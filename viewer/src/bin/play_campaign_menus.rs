//! The front end's campaign path (#226; viewer/docs/menu.md § Campaign): CAMPAIGN on the main
//! menu, then CAMPAIGN TYPE, SELECT PROFILE, SELECT CAMPAIGN, ENTER NAME, SELECT DIFFICULTY,
//! SELECT MISSION (#742, a saved campaign's) and JOIN CAMPAIGN, as take01 goes through them
//! (todo/28-tutorial/, 6.8-35.4 s); START on JOIN CAMPAIGN starts the campaign taken (a new one or a
//! saved one, #741) at the difficulty chosen, at the mission and zone SELECT MISSION took (or where
//! the campaign resumes when that list is passed): its zone's briefing movies (play_briefing.rs),
//! LOADING and the zone (a new campaign's the tutorial). A child of play_menu.rs.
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
//!    a later screen on the campaign taken (take06 36.8 s). Up / Down step the row as the listbox's
//!    input takes them (0x102820): held at the ends with no sound, the move sound only when the row
//!    changed (`step_listbox`; #797).
//!  * SELECT PROFILE's buttons (#744): A takes the profile (FUN_000f55b0: in force, play_profiles.rs) or
//!    starts New Profile; Y is New Profile from any row (0xf66b0); X on a made profile asks "Are you sure
//!    you wish to delete this profile and lose its settings?" (FUN_00101e50: the message box alone over the
//!    background, take03 2.8 s; A deletes, FUN_00101e10, B keeps) and does nothing on the built-ins and New
//!    Profile, whose Delete Profile legend is grey (take03 17.3 s). New Profile (FUN_00101d30) opens the
//!    profile's ENTER NAME (h_105c24bb) on "PLAYER" and the first free number (0x7e310; take01 15.0 s), or
//!    the box "You have already created the maximum number of player profiles." at the limit; its DONE
//!    makes the profile ("Saving...", 0x7dbc0) and opens PROFILE OPTIONS (h_edfe1721, play_settings_menu.rs's
//!    page `PROFILE_TAB`: take01 18.1 s), or shows the refusal in the box, A only, whose A brings SELECT
//!    PROFILE back on New Profile (FUN_00101ef0; take04: an empty name, DEFAULT, a name taken; a
//!    campaign's name is taken too, #774: `profile_name_input`). PROFILE
//!    OPTIONS' A saves the options ("Saving...", 0x7df10) and goes on to SELECT CAMPAIGN with the new profile
//!    chosen (FUN_000f0780; take01 23.6 s); its B drops the page's changes and brings SELECT PROFILE back on
//!    the new profile (Reloaded's own: no take shows that B, and the game's menu sequence would go back to
//!    ENTER NAME, whose DONE would then refuse the name it has just made).
//!  * SELECT PROFILE from OPTIONS (#771: the game's OPTIONS menu's PROFILE OPTIONS button runs the sequence
//!    h_f337967a, SELECT PROFILE then PROFILE OPTIONS; Reloaded's is the OPTIONS screen's PROFILE tab,
//!    `open_profile_list`, `Path::options`): the same list and legends without DEFAULT and INVERTED (0x105e90:
//!    FUN_00101a30's second argument 0; todo/settings-epic/ take01b and take03: the made ones and "New Profile"),
//!    opening on the row last acted on there, else on the profile in force's where it has a row, else the first
//!    (`Profiles::list_row`: the OPTIONS controller's +4, read from the code, not filmed). A edits the row's
//!    profile in PROFILE OPTIONS and takes none (FUN_001050a0: no GARNER check), New Profile goes through ENTER
//!    NAME to it, and its A (saved) or B (dropped) comes back to the list on that row (todo/settings-epic/ take03
//!    105 s, 123 s); B goes back to OPTIONS.
//!  * SELECT CAMPAIGN's buttons (#741, FUN_000f3fb0): A on a campaign reads it (`Saves::load_unless_locked`) and
//!    goes to SELECT DIFFICULTY on the campaign's own, or shows "Unable to load ..." in the box; A on New Campaign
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
//!    (`saves::name_refusal`, then `Saves::create`); a name refused (the game's words: taken, by a
//!    campaign or a made profile (#774), reserved, past the limit) gives the box (FUN_00102300). The
//!    box's A goes back to SELECT CAMPAIGN on New Campaign (take04's profile's, 11 s). Both ENTER NAMEs
//!    take the PC's keyboard too (#878, Reloaded's own: `keys_input`, `typing`).
//!  * SELECT DIFFICULTY: STANDARD, HARD, BRUTAL, opening on the session's (FUN_000f1340: a new
//!    campaign's STANDARD, a saved one's own); A stores game-options' -4, 0 or 4 (FUN_000f13c0).
//!  * JOIN CAMPAIGN: the panel and four quadrant menus (232 x 129) the controller places: the
//!    first controller's character choice h_ebad668d (its profile's name, the selected character's
//!    picture, "Select Character" and the character spinner), after A its ready line h_e3cb03c9
//!    ("Controller 1 ready! Press START to begin!", FUN_000f2700), the others' h_1ca7cb7b ("Press
//!    START to Join"). The spinner lists the zone's available squad members in squad order
//!    (`join_characters`: the session's +0xf4, FUN_00080f20: the squad members the zone has). The
//!    extra marines that fill its missing members' places (FUN_00080ff0, the V-squad) are left to
//!    co-op players 2-4, not this single-player choice (Reloaded's own). Left / Right or the wheel
//!    scroll them (wrapping) with the change sound, and START begins as the selected one
//!    (`Campaign::start`'s `last_character`).
//!
//! START on JOIN CAMPAIGN starts the campaign taken (#741): its flags (a new one's the defaults, a
//! saved one's as its file holds them) with the difficulty written (play_flags.rs
//! `Campaign::start`), at the mission and zone SELECT MISSION took (play_campaign_saves.rs
//! `start_level_for`; a new campaign's first mission, or the save's own zone when the list is passed),
//! saved there (`campaign_saves::restart`, 0x7ede0) and
//! made the install file's last campaign (`campaign_saves::played`, FUN_00102210: the `GlobalData`
//! resource, with the profile in force its last profile); the status
//! line's "Saving...", "Saving Campaign...", "Saving..." (take01 35.85-38.38 s: 1, 1 and 0.5 s) over
//! the zone's pre-movies, then LOADING and the zone. The take freezes the screen for about half a
//! second after DONE and after START while the game saves (20.56-20.97 s, 35.35-35.83 s): Reloaded
//! writes its small files and goes on at once.
//!
//! SELECT MISSION is #742's: a saved campaign's missions through its progress, the first locked one,
//! the resumed mission on opening, and the replay warning. QUICK CAMPAIGN and RESUME LAST are #743's:
//! each button is enabled by the game's own tests (`TypeState`, FUN_000f7340 / FUN_000f7560) and
//! drawn in the style's disabled colour when not; QUICK CAMPAIGN (A, FUN_000f7230) makes "QUICK%03d"
//! (the first free, 0x7e1f0 as 0xf7340 asks), stores the last campaign and profile (FUN_00102210),
//! starts the first mission's first zone at STANDARD (0x7c750 with game-options' easy, -4), saves it
//! (0x7ede0) and plays its pre-movies; RESUME LAST (A, 0xf7140) reads the last campaign, puts its
//! last profile in force, starts the zone its `RESUME_ZONE` names at STANDARD, saves it and plays its
//! pre-movies, with no profile, campaign, difficulty or mission screen. HOST SESSION (#788, the product
//! owner's D5) runs the host's path (play_host_menu.rs: the game's sequence h_e9d283fc, SELECT PROFILE,
//! Reloaded's SESSION NAME, SELECT CAMPAIGN, SELECT DIFFICULTY, SELECT MISSION, then WAITING FOR PEERS in
//! JOIN CAMPAIGN's place); JOIN SESSION opens the session list, CAMPAIGN SESSIONS (#789,
//! play_join_menu.rs: the game's h_17106743, the list, WAITING FOR PEERS as a client, JOIN). CAMPAIGN TYPE's texts are in
//! Reloaded's words for the Xbox ones (D2, as the MULTIPLAYER panels': its bands LOCAL PLAY and NETWORK
//! PLAY, "on one PC", "on 2 to 4 PCs over a network"). SELECT PROFILE's panel (#745, play_profile_stats.rs
//! `ProfilePanel`; `profile_panel`) shows the selected made profile's saved stats, nothing for a built-in or
//! New Profile: the labels, the Campaign and DM/SDM columns and the records lines, at once (the six items
//! have no animation), the records line stepping in place every 10 s (`animate`). The game's animations: the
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
//! **The mouse** (Reloaded's own: the game has none) works on the path as on the main menu and the
//! MULTIPLAYER submenu (play_menu.rs `Item::Campaign`, `point`): every control has an invisible
//! target over its data box. Pointing at a button of CAMPAIGN TYPE or SELECT DIFFICULTY, a row of
//! SELECT PROFILE or SELECT CAMPAIGN or a key of ENTER NAME picks it (the move sound); a click picks
//! it and acts as A there (a button, a row, SELECT MISSION's middle picture or JOIN CAMPAIGN's first
//! quadrant). A click on a list's arrow steps it (as Up / Down), on SELECT MISSION's side pictures
//! or arrows scrolls the carousel, on JOIN CAMPAIGN's spinner arrows scrolls the character spinner
//! (the rest of the first quadrant joins), and on a legend does its button (A Select, B Back, Y
//! New Profile, X Delete when the legend is lit); the message box's A Accept and B Back are
//! targets too. The wheel scrolls SELECT MISSION's carousel and JOIN CAMPAIGN's character spinner
//! (up previous, down next, wrapping) with the scroll sound.
//!
//! The helpers that draw a game-options menu (`pictures`, `buttons`, `texts`, `legend`,
//! `step_pick`) also draw the MULTIPLAYER submenu, CAMPAIGN TYPE's twin (play_multiplayer_menu.rs,
//! #310), and the OPTIONS screen's panel, title and legends (play_settings_menu.rs, #507).

use std::collections::HashMap;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bf_viewer::bf::campaign::Campaign as Missions;
use bf_viewer::bf::character::{CampaignLevel, Game, GameCharacter, GameTeamColor};
use bf_viewer::bf::gameflags::GameFlags;
use bf_viewer::bf::hash::h;
use bf_viewer::bf::menus::{GameMenu, GameMenus, ItemKind, Keyboard, MenuItem, MenuStyle};

use super::super::briefing::{self, List, Then};
use super::super::campaign_saves::{self, CampaignSaves};
use super::super::flags::{self as play_flags};
use super::super::fonts::{self, record_text, Across, Record, RecordText, HEADING24};
use super::super::mission::{self, endmenu};
use super::super::profile_stats::{self, ProfilePanel};
use super::super::profiles::{ProfileParams, Profiles};
use super::super::saves::{self, CampaignSave, GlobalData, Kind, Saves};
use super::super::triggers::panels::{legend_icon, ICON12_ATLAS};
use super::super::unlocks;
use super::options::{self, Leave, OptionsParams};
use super::text_entry;
use super::{play, Asked, Clock, Held, Item, Menu, Screen, Sfx, ECHO_COLOR, ECHO_PULSE, ECHO_SCALE, ECHO_TIME, FADE_TIME, SLIDE_FROM, SLIDE_TIME,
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
/// SELECT MISSION (h_16ddaa42), between SELECT DIFFICULTY and JOIN CAMPAIGN in the campaign
/// sequence (#742): a mission's preview carousel, its name, day, planet and status, the best score
/// over the mission's max and its medals. A new campaign skips it (FUN_000f3fb0).
const M_SELECT: u32 = 0x16DD_AA42;
pub(super) const M_JOIN: u32 = 0x0130_D4E8;
/// JOIN CAMPAIGN's quadrant menus: a controller choosing its character (h_ebad668d), ready
/// (h_e3cb03c9), and a free controller's (h_1ca7cb7b).
pub(super) const M_CHARACTER: u32 = 0xEBAD_668D;
pub(super) const M_READY: u32 = 0xE3CB_03C9;
pub(super) const M_FREE: u32 = 0x1CA7_CB7B;
/// Where JOIN CAMPAIGN's controller puts the four quadrant menus (232 x 129 each, the first
/// controller's at the top left): h_1ca7cb7b's own place, (68, 114), and its neighbours. take01
/// at 31.5 s: the quadrants' lines at x 68, 300 and 531, y 114, 243 and 371.
pub(super) const QUADRANTS: [Vec2; 4] = [Vec2::new(68.0, 114.0), Vec2::new(300.0, 114.0), Vec2::new(68.0, 243.0), Vec2::new(300.0, 243.0)];
/// A quadrant menu's size (232 x 129: the frame picture h_13e86bd6 in the quadrant menus
/// h_ebad668d and h_1ca7cb7b).
pub(super) const QUADRANT_SIZE: Vec2 = Vec2::new(232.0, 129.0);
/// The quadrant items the code fills: the profile's name (h_f420b712), the character's picture
/// (h_0aecc0f9), the lock over a locked one (h_139b76d9, left out: the campaign's characters
/// aren't locked) and the character spinner (h_f39f1075, a value control h_fbe6d17c).
pub(super) const I_PROFILE_NAME: u32 = 0xF420_B712;
pub(super) const I_PORTRAIT: u32 = 0x0AEC_C0F9;
pub(super) const I_LOCK: u32 = 0x139B_76D9;
const SPINNER: u32 = 0xFBE6_D17C;
/// Tex's picture (campaign-bf.xmb `<squad-char char-id="tex" h_1b561f3f>`, 128 x 128) and his
/// name (h_eccb7800 "Tex", mp_tex's h_07f2f670 in game-options): the fallback when JOIN CAMPAIGN's
/// character list is empty (the list itself is `join_characters`).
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
/// The legend item names the path's screens share (game-options h_f9728897, h_14761942,
/// h_e61ae053, h_e37b5c35, h_1a6884c5, h_16ddaa42, h_0130d4e8, h_0ec41ef2): the A Select legend
/// (h_0499ce0b, "Select", or "Accept" on ENTER NAME), the B Back legend (h_0e8204a4, "Back") and
/// the Y New Profile legend (h_0955f252, SELECT PROFILE's). The B legend is left out of a box that
/// takes A alone (the game's +0x34 box: take04's refusals show "Accept" alone).
const I_SELECT: u32 = 0x0499_CE0B;
const I_BOX_BACK: u32 = 0x0E82_04A4;
const I_NEW_PROFILE: u32 = 0x0955_F252;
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
/// SELECT MISSION's static texts (#742; game-options-en.xml h_16ddaa42): the mission's name
/// (h_e33b8410), "Day: %d" (h_e9251f1c, item h_fd3cbb90), "Planet: %s" (h_fa5634c8, item
/// h_fd3139ce), the status line (h_15a70377, item h_0d9b27ca) and the best score (h_173ebcaf,
/// item `score`).
const S_MISSION_DAY: u32 = 0xE925_1F1C;
const S_MISSION_PLANET: u32 = 0xFA56_34C8;
const S_MISSION_STATUS: u32 = 0x15A7_0377;
const S_MISSION_SCORE: u32 = 0x173E_BCAF;
/// The item names the code fills (game-options-en.xml h_16ddaa42): the texts' own, and `score`.
const I_MISSION_NAME: u32 = 0xE33B_8410;
const I_MISSION_DAY: u32 = 0xFD3C_BB90;
const I_MISSION_PLANET: u32 = 0xFD31_39CE;
const I_MISSION_STATUS: u32 = 0x0D9B_27CA;
const I_MISSION_SCORE: u32 = h("score");
/// QUICK CAMPAIGN's item name (h_00245356, game-options h_f9728897) and the prefix of its name
/// (h_13e3990c "QUICK", 0x7e1f0 as 0xf7340 asks: S.vt+0x19c(1)). RESUME LAST's item name is
/// h_1b744c5f; both descriptions are the buddy-controls h_f7c4f81f and h_1a8355c0.
const I_QUICK: u32 = 0x0024_5356;
const S_QUICK: u32 = 0x13E3_990C;
const I_RESUME: u32 = 0x1B74_4C5F;
/// The status words (h_f3ae1eda, h_e707e3e5, h_0353c137, h_f2c845f8): a mission not yet open, the
/// one the campaign is in, one completed, and one open but not done.
const S_LOCKED: u32 = 0xF3AE_1EDA;
const S_IN_PROGRESS: u32 = 0xE707_E3E5;
const S_MISSION_COMPLETE: u32 = 0x0353_C137;
const S_AVAILABLE: u32 = 0xF2C8_45F8;
/// The replay warning (h_1ec45449): "%s" is the mission whose progress another mission's start
/// loses (take07b's box, #742).
const S_REPLAY_WARNING: u32 = 0x1EC4_5449;
/// SELECT MISSION's four 32 x 32 icon items, left to right (game-options-en.xml h_16ddaa42;
/// #742, the B2 contact sheet): DNA at 392, then BRUTAL, HARD and STANDARD at 428, 464 and 500,
/// y 338. The data has no fifth item for the no-loss medal (`h_fde1e1bc` is the code's name,
/// absent from the menu).
const MEDAL_ITEMS: [(u32, f32); 4] = [(0xF457_7A0D, 392.0), (0xEA6F_5480, 428.0), (0xE6D2_4452, 464.0), (0xF290_87B3, 500.0)];
/// The medals' textures (#742, from play_endmenu.rs's end screen and the menus' own): completed
/// and all-cash per difficulty, their dim placeholders, and DNA's and its dim.
const MEDAL_COMPLETE: [u32; 3] = [0xEF02_24C4, 0x12E4_A006, 0x001B_DB97];
const MEDAL_CASH: [u32; 3] = [0xE3FA_BE34, 0x1E1C_3AF6, 0x0CE3_4167];
const MEDAL_DIM: [u32; 3] = [0xF7F1_7ABC, 0x106F_E748, 0x1A56_C51C];
const MEDAL_DNA: u32 = 0x08B1_797B;
const MEDAL_DNA_DIM: u32 = 0x0897_75D1;
/// The carousel's three preview pictures (h_e1e43af2 at 106 102, 394 x 140; the pictures 128 x
/// 128), as play_menu.rs's MULTIPLAYER has them: the ones beside the selected mission at x 106 and
/// 372, the selected at 239, all at y 108; its arrows (texture h_158f87c1) at x 76 and 509.
const CAROUSEL_AT: [Vec2; 3] = [Vec2::new(106.0, 108.0), Vec2::new(239.0, 108.0), Vec2::new(372.0, 108.0)];
const CAROUSEL_SIZE: Vec2 = Vec2::new(128.0, 128.0);
const ARROW: u32 = 0x158F_87C1;
const ARROW_AT: [f32; 2] = [76.0, 509.0];
const ARROW_SIZE: Vec2 = Vec2::new(20.0, 128.0);
/// The padlock over a locked mission's picture (the carousel style h_03268196's texture-2,
/// h_eb0422cc: 64 x 64, centered in the 128-unit picture) and the tint its picture takes (the style's
/// `color-disabled` 100 100 100 200). take06 48.8 s: the locked mission's picture is dark, the padlock
/// is over it, and its name, day and planet are blank.
const LOCK: u32 = 0xEB04_22CC;
const LOCK_SIZE: f32 = 64.0;
const LOCKED_TINT: Color = Color::srgba_u8(100, 100, 100, 200);
/// The hairline round the selected preview (2 units, as the MULTIPLAYER carousel's: play_menu.rs).
const SELECTED_BORDER: f32 = 2.0;
/// The carousel's scroll sound (h_1dffc5a1, play_menu.rs's SND_CHANGE).
const SND_CHANGE: u32 = 0x1DFF_C5A1;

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
    /// SELECT MISSION (h_16ddaa42), #742: the campaign's open missions, the one taken in `Path::mission`
    SelectMission,
    Join,
    /// New Profile's ENTER NAME (h_105c24bb)
    ProfileName,
    /// PROFILE OPTIONS (h_edfe1721): the new profile's, or (#771) a row's of OPTIONS' list
    ProfileOptions,
    /// the message box (h_0ec41ef2) of Delete Profile's question or a refusal (`Path::ask`), alone over the
    /// background
    ProfileBox,
    /// the message box of SELECT CAMPAIGN (#741): Delete Campaign's question, a refusal (New Campaign at the
    /// limit, a campaign that doesn't read, ENTER NAME's DONE) or one of the list's messages; its parent is
    /// SELECT CAMPAIGN (play_menu.rs `b_target`), which closing it steps back to
    CampaignBox,
    /// SELECT MISSION's replay question (#742): another mission's start would lose the progress of
    /// the one the campaign resumes in; A goes on to JOIN CAMPAIGN, B back to SELECT MISSION
    MissionBox,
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
            Step::SelectMission => M_SELECT,
            Step::Join => M_JOIN,
            Step::ProfileName => M_PROFILE_NAME,
            Step::ProfileOptions => M_PROFILE_OPTIONS,
            Step::ProfileBox | Step::CampaignBox | Step::MissionBox => options::M_MESSAGE_BOX,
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
    /// SELECT MISSION's replay question (#742, h_1ec45449): the name of the mission whose progress
    /// another mission's START loses; A goes on, B back to SELECT MISSION
    Replay(String),
}

/// Where the player is on the path: each screen's choice.
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Path {
    /// CAMPAIGN TYPE's button (0 CAMPAIGN .. 4 JOIN SESSION)
    kind: usize,
    /// SELECT PROFILE's row (0 DEFAULT, 1 INVERTED, the made profiles, then New Profile:
    /// play_profiles.rs `Profiles::rows`) and, of the rows shown (from `first_row`), the first in view (a
    /// list longer than its display count scrolls)
    profile: usize,
    top: usize,
    /// SELECT PROFILE opened from OPTIONS (#771, `open_profile_list`): without the built-ins, its A editing the
    /// row's profile and its B back to OPTIONS
    options: bool,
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
    /// SELECT MISSION's row, in `mission_rows`' order, when the screen was on the path: None when
    /// SELECT DIFFICULTY passed it (a new campaign, or no save's mission list)
    mission: Option<usize>,
    /// JOIN CAMPAIGN: the first controller has picked its character
    joined: bool,
    /// JOIN CAMPAIGN: the character the spinner picked (its type hash), None until it is moved:
    /// the spinner opens on the saved campaign's last character when the zone has it, else the
    /// first (Tex)
    character: Option<u32>,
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

    /// The first of `Profiles::rows`' rows SELECT PROFILE shows: the built-ins' first, or from OPTIONS (#771),
    /// whose list the game fills without them (0x105e90), the first made profile's.
    fn first_row(&self) -> usize {
        if self.options { super::super::profiles::BUILT_IN_ROWS } else { 0 }
    }
}

/// Something of the path to point at with the mouse (play_menu.rs `Item::Campaign`): a button of
/// CAMPAIGN TYPE or SELECT DIFFICULTY (its index), a row of SELECT PROFILE or SELECT CAMPAIGN
/// (its index), a list's arrow (up), a legend, a key of ENTER NAME's keyboard (its index), a place
/// on SELECT MISSION's carousel (offset from the middle: -1 the left picture or arrow, 0 the
/// middle picture, 1 the right), JOIN CAMPAIGN's first quadrant, or its character spinner's arrow
/// (true left / previous, false right / next).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Target {
    Button(usize),
    Row(usize),
    Arrow(bool),
    Legend(Legend),
    Key(usize),
    Carousel(i32),
    Join,
    JoinArrow(bool),
}

/// What a legend of the path's screens does when clicked: its button's action there (A Select,
/// B Back, X Delete, Y New Profile).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Legend {
    Select,
    Back,
    Delete,
    NewProfile,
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
    pub(super) fn pick(&mut self, to: usize, rows: usize, shown: usize) {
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
    pub(super) fn top(&self) -> usize {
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
    /// (h_e8047c6d), the characters' pictures (the squad members' and the extra marines') and the
    /// legends' icon font (ICON12_ATLAS); the OPTIONS screen's panel (h_e462c760's pieces)
    textures: Vec<(u32, Rgba)>,
    /// see CampaignMenus
    difficulties: [i64; 3],
    missions: Missions,
    /// campaign-bf's levels (`Game::campaign`): SELECT MISSION's data (#742)
    levels: Vec<CampaignLevel>,
    default_flags: GameFlags,
    /// game-options' `<character>` entries (`Game::option_characters`): the squad members' names
    /// by their pictures (JOIN CAMPAIGN's character spinner)
    characters: Vec<GameCharacter>,
    /// game-options' `<team-color>` entries (`Game::team_colors`): the matches' join page's deathmatch
    /// teams (#786, play_multiplayer_menu.rs)
    team_colors: Vec<GameTeamColor>,
}

/// The path's data in the world (see CampaignData): the textures as images with their sizes.
#[derive(Resource)]
pub struct CampaignMenus {
    /// game-options' menus, styles and picture sets (the MULTIPLAYER submenu draws from CAMPAIGN
    /// TYPE's too, and the matches' panels, rules pages and "not available yet" box from their own
    /// records: play_multiplayer_menu.rs, #785)
    pub(super) menus: GameMenus,
    /// each texture's image and its own size
    pub(super) images: HashMap<u32, (Handle<Image>, Vec2)>,
    /// game-options' `<difficulty-settings>`: STANDARD, HARD, BRUTAL's n (-4, 0, 4)
    difficulties: [i64; 3],
    /// campaign-bf's missions (`Game::missions`): the level START plays and the days the campaign's
    /// save sets its progress by (#741, play_campaign_saves.rs)
    missions: Missions,
    /// campaign-bf's levels (`Game::campaign`): SELECT MISSION's names, planets, ids and previews (#742)
    levels: Vec<CampaignLevel>,
    /// a new campaign's flags, common's default-gameflags (`Game::default_flags`): a new campaign's
    /// file holds them (0x7e570), and a saved one's file is read over them (#741)
    default_flags: GameFlags,
    /// game-options' `<character>` entries (`Game::option_characters`): the squad members' names
    /// by their pictures (JOIN CAMPAIGN's character spinner; the matches' join page's characters,
    /// #786)
    pub(super) characters: Vec<GameCharacter>,
    /// game-options' `<team-color>` entries (`Game::team_colors`): the matches' join page's deathmatch
    /// teams and their flags (#786, play_multiplayer_menu.rs)
    pub(super) team_colors: Vec<GameTeamColor>,
}

/// Gather the path's data (see CampaignData).
pub fn gather(game: &mut Game) -> CampaignData {
    let menus = game.menus.clone();
    let mut wanted: Vec<u32> = vec![TEX_PICTURE, ICON12_ATLAS, ARROW, LOCK];
    // JOIN CAMPAIGN's character spinner: the squad members' pictures
    wanted.extend(game.missions.squad_pictures.iter().copied());
    // SELECT MISSION's dynamic pictures (#742): its medals and the missions' previews
    wanted.extend(MEDAL_COMPLETE);
    wanted.extend(MEDAL_CASH);
    wanted.extend(MEDAL_DIM);
    wanted.extend([MEDAL_DNA, MEDAL_DNA_DIM]);
    wanted.extend(game.campaign.iter().map(|l| l.preview));
    // the matches' join page (#786, play_multiplayer_menu.rs): the deathmatch teams' flags and every
    // character's picture (a squad deathmatch squad's members are game-options characters), and
    // Reloaded's squads' members' select pictures (#795, `SquadMember::picture`: splash_screen's, which
    // play_menu.rs `gather` has loaded by now, `Game::load_picture_sources`; the Red Hand's Reloaded's
    // own, which `Game::texture_rgba` makes)
    wanted.extend(game.team_colors.iter().map(|t| t.flag));
    wanted.extend(game.option_characters.iter().map(|c| c.picture));
    wanted.extend(bf_viewer::bf::character_class::RELOADED_SQUADS.iter().flat_map(|s| s.members().map(|m| m.picture)));
    // (and the OPTIONS screen's menus: its panel, the spinner's arrows; play_settings_menu.rs; the
    // matches' panels and rules pages, play_multiplayer_menu.rs, #785, and their join page's quadrants,
    // #786; WAITING FOR PEERS and its rows, play_host_menu.rs, #788; the session list and its rows' bar,
    // play_join_menu.rs, #789)
    let path = [M_TYPE, M_PROFILE, M_SLOT, M_NAME, M_DIFFICULTY, M_SELECT, M_JOIN, M_CHARACTER, M_READY, M_FREE, M_PROFILE_NAME];
    for m in path.into_iter().chain(super::options::MENUS).chain(super::multiplayer::MENUS).chain(super::multiplayer::JOIN_MENUS)
        .chain(super::host::MENUS).chain(super::join::MENUS) {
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
    // (the results' folders aren't in default-gameflags: make them, so a save's results read in)
    let mut default_flags = game.default_flags.clone();
    super::super::flags::ensure_mission_results(&mut default_flags, &game.missions);
    // (the game's own defaults carry the folders too: a mission's end saves over them, play_endmenu.rs)
    game.default_flags = default_flags.clone();
    CampaignData { menus, textures, difficulties: game.difficulty_settings.unwrap_or([-4, 0, 4]), missions: game.missions.clone(),
                   levels: game.campaign.clone(), default_flags, characters: game.option_characters.clone(), team_colors: game.team_colors.clone() }
}

/// Put the path's data in the world (its textures as images).
pub fn install(world: &mut World, data: CampaignData) {
    let CampaignData { menus, textures, difficulties, missions, levels, default_flags, characters, team_colors } = data;
    let mut assets = world.resource_mut::<Assets<Image>>();
    let images = textures.into_iter().map(|(t, (w, hgt, px))| (t, (assets.add(Image::new(
        bevy::render::render_resource::Extent3d { width: w, height: hgt, depth_or_array_layers: 1 },
        bevy::render::render_resource::TextureDimension::D2, px, bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
        bevy::asset::RenderAssetUsages::default())), Vec2::new(w as f32, hgt as f32)))).collect();
    world.insert_resource(CampaignMenus { menus, images, difficulties, missions, levels, default_flags, characters, team_colors });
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

impl PathParams<'_> {
    /// The path's data, for the mouse's handler (`point`).
    pub(super) fn cm(&self) -> Option<&CampaignMenus> {
        self.cm.as_deref()
    }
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
/// A text on a menu whose sounds are off: a typed title on it types in with no clicks (the typing
/// text's next character sends its click only while its menu's +0x66 bit 0 is set, 0x10aa53-0x10aa89;
/// FUN_000f3520 clears the bit on a client's WAITING FOR PEERS, 0xf377f-0xf37a5: play_host_menu.rs
/// `draw_peers`, #789).
#[derive(Component)]
pub(super) struct Quiet;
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
/// A line of SELECT PROFILE's records items (#745, `profile_panel`): its item (play_profile_stats.rs
/// `RECORD_ITEMS`), its line in it, and the item's width (its lines' layout), so the 10 s step changes its
/// text in place (`animate`) and the screen isn't made again (which would start the list's echo over).
#[derive(Component)]
pub(super) struct PanelLine {
    item: u32,
    line: usize,
    width: f32,
}

/// What CAMPAIGN TYPE's two conditional buttons test when the screen opens (#743): QUICK CAMPAIGN
/// (FUN_000f7340) needs a free "QUICK%03d" name (S.vt+0x19c(1); its more-than-9-free-blocks test is
/// the console's disk, dropped on PC: #743's out of scope); RESUME LAST (FUN_000f7560) needs the
/// install file's last campaign on the disk, its `RESUME_ZONE` a zone of one of its missions
/// (S.vt+0xd4 and +0x74), and its last profile (+8) on the disk (S.vt+0x18c).
#[derive(Clone, Default, Debug)]
pub(super) struct TypeState {
    /// the free quick campaign's name, None when no "QUICK%03d" is free (or 32 campaigns saved)
    quick: Option<String>,
    /// the last campaign read, when RESUME LAST is enabled
    resume: Option<CampaignSave>,
}

impl TypeState {
    /// Whether CAMPAIGN TYPE's item is enabled: QUICK CAMPAIGN and RESUME LAST by their tests, the
    /// others (CAMPAIGN, the System Link entries) always as the data has them.
    fn enabled(&self, item: &MenuItem) -> bool {
        match item.name {
            I_QUICK => self.quick.is_some(),
            I_RESUME => self.resume.is_some(),
            _ => true,
        }
    }
}

/// CAMPAIGN TYPE's tests (`TypeState`, #743): reads the campaigns' folder for QUICK CAMPAIGN's name
/// and, for RESUME LAST, the install file's last campaign and last profile. The saves folder's list
/// is read as SELECT CAMPAIGN reads it (the store's own); its messages aren't queued here, the
/// screen's opening reads them (`kept.told`).
pub(super) fn type_state(cm: &CampaignMenus, saves: Option<&mut Saves>, global: Option<&GlobalData>, profiles: Option<&Profiles>,
              strings: &HashMap<u32, String>) -> TypeState {
    let Some(saves) = saves else { return TypeState::default() };
    let mut state = TypeState::default();
    let word = string(strings, S_QUICK);
    let word = if word.is_empty() { "QUICK".to_string() } else { word };
    let names = saves.list(Kind::Campaign).names;
    state.quick = campaign_saves::default_name(&names, &held_for_campaign(saves, profiles), &word);
    let (Some(global), Some(profiles)) = (global, profiles) else { return state };
    let (Some(last), Some(profile)) = (global.last_campaign.as_deref(), global.last_profile.as_deref()) else { return state };
    if profiles.named(profile).is_none() {
        return state;
    }
    // (one that can't be read leaves RESUME LAST off; a lock doesn't mark the file)
    if let Ok(Some(save)) = saves.load_unless_locked::<CampaignSave>(last, &cm.default_flags) {
        if resume_mission(cm, &save.flags).is_some() {
            state.resume = Some(save);
        }
    }
    state
}

/// The names a new campaign's default passes over beside the campaigns listed (Reloaded's own,
/// `campaign_saves::default_name`): the files of the campaigns' and the profiles' folders (`Saves::stems_in_use`)
/// and the profiles made this run (a run without a saves folder has no files).
fn held_for_campaign(saves: &Saves, profiles: Option<&Profiles>) -> Vec<String> {
    let mut held = saves.stems_in_use(Kind::Campaign);
    held.extend(profiles.map_or_else(Vec::new, Profiles::made_names));
    held
}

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

/// An invisible mouse target over a box of the screen (as the main menu's, the MULTIPLAYER
/// submenu's and the map editor menu's, play_editor_menu.rs `target`).
fn target(commands: &mut Commands, screen: Entity, at: Vec2, size: Vec2, t: Target) {
    commands.spawn((Button, Item::Campaign(t), super::super::hud::at(at.x, at.y, size.x, size.y), ChildOf(screen)));
}

/// What a legend's item name asks: A Select, B Back, X Delete, Y New Profile.
fn legend_target(name: u32) -> Option<Legend> {
    match name {
        I_SELECT => Some(Legend::Select),
        I_BOX_BACK => Some(Legend::Back),
        I_DELETE => Some(Legend::Delete),
        I_NEW_PROFILE => Some(Legend::NewProfile),
        _ => None,
    }
}

/// A listbox's mouse targets (`list` draws the same boxes): the rows in view, `n` in all from
/// `top` (`shown` in the item's height), and the arrows above and below when its style has the
/// arrow texture in `cm.images`.
fn list_target_boxes(cm: &CampaignMenus, menu: &GameMenu, top: usize, n: usize) -> Vec<(Target, Vec2, Vec2)> {
    let mut out = vec![];
    for item in &menu.items {
        let ItemKind::List { rows, .. } = item.kind else { continue };
        let shown = (rows as usize).max(1);
        let style = cm.menus.styles.get(&item.style).cloned().unwrap_or_default();
        let corner = menu.at + item.at;
        let pitch = item.size.y / shown as f32;
        for k in top..(top + shown).min(n) {
            out.push((Target::Row(k), Vec2::new(corner.x, corner.y + (k - top) as f32 * pitch), Vec2::new(item.size.x, pitch)));
        }
        if let Some((_, own)) = cm.images.get(&style.textures[0]) {
            let x = corner.x + (item.size.x - own.x) * 0.5;
            out.push((Target::Arrow(true), Vec2::new(x, corner.y - own.y), *own));
            out.push((Target::Arrow(false), Vec2::new(x, corner.y + item.size.y), *own));
        }
    }
    out
}

/// A screen's static texts (see `endmenu::text_item`), but for the buttons' descriptions not
/// selected (`hidden`) and the ones the code fills (`filled`: their text, or left out): each with
/// its animations (fade in; the title typed), which run on from when the screen opened. Returns the
/// nodes made (a page whose menu has its sounds off marks them `Quiet`).
#[allow(clippy::too_many_arguments)]
pub(super) fn texts(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, strings: &HashMap<u32, String>, menu: &GameMenu, origin: Vec2,
                    hidden: &[u32], filled: &dyn Fn(u32) -> Option<Option<String>>) -> Vec<Entity> {
    let mut made = vec![];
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
        made.extend(nodes);
    }
    made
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
    buttons_draw(commands, screen, cm, menu, pick, now, word, &|_| true)
}

/// CAMPAIGN TYPE's buttons (#743): QUICK CAMPAIGN and RESUME LAST in the style's `color-disabled`
/// when their tests fail (FUN_000ef3a0: a disabled item is drawn in its disabled colour, selected or
/// not), the others as `buttons`.
#[allow(clippy::too_many_arguments)]
fn buttons_state(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, strings: &HashMap<u32, String>, menu: &GameMenu, pick: usize,
                 now: f32, state: &TypeState) -> Vec<u32> {
    buttons_draw(commands, screen, cm, menu, pick, now, &|id| string(strings, id), &|item| state.enabled(item))
}

/// `buttons_worded` with each item's enabled state from `enabled`: a disabled item has its style's
/// disabled colour (FUN_000ef3a0), selected or not; its description shows as any selected button's.
#[allow(clippy::too_many_arguments)]
fn buttons_draw(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, menu: &GameMenu, pick: usize, now: f32,
                word: &dyn Fn(u32) -> String, enabled: &dyn Fn(&MenuItem) -> bool) -> Vec<u32> {
    let mut hidden = vec![];
    let all: Vec<&MenuItem> = menu.items.iter().filter(|i| matches!(i.kind, ItemKind::Button { .. })).collect();
    for (k, item) in all.iter().enumerate() {
        let ItemKind::Button { text, buddies } = &item.kind else { continue };
        if k != pick {
            hidden.extend(buddies);
        }
        let style = cm.menus.styles.get(&item.style).cloned().unwrap_or_default();
        let record = fonts::record_of(&style);
        let colour = (if !enabled(item) { style.disabled } else if k == pick { style.selected.or(style.color) } else { style.color })
            .map_or(Color::WHITE, rgba);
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

/// A value spinner (`<h_fbe6d17c>`, the game's text-spinner) as its draw (0x10c490) lays it out
/// (#785, the matches' rules pages): `value` centred in its box in its style's font with a black
/// shadow (the OPTIONS screen's value has it: play_settings_menu.rs `row_nodes`), in the style's
/// `color-normal`, or its `color-selected` while `selected` (a button's buddies take its selected bit:
/// 0x1094e0); while selected the style's `texture-1` (the arrows, h_158f87c1) at its own size at the
/// box's left edge and mirrored at its right, centred down. The style's h_f679aef5 fill isn't drawn
/// (OPTIONS' value leaves it out too). The value slides and fades in with the item's own animations,
/// as a button's words do; the arrows stand at full from the first frame (Reloaded's simplification),
/// and neither pulses, though the game's selected spinner does (its style leaves the selection pulse on,
/// FUN_000fbdd0; the arrows' colour block, 0x10c600): not done here.
pub(super) fn spinner(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, origin: Vec2, item: &MenuItem, value: &str, selected: bool) {
    let style = cm.menus.styles.get(&item.style).cloned().unwrap_or_default();
    let record = fonts::record_of(&style);
    let corner = origin + item.at;
    let colour = if selected { style.selected.or(style.color) } else { style.color }.map_or(Color::WHITE, rgba);
    let (e, centre) = line_in(commands, screen, value, corner, item.size, record, colour, Some(Color::BLACK), (2, 2));
    if item.anims.iter().any(|a| ANIM_SLIDE.contains(a)) {
        commands.entity(e).insert(SlideIn { home: centre.y - record.height() * 0.5 });
    }
    if item.anims.contains(&ANIM_FADE) {
        commands.entity(e).insert(FadeIn);
    }
    if selected {
        if let Some((image, own)) = cm.images.get(&style.textures[0]) {
            let y = corner.y + (item.size.y - own.y) * 0.5;
            picture(commands, screen, image, Vec2::new(corner.x, y), *own, Color::WHITE, false, true);
            picture(commands, screen, image, Vec2::new(corner.x + item.size.x - own.x, y), *own, Color::WHITE, true, true);
        }
    }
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
/// the key selected (its index in the data) and `extra` the EXTRA set on: the path's (`Path`), the
/// map editor menu's rename (play_editor_menu.rs, #309) or HOST SESSION's SESSION NAME
/// (play_text_entry.rs, #788), whose names can be wider than the field: one is drawn smaller to fit
/// it, its box with it. The keys in `off` (their indices: JOIN SESSION's ENTER CODE has EXTRA ALPHA
/// and SPACE off, #789) have their words in the style's disabled colour (h_0000fa26's 100 100 100
/// 200; Reloaded's own use of it: the game's keyboard has every key on).
#[allow(clippy::too_many_arguments)]
pub(super) fn keyboard(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, strings: &HashMap<u32, String>, menu: &GameMenu, name: &str,
                       fresh: bool, key: usize, extra: bool, off: &[usize]) {
    for item in &menu.items {
        let ItemKind::Keyboard(kb) = &item.kind else { continue };
        let style = cm.menus.styles.get(&item.style).cloned().unwrap_or_default();
        let corner = menu.at + item.at;
        let record: &'static Record = fonts::record_of(&style);
        // the name, centred at the top in the field's height, over its box while it's the default; a
        // name wider than the field drawn smaller to fit it (the campaign's names have 12 letters at
        // most), its box with it: the field's width, the smaller text's height (#788's review: a
        // 19-letter session name's box ran off the panel)
        let width = record.measure(name);
        let k = if width > item.size.x { item.size.x / width } else { 1.0 };
        let top = corner.y + ((kb.field - record.height()) * 0.5).floor();
        let left = (corner.x + (item.size.x - width * k) * 0.5).floor();
        if fresh && !name.is_empty() {
            commands.spawn((super::super::hud::at(left, top, width * k, record.height() * k), BackgroundColor(FIELD_BOX), ChildOf(screen)));
        }
        let selected = style.selected.map_or(Color::WHITE, rgba);
        let shown = commands.spawn((record_text(name, corner.x + item.size.x * 0.5, top, record, vec![selected], Some(Color::BLACK), Across::Centre),
                                    ChildOf(screen))).id();
        if k < 1.0 {
            commands.entity(shown).entry::<RecordText>().and_modify(move |mut r| r.scale = k);
        }
        let lit = style.edge.map_or(Color::WHITE, rgba);
        let dim = style.fill.map_or(Color::srgb(0.4, 0.4, 0.4), rgba);
        let normal = style.color.map_or(Color::WHITE, rgba);
        let disabled = style.disabled.map_or(normal, rgba);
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
            let colour = if off.contains(&k) { disabled } else { normal };
            let (e, _) = line_in(commands, screen, &word, at, size, &HEADING24, colour, None, (2, 2));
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
    // (the character spinner's list for the zone the campaign starts at, and the selected one)
    let list = join_characters(cm, path);
    let at = join_selected(path, &list);
    let chosen = list.get(at);
    let char_picture = chosen.map_or(TEX_PICTURE, |c| c.picture);
    let char_name = chosen.map_or(S_TEX, |c| c.name);
    for (q, origin) in QUADRANTS.into_iter().enumerate() {
        let name = if q > 0 { M_FREE } else if path.joined { M_READY } else { M_CHARACTER };
        let Some(menu) = cm.menus.menus.get(&name) else { continue };
        let active = q == 0;
        // the pictures first: the frame, the character's picture (the lock left out), the pad (a
        // free controller's in its style's disabled colour)
        let fill = |n: u32| if n == I_PORTRAIT { Some(char_picture) } else { None };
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
                    line_in(commands, screen, &string(strings, char_name), corner, item.size, fonts::record_of(&style), colour, shadow, (2, 2));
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

/// SELECT PROFILE's selection read into its stats panel (#745; play_menu.rs `build`, before `build` draws the
/// screen): `opened` the screen has just opened, `back` by a step back to it (B from SELECT CAMPAIGN, its
/// boxes, ENTER NAME, PROFILE OPTIONS). A step forward onto it starts the records again (FUN_00105af0:
/// `ProfilePanel::open`), a step back keeps them where they were (take01: the record's 10 s run on across
/// New Profile's screens, 9.32 s before and 0.67 s after); either reads the selected profile's stats again
/// (FUN_00105910), and a move of the selection reads another's.
pub(super) fn profile_panel_select(panel: &mut ProfilePanel, path: &Path, profiles: Option<&Profiles>, saves: Option<&mut Saves>, opened: bool,
                                   back: bool) {
    if opened && !back {
        panel.open();
    }
    let profile = profiles.and_then(|p| match path.profile {
        k if k < super::super::profiles::BUILT_IN_ROWS => Some(super::super::saves::ProfileSave::built_ins()[k].clone()),
        k => p.made_at(k).cloned(),
    });
    panel.select(profile.as_ref(), saves, opened);
}

/// SELECT PROFILE's stats panel (#745, play_profile_stats.rs `ProfilePanel::texts`: FUN_00105910's fill),
/// nothing when it is hidden (a built-in profile, New Profile): each of its six static texts' lines in the
/// item's style (`endmenu::text_item`'s look: its record, its disabled colour or else its own, its shadow and
/// its alignment), a line every (line + 1), the spaces at the lines' ends kept (`profile_stats::item_lines`:
/// the figures' space after them, take01's 461 against the heading's 465). No fade: the items have no
/// animation (take01: the panel is whole in the frame the screen or the selection changes). The records
/// items are drawn with `RECORD_LINES` lines each, marked `PanelLine`, for their step (`animate`).
fn profile_panel(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, strings: &HashMap<u32, String>, menu: &GameMenu, panel: &ProfilePanel) {
    let Some(texts) = panel.texts(strings) else { return };
    for (name, text) in texts {
        let Some(item) = menu.items.iter().find(|i| i.name == name) else { continue };
        let style = cm.menus.styles.get(&item.style).cloned().unwrap_or_default();
        let record = fonts::record_of(&style);
        let colour = style.disabled.or(style.color).map_or(Color::WHITE, rgba);
        let corner = menu.at + item.at;
        let lines = profile_stats::item_lines(&text, item.size.x, record);
        let pitch = record.height();
        let top = match style.align.1 {
            2 => corner.y + ((item.size.y - lines.len() as f32 * pitch) * 0.5).floor(),
            1 => corner.y + item.size.y - lines.len() as f32 * pitch,
            _ => corner.y,
        };
        let (x, how) = match style.align.0 {
            1 => (corner.x + item.size.x, Across::Right),
            2 => (corner.x + item.size.x * 0.5, Across::Centre),
            _ => (corner.x, Across::Left),
        };
        let marked = profile_stats::RECORD_ITEMS.contains(&name);
        let count = if marked { lines.len().max(profile_stats::RECORD_LINES) } else { lines.len() };
        for n in 0..count {
            let line = lines.get(n).map_or("", String::as_str);
            let mut e = commands.spawn((record_text(line, x, top + n as f32 * pitch, record, vec![colour], style.edge.map(rgba), how), ChildOf(screen)));
            if marked {
                e.insert(PanelLine { item: name, line: n, width: item.size.x });
            }
        }
    }
}

/// Build a screen of the path (play_menu.rs `build` calls it when the menu changes): its panel and
/// pictures, texts, buttons, list or keyboard, quadrants and legends, their animations running
/// from when it opened (the menu's Clock); its first item's sound when it has just `opened`. SELECT
/// PROFILE's stats panel is `panel`'s (#745, `profile_panel`).
#[allow(clippy::too_many_arguments)]
pub fn build(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, strings: &HashMap<u32, String>, sfx: &Sfx, step: Step, path: &Path,
             profiles: Option<&Profiles>, state: &TypeState, now: f32, opened: bool, panel: Option<&ProfilePanel>) {
    let Some(menu) = cm.menus.menus.get(&step.menu()) else {
        eprintln!("menu: game-options has no menu h_{:08x}", step.menu());
        return;
    };
    if matches!(step, Step::ProfileBox | Step::CampaignBox | Step::MissionBox) {
        // (the box alone over the background, as the game's: take03 2.8 s, take04, take08 9.5 s)
        message_box(commands, screen, cm, strings, menu, path.ask.as_ref());
        return;
    }
    let none = |_: u32| None;
    // (SELECT MISSION's medal items draw their own textures, the mission's: #742)
    let draw_menu = if step == Step::SelectMission {
        GameMenu { items: menu.items.iter().filter(|i| !MEDAL_ITEMS.iter().any(|(n, _)| *n == i.name)).cloned().collect(), ..menu.clone() }
    } else {
        menu.clone()
    };
    pictures(commands, screen, cm, &draw_menu, menu.at, &none, None);
    let hidden = match step {
        Step::Type => buttons_state(commands, screen, cm, strings, menu, path.kind, now, state),
        Step::Difficulty => buttons(commands, screen, cm, strings, menu, path.difficulty, now),
        _ => vec![],
    };
    // (SELECT PROFILE's six panel texts have no text of their own: `profile_panel` draws them below, #745;
    // CAMPAIGN TYPE's texts in Reloaded's words for the Xbox ones, as the MULTIPLAYER panels': #788, D2)
    let filled = |name: u32| match step {
        Step::SelectMission => mission_text(cm, strings, path, name),
        Step::Type => match menu.items.iter().find(|i| i.name == name)?.kind {
            ItemKind::Text(id) => Some(Some(super::multiplayer::panel_word(strings, id))),
            _ => None,
        },
        _ => None,
    };
    texts(commands, screen, cm, strings, menu, menu.at, &hidden, &filled);
    if matches!(step, Step::Type | Step::Difficulty) {
        // (the mouse's targets: each button's data box)
        for (k, item) in menu.items.iter().filter(|i| matches!(i.kind, ItemKind::Button { .. })).enumerate() {
            target(commands, screen, menu.at + item.at, item.size, Target::Button(k));
        }
    }
    let rows = profiles.map(|p| p.rows(strings)).unwrap_or_default();
    match step {
        Step::SelectMission => {
            select_mission(commands, screen, cm, path);
            // (the mouse's targets: the carousel's three pictures and its arrows)
            for (slot, d) in [(0usize, -1i32), (1, 0), (2, 1)] {
                target(commands, screen, CAROUSEL_AT[slot], CAROUSEL_SIZE, Target::Carousel(d));
            }
            if cm.images.contains_key(&ARROW) {
                for (x, d) in [(ARROW_AT[0], -1), (ARROW_AT[1], 1)] {
                    target(commands, screen, Vec2::new(x, CAROUSEL_AT[1].y), ARROW_SIZE, Target::Carousel(d));
                }
            }
        }
        Step::Profile => {
            // (the rows shown: all of them, or OPTIONS' without the built-ins, #771)
            let first = path.first_row();
            let shown = rows.get(first..).unwrap_or_default();
            list(commands, screen, cm, menu, shown, path.profile.saturating_sub(first), path.top, now);
            for (t, at, size) in list_target_boxes(cm, menu, path.top, shown.len()) {
                target(commands, screen, at, size, t);
            }
            // (the selected made profile's stats, #745)
            if let Some(panel) = panel {
                profile_panel(commands, screen, cm, strings, menu, panel);
            }
        }
        Step::Slot => {
            let slot_rows = slot_rows(strings, path);
            list(commands, screen, cm, menu, &slot_rows, path.slot, path.slot_window.top(), now);
            for (t, at, size) in list_target_boxes(cm, menu, path.slot_window.top(), slot_rows.len()) {
                target(commands, screen, at, size, t);
            }
        }
        Step::Name | Step::ProfileName => {
            // (an apostrophe, typed on the PC's keyboard, drawn as ´, which the field's font has: #794)
            keyboard(commands, screen, cm, strings, menu, &text_entry::shown(&path.name), path.fresh, path.key, path.extra, &[]);
            for item in &menu.items {
                let ItemKind::Keyboard(kb) = &item.kind else { continue };
                for (k, (at, size)) in key_boxes(kb, menu.at + item.at, item.size).into_iter().enumerate() {
                    target(commands, screen, at, size, Target::Key(k));
                }
            }
        }
        Step::Join => {
            quadrants(commands, screen, cm, strings, path, profiles);
            target(commands, screen, QUADRANTS[0], QUADRANT_SIZE, Target::Join);
            // (the character spinner's arrows scroll: targets over the drawn arrows, on top of the
            // quadrant's A target; the ready line has no spinner)
            if !path.joined {
                if let Some(menu) = cm.menus.menus.get(&M_CHARACTER) {
                    if let Some(item) = menu.items.iter().find(|i| matches!(i.kind, ItemKind::Other(SPINNER))) {
                        let style = cm.menus.styles.get(&item.style).cloned().unwrap_or_default();
                        if let Some((_, own)) = style.textures.first().and_then(|t| cm.images.get(t)) {
                            let corner = QUADRANTS[0] + item.at;
                            let y = corner.y + (item.size.y - own.y) * 0.5;
                            target(commands, screen, Vec2::new(corner.x, y), *own, Target::JoinArrow(true));
                            target(commands, screen, Vec2::new(corner.x + item.size.x - own.x, y), *own, Target::JoinArrow(false));
                        }
                    }
                }
            }
        }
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
            if enabled {
                if let Some(l) = legend_target(item.name) {
                    target(commands, screen, menu.at + item.at, item.size, Target::Legend(l));
                }
            }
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
        Ask::Replay(name) => (string(strings, S_REPLAY_WARNING).replacen("%s", name, 1), true),
        Ask::Refused { id, text, .. } => (id.and_then(|i| strings.get(&i).cloned()).unwrap_or_else(|| text.clone()), false),
    };
    message_box_words(commands, screen, cm, strings, menu, &words, both);
}

/// The message box (h_0ec41ef2's record, `menu`) with the caller's `words`: its frame, "Attention",
/// the words, A "Accept" and, with `both`, B "Back" (see `message_box`). The legends' mouse targets
/// are the path's (`Target::Legend`); on HOST SESSION's and JOIN SESSION's pages (#788, #789: their
/// "not available yet" boxes, with A alone, and their leave questions) those pages' own `point` takes
/// them (play_host_menu.rs, play_join_menu.rs).
pub(super) fn message_box_words(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, strings: &HashMap<u32, String>, menu: &GameMenu,
                                words: &str, both: bool) {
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
                    (words.to_string(), style, normal)
                };
                endmenu::text_item(commands, screen, endmenu::BOX_AT, item, &style, &text, colours, 0.0);
            }
            ItemKind::Legend { button, label } if both || item.name != I_BOX_BACK => {
                legend(commands, screen, cm, strings, endmenu::BOX_AT, item, *button, *label, true);
                let l = if item.name == I_BOX_BACK { Legend::Back } else { Legend::Select };
                target(commands, screen, endmenu::BOX_AT + item.at, item.size, Target::Legend(l));
            }
            _ => {}
        }
    }
}

/// The flags SELECT MISSION shows: the campaign's saved flags when there is a campaign taken, else the
/// defaults (a new campaign's).
fn path_flags<'a>(path: &'a Path, cm: &'a CampaignMenus) -> &'a GameFlags {
    path.chosen.as_ref().map_or(&cm.default_flags, |c| &c.flags)
}

/// Whether the campaign taken is named VENGAR: the game opens every mission for it, whatever its
/// progress (0x40cd64; leads §3.1, §3.5).
fn is_vengar(path: &Path) -> bool {
    path.chosen.as_ref().is_some_and(|c| c.name.eq_ignore_ascii_case("VENGAR"))
}

/// The campaign missions in day order (the mission list's own), their indexes in `Missions::missions`.
fn mission_indices(cm: &CampaignMenus) -> Vec<usize> {
    cm.missions.missions.iter().enumerate().filter(|(_, m)| m.id != 0 && m.day > 0).map(|(i, _)| i).collect()
}

/// The mission whose zone the save resumes in and the zone's index in it (#741's `RESUME_ZONE`).
fn resume_mission(cm: &CampaignMenus, flags: &GameFlags) -> Option<(usize, usize)> {
    let zone = flags.value(&play_flags::RESUME_ZONE).map_or(0, |v| v.as_int() as u32);
    let (m, z) = cm.missions.zone_by_hash(zone)?;
    let mission = cm.missions.missions.iter().position(|x| x.id == m.id)?;
    let at = m.zones.iter().position(|x| x.file == z.file)?;
    Some((mission, at))
}

/// The missions SELECT MISSION shows (#742): a campaign in progress shows the missions through the
/// one it resumes at, then the first mission after it locked; a finished campaign (or one the
/// tutorial hasn't a progress for) shows them all. A new campaign doesn't reach the screen
/// (`select_shown`).
fn mission_rows(cm: &CampaignMenus, flags: &GameFlags, vengar: bool) -> Vec<usize> {
    let all = mission_indices(cm);
    if all.is_empty() || !select_shown(flags, vengar) || vengar {
        return all;
    }
    let progress = flags.value(&play_flags::PROGRESS).map_or(0, |v| v.as_int()).max(0) as usize;
    if progress >= all.len() {
        return all;
    }
    let open = progress.saturating_sub(1).min(all.len() - 1);
    let mut rows = all[..=open].to_vec();
    if open + 1 < all.len() {
        rows.push(all[open + 1]);
    }
    rows
}

/// Whether a campaign opens SELECT MISSION: a saved campaign whose progress is at least the first
/// mission past the tutorial (the session's +0x48 under 2 skips it, FUN_000f3fb0), or its `vengar`
/// flag (the end).
fn select_shown(flags: &GameFlags, vengar: bool) -> bool {
    flags.value(&play_flags::PROGRESS).map_or(0, |v| v.as_int()) >= 2 || vengar
}

/// A mission's state on SELECT MISSION (#742).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum MissionState {
    /// the first mission after the one the campaign resumes at: not taken yet
    Locked,
    /// the mission the campaign resumes in, at a later zone
    InProgress,
    /// a mission whose completed medal is set
    Complete,
    /// an open mission not started
    Available,
}

/// Whether any difficulty's completed medal is set for `mission`.
fn mission_done(flags: &GameFlags, mission: u32) -> bool {
    play_flags::MEDAL_BITS[..3].iter().any(|&bit| {
        flags.value(&play_flags::mission_result_path(mission, &[play_flags::MEDALS, bit])).is_some_and(|v| v.as_bool())
    })
}

/// A mission's state on SELECT MISSION: Locked for the last row while the progress is before the end,
/// In Progress when the save resumes in it past its first zone, else Complete or Available.
fn mission_state(cm: &CampaignMenus, flags: &GameFlags, rows: &[usize], at: usize, vengar: bool) -> MissionState {
    let Some(&mission) = rows.get(at) else { return MissionState::Available };
    let resume = resume_mission(cm, flags);
    let progress = flags.value(&play_flags::PROGRESS).map_or(0, |v| v.as_int()).max(0) as usize;
    let locked = !vengar && at + 1 == rows.len() && progress < mission_indices(cm).len();
    if locked {
        return MissionState::Locked;
    }
    if resume.is_some_and(|(m, _)| m == mission) {
        if resume.is_some_and(|(_, z)| z > 0) {
            return MissionState::InProgress;
        }
    }
    if mission_done(flags, cm.missions.missions[mission].id) {
        MissionState::Complete
    } else {
        MissionState::Available
    }
}

/// The status word's string id for a state.
fn status_word(state: MissionState) -> u32 {
    match state {
        MissionState::Locked => S_LOCKED,
        MissionState::InProgress => S_IN_PROGRESS,
        MissionState::Complete => S_MISSION_COMPLETE,
        MissionState::Available => S_AVAILABLE,
    }
}

/// A campaign level by its mission id.
fn mission_level<'a>(cm: &'a CampaignMenus, id: u32) -> Option<&'a CampaignLevel> {
    cm.levels.iter().find(|l| l.id == id)
}

/// A mission's name in the game's words, else its hash.
fn mission_name(cm: &CampaignMenus, strings: &HashMap<u32, String>, mission: usize) -> String {
    let id = cm.missions.missions[mission].id;
    mission_level(cm, id).map(|l| string(strings, l.name)).filter(|s| !s.is_empty()).unwrap_or_else(|| format!("h_{id:08x}"))
}

/// The best and max scores and the medals SELECT MISSION shows for a mission, in the item order
/// (DNA, BRUTAL, HARD, STANDARD; B2: the rightmost icon is STANDARD, the gold all-cash one): the
/// DNA canister or its dim; each difficulty's completed or all-cash medal when earned, else its
/// dim placeholder.
fn mission_medals(flags: &GameFlags, mission: u32) -> [u32; 4] {
    let bit = |b: usize| flags.value(&play_flags::mission_result_path(mission, &[play_flags::MEDALS, play_flags::MEDAL_BITS[b]])).is_some_and(|v| v.as_bool());
    let medal = |d: usize| {
        let done = bit(d);
        let cash = bit(3 + d);
        if done || cash { if cash { MEDAL_CASH[d] } else { MEDAL_COMPLETE[d] } } else { MEDAL_DIM[d] }
    };
    [if bit(6) { MEDAL_DNA } else { MEDAL_DNA_DIM }, medal(2), medal(1), medal(0)]
}

/// SELECT MISSION's static texts' fill (#742): the mission `Path::mission` points at in `mission_rows`.
/// Day, planet, status and score replace their labels' `%d` / `%s`; the score is left out for a
/// locked mission and for one the campaign hasn't passed (the game's "below progress"). A locked
/// mission's name, day and planet are left out too, leaving its status word (take06 48.8 s).
fn mission_text(cm: &CampaignMenus, strings: &HashMap<u32, String>, path: &Path, name: u32) -> Option<Option<String>> {
    let flags = path_flags(path, cm);
    let vengar = is_vengar(path);
    let rows = mission_rows(cm, flags, vengar);
    let at = path.mission.unwrap_or(0).min(rows.len().checked_sub(1)?);
    let mission = *rows.get(at)?;
    let data = &cm.missions.missions[mission];
    let level = mission_level(cm, data.id);
    let state = mission_state(cm, flags, &rows, at, vengar);
    match name {
        I_MISSION_NAME | I_MISSION_DAY | I_MISSION_PLANET if state == MissionState::Locked => Some(None),
        I_MISSION_NAME => Some(Some(mission_name(cm, strings, mission))),
        I_MISSION_DAY => Some(Some(string(strings, S_MISSION_DAY).replacen("%d", &data.day.to_string(), 1))),
        I_MISSION_PLANET => Some(Some(string(strings, S_MISSION_PLANET).replacen("%s", &level.map_or_else(String::new, |l| string(strings, l.planet)), 1))),
        I_MISSION_STATUS => Some(Some(string(strings, S_MISSION_STATUS).replacen("%s", &string(strings, status_word(state)), 1))),
        I_MISSION_SCORE => {
            let progress = flags.value(&play_flags::PROGRESS).map_or(0, |v| v.as_int()).max(0) as usize;
            let show = state != MissionState::Locked && at + 1 < progress;
            if !show {
                return Some(None);
            }
            let best = flags.value(&play_flags::mission_result_path(data.id, &[play_flags::BEST_SCORE])).map_or(0, |v| v.as_int());
            let max = flags.value(&play_flags::mission_result_path(data.id, &[play_flags::MAX_SCORE])).map_or(0, |v| v.as_int());
            let percent = if max > 0 { best * 100 / max } else { 0 };
            // The data escapes the sign (`(%d%%)`); the text's formatter draws one `%`.
            Some(Some(string(strings, S_MISSION_SCORE).replacen("%d", &best.to_string(), 1).replacen("%d", &max.to_string(), 1)
                .replacen("%d", &percent.to_string(), 1).replace("%%", "%")))
        }
        _ => None,
    }
}

/// The replay warning for taking row `at` (#742): the mission the campaign resumes in, when another
/// mission's start would lose its progress (a mission before it in the list, with the save's zone a
/// later zone of the resumed mission). The name the warning's `%s` takes; None when the start loses
/// nothing (the resumed mission's own start, the locked mission's refused press, or a first zone).
fn replay_warning(cm: &CampaignMenus, strings: &HashMap<u32, String>, flags: &GameFlags, rows: &[usize], at: usize) -> Option<String> {
    let (resume, zone) = resume_mission(cm, flags)?;
    if zone == 0 {
        return None;
    }
    let open = rows.iter().position(|&i| i == resume)?;
    (at < open).then(|| mission_name(cm, strings, resume))
}

/// SELECT MISSION's pictures (#742): the selected mission's preview and the two beside it (wrapping),
/// the selected one outlined, the carousel's arrows, and its four medals. A locked mission's picture
/// is dimmed and gets its padlock centered (take06 48.8 s); its texts are `mission_text`'s.
fn select_mission(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, path: &Path) {
    let flags = path_flags(path, cm);
    let vengar = is_vengar(path);
    let rows = mission_rows(cm, flags, vengar);
    if rows.is_empty() {
        return;
    }
    let at = path.mission.unwrap_or(0).min(rows.len() - 1);
    for (slot, step) in [(0usize, -1isize), (1, 0), (2, 1)] {
        let k = (at as isize + step).rem_euclid(rows.len() as isize) as usize;
        let Some(level) = mission_level(cm, cm.missions.missions[rows[k]].id) else { continue };
        let locked = mission_state(cm, &flags, &rows, k, vengar) == MissionState::Locked;
        let at = CAROUSEL_AT[slot];
        if slot == 1 {
            let frame = Node { border: UiRect::all(Val::Px(SELECTED_BORDER)), ..super::super::hud::at(at.x - SELECTED_BORDER, at.y - SELECTED_BORDER,
                CAROUSEL_SIZE.x + 2.0 * SELECTED_BORDER, CAROUSEL_SIZE.y + 2.0 * SELECTED_BORDER) };
            commands.spawn((frame, BorderColor(Color::WHITE), ChildOf(screen)));
        }
        if let Some((image, _)) = cm.images.get(&level.preview) {
            picture(commands, screen, image, at, CAROUSEL_SIZE, if locked { LOCKED_TINT } else { Color::WHITE }, false, true);
        }
        if locked {
            if let Some((image, _)) = cm.images.get(&LOCK) {
                picture(commands, screen, image, at + Vec2::splat((CAROUSEL_SIZE.x - LOCK_SIZE) * 0.5), Vec2::splat(LOCK_SIZE), Color::WHITE, false, true);
            }
        }
    }
    if let Some((image, _)) = cm.images.get(&ARROW) {
        for (x, flip) in [(ARROW_AT[0], true), (ARROW_AT[1], false)] {
            picture(commands, screen, image, Vec2::new(x, CAROUSEL_AT[1].y), ARROW_SIZE, Color::WHITE, flip, true);
        }
    }
    let medals = mission_medals(flags, cm.missions.missions[rows[at]].id);
    for ((_, x), texture) in MEDAL_ITEMS.iter().zip(medals) {
        if let Some((image, _)) = cm.images.get(&texture) {
            picture(commands, screen, image, Vec2::new(*x, 338.0), Vec2::splat(32.0), Color::WHITE, false, true);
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

/// SELECT PROFILE on row `row` of `profiles`' rows, the row in view among those shown (`first_row`: a row
/// before them is the first's, as the game's list takes its first row for an id it hasn't: FUN_00102e60).
fn select_profile_row(path: &mut Path, cm: &CampaignMenus, profiles: &Profiles, row: usize) {
    let n = profiles.new_profile_row() + 1;
    let first = path.first_row();
    path.profile = row.clamp(first, n - 1);
    path.top = window(path.top, path.profile - first, n - first, shown_rows(cm, M_PROFILE));
}

/// SELECT PROFILE from OPTIONS' PROFILE tab (#771): the list without DEFAULT and INVERTED, on the row last acted
/// on there, else the profile in force's where it has a row, else the first (0x105e90's fill, FUN_00101a30, then
/// 0x105eaa: `Profiles::list_row`), with the select sound. The campaign path's choices are kept (CAMPAIGN asks
/// its rows anew); no session is hosted.
pub(super) fn open_profile_list(commands: &mut Commands, sfx: &Sfx, menu: &mut Menu, cm: &CampaignMenus, profiles: &Profiles) {
    menu.host = Default::default();
    menu.path.options = true;
    select_profile_row(&mut menu.path, cm, profiles, profiles.list_row());
    go_to(commands, sfx, menu, Step::Profile);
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
    refuse_to(commands, sfx, sound, menu, id, text, Step::Slot);
}

/// `refuse`, its box's A going back to the screen `then` (SELECT CAMPAIGN's list, or CAMPAIGN TYPE for
/// QUICK CAMPAIGN's own refusal).
fn refuse_to(commands: &mut Commands, sfx: &Sfx, sound: u32, menu: &mut Menu, id: Option<u32>, text: String, then: Step) {
    menu.path.ask = Some(Ask::Refused { id, text, then });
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

/// HOST SESSION's first page (#788, play_host_menu.rs `open`): SELECT PROFILE on the profile in force
/// (FUN_00101a30, as CAMPAIGN's) with the select sound. A match's host starts the path's choices afresh
/// (`fresh`: the campaign's are its own); the campaign's keeps CAMPAIGN TYPE's button for its way back.
pub(super) fn open_profiles(commands: &mut Commands, sfx: &Sfx, menu: &mut Menu, cm: &CampaignMenus, profiles: &Profiles, fresh: bool) {
    if fresh {
        menu.path = Path::default();
    }
    // (never OPTIONS' list, #771: this one lists the built-ins, however that one was last left)
    menu.path.options = false;
    select_profile_row(&mut menu.path, cm, profiles, profiles.current_row());
    go_to(commands, sfx, menu, Step::Profile);
}

/// SESSION NAME's DONE on the campaign's host path (#788): SELECT CAMPAIGN, its list read
/// (`show_slots`, as SELECT PROFILE's A opens it on the local path) and its window on its row, with the
/// select sound.
pub(super) fn open_campaigns(commands: &mut Commands, sfx: &Sfx, menu: &mut Menu, params: &mut PathParams, opts: &mut OptionsParams) {
    play(commands, sfx, SND_SELECT);
    show_slots(menu, opts.profiles().0, &mut params.kept, None);
    follow_slot(menu, params);
}

/// The page before JOIN CAMPAIGN (or a host's WAITING FOR PEERS, #788) on the path as it went: SELECT
/// MISSION when it was shown, else SELECT DIFFICULTY (JOIN CAMPAIGN's own B, `step_input`).
pub(super) fn before_join(path: &Path) -> Step {
    if path.mission.is_some() { Step::SelectMission } else { Step::Difficulty }
}

/// The path as the campaign's host has it on WAITING FOR PEERS for BF_MENU_SCREEN=peers (#788): on
/// CAMPAIGN TYPE's HOST SESSION, a new campaign (no mission list: B goes to SELECT DIFFICULTY).
pub(super) fn hosting_path() -> Path {
    Path { kind: 3, ..Path::default() }
}

/// The path as CAMPAIGN TYPE's JOIN SESSION leaves it (#789, BF_MENU_SCREEN=sessions): on that button,
/// for the session list's B.
pub(super) fn joining_path() -> Path {
    Path { kind: 4, ..Path::default() }
}

/// JOIN CAMPAIGN opened with the select sound (`go_to`), or while hosting the campaign (#788) WAITING
/// FOR PEERS in its place (the game's h_e9d283fc has it before JOIN), with the select sound too.
fn join_or_peers(commands: &mut Commands, sfx: &Sfx, menu: &mut Menu) {
    if super::host::peers_instead(menu, super::host::Mode::Campaign) {
        play(commands, sfx, SND_SELECT);
    } else {
        go_to(commands, sfx, menu, Step::Join);
    }
}

/// ENTER NAME's start: a new campaign's name (0x7e1f0, `campaign_saves::default_name`: "CAMP" and the
/// first number no campaign listed has, 1 with nothing saved, take06's CAMP002 beside CAMP001, and none
/// `held` has, `held_for_campaign`), standing selected, the selection on DONE.
fn new_name(path: &mut Path, strings: &HashMap<u32, String>, cm: &CampaignMenus, held: &[String]) {
    path.character = None;
    let word = string(strings, S_CAMP);
    let name = campaign_saves::default_name(&path.campaigns, held, &word).unwrap_or_else(|| format!("{word}001"));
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
        "mission" => Step::SelectMission,
        "join" => Step::Join,
        _ => Step::Type,
    };
    let mut path = Path::default();
    if let Some(cm) = cm {
        new_name(&mut path, strings, cm, &[]);
        if step == Step::SelectMission {
            path.mission = Some(0);
        }
    }
    (Screen::Campaign(step), path)
}

/// Step a selection by one up or down within `n`, round at the ends, with the move sound, on a press and on
/// a held direction's repeat alike (#950). It is the game's menus' own step: their input 0x100250 takes Up and
/// Down to the previous and the next selectable item (FUN_000ffc40, FUN_000ffca0), from the last to the first
/// and from the first to the last, in every menu but the end screen (its +0x64 bit 5, which the constructor
/// FUN_000ff7b0 sets and only the end screen's opening clears, 0x106f04), and plays `menu_selection_change`
/// h_e29fd995 when that is another item: with one item alone nothing moves and nothing plays. Whether a step
/// was asked. For the menus' buttons and rows; a listbox's rows step by `step_listbox`, which stops at its ends.
pub(super) fn step_pick(commands: &mut Commands, sfx: &Sfx, pick: &mut usize, n: usize, asked: &Asked) -> bool {
    if !(asked.up || asked.down) {
        return false;
    }
    let to = options::wrap(*pick, n, !asked.up);
    if to != *pick {
        *pick = to;
        play(commands, sfx, SND_MOVE);
    }
    true
}

/// Step a listbox's row by one up or down within `n` (SELECT PROFILE's and SELECT CAMPAIGN's, and the
/// editor's lists, drawn as them), as the game's listbox takes it (0x102820: Up and Down are always
/// taken, call 0x102e60, which holds the index within the rows, as only its constructor, 0x102747,
/// writes its wrap byte +0xa4, and send `menu_selection_change` h_e29fd995 only if the index changed,
/// 0x10296c): the move sound on a step, and at an end or with no rows nothing moves and nothing plays,
/// on a press and on a held direction's repeat alike (#797). Whether a step was asked.
pub(super) fn step_listbox(commands: &mut Commands, sfx: &Sfx, pick: &mut usize, n: usize, asked: &Asked) -> bool {
    if !(asked.up || asked.down) {
        return false;
    }
    if let Some(i) = if asked.up { pick.checked_sub(1) } else { Some(*pick + 1).filter(|&i| i < n) } {
        *pick = i;
        play(commands, sfx, SND_MOVE);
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

/// The mouse on one of the path's targets (play_menu.rs `input`, for a press or, the cursor
/// moved, a hover): pointing picks a button, a list row or a keyboard key (the move sound); a
/// click picks it and asks what A there does (a button, a row, a key typed, SELECT MISSION's middle
/// picture, JOIN CAMPAIGN's first quadrant) or does the legend's or arrow's ask (a list arrow
/// steps, a carousel arrow scrolls, A Select / B Back / X Delete / Y New Profile). The path is
/// changed only when something is (the screen is built again when it is).
#[allow(clippy::too_many_arguments)]
pub(super) fn point(commands: &mut Commands, menu: &mut ResMut<Menu>, sfx: &Sfx, t: Target, click: bool, asked: &mut Asked,
                    cm: Option<&CampaignMenus>, profiles: Option<&Profiles>) {
    let Screen::Campaign(step) = menu.screen else { return };
    let mut moved = false;
    match (step, t) {
        (Step::Type, Target::Button(k)) => {
            if menu.path.kind != k {
                menu.path.kind = k;
                moved = true;
            }
            asked.select |= click;
        }
        (Step::Difficulty, Target::Button(k)) => {
            if menu.path.difficulty != k {
                menu.path.difficulty = k;
                moved = true;
            }
            asked.select |= click;
        }
        (Step::Profile, Target::Row(k)) => {
            if let (Some(cm), Some(p)) = (cm, profiles) {
                // (the target's row is among those shown)
                let k = k + menu.path.first_row();
                if k <= p.new_profile_row() {
                    if menu.path.profile != k {
                        select_profile_row(&mut menu.path, cm, p, k);
                        moved = true;
                    }
                    asked.select |= click;
                }
            }
        }
        (Step::Slot, Target::Row(k)) => {
            if k < menu.path.campaigns.len() + 1 {
                if menu.path.slot != k {
                    menu.path.slot = k;
                    moved = true;
                }
                asked.select |= click;
            }
        }
        (Step::Profile | Step::Slot, Target::Arrow(up)) if click => {
            asked.up |= up;
            asked.down |= !up;
        }
        (_, Target::Legend(l)) if click => match l {
            Legend::Select => asked.select = true,
            Legend::Back => asked.back = true,
            Legend::Delete => asked.x = true,
            Legend::NewProfile => asked.y = true,
        },
        (Step::Name | Step::ProfileName, Target::Key(k)) => {
            if menu.path.key != k {
                menu.path.key = k;
                moved = true;
            }
            asked.select |= click;
        }
        // (the carousel's side pictures and arrows scroll; its middle picture takes the mission)
        (Step::SelectMission, Target::Carousel(d)) if click => {
            if d != 0 {
                asked.left = d < 0;
                asked.right = d > 0;
            } else {
                asked.select = true;
            }
        }
        (Step::Join, Target::Join) => asked.select |= click,
        (Step::Join, Target::JoinArrow(left)) if click => {
            asked.left |= left;
            asked.right |= !left;
        }
        _ => {}
    }
    if moved {
        play(commands, sfx, SND_MOVE);
    }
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
pub(super) fn follow_slot(menu: &mut Menu, params: &PathParams) {
    if let Some(cm) = params.cm.as_deref() {
        let shown = shown_rows(cm, M_SLOT);
        let path = &mut menu.path;
        path.slot_window.pick(path.slot, path.campaigns.len() + 1, shown);
    }
}

/// New Profile (FUN_00101d30; from A on its row or Y anywhere, 0xf66b0): the profile's ENTER NAME on
/// "PLAYER" and the first free number (0x7e310, and Reloaded's own: none `held` has, `Profiles::default_name`)
/// with the select sound, or at the limit the box saying so (A only; its A brings SELECT PROFILE back on New
/// Profile).
fn new_profile(commands: &mut Commands, menu: &mut Menu, sfx: &Sfx, cm: &CampaignMenus, profiles: &Profiles, held: &[String],
               strings: &HashMap<u32, String>) {
    select_profile_row(&mut menu.path, cm, profiles, profiles.new_profile_row());
    match profiles.default_name(strings, held) {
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

/// SELECT PROFILE's presses (#744, the module notes): Up / Down move (`step_listbox`: silent at the ends), A takes
/// the profile (then SELECT CAMPAIGN, its list read: `show_slots`, #741) or starts New Profile, Y starts New
/// Profile, X asks to delete a made profile (nothing on the others), B goes back to CAMPAIGN TYPE. Every A
/// runs the GARNER check first (#740: FUN_000f55b0 calls FUN_000f5510 at 0xf55f3 for any row, Y's New Profile
/// too, 0xf66b0): the character cheat set to whether the profile taken is named GARNER, with "Character cheat
/// enabled!" on the status line for 4 s when it is (todo/27-saving-progress/ take22: the line up while SELECT
/// CAMPAIGN comes in), and cleared by any other row (take25), New Profile's included (the profile it makes is
/// checked as PROFILE OPTIONS' A comes back: `sheet_input`).
///
/// **From OPTIONS** (#771, `Path::options`): the built-ins' rows aren't there; A edits the row's profile in
/// PROFILE OPTIONS and takes none (FUN_001050a0, without the GARNER check, which is the campaign path's
/// controller's); B goes back to OPTIONS: true, for the caller (`step_input`) to open it. A, Y and X note the
/// row, which the list opens on next (`Profiles::note_row`).
#[allow(clippy::too_many_arguments)]
#[must_use]
fn profile_input(commands: &mut Commands, menu: &mut Menu, asked: &Asked, sfx: &Sfx, cm: &CampaignMenus, opts: &mut OptionsParams,
                 strings: &HashMap<u32, String>, kept: &mut CampaignSaves, now: f32) -> bool {
    let (keep, settings) = opts.profiles();
    let n = keep.profiles.new_profile_row() + 1;
    let first = menu.path.first_row();
    let pick = menu.path.profile.clamp(first, n - 1);
    let mut shown = pick - first;
    if step_listbox(commands, sfx, &mut shown, n - first, asked) {
        select_profile_row(&mut menu.path, cm, &keep.profiles, first + shown);
    } else if asked.y || (asked.select && pick == keep.profiles.new_profile_row()) {
        // (New Profile's row has no profile: the cheat cleared, no line)
        if !menu.path.options {
            keep.cheat.choose(None, strings);
        } else {
            let row = keep.profiles.new_profile_row();
            keep.profiles.note_row(row);
        }
        let held = keep.saves.stems_in_use(Kind::Profile);
        new_profile(commands, menu, sfx, cm, &keep.profiles, &held, strings);
    } else if asked.select && menu.path.options {
        // (a row with no profile to edit opens nothing: the profile in force isn't edited by mistake)
        if keep.edit_row(pick, settings) {
            keep.profiles.note_row(pick);
            select_profile_row(&mut menu.path, cm, &keep.profiles, pick);
            menu.path.sheet = options::open_profile(opts.clocks(), now);
            go_to(commands, sfx, menu, Step::ProfileOptions);
        } else {
            play(commands, sfx, SND_ERROR);
        }
    } else if asked.select {
        let name = keep.profiles.made_at(pick).map(|p| p.name.clone());
        if keep.cheat.choose(name.as_deref(), strings) {
            keep.console.say(&string(strings, unlocks::S_CHEAT_ENABLED), super::multiplayer::STATUS_SECS);
        }
        keep.choose(pick, settings);
        play(commands, sfx, SND_SELECT);
        if menu.host.mode.is_some() {
            // (HOST SESSION's: the session named after the profile, FUN_000f50f0, #788)
            let name = Profiles::shown_name(keep.profiles.current(), strings);
            super::host::name_session(menu, cm, strings, &name);
        } else {
            show_slots(menu, keep, kept, None);
        }
    } else if asked.x {
        // (the question for a made profile; nothing, no sound, on the others: FUN_00101e50's 0. The box's
        // sound is a guess, the select sound: no take's sound has it apart from the music)
        if keep.profiles.made_at(pick).is_some() {
            if menu.path.options {
                keep.profiles.note_row(pick);
            }
            menu.path.ask = Some(Ask::Delete);
            go_to(commands, sfx, menu, Step::ProfileBox);
        }
    } else if asked.back && menu.path.options {
        return true;
    } else if asked.back && !super::host::leave_profiles(menu) {
        menu.screen = Screen::Campaign(Step::Type);
    }
    false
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
        let list = if menu.screen == Screen::Campaign(Step::CampaignBox) { Step::Slot } else if menu.screen == Screen::Campaign(Step::MissionBox) { Step::SelectMission } else { Step::Profile };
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
                        menu.path.character = None;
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
        Ask::Replay(_) if asked.select => {
            menu.path.ask = None;
            menu.path.joined = false;
            join_or_peers(commands, sfx, menu);
        }
        Ask::Replay(_) if asked.back => {
            menu.path.ask = None;
            menu.screen = Screen::Campaign(Step::SelectMission);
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
/// its list read (`show_slots`, #741), after the GARNER check on the new profile (#740: SELECT PROFILE's
/// return handler 0xf6700 runs FUN_000f5510 at 0xf6732 while New Profile's flag [0x469a04] is set, which only
/// B clears); a save the store refuses shows its reason in the box, whose A comes back here. Its B drops the
/// page's changes and New Profile's flag (0x1060d0, the options controller's B: the flag at 0x1060f6) and
/// brings SELECT PROFILE back on the new profile (the module notes), with no check.
///
/// **From OPTIONS' list** (#771, `Path::options`): A saves and B drops the edited profile's options (FUN_00105110
/// closes the page only when the save succeeds; todo/settings-epic/ take03 105 s and 123 s), and both come back
/// to the list on that profile; no campaign and no GARNER check.
#[allow(clippy::too_many_arguments)]
pub fn sheet_input(commands: &mut Commands, menu: &mut ResMut<Menu>, asked: &Asked, held: &Held, sfx: &Sfx, params: &mut PathParams,
                   opts: &mut OptionsParams, moved: bool, dt: f32, now: f32, strings: &HashMap<u32, String>) {
    let mut page = menu.path.sheet;
    let leave = options::input(commands, &mut page, asked, held, sfx, opts, options::Fit::Menu, moved, dt, now);
    if page != menu.path.sheet {
        menu.path.sheet = page;
    }
    let (keep, settings) = opts.profiles();
    // (the profile the page shows, before its A or B puts another in force)
    let edited = keep.profiles.edited().name.clone();
    match leave {
        // (PROFILE OPTIONS' rows are the profile's: Game Folder and the PROFILE tab's row, the OPTIONS
        // sheet's, are never on its page)
        Leave::Stay | Leave::GameFolder | Leave::Profiles => {}
        Leave::Accept => match keep.accept(settings, strings) {
            Ok(()) if menu.path.options => {
                play(commands, sfx, SND_SELECT);
                back_on_list(menu, params.cm.as_deref(), &keep.profiles, &edited);
            }
            Ok(()) => {
                play(commands, sfx, SND_SELECT);
                // (the GARNER check on the new profile, #740: back on SELECT PROFILE with New Profile's flag
                // still set, 0xf6700 runs FUN_000f5510 at 0xf6732 before FUN_000f50f0, so a profile made as
                // GARNER and accepted turns the character cheat on, its line after "Saving..."; the code's
                // reading, not filmed: takes 18 and 19 left the page with B)
                let name = keep.profiles.current().name.clone();
                if keep.cheat.choose(Some(&name), strings) {
                    keep.console.say(&string(strings, unlocks::S_CHEAT_ENABLED), super::multiplayer::STATUS_SECS);
                }
                if menu.host.mode.is_some() {
                    // (HOST SESSION's: SESSION NAME on the new profile's session name, #788: back on
                    // SELECT PROFILE with New Profile's flag [0x469a04] set, its return handler 0xf6700
                    // names the session, FUN_000f50f0 at 0xf6737, as SELECT PROFILE's A does)
                    if let Some(cm) = params.cm.as_deref() {
                        let name = Profiles::shown_name(keep.profiles.current(), strings);
                        super::host::name_session(menu, cm, strings, &name);
                    }
                } else {
                    show_slots(menu, keep, &mut params.kept, None);
                    follow_slot(menu, params);
                }
            }
            Err(why) => {
                menu.path.ask = Some(Ask::Refused { id: saves::words_id(&why), text: why, then: Step::ProfileOptions });
                go_to(commands, sfx, menu, Step::ProfileBox);
            }
        },
        Leave::Back => {
            keep.revert(settings);
            back_on_list(menu, params.cm.as_deref(), &keep.profiles, &edited);
        }
    }
}

/// SELECT PROFILE again as PROFILE OPTIONS closes, on the profile called `name` (the one edited: the campaign's
/// New Profile's, or a row of OPTIONS' list, #771), else the one in force's row.
fn back_on_list(menu: &mut Menu, cm: Option<&CampaignMenus>, profiles: &Profiles, name: &str) {
    if let Some(cm) = cm {
        let row = profiles.row_of(name).unwrap_or_else(|| profiles.current_row());
        select_profile_row(&mut menu.path, cm, profiles, row);
    }
    menu.screen = Screen::Campaign(Step::Profile);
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
                // CAMPAIGN runs the sequence (#743: QUICK CAMPAIGN and RESUME LAST are their own buttons,
                // enabled by the tests `type_state` reads; HOST SESSION the host's path, #788; JOIN SESSION
                // the session list, #789)
                if kind == 0 {
                    let (keep, _) = opts.profiles();
                    // (a campaign of one PC: nothing hosted)
                    menu.host = Default::default();
                    // SELECT PROFILE opens on the profile in force (FUN_00101a30: the controller's, else
                    // the last one)
                    menu.path.options = false;
                    let row = keep.profiles.current_row();
                    select_profile_row(&mut menu.path, cm, &keep.profiles, row);
                    go_to(commands, sfx, menu, Step::Profile);
                } else if kind == 1 {
                    let (keep, _) = opts.profiles();
                    let state = type_state(cm, Some(&mut keep.saves), Some(&keep.global), Some(&keep.profiles), strings);
                    if let Some(name) = state.quick.as_deref() {
                        quick_campaign(commands, menu, sfx, (cm, strings), keep, &mut params.campaign, next, name);
                    } else {
                        play(commands, sfx, SND_ERROR);
                    }
                } else if kind == 2 {
                    let (keep, settings) = opts.profiles();
                    let state = type_state(cm, Some(&mut keep.saves), Some(&keep.global), Some(&keep.profiles), strings);
                    if let Some(save) = state.resume.as_ref() {
                        resume_last(commands, menu, sfx, (cm, strings), (keep, settings), &mut params.campaign, next, save);
                    } else {
                        play(commands, sfx, SND_ERROR);
                    }
                } else if kind == 3 {
                    // HOST SESSION (D5): the game's h_e9d283fc, SELECT PROFILE first (play_host_menu.rs)
                    let (keep, _) = opts.profiles();
                    super::host::open(commands, sfx, menu, super::host::Mode::Campaign, cm, &keep.profiles);
                } else {
                    // JOIN SESSION (D5): the game's h_17106743, CAMPAIGN SESSIONS first (play_join_menu.rs)
                    super::join::open(commands, sfx, menu, super::host::Mode::Campaign, Some(cm));
                }
            } else if asked.back {
                menu.screen = Screen::Main;
                menu.main = 0;
            }
        }
        Step::Profile => {
            if profile_input(commands, menu, asked, sfx, cm, opts, strings, &mut params.kept, now) {
                // (B from OPTIONS' list, #771: back to OPTIONS on its PROFILE tab, its opening again with
                // the title whole; B itself silent, as on the front end's other screens)
                menu.path.options = false;
                menu.options = options::open(opts.clocks(), now, Some(options::PROFILE_LIST_TAB));
                menu.screen = Screen::Options;
            }
        }
        Step::ProfileName => profile_name_input(commands, menu, asked, sfx, cm, opts, strings, now),
        Step::ProfileBox | Step::CampaignBox | Step::MissionBox => {
            let (keep, settings) = opts.profiles();
            box_input(commands, menu, asked, sfx, cm, keep, settings, &mut params.kept);
        }
        // (its presses are `sheet_input`'s, every frame)
        Step::ProfileOptions => {}
        Step::Slot => {
            let mut pick = menu.path.slot;
            let saved = menu.path.campaigns.get(pick).cloned();
            if step_listbox(commands, sfx, &mut pick, slot_rows(strings, &menu.path).len(), asked) {
                menu.path.slot = pick;
            } else if asked.select {
                match saved {
                    // a saved campaign: read, then SELECT DIFFICULTY on its own (FUN_000f3fb0, FUN_000f1340)
                    Some(name) => match opts.profiles().0.saves.load_unless_locked::<CampaignSave>(&name, &cm.default_flags) {
                        Ok(Some(save)) => {
                            menu.path.difficulty = difficulty_button(cm, &save.flags);
                            menu.path.chosen = Some(save);
                            menu.path.character = None;
                            go_to(commands, sfx, menu, Step::Difficulty);
                        }
                        // (gone or unreadable since the list: the game's words for a save it can't load; a lock
                        // doesn't mark it, so A again after it is let go reads it)
                        Ok(None) | Err(_) => {
                            let text = string(strings, S_UNABLE_TO_LOAD).replacen("%s", &name, 1);
                            refuse(commands, sfx, SND_SELECT, menu, None, text);
                        }
                    },
                    // New Campaign: ENTER NAME, the new name standing selected, on DONE; with the
                    // limit saved, FUN_000f3d40's box instead (the session's +0x19c fails)
                    // (the limit alone is asked: the listed campaigns)
                    None if campaign_saves::default_name(&menu.path.campaigns, &[], "").is_none() => {
                        refuse(commands, sfx, SND_SELECT, menu, Some(S_MAX_CAMPAIGNS), string(strings, S_MAX_CAMPAIGNS));
                    }
                    None => {
                        let keep = opts.profiles().0;
                        let held = held_for_campaign(&keep.saves, Some(&keep.profiles));
                        new_name(&mut menu.path, strings, cm, &held);
                        go_to(commands, sfx, menu, Step::Name);
                    }
                }
            } else if asked.x {
                // Delete Campaign (0xefc40): the question, for a saved campaign's row only
                if let Some(name) = saved {
                    menu.path.ask = Some(Ask::DeleteCampaign(name));
                    go_to(commands, sfx, menu, Step::CampaignBox);
                }
            } else if asked.back && !super::host::back_from_campaigns(menu) {
                // (a host's B: SESSION NAME, or the leave question once its session is up, #788)
                menu.screen = Screen::Campaign(Step::Profile);
            }
        }
        Step::Name => name_input(commands, menu, asked, sfx, cm, strings, opts.profiles().0),
        Step::SelectMission => select_mission_input(commands, menu, asked, sfx, cm, strings),
        Step::Difficulty => {
            let mut pick = menu.path.difficulty;
            if step_pick(commands, sfx, &mut pick, 3, asked) {
                menu.path.difficulty = pick;
            } else if asked.select {
                // (#742: a new campaign (progress under 2) passes SELECT MISSION, the game's own
                // FUN_000f3fb0; a saved one opens on the mission it resumes in)
                let shown = select_shown(path_flags(&menu.path, cm), is_vengar(&menu.path));
                menu.path.joined = false;
                if shown {
                    let flags = path_flags(&menu.path, cm);
                    let rows = mission_rows(cm, flags, is_vengar(&menu.path));
                    let at = resume_mission(cm, flags).and_then(|(m, _)| rows.iter().position(|&i| i == m)).unwrap_or(0);
                    menu.path.mission = Some(at);
                    go_to(commands, sfx, menu, Step::SelectMission);
                } else {
                    menu.path.mission = None;
                    join_or_peers(commands, sfx, menu);
                }
            } else if asked.back {
                // (SELECT CAMPAIGN again, on the campaign taken: take06 36.8 s, CAMP002 just made)
                let on = menu.path.chosen.as_ref().map(|c| c.name.clone());
                show_slots(menu, opts.profiles().0, &mut params.kept, on.as_deref());
            }
        }
        Step::Join => {
            if join_scroll(commands, menu, asked, sfx, cm) {
                // (the character spinner took the press)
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
                    // (#742: back to the mission list when the path came through it; a new campaign's
                    // no list, SELECT DIFFICULTY as the game's)
                    menu.screen = Screen::Campaign(if menu.path.mission.is_some() { Step::SelectMission } else { Step::Difficulty });
                }
            }
        }
    }
}

/// SELECT MISSION's presses (#742): left / right or the wheel (up previous, down next) scroll the
/// carousel (wrapping) with its sound; A takes the mission, or on the locked one gives the error
/// sound, or opens the replay question when the start would lose the resumed mission's later zone
/// (to JOIN CAMPAIGN on A); B goes back to SELECT DIFFICULTY (the screen's own, as play_menu.rs's
/// b_target has it).
fn select_mission_input(commands: &mut Commands, menu: &mut Menu, asked: &Asked, sfx: &Sfx, cm: &CampaignMenus, strings: &HashMap<u32, String>) {
    let flags = path_flags(&menu.path, cm);
    let vengar = is_vengar(&menu.path);
    let rows = mission_rows(cm, flags, vengar);
    if rows.is_empty() {
        // (a held direction's repeat stays silent, #882)
        if !asked.repeat {
            play(commands, sfx, SND_ERROR);
        }
        return;
    }
    let mut at = menu.path.mission.unwrap_or(0).min(rows.len() - 1);
    if let Some(next) = super::carousel_step(at, rows.len(), asked.left, asked.right, asked.wheel) {
        if next != at {
            at = next;
            menu.path.mission = Some(at);
            play(commands, sfx, SND_CHANGE);
        }
    } else if asked.select {
        if mission_state(cm, flags, &rows, at, vengar) == MissionState::Locked {
            play(commands, sfx, SND_ERROR);
        } else if let Some(name) = replay_warning(cm, strings, flags, &rows, at) {
            menu.path.ask = Some(Ask::Replay(name));
            go_to(commands, sfx, menu, Step::MissionBox);
        } else {
            menu.path.joined = false;
            join_or_peers(commands, sfx, menu);
        }
    } else if asked.back {
        menu.screen = Screen::Campaign(Step::Difficulty);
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

/// Whether `screen` is an ENTER NAME, the campaign's or the profile's: its field takes the PC's keys as
/// text (#878), which play_menu.rs `input` reads.
pub(super) fn typing(screen: Screen) -> bool {
    matches!(screen, Screen::Campaign(Step::Name | Step::ProfileName))
}

/// The campaign's ENTER NAME's presses: its keys (`keys_input`), B back to SELECT CAMPAIGN. DONE (0x10d870)
/// with nothing typed is the keyboard's own refusal: the error sound and its box, no "Saving...". With a name
/// the campaign is saved (the menu's A, 0x100ea0 -> FUN_000f3140 -> the session's +0x1b0, 0x7e570):
/// "Saving..." first, whatever the name (0x7e570 queues it before it looks), then the name's rule
/// (`saves::name_refusal`, #744's for both kinds: a made profile's name is taken too, as the game's saved
/// games share one name space, #774) and its file made (`Saves::create`, over the defaults) and SELECT
/// DIFFICULTY on STANDARD; a name refused gives the box (FUN_00102300) under the select sound the keyboard
/// sent. Either box's A goes back to SELECT CAMPAIGN on New Campaign (take04's profile's, 11 s).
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
            let made = match saves::name_refusal(Kind::Campaign, &name, &menu.path.campaigns, &keep.profiles.made_names()) {
                Some(words) => Err(words.to_string()),
                None => keep.saves.create(&CampaignSave::new(&name, &cm.default_flags), &cm.default_flags),
            };
            match made {
                Ok(()) => {
                    menu.path.chosen = Some(CampaignSave::new(&name, &cm.default_flags));
                    menu.path.character = None;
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
/// (take01 18.1 s), or the refusal's box. The box's sound is the keyboard's (0x10d870, its DONE): the error
/// sound for an empty name, its own refusal, and the select sound for any other, sent before the action
/// that refuses it (take04's refusals were heard as silent under the music, which proves nothing). From
/// OPTIONS' list (#771) the profile is made and edited but not taken (`make`, `edit_profile`: FUN_00101ef0
/// gets the new id in the options controller's +4, the profile its page edits, and sets no player's), its row
/// noted (`note_row`); a refused name leaves none noted (`forget_row`).
#[allow(clippy::too_many_arguments)]
fn profile_name_input(commands: &mut Commands, menu: &mut Menu, asked: &Asked, sfx: &Sfx, cm: &CampaignMenus, opts: &mut OptionsParams,
                      strings: &HashMap<u32, String>, now: f32) {
    match keys_input(commands, &mut menu.path, asked, sfx, cm, strings, M_PROFILE_NAME) {
        Entered::Nothing => {}
        Entered::Back => menu.screen = Screen::Campaign(Step::Profile),
        Entered::Done => {
            let name = menu.path.name.clone();
            let (keep, settings) = opts.profiles();
            let made = if menu.path.options {
                keep.make(&name, strings).map(|profile| {
                    if let Some(row) = keep.profiles.row_of(&profile.name) {
                        keep.profiles.note_row(row);
                    }
                    keep.edit_profile(profile, settings);
                })
            } else {
                keep.create(&name, settings, strings).map(|()| keep.edit(settings))
            };
            match made {
                Ok(()) => {
                    let row = keep.profiles.row_of(&keep.profiles.edited().name).unwrap_or_else(|| keep.profiles.current_row());
                    select_profile_row(&mut menu.path, cm, &keep.profiles, row);
                    menu.path.sheet = options::open_profile(opts.clocks(), now);
                    go_to(commands, sfx, menu, Step::ProfileOptions);
                }
                Err(why) => {
                    if menu.path.options {
                        keep.profiles.forget_row();
                    }
                    let row = keep.profiles.new_profile_row();
                    select_profile_row(&mut menu.path, cm, &keep.profiles, row);
                    menu.path.ask = Some(Ask::Refused { id: saves::words_id(&why), text: why, then: Step::Profile });
                    menu.screen = Screen::Campaign(Step::ProfileBox);
                    play(commands, sfx, if name.is_empty() { SND_ERROR } else { SND_SELECT });
                }
            }
        }
    }
}

/// An ENTER NAME's keys (the campaign's, the profile's: `menu` names its keyboard): the d-pad moves over
/// the keys (round at the edges), A types the key (BACK takes the last character, SPACE adds one, EXTRA
/// ALPHA switches the set), and says DONE's A and B for the caller. The PC's keyboard types beside them
/// (#878, Reloaded's own: the game's name is its on-screen keyboard's alone): its characters
/// (`asked.typed`) by every name field's rule, as capitals (play_text_entry.rs `capital_char`), Backspace
/// (`asked.erase`) as BACK, Enter (`asked.done`) as DONE and Esc as B. The name holds the keyboard's
/// longest (12, h_1ef5b830), and the first character typed replaces the default standing selected, as a
/// key's does (FUN_0010d9d0); a character the field can't draw, one with no room, or a space at the
/// name's start (the game adds a space only after a character: FUN_0010d9d0) gets the error sound.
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
    // (what the frame asks of the name: the key selected, typed by A or the mouse, and the PC's keys)
    let mut add = String::new();
    let (mut erase, mut done) = (asked.erase, asked.done);
    if asked.select {
        match key.label {
            KEY_DONE => done = true,
            KEY_BACK => erase = true,
            KEY_EXTRA => {
                path.extra = !path.extra;
                play(commands, sfx, SND_SELECT);
                return Entered::Nothing;
            }
            // (A on SPACE clears a default standing selected, as on any key but DONE and EXTRA ALPHA, so
            // the space comes first: refused below)
            KEY_SPACE => {
                if path.fresh {
                    path.name.clear();
                    path.fresh = false;
                }
                add.push(' ');
            }
            label => add.push_str(&key_word(strings, label, path.extra)),
        }
    }
    let typed: Vec<char> = asked.typed.chars().filter_map(text_entry::capital_char).collect();
    let mut refused = typed.len() < asked.typed.chars().count();
    add.extend(typed);
    // (no name starts with a space: the game's SPACE adds one only after a character, else the error sound
    // (FUN_0010d9d0, 0x10dab5-0x10db2d). The PC's leading spaces are dropped, the default left as it was.)
    if path.fresh || path.name.is_empty() {
        let kept = add.trim_start_matches(' ');
        if kept.len() < add.len() {
            add = kept.to_string();
            refused = true;
        }
    }
    if erase {
        // (on the default name, standing selected, it clears it all: FUN_0010d9d0 clears the text on A on
        // any key but DONE and EXTRA ALPHA while it stands so)
        if path.fresh {
            path.name.clear();
        } else {
            path.name.pop();
        }
        path.fresh = false;
        play(commands, sfx, SND_SELECT);
    } else if !add.is_empty() {
        if path.fresh {
            path.name.clear();
            path.fresh = false;
        }
        let room = (kb.longest.max(1) as usize).saturating_sub(path.name.chars().count());
        let n = add.chars().count();
        path.name.extend(add.chars().take(room));
        play(commands, sfx, if room >= n && !refused { SND_SELECT } else { SND_ERROR });
    } else if refused {
        // (nothing of what was typed is taken: the name, the default too, as it was)
        play(commands, sfx, SND_ERROR);
    } else if done {
        return Entered::Done;
    }
    Entered::Nothing
}

/// The key the d-pad moves to from key `key` (its index in the data) on keyboard `kb`: along its row or
/// column, round at the edges, a wide key taking its first slot's column (ENTER NAME's, `name_input`;
/// the map editor menu's rename, play_editor_menu.rs). None without a direction asked, or no keys.
pub(super) fn key_step(kb: &Keyboard, key: usize, asked: &Asked) -> Option<usize> {
    key_step_on(kb, key, asked, &|_| true)
}

/// `key_step` passing over the keys that aren't `on` (by their index; play_text_entry.rs `key_on`,
/// #789's ENTER CODE): on along the row key by key, or down the column of the key it starts from, to
/// the first one that is; None when it comes round to where it began. With every key on, `key_step`'s
/// one step.
pub(super) fn key_step_on(kb: &Keyboard, key: usize, asked: &Asked, on: &dyn Fn(usize) -> bool) -> Option<usize> {
    let start = key.min(kb.keys.len().checked_sub(1)?);
    let across = kb.across.max(1);
    let rows = kb.rows.max(1);
    let at = |slot: u32| kb.keys.iter().position(|k| (k.slot..k.slot + k.width).contains(&slot));
    let first = &kb.keys[start];
    let (row, col) = (first.slot / across, first.slot % across);
    let mut from = first;
    for n in 1..=across.max(rows) {
        let next = if asked.left {
            at(row * across + (from.slot % across + across - 1) % across)
        } else if asked.right {
            at(row * across + (from.slot % across + from.width) % across)
        } else if asked.up {
            at(((row + n * (rows - 1)) % rows) * across + col)
        } else if asked.down {
            at(((row + n) % rows) * across + col)
        } else {
            None
        }?;
        if on(next) {
            return (n == 1 || next != start).then_some(next);
        }
        if next == start {
            return None;
        }
        from = &kb.keys[next];
    }
    None
}

/// One character JOIN CAMPAIGN's spinner offers: its type (the value `Campaign::start` takes as
/// `last_character`), its name's string id and its picture's texture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct JoinCharacter {
    kind: u32,
    name: u32,
    picture: u32,
}

/// The mission and zone the campaign starts at (`begin`): the mission SELECT MISSION took, or the
/// save's own zone (`campaign_saves::start_level_for` / `start_level`).
fn start_of(cm: &CampaignMenus, path: &Path) -> Option<(u32, usize, String)> {
    let flags = path_flags(path, cm);
    let selected = path.mission.and_then(|at| {
        let rows = mission_rows(cm, flags, is_vengar(path));
        rows.get(at).and_then(|&i| cm.missions.missions.get(i))
    });
    match selected {
        Some(m) => campaign_saves::start_level_for(&cm.missions, flags, Some(m)),
        None => campaign_saves::start_level(&cm.missions, flags),
    }
}

/// The characters JOIN CAMPAIGN's spinner offers for the zone whose archive is `file`: the squad
/// members the zone has (`campaign-bf`'s `<squad-char>`s, in order; the session's +0xf4,
/// FUN_00080f20). The extra marines that fill the zone's missing members' places (`<h_1f45a087>`,
/// FUN_00080ff0: the V-squad) are left to co-op players 2-4, not this single-player choice
/// (Reloaded's own). A squad member's name is the game-options `<character>` name whose picture is
/// the member's.
fn join_characters_for(cm: &CampaignMenus, file: &str) -> Vec<JoinCharacter> {
    let Some((_, zone)) = cm.missions.mission_of(file) else { return vec![] };
    let mut list = Vec::new();
    for (i, &kind) in cm.missions.squad.iter().enumerate() {
        if zone.unavailable.contains(&kind) {
            continue;
        }
        let picture = cm.missions.squad_pictures.get(i).copied().unwrap_or(0);
        let name = cm.characters.iter().find(|c| picture != 0 && c.picture == picture).map_or(0, |c| c.name);
        list.push(JoinCharacter { kind, name, picture });
    }
    list
}

/// The characters JOIN CAMPAIGN's spinner offers for the campaign's start zone (`start_of`).
fn join_characters(cm: &CampaignMenus, path: &Path) -> Vec<JoinCharacter> {
    start_of(cm, path).map_or_else(Vec::new, |(_, _, file)| join_characters_for(cm, &file))
}

/// The spinner's selected character: `path.character` when the list has it, else the saved
/// campaign's last character when the list has it, else the first (Tex in every campaign zone).
fn join_selected(path: &Path, list: &[JoinCharacter]) -> usize {
    let saved = path.chosen.as_ref().and_then(|c| c.last_character);
    path.character.or(saved).and_then(|k| list.iter().position(|c| c.kind == k)).unwrap_or(0)
}

/// JOIN CAMPAIGN's character spinner: Left / Right or the wheel (up previous, down next) scroll
/// the zone's characters (wrapping) with the change sound; a zone with one character (or none)
/// takes the press silently (0x10c479). Whether a scroll press was taken (so the caller doesn't
/// also treat it as A / B).
fn join_scroll(commands: &mut Commands, menu: &mut Menu, asked: &Asked, sfx: &Sfx, cm: &CampaignMenus) -> bool {
    if !(asked.left || asked.right || asked.wheel != 0) {
        return false;
    }
    if menu.path.joined {
        return true;
    }
    let list = join_characters(cm, &menu.path);
    if list.len() <= 1 {
        // (the spinner's input takes Left / Right silently at its end: 0x10c479)
        return true;
    }
    let at = join_selected(&menu.path, &list);
    if let Some(next) = super::carousel_step(at, list.len(), asked.left, asked.right, asked.wheel) {
        if next != at {
            menu.path.character = Some(list[next].kind);
            play(commands, sfx, SND_CHANGE);
        }
    }
    true
}

/// JOIN CAMPAIGN's START (see the module notes): the campaign taken (a new one's flags the defaults,
/// a saved one's its file's) at the difficulty chosen, at the mission SELECT MISSION took (or the zone
/// the save resumes at: `campaign_saves::start_level_for`), saved there (`campaign_saves::restart`,
/// 0x7ede0) and made the
/// install file's last campaign, with the profile in force its last profile (`campaign_saves::played`,
/// FUN_00102210); the status line's saves (take01's three, whatever was written), the zone's
/// pre-movies, then LOADING and the zone.
fn begin(commands: &mut Commands, menu: &mut Menu, sfx: &Sfx, (cm, strings): (&CampaignMenus, &HashMap<u32, String>),
         (keep, campaign): (&mut ProfileParams, &mut super::super::flags::Campaign), next: &mut NextState<super::super::AppState>) {
    let (flags, save, saved_character) = match &menu.path.chosen {
        Some(c) => (c.flags.clone(), Some(c.name.clone()), c.last_character),
        None => (cm.default_flags.clone(), None, None),
    };
    // (#742: the mission SELECT MISSION took, when the path came through it)
    let Some((mission_id, zone, file)) = start_of(cm, &menu.path) else {
        eprintln!("menu: the campaign has no mission to start");
        play(commands, sfx, SND_ERROR);
        return;
    };
    // (the character JOIN CAMPAIGN's spinner shows: the chosen one, else the save's last played
    // one when the zone has it, else the first: `Campaign::start`'s `last_character`)
    let list = join_characters_for(cm, &file);
    let at = join_selected(&menu.path, &list);
    let last_character = list.get(at).map_or(saved_character, |c| Some(c.kind));
    let n = cm.difficulties[menu.path.difficulty.min(2)];
    campaign.start(flags, save.clone(), n, last_character);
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

/// QUICK CAMPAIGN's A (FUN_000f7230; #743): makes the campaign `name` (the first free "QUICK%03d",
/// `TypeState::quick`) at the default flags (its file created, 0x7e570, "Saving..." for 1 s), stores it
/// and the profile in force as the last played (FUN_00102210, 0x7b5f0, 0.5 s), starts the first
/// mission's first zone at STANDARD (game-options' easy, 0x7c750 with -4), saves it there (0x7ede0:
/// "Saving..." 1 s then "Saving Campaign..." 1 s) and plays the zone's pre-movies. A campaign that
/// can't be made (its file can't be written; the names and the limit are read again just before) gives the
/// refusal in the message box, whose A comes back to CAMPAIGN TYPE (FUN_00102300's box).
#[allow(clippy::too_many_arguments)]
fn quick_campaign(commands: &mut Commands, menu: &mut Menu, sfx: &Sfx, (cm, strings): (&CampaignMenus, &HashMap<u32, String>),
                  keep: &mut ProfileParams, campaign: &mut super::super::flags::Campaign, next: &mut NextState<super::super::AppState>, name: &str) {
    keep.console.say(&string(strings, mission::S_SAVING), 1.0);
    let save = CampaignSave::new(name, &cm.default_flags);
    if let Err(why) = keep.saves.create(&save, &cm.default_flags) {
        refuse_to(commands, sfx, SND_SELECT, menu, saves::words_id(&why), why, Step::Type);
        return;
    }
    let Some((mission_id, zone, file)) = campaign_saves::start_level(&cm.missions, &cm.default_flags) else {
        eprintln!("menu: QUICK CAMPAIGN: the campaign has no mission to start");
        play(commands, sfx, SND_ERROR);
        return;
    };
    let n = cm.difficulties[0];
    let profile = keep.profiles.current().name.clone();
    let kept_last = campaign_saves::played(&mut keep.global, &mut keep.saves, Some(name), &profile);
    keep.console.say(&string(strings, mission::S_SAVING), 0.5);
    campaign.start(cm.default_flags.clone(), Some(name.to_string()), n, None);
    let (_, wrote) = campaign_saves::restart(campaign, &cm.missions, &cm.default_flags, &mut keep.saves, &file);
    for (text, secs) in [(mission::S_SAVING, 1.0), (mission::S_SAVING_CAMPAIGN, 1.0)] {
        keep.console.say(&string(strings, text), secs);
    }
    menu.path.chosen = Some(CampaignSave { name: name.to_string(), flags: campaign.flags.clone(), last_character: campaign.last_character });
    menu.path.character = None;
    menu.path.difficulty = 0;
    menu.path.mission = None;
    if std::env::var("BF_MISSION_LOG").is_ok() {
        let saved = |w: bool| if w { "saved" } else { "not saved" };
        println!("menu: QUICK CAMPAIGN {name:?} at difficulty {n}: mission h_{mission_id:08x}, {file} (zone {zone}); the campaign {}, the last played {}",
                 saved(wrote), saved(kept_last));
    }
    play(commands, sfx, SND_SELECT);
    briefing::start(commands, next, mission_id, zone, List::Pre, Then::Zone(file));
}

/// RESUME LAST's A (0xf7140; #743): the last campaign (`TypeState::resume`) made current at the zone
/// its `RESUME_ZONE` names, its last profile made the profile in force (`ProfileParams::choose_last`),
/// at STANDARD (0x7c750 with game-options' easy, -4), saved there (0x7ede0: "Saving..." 1 s then
/// "Saving Campaign..." 1 s, take09) and its pre-movies played, with no profile, campaign, difficulty
/// or mission screen. The install file isn't written again: the last campaign and profile are already
/// there (0xf7140 reads them and doesn't call FUN_00102210).
#[allow(clippy::too_many_arguments)]
fn resume_last(commands: &mut Commands, menu: &mut Menu, sfx: &Sfx, (cm, strings): (&CampaignMenus, &HashMap<u32, String>),
               (keep, settings): (&mut ProfileParams, &mut ResMut<super::super::Settings>),
               campaign: &mut super::super::flags::Campaign, next: &mut NextState<super::super::AppState>, save: &CampaignSave) {
    let Some((mission_id, zone, file)) = campaign_saves::start_level(&cm.missions, &save.flags) else {
        eprintln!("menu: RESUME LAST: {:?} has no zone to resume at", save.name);
        play(commands, sfx, SND_ERROR);
        return;
    };
    if keep.choose_last(settings).is_none() {
        eprintln!("menu: RESUME LAST: the last profile isn't there");
        play(commands, sfx, SND_ERROR);
        return;
    };
    let n = cm.difficulties[0];
    campaign.start(save.flags.clone(), Some(save.name.clone()), n, save.last_character);
    let (_, wrote) = campaign_saves::restart(campaign, &cm.missions, &cm.default_flags, &mut keep.saves, &file);
    for (text, secs) in [(mission::S_SAVING, 1.0), (mission::S_SAVING_CAMPAIGN, 1.0)] {
        keep.console.say(&string(strings, text), secs);
    }
    menu.path.chosen = Some(CampaignSave { name: save.name.clone(), flags: campaign.flags.clone(), last_character: save.last_character });
    menu.path.character = None;
    menu.path.difficulty = 0;
    menu.path.mission = None;
    if std::env::var("BF_MISSION_LOG").is_ok() {
        let saved = |w: bool| if w { "saved" } else { "not saved" };
        println!("menu: RESUME LAST {:?} at difficulty {n}: mission h_{mission_id:08x}, {file} (zone {zone}); the campaign {}",
                 save.name, saved(wrote));
    }
    play(commands, sfx, SND_SELECT);
    briefing::start(commands, next, mission_id, zone, List::Pre, Then::Zone(file));
}

/// What the path's animations (`Animations::run`) move: the texts and fills that slide, fade, type and
/// echo, and the typed titles' clicks (their sounds and the letters clicked so far); and SELECT PROFILE's
/// records lines (`PanelLine`, #745: `animate`'s step), in the same query as they are record texts too.
#[derive(SystemParam)]
#[allow(clippy::type_complexity)]
pub(super) struct Animations<'w, 's> {
    commands: Commands<'w, 's>,
    sfx: Option<Res<'w, Sfx>>,
    clicked: ResMut<'w, Clicked>,
    texts: Query<'w, 's, (&'static mut RecordText, Option<&'static SlideIn>, Option<&'static FadeIn>, Option<&'static Typed>, Option<&'static mut Echo>,
                          Option<&'static Pulse>, Has<Quiet>, Option<&'static PanelLine>)>,
    fills: Query<'w, 's, (&'static FadeFill, &'static mut BackgroundColor)>,
    cm: Option<Res<'w, CampaignMenus>>,
}

/// The path's animations (see the module notes) in the front end, on the menu's clock (`Animations::run`);
/// and SELECT PROFILE's records line (#745): while the screen is up its timer runs on the frame's time
/// (paused under its box and the screens after it) and past 10 s the next record's lines take the records
/// items' place, in place (FUN_001057f0: `ProfilePanel::step`, then FUN_001051e0's texts).
pub fn animate(time: Res<Time>, clock: Res<Clock>, mut a: Animations,
               (menu, panel, assets): (Option<Res<Menu>>, Option<ResMut<ProfilePanel>>, Option<Res<super::Assets2>>)) {
    a.run(super::menu_clock(&time), clock.opened, clock.back);
    let (Some(menu), Some(mut panel), Some(assets)) = (menu, panel, assets) else { return };
    if menu.screen != Screen::Campaign(Step::Profile) || !panel.step(time.delta_secs()) {
        return;
    }
    let Some(texts) = panel.records(&assets.strings) else { return };
    for (mut r, .., line) in a.texts.iter_mut() {
        let Some(at) = line else { continue };
        let Some((_, text)) = texts.iter().find(|(item, _)| *item == at.item) else { continue };
        let lines = profile_stats::item_lines(text, at.width, r.record);
        let want = lines.get(at.line).cloned().unwrap_or_default();
        if r.text != want {
            r.text = want;
        }
    }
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
              texts: &mut Query<(&mut RecordText, Option<&SlideIn>, Option<&FadeIn>, Option<&Typed>, Option<&mut Echo>, Option<&Pulse>, Has<Quiet>,
                                 Option<&PanelLine>)>,
              fills: &mut Query<(&FadeFill, &mut BackgroundColor)>, cm: Option<&CampaignMenus>, now: f32, opened: f32, back: bool) {
    let t = now - opened;
    let fade = fade_level(t);
    if clicked.opened != opened {
        *clicked = Clicked { opened, letters: HashMap::new() };
    }
    let k = (t / SLIDE_TIME).clamp(0.0, 1.0);
    let ease = 1.0 - (1.0 - k) * (1.0 - k);
    for (mut r, slide, fade_in, typed, echo, pulse, quiet, _) in texts.iter_mut() {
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
            // (none on a menu with its sounds off: `Quiet`)
            if let (Some(sfx), false) = (sfx, quiet) {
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

/// A front end's menus for tests: ENTER NAME's keyboard as the data lays it out (36 one-slot keys, labelled
/// 0x100 + k, then BACK, EXTRA ALPHA, SPACE and DONE) on both its pages, SELECT PROFILE's list of six rows
/// (take01 12.2 s), and nothing else.
#[cfg(test)]
pub(super) fn test_menus() -> CampaignMenus {
    use bf_viewer::bf::menus::Key;
    let mut keys: Vec<Key> = (0..36).map(|k| Key { label: 0x100 + k, slot: k, width: 1 }).collect();
    keys.extend([(KEY_BACK, 36, 4), (KEY_EXTRA, 40, 3), (KEY_SPACE, 43, 4), (KEY_DONE, 47, 3)].map(|(label, slot, width)| Key { label, slot, width }));
    let menu = |kind| GameMenu {
        at: Vec2::ZERO,
        items: vec![MenuItem { kind, name: 0, style: 0, at: Vec2::ZERO, size: Vec2::new(420.0, 248.0), anims: vec![], entries: vec![] }],
        ..default()
    };
    let mut menus = GameMenus::default();
    for id in [M_NAME, M_PROFILE_NAME] {
        let kb = Keyboard { field: 38.0, slot: 40.0, longest: 12, across: 10, rows: 5, keys: keys.clone() };
        menus.menus.insert(id, menu(ItemKind::Keyboard(kb)));
    }
    menus.menus.insert(M_PROFILE, menu(ItemKind::List { rows: 6, element: Vec2::new(240.0, 180.0) }));
    CampaignMenus { menus, images: HashMap::new(), difficulties: [-4, 0, 4], missions: Missions::default(), levels: vec![],
                    default_flags: GameFlags::default(), characters: vec![], team_colors: vec![] }
}

#[cfg(test)]
mod tests {
    use super::super::asked_sounds;
    use super::*;
    use bf_viewer::bf::campaign::{Mission, Zone};
    use bf_viewer::bf::gameflags::FlagValue;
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

    /// The campaign path's test data: five missions (m00, m01, e01, m02 with two zones, e05), no
    /// levels, the default flags.
    fn mission_test_cm() -> CampaignMenus {
        let zone = |f: &str| Zone { file: f.into(), unavailable: vec![] };
        let missions = Missions {
            missions: [("m00", 1), ("m01", 3), ("e01", 9), ("m02", 17), ("e05", 34)].iter().map(|(id, day)| Mission {
                id: h(id), day: *day,
                zones: if *id == "m02" { vec![zone("m02_a"), zone("m02_b")] } else { vec![zone(&format!("{id}_a"))] },
                ..Mission::default()
            }).collect(),
            ..Missions::default()
        };
        CampaignMenus { menus: GameMenus::default(), images: HashMap::new(), difficulties: [-4, 0, 4], missions,
                        levels: vec![], default_flags: GameFlags::default(), characters: vec![], team_colors: vec![] }
    }

    /// SELECT MISSION's list and states (#742): progress 4 opens missions 1-4, then mission 5
    /// Locked!; the resumed mission (M02_b) is In Progress; a campaign named VENGAR opens all 18
    /// even at progress 0.
    #[test]
    fn the_mission_list_stops_at_progress_and_locks_the_next() {
        let cm = mission_test_cm();
        let mut flags = GameFlags::default();
        flags.ensure(&play_flags::PROGRESS, FlagValue::Int(0));
        flags.set(&play_flags::PROGRESS, FlagValue::Int(4));
        flags.ensure(&play_flags::RESUME_ZONE, FlagValue::Int(0));
        flags.set(&play_flags::RESUME_ZONE, FlagValue::Int(h("m02_b") as i32));
        let rows = mission_rows(&cm, &flags, false);
        assert_eq!(rows, vec![0, 1, 2, 3, 4]);
        assert_eq!(mission_state(&cm, &flags, &rows, 0, false), MissionState::Available);
        assert_eq!(mission_state(&cm, &flags, &rows, 3, false), MissionState::InProgress);
        assert_eq!(mission_state(&cm, &flags, &rows, 4, false), MissionState::Locked);
        let strings: HashMap<u32, String> = [(S_MISSION_STATUS, "Status: %s".into()), (S_LOCKED, "Locked!".into()),
            (S_MISSION_SCORE, "Best Score: %d / %d  (%d%%)".into())].into();
        let locked_path = Path { chosen: Some(CampaignSave { name: "CAMP001".into(), flags: flags.clone(), last_character: None }), mission: Some(4), ..Path::default() };
        assert_eq!(mission_text(&cm, &strings, &locked_path, I_MISSION_NAME), Some(None));
        assert_eq!(mission_text(&cm, &strings, &locked_path, I_MISSION_DAY), Some(None));
        assert_eq!(mission_text(&cm, &strings, &locked_path, I_MISSION_PLANET), Some(None));
        assert_eq!(mission_text(&cm, &strings, &locked_path, I_MISSION_STATUS), Some(Some("Status: Locked!".into())));
        for (field, value) in [(play_flags::BEST_SCORE, 1500), (play_flags::MAX_SCORE, 3000)] {
            flags.ensure(&play_flags::mission_result_path(h("m00"), &[field]), FlagValue::Int(value));
        }
        let scored_path = Path { chosen: Some(CampaignSave { name: "CAMP001".into(), flags: flags.clone(), last_character: None }), mission: Some(0), ..Path::default() };
        assert_eq!(mission_text(&cm, &strings, &scored_path, I_MISSION_SCORE), Some(Some("Best Score: 1500 / 3000  (50%)".into())));
        let path = Path { chosen: Some(CampaignSave { name: "VENGAR".into(), flags: GameFlags::default(), last_character: None }), ..Path::default() };
        assert!(is_vengar(&path));
        assert!(select_shown(&GameFlags::default(), true));
        assert_eq!(mission_rows(&cm, &GameFlags::default(), true).len(), 5);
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

    /// The campaign path's mouse targets: each legend's item name is its button's action; a
    /// listbox's targets cover the rows in view from `top` (one pitch each, `n` rows in all), with
    /// its arrows above and below when its style's arrow texture is loaded.
    #[test]
    fn mouse_targets_cover_rows_arrows_and_legends() {
        assert_eq!(legend_target(I_SELECT), Some(Legend::Select));
        assert_eq!(legend_target(I_BOX_BACK), Some(Legend::Back));
        assert_eq!(legend_target(I_DELETE), Some(Legend::Delete));
        assert_eq!(legend_target(I_NEW_PROFILE), Some(Legend::NewProfile));
        assert_eq!(legend_target(h("Title")), None);
        let style_id = h("MouseListStyle");
        let arrow = h("MouseListArrow");
        let mut menus = GameMenus::default();
        menus.styles.insert(style_id, MenuStyle { textures: [arrow, 0, 0, 0], ..default() });
        let mut cm = CampaignMenus { menus, images: HashMap::new(), difficulties: [0; 3], missions: Missions::default(),
                                     levels: vec![], default_flags: GameFlags::default(), characters: vec![], team_colors: vec![] };
        cm.images.insert(arrow, (Handle::default(), Vec2::new(20.0, 16.0)));
        let menu = GameMenu { at: Vec2::new(70.0, 140.0), items: vec![MenuItem {
            kind: ItemKind::List { rows: 6, element: Vec2::new(240.0, 180.0) }, name: 0, style: style_id, at: Vec2::ZERO,
            size: Vec2::new(240.0, 180.0), anims: vec![], entries: vec![],
        }], ..default() };
        let t = list_target_boxes(&cm, &menu, 4, 8);
        assert_eq!(t.len(), 6);
        assert_eq!(t[0], (Target::Row(4), Vec2::new(70.0, 140.0), Vec2::new(240.0, 30.0)));
        assert_eq!(t[3], (Target::Row(7), Vec2::new(70.0, 230.0), Vec2::new(240.0, 30.0)));
        assert_eq!(t[4], (Target::Arrow(true), Vec2::new(180.0, 124.0), Vec2::new(20.0, 16.0)));
        assert_eq!(t[5], (Target::Arrow(false), Vec2::new(180.0, 320.0), Vec2::new(20.0, 16.0)));
        cm.images.clear();
        assert_eq!(list_target_boxes(&cm, &menu, 0, 2).len(), 2);
    }

    #[derive(Resource)]
    struct TestAsked(Asked);

    /// Run the mouse's handler (`point`) once on a screen and path as play_menu.rs `input` does:
    /// the screen and path after, and what it asked.
    fn point_once(screen: Screen, path: Path, t: Target, click: bool) -> (Screen, Path, Asked) {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        let mut menu = Menu::default();
        menu.screen = screen;
        menu.path = path;
        world.insert_resource(menu);
        world.insert_resource(Sfx::default());
        world.insert_resource(TestAsked(Asked::default()));
        world.run_system_once(move |mut commands: Commands, mut menu: ResMut<Menu>, sfx: Res<Sfx>, mut asked: ResMut<TestAsked>| {
            point(&mut commands, &mut menu, &sfx, t, click, &mut asked.0, None, None);
        }).expect("point");
        let screen = world.resource::<Menu>().screen;
        let path = world.resource::<Menu>().path.clone();
        let asked = world.remove_resource::<TestAsked>().unwrap().0;
        (screen, path, asked)
    }

    /// The mouse on the path's targets (`point`): pointing picks a button, a row or a key (no
    /// ask); a click picks it and asks as A there. A list arrow asks a step; a legend asks its
    /// button's action (A Select, B Back, X Delete, Y New Profile); SELECT MISSION's side pictures
    /// and its arrows ask Left / Right, its middle picture A; JOIN CAMPAIGN's quadrant asks A. A
    /// hovered legend, a row past the end and a target of another screen do nothing.
    #[test]
    fn mouse_pointing_picks_and_clicking_asks() {
        let ty = Screen::Campaign(Step::Type);
        let (screen, path, asked) = point_once(ty, Path::default(), Target::Button(1), false);
        assert!(screen == ty && path.kind == 1 && asked == Asked::default(), "hover a button picks it with no ask");
        let (_, path, asked) = point_once(ty, Path { kind: 1, ..default() }, Target::Button(2), true);
        assert!(path.kind == 2 && asked == Asked { select: true, ..default() });
        let difficulty = Screen::Campaign(Step::Difficulty);
        let (_, path, asked) = point_once(difficulty, Path::default(), Target::Button(2), true);
        assert!(path.difficulty == 2 && asked == Asked { select: true, ..default() });
        let slot = Screen::Campaign(Step::Slot);
        let saved = Path { campaigns: vec!["A".into(), "B".into()], ..default() };
        let (_, path, asked) = point_once(slot, saved.clone(), Target::Row(2), false);
        assert!(path.slot == 2 && asked == Asked::default());
        let (_, path, asked) = point_once(slot, saved.clone(), Target::Row(3), true);
        assert!(path.slot == 0 && asked == Asked::default(), "past the last row: nothing");
        let (_, path, asked) = point_once(slot, saved.clone(), Target::Row(1), true);
        assert!(path.slot == 1 && asked == Asked { select: true, ..default() });
        let (_, path, asked) = point_once(slot, saved.clone(), Target::Arrow(false), true);
        assert!(path.slot == 0 && asked == Asked { down: true, ..default() });
        let (_, path, asked) = point_once(slot, saved.clone(), Target::Arrow(true), true);
        assert!(path.slot == 0 && asked == Asked { up: true, ..default() });
        let name = Screen::Campaign(Step::Name);
        let (_, path, asked) = point_once(name, Path::default(), Target::Key(4), false);
        assert!(path.key == 4 && asked == Asked::default());
        let (_, path, asked) = point_once(name, Path { key: 4, ..default() }, Target::Key(5), true);
        assert!(path.key == 5 && asked == Asked { select: true, ..default() });
        let (_, path, asked) = point_once(Screen::Campaign(Step::ProfileName), Path::default(), Target::Key(2), true);
        assert!(path.key == 2 && asked == Asked { select: true, ..default() });
        let (_, _, asked) = point_once(Screen::Campaign(Step::Profile), Path::default(), Target::Arrow(true), true);
        assert!(asked == Asked { up: true, ..default() });
        let mission = Screen::Campaign(Step::SelectMission);
        for (d, want) in [(-1, Asked { left: true, ..default() }), (1, Asked { right: true, ..default() }), (0, Asked { select: true, ..default() })] {
            let (_, _, asked) = point_once(mission, Path::default(), Target::Carousel(d), true);
            assert!(asked == want, "carousel {d}");
        }
        let (_, _, asked) = point_once(mission, Path::default(), Target::Carousel(1), false);
        assert!(asked == Asked::default(), "a hovered carousel picture does nothing");
        let join = Screen::Campaign(Step::Join);
        let (_, _, asked) = point_once(join, Path::default(), Target::Join, true);
        assert!(asked == Asked { select: true, ..default() });
        for (left, want) in [(true, Asked { left: true, ..default() }), (false, Asked { right: true, ..default() })] {
            let (_, _, asked) = point_once(join, Path::default(), Target::JoinArrow(left), true);
            assert!(asked == want, "spinner arrow {left}");
        }
        let (_, _, asked) = point_once(join, Path::default(), Target::JoinArrow(true), false);
        assert!(asked == Asked::default(), "a hovered spinner arrow does nothing");
        for (l, want) in [(Legend::Select, Asked { select: true, ..default() }), (Legend::Back, Asked { back: true, ..default() }),
                          (Legend::Delete, Asked { x: true, ..default() }), (Legend::NewProfile, Asked { y: true, ..default() })] {
            let (_, _, asked) = point_once(Screen::Campaign(Step::Profile), Path::default(), Target::Legend(l), true);
            assert!(asked == want, "legend {l:?}");
            let (_, _, asked) = point_once(Screen::Campaign(Step::Profile), Path::default(), Target::Legend(l), false);
            assert!(asked == Asked::default(), "a hovered legend does nothing");
        }
        let (_, _, asked) = point_once(Screen::Campaign(Step::ProfileBox), Path::default(), Target::Legend(Legend::Back), true);
        assert!(asked == Asked { back: true, ..default() }, "the message box's Back");
        let (_, _, asked) = point_once(mission, Path::default(), Target::Button(1), true);
        assert!(asked == Asked::default(), "another screen's target does nothing");
    }

    /// The menus with SELECT PROFILE's list of six rows (take01 12.2 s), for the tests of its rows' window.
    fn profile_list_cm() -> CampaignMenus {
        let mut cm = mission_test_cm();
        let list = MenuItem { kind: ItemKind::List { rows: 6, element: Vec2::new(240.0, 180.0) }, name: 0, style: 0, at: Vec2::ZERO,
                              size: Vec2::new(240.0, 180.0), anims: vec![], entries: vec![] };
        cm.menus.menus.insert(M_PROFILE, GameMenu { at: Vec2::ZERO, items: vec![list], ..default() });
        cm
    }

    /// Ten made profiles, "P01" to "P10" (rows 2 to 11, New Profile 12), with this one in force.
    fn ten_profiles(current: Option<&str>) -> Profiles {
        let names: Vec<String> = (1..=10).map(|n| format!("P{n:02}")).collect();
        Profiles::for_test(&names.iter().map(String::as_str).collect::<Vec<_>>(), current)
    }

    /// OPTIONS' list (#771) is SELECT PROFILE without the built-ins: `first_row` is the first made profile's,
    /// and a row picked stays among those shown, the window over them.
    #[test]
    fn options_list_rows_start_at_the_made_profiles() {
        let (cm, profiles) = (profile_list_cm(), ten_profiles(None));
        let pick = |path: &mut Path, row: usize| {
            select_profile_row(path, &cm, &profiles, row);
            (path.profile, path.top)
        };
        let mut path = Path::default();
        assert_eq!(path.first_row(), 0);
        assert_eq!((pick(&mut path, 0), pick(&mut path, 99)), ((0, 0), (12, 7)));
        let mut path = Path { options: true, ..default() };
        assert_eq!(path.first_row(), super::super::super::profiles::BUILT_IN_ROWS);
        assert_eq!(pick(&mut path, 0), (2, 0), "a built-in's row: the first made profile's");
        assert_eq!(pick(&mut path, 99), (12, 5), "past New Profile: New Profile, the last six in view");
        assert_eq!(pick(&mut path, 8), (8, 5), "inside the window");
        assert_eq!(pick(&mut path, 3), (3, 1));
    }

    /// The mouse on OPTIONS' list: its rows are those shown, from the first made profile's.
    #[test]
    fn the_mouse_picks_options_list_rows() {
        let point_row = |path: Path, k: usize, click: bool| {
            use bevy::ecs::system::RunSystemOnce;
            let mut world = World::new();
            let mut menu = Menu::default();
            menu.screen = Screen::Campaign(Step::Profile);
            menu.path = path;
            world.insert_resource(menu);
            world.insert_resource(Sfx::default());
            world.insert_resource(TestAsked(Asked::default()));
            world.insert_resource(profile_list_cm());
            world.insert_resource(ten_profiles(None));
            world.run_system_once(move |mut commands: Commands, mut menu: ResMut<Menu>, sfx: Res<Sfx>, mut asked: ResMut<TestAsked>,
                                        cm: Res<CampaignMenus>, profiles: Res<Profiles>| {
                point(&mut commands, &mut menu, &sfx, Target::Row(k), click, &mut asked.0, Some(&cm), Some(&profiles));
            }).expect("point");
            (world.resource::<Menu>().path.profile, world.remove_resource::<TestAsked>().unwrap().0)
        };
        let options = || Path { options: true, profile: 2, ..default() };
        let select = || Asked { select: true, ..default() };
        assert_eq!(point_row(options(), 1, false), (3, Asked::default()), "the second row shown: P02");
        assert_eq!(point_row(options(), 3, true), (5, select()));
        assert_eq!(point_row(options(), 10, true), (12, select()), "New Profile");
        assert_eq!(point_row(options(), 11, true), (2, Asked::default()), "past the last");
        assert_eq!(point_row(Path::default(), 1, false), (1, Asked::default()), "the campaign's: INVERTED");
    }

    /// OPTIONS' PROFILE tab opens the list on the row last acted on there; PROFILE OPTIONS' A and B come back to
    /// it on the profile edited, else the one in force's; HOST SESSION's SELECT PROFILE is never that list.
    #[test]
    fn options_list_opens_and_comes_back_on_its_row() {
        use bevy::ecs::system::RunSystemOnce;
        let mut profiles = ten_profiles(Some("P02"));
        profiles.note_row(9);
        let mut world = World::new();
        world.insert_resource(Menu::default());
        world.insert_resource(Sfx::default());
        world.insert_resource(profile_list_cm());
        world.insert_resource(profiles);
        world.run_system_once(|mut commands: Commands, mut menu: ResMut<Menu>, sfx: Res<Sfx>, cm: Res<CampaignMenus>, profiles: Res<Profiles>| {
            open_profile_list(&mut commands, &sfx, &mut menu, &cm, &profiles);
        }).expect("open");
        let path = &world.resource::<Menu>().path;
        assert_eq!((path.options, path.profile), (true, 9));
        world.run_system_once(|mut menu: ResMut<Menu>, cm: Res<CampaignMenus>, profiles: Res<Profiles>| {
            menu.screen = Screen::Campaign(Step::ProfileOptions);
            back_on_list(&mut menu, Some(&cm), &profiles, "P07");
            assert_eq!((menu.screen, menu.path.profile), (Screen::Campaign(Step::Profile), 8));
            back_on_list(&mut menu, Some(&cm), &profiles, "gone");
            assert_eq!(menu.path.profile, 3, "the one in force's");
        }).expect("back");
        world.run_system_once(|mut commands: Commands, mut menu: ResMut<Menu>, sfx: Res<Sfx>, cm: Res<CampaignMenus>, profiles: Res<Profiles>| {
            open_profiles(&mut commands, &sfx, &mut menu, &cm, &profiles, false);
        }).expect("host");
        let path = &world.resource::<Menu>().path;
        assert_eq!((path.options, path.profile), (false, 3));
    }

    /// Run SELECT MISSION's input handler once on a path, as play_menu.rs `input` does: the path
    /// and screen after.
    fn mission_input_once(path: Path, asked: Asked) -> (Path, Screen) {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        let mut menu = Menu::default();
        menu.screen = Screen::Campaign(Step::SelectMission);
        menu.path = path;
        world.insert_resource(menu);
        world.insert_resource(mission_test_cm());
        world.insert_resource(Sfx::default());
        world.run_system_once(move |mut commands: Commands, mut menu: ResMut<Menu>, sfx: Res<Sfx>, cm: Res<CampaignMenus>| {
            let strings = HashMap::new();
            select_mission_input(&mut commands, &mut menu, &asked, &sfx, &cm, &strings);
        }).expect("select_mission_input");
        let menu = world.resource::<Menu>();
        (menu.path.clone(), menu.screen)
    }

    /// SELECT MISSION's wheel: down goes to the next mission, up to the previous, wrapping round
    /// the list as Left / Right do; the screen stays on SELECT MISSION.
    #[test]
    fn the_mission_carousel_takes_the_wheel() {
        let mut flags = GameFlags::default();
        flags.ensure(&play_flags::PROGRESS, FlagValue::Int(0));
        flags.set(&play_flags::PROGRESS, FlagValue::Int(4));
        let path = Path { chosen: Some(CampaignSave { name: "CAMP001".into(), flags, last_character: None }), mission: Some(0), ..Path::default() };
        let (next, screen) = mission_input_once(path.clone(), Asked { wheel: -1, ..default() });
        assert_eq!((next.mission, screen), (Some(1), Screen::Campaign(Step::SelectMission)), "wheel down");
        let (prev, _) = mission_input_once(path.clone(), Asked { wheel: 1, ..default() });
        assert_eq!(prev.mission, Some(4), "wheel up wraps to the last");
        let (next, _) = mission_input_once(Path { mission: Some(4), ..path.clone() }, Asked { wheel: -1, ..default() });
        assert_eq!(next.mission, Some(0), "wheel down wraps to the first");
        let (same, _) = mission_input_once(path, Asked::default());
        assert_eq!(same.mission, Some(0), "no wheel, no move");
    }

    /// JOIN CAMPAIGN's test data: the four squad members with their pictures, the three extra
    /// marines' types (the V-squad, which the single-player spinner leaves out), and the zones'
    /// unavailable lists (the tutorial and m01_a lack brutus, hawk and flint; m01_b lacks hawk and
    /// flint; m02_a lacks flint; e34 has all four).
    fn join_test_cm() -> CampaignMenus {
        let zone = |f: &str, unavailable: &[&str]| Zone { file: f.into(), unavailable: unavailable.iter().map(|s| h(s)).collect() };
        let missions = Missions {
            squad: ["tex", "brutus", "flint", "hawk"].iter().map(|s| h(s)).collect(),
            squad_pictures: vec![0x0F35_D3D4, 0xF319_E17D, 0xF487_87CF, 0x0006_5342],
            extras: vec![0xEF87_87E4, 0xF48E_D65E, 0xFD89_E6C8],
            missions: vec![
                Mission { id: h("m00"), day: 1, zones: vec![zone("tutorial", &["brutus", "hawk", "flint"])], ..Mission::default() },
                Mission { id: h("m01"), day: 3, zones: vec![zone("m01_a", &["brutus", "hawk", "flint"]), zone("m01_b", &["hawk", "flint"])], ..Mission::default() },
                Mission { id: h("m02"), day: 17, zones: vec![zone("m02_a", &["flint"]), zone("m02_b", &[])], ..Mission::default() },
                Mission { id: h("e34"), day: 100, zones: vec![zone("e34", &[])], ..Mission::default() },
            ],
            ..Missions::default()
        };
        let characters = vec![
            GameCharacter { name: S_TEX, picture: 0x0F35_D3D4, ..GameCharacter::default() },
            GameCharacter { name: 0xF904_AEA8, picture: 0xF487_87CF, ..GameCharacter::default() },
            GameCharacter { name: 0xFF49_E30F, picture: 0xF319_E17D, ..GameCharacter::default() },
            GameCharacter { name: 0xF422_32F9, picture: 0x0006_5342, ..GameCharacter::default() },
        ];
        CampaignMenus { menus: GameMenus::default(), images: HashMap::new(), difficulties: [-4, 0, 4], missions,
                        levels: vec![], default_flags: GameFlags::default(), characters, team_colors: vec![] }
    }

    /// JOIN CAMPAIGN's character list: the squad members the zone has (the session's +0xf4,
    /// FUN_00080f20), in squad order; the V-squad extras for the members it lacks (FUN_00080ff0)
    /// are left to co-op players 2-4 (Reloaded's own). The squad members' names come from
    /// game-options by their pictures. The spinner opens on the saved campaign's last character
    /// when the zone has it, else the first; a chosen character wins when the list has it.
    #[test]
    fn join_characters_follow_the_zone() {
        let cm = join_test_cm();
        let kinds = |list: &[JoinCharacter]| list.iter().map(|c| c.kind).collect::<Vec<_>>();
        let tutorial = join_characters_for(&cm, "tutorial");
        assert_eq!(kinds(&tutorial), [h("tex")], "the tutorial offers Tex alone, no V-squad extras");
        assert_eq!(tutorial.iter().map(|c| c.name).collect::<Vec<_>>(), [S_TEX]);
        assert_eq!(tutorial.iter().map(|c| c.picture).collect::<Vec<_>>(), [0x0F35_D3D4]);
        assert_eq!(kinds(&join_characters_for(&cm, "m01_b")), [h("tex"), h("brutus")]);
        assert_eq!(kinds(&join_characters_for(&cm, "m02_a")), [h("tex"), h("brutus"), h("hawk")]);
        assert_eq!(kinds(&join_characters_for(&cm, "e34")), [h("tex"), h("brutus"), h("flint"), h("hawk")]);
        assert!(join_characters_for(&cm, "nowhere").is_empty());
        let e34 = join_characters_for(&cm, "e34");
        let saved = |last_character| Path { chosen: Some(CampaignSave { name: "CAMP001".into(), flags: GameFlags::default(), last_character }), ..Path::default() };
        assert_eq!(join_selected(&saved(Some(h("hawk"))), &e34), 3, "the saved last character");
        assert_eq!(join_selected(&saved(Some(0xF48E_D65E)), &e34), 0, "not in the zone: the first");
        assert_eq!(join_selected(&Path { character: Some(h("flint")), ..saved(Some(h("hawk"))) }, &e34), 2, "the chosen one wins");
        let m02 = join_characters_for(&cm, "m02_a");
        assert_eq!(join_selected(&saved(Some(0xF48E_D65E)), &m02), 0, "Cogburn isn't in m02_a's list");
        // (a saved campaign's mission picked in SELECT MISSION chooses that mission's first zone)
        let mut flags = GameFlags::default();
        flags.ensure(&play_flags::PROGRESS, FlagValue::Int(0));
        flags.set(&play_flags::PROGRESS, FlagValue::Int(4));
        let path = Path { chosen: Some(CampaignSave { name: "CAMP001".into(), flags, last_character: None }), mission: Some(2), ..Path::default() };
        assert_eq!(kinds(&join_characters(&cm, &path)), [h("tex"), h("brutus"), h("hawk")]);
    }

    /// Run JOIN CAMPAIGN's character spinner (`join_scroll`) once on a path, as `step_input` does:
    /// the path after.
    fn join_scroll_once(path: Path, asked: Asked, cm: CampaignMenus) -> Path {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        let mut menu = Menu::default();
        menu.screen = Screen::Campaign(Step::Join);
        menu.path = path;
        world.insert_resource(menu);
        world.insert_resource(cm);
        world.insert_resource(Sfx::default());
        world.run_system_once(move |mut commands: Commands, mut menu: ResMut<Menu>, sfx: Res<Sfx>, cm: Res<CampaignMenus>| {
            join_scroll(&mut commands, &mut menu, &asked, &sfx, &cm);
        }).expect("join_scroll");
        world.resource::<Menu>().path.clone()
    }

    /// JOIN CAMPAIGN's character spinner: Left / Right and the wheel (up previous, down next)
    /// scroll the zone's available squad members, wrapping, with the change sound; a joined
    /// controller's spinner doesn't move; a zone with one character takes the press silently and
    /// doesn't move.
    #[test]
    fn the_character_spinner_scrolls() {
        // (a saved campaign resuming at m02_a: Tex, Brutus and Hawk, no V-squad extras)
        let mut flags = GameFlags::default();
        flags.ensure(&play_flags::PROGRESS, FlagValue::Int(0));
        flags.set(&play_flags::PROGRESS, FlagValue::Int(4));
        flags.ensure(&play_flags::RESUME_ZONE, FlagValue::Int(0));
        flags.set(&play_flags::RESUME_ZONE, FlagValue::Int(h("m02_a") as i32));
        let start = Path { chosen: Some(CampaignSave { name: "CAMP001".into(), flags, last_character: None }), ..Path::default() };
        let right = join_scroll_once(start.clone(), Asked { right: true, ..default() }, join_test_cm());
        assert_eq!(right.character, Some(h("brutus")), "right: Tex to Brutus");
        let right2 = join_scroll_once(right.clone(), Asked { right: true, ..default() }, join_test_cm());
        assert_eq!(right2.character, Some(h("hawk")), "right: Brutus to Hawk");
        let left = join_scroll_once(right2.clone(), Asked { left: true, ..default() }, join_test_cm());
        assert_eq!(left.character, Some(h("brutus")), "left: Hawk to Brutus");
        let wrap = join_scroll_once(start.clone(), Asked { left: true, ..default() }, join_test_cm());
        assert_eq!(wrap.character, Some(h("hawk")), "left from Tex wraps to Hawk");
        let wheel_up = join_scroll_once(start.clone(), Asked { wheel: 1, ..default() }, join_test_cm());
        assert_eq!(wheel_up.character, Some(h("hawk")), "wheel up: previous, wrapping");
        let wheel_down = join_scroll_once(wheel_up.clone(), Asked { wheel: -1, ..default() }, join_test_cm());
        assert_eq!(wheel_down.character, Some(h("tex")), "wheel down: next, wrapping");
        let joined = join_scroll_once(Path { joined: true, ..start.clone() }, Asked { right: true, ..default() }, join_test_cm());
        assert_eq!(joined.character, None, "the ready line's spinner doesn't move");
        let none = join_scroll_once(start.clone(), Asked::default(), join_test_cm());
        assert_eq!(none.character, None, "no press, no move");
        // (the tutorial now offers Tex alone: the press is taken silently, no move)
        let single = join_scroll_once(Path::default(), Asked { right: true, ..default() }, join_test_cm());
        assert_eq!(single.character, None, "one character: no move");
    }

    /// The front end's `input` on the campaign path, driven as winit drives it (keys pressed in
    /// `ButtonInput` and their events with their text), in a world without the game's data.
    struct Front {
        world: World,
        input: bevy::ecs::system::SystemId,
    }

    impl Front {
        /// The front end on `screen`, with these profiles and saves.
        fn new(screen: Screen, profiles: Profiles, saves: Saves) -> Front {
            use super::super::{Assets2, AtlasFont, Presses};
            use super::super::editor_menu::Grounds;
            use super::super::options::Clocks;
            use super::super::super::video::Video;
            use super::super::super::unlocks::CharacterCheat;
            use super::super::super::{AppState, Settings};
            let font = || AtlasFont::new(Handle::default(), HashMap::new());
            let mut world = World::new();
            world.init_resource::<Settings>();
            world.insert_resource(Video::new(&Settings::default(), None, false));
            world.init_resource::<Clocks>();
            world.init_resource::<ButtonInput<MouseButton>>();
            world.init_resource::<ButtonInput<KeyCode>>();
            world.init_resource::<UiScale>();
            world.init_resource::<Events<bevy::input::mouse::MouseWheel>>();
            world.init_resource::<Events<bevy::input::keyboard::KeyboardInput>>();
            world.init_resource::<Events<CursorMoved>>();
            world.init_resource::<Events<AppExit>>();
            world.init_resource::<Time>();
            world.init_resource::<Sfx>();
            world.init_resource::<Presses>();
            world.init_resource::<NextState<AppState>>();
            world.insert_resource(profiles);
            world.insert_resource(saves);
            world.init_resource::<GlobalData>();
            world.init_resource::<mission::Console>();
            world.init_resource::<CharacterCheat>();
            world.init_resource::<play_flags::Campaign>();
            world.init_resource::<CampaignSaves>();
            world.init_resource::<Grounds>();
            world.init_resource::<Assets<Image>>();
            world.insert_resource(test_menus());
            world.insert_resource(Assets2 { platoon_cards: vec![], maps: HashMap::new(), strings: HashMap::new(), font: font(), body: font(), buttons: Handle::default(),
                                            button_rects: vec![], logo: None, squads: vec![], panel: vec![], arrow: None, ring: vec![] });
            world.insert_resource(Menu { screen, ..default() });
            let input = world.register_system(super::super::input);
            Front { world, input }
        }

        /// One frame: the keys `down` pressed (their events sent) and let go after it, `held` held through it,
        /// and the text events `events` (key, text, whether it's an OS key repeat).
        fn frame(&mut self, down: &[KeyCode], held: &[KeyCode], events: &[(KeyCode, &str, bool)]) {
            use bevy::input::keyboard::{Key, KeyboardInput};
            use bevy::input::ButtonState;
            let mut keys = self.world.resource_mut::<ButtonInput<KeyCode>>();
            keys.clear();
            for &k in down.iter().chain(held) {
                keys.press(k);
            }
            for &(key_code, text, repeat) in events {
                self.world.send_event(KeyboardInput { key_code, logical_key: Key::Character(text.into()), state: ButtonState::Pressed,
                                                      text: Some(text.into()), repeat, window: Entity::PLACEHOLDER });
            }
            self.world.run_system(self.input).expect("input");
            let mut keys = self.world.resource_mut::<ButtonInput<KeyCode>>();
            for &k in down.iter().chain(held) {
                keys.release(k);
            }
            keys.clear();
        }

        /// A key pressed and let go, typing `text`.
        fn tap(&mut self, key: KeyCode, text: &str) {
            self.frame(&[key], &[], &[(key, text, false)]);
        }

        /// A frame with nothing pressed.
        fn idle(&mut self) {
            self.frame(&[], &[], &[]);
        }

        /// A pressed on a pad and let go (it types the key selected, as a click does).
        fn pad_a(&mut self) {
            let mut pad = Gamepad::default();
            pad.digital_mut().press(GamepadButton::South);
            let pad = self.world.spawn(pad).id();
            self.frame(&[], &[], &[]);
            self.world.despawn(pad);
        }

        fn screen(&self) -> Screen {
            self.world.resource::<Menu>().screen
        }

        /// The name in the field and whether it still stands selected.
        fn name(&self) -> (String, bool) {
            let path = &self.world.resource::<Menu>().path;
            (path.name.clone(), path.fresh)
        }

        /// The refusal the message box holds.
        fn refusal(&self) -> Option<(Option<u32>, String)> {
            match &self.world.resource::<Menu>().path.ask {
                Some(Ask::Refused { id, text, .. }) => Some((*id, text.clone())),
                _ => None,
            }
        }

        /// ENTER NAME opened on `name`, standing selected (as `start_name` opens it).
        fn enter_name(&mut self, step: Step, name: &str) {
            let mut menu = self.world.resource_mut::<Menu>();
            menu.screen = Screen::Campaign(step);
            menu.path.name = name.to_string();
            menu.path.fresh = true;
            menu.path.extra = false;
            menu.path.key = 39;
        }
    }

    /// Saves without a folder (a test run's).
    fn no_folder() -> Saves {
        Saves::new(&super::super::super::settings::Env::of(&[("BF_CAPTURE", "c:/caps")], None))
    }

    /// ENTER NAME takes the PC's keys (#878), through the front end's own input: the key that opens the page
    /// types nothing, nor does a key held (its repeats) or a Ctrl shortcut; a character the field can't draw
    /// is refused with the error sound, the default kept; the first one taken replaces the default, a capital;
    /// Space types (it isn't A), AltGr's characters type; 12 at most; Backspace takes one off, the whole
    /// default at once; the arrows move over the keys and the letters type; Esc is B, Enter DONE, and an empty
    /// name's DONE is refused with the error sound (#774). No name starts with a space (FUN_0010d9d0): the PC's
    /// Space leaves the default as it was, SPACE's key clears it first, and both sound the error.
    #[test]
    fn enter_name_takes_the_pcs_keys() {
        let page = Screen::Campaign(Step::ProfileName);
        let mut front = Front::new(Screen::Campaign(Step::Profile), Profiles::for_test(&[], None), no_folder());
        front.tap(KeyCode::KeyY, "y");
        assert_eq!(front.screen(), page);
        front.idle();
        assert_eq!(front.name(), ("PLAYER001".to_string(), true), "the 'y' that opened it isn't typed");
        front.frame(&[], &[KeyCode::KeyY], &[(KeyCode::KeyY, "y", true)]);
        assert_eq!(front.name(), ("PLAYER001".to_string(), true), "a key held types once");
        front.frame(&[KeyCode::KeyV], &[KeyCode::ControlLeft], &[(KeyCode::KeyV, "v", false)]);
        assert_eq!(front.name(), ("PLAYER001".to_string(), true), "Ctrl+V types nothing");
        asked_sounds();
        front.tap(KeyCode::Minus, "-");
        assert_eq!((front.name(), asked_sounds()), (("PLAYER001".to_string(), true), vec![SND_ERROR]), "a dash the field can't draw");
        front.tap(KeyCode::KeyT, "t");
        assert_eq!((front.name(), asked_sounds()), (("T".to_string(), false), vec![SND_SELECT]));
        front.tap(KeyCode::KeyE, "\u{e9}");
        front.frame(&[KeyCode::KeyV], &[KeyCode::ControlLeft, KeyCode::AltRight], &[(KeyCode::KeyV, "@", false)]);
        front.tap(KeyCode::Space, " ");
        assert_eq!((front.name().0.as_str(), front.screen()), ("T\u{c9}@ ", page), "Space typed, A not pressed");
        front.tap(KeyCode::KeyS, "s");
        assert_eq!(front.name().0, "T\u{c9}@ S", "S types, the selection stays on DONE");
        assert_eq!(front.world.resource::<Menu>().path.key, 39);
        front.tap(KeyCode::Quote, "'");
        for _ in 0..6 {
            front.tap(KeyCode::KeyA, "a");
        }
        assert_eq!(front.name().0, "T\u{c9}@ S'AAAAAA");
        asked_sounds();
        front.tap(KeyCode::KeyB, "b");
        assert_eq!((front.name().0.as_str(), asked_sounds()), ("T\u{c9}@ S'AAAAAA", vec![SND_ERROR]), "12 at most");
        front.frame(&[KeyCode::Backspace], &[], &[(KeyCode::Backspace, "\u{8}", false)]);
        assert_eq!((front.name().0.as_str(), asked_sounds()), ("T\u{c9}@ S'AAAAA", vec![SND_SELECT]));
        front.tap(KeyCode::ArrowLeft, "");
        assert_eq!(front.world.resource::<Menu>().path.key, 38, "the arrows move: DONE's left is SPACE");
        front.frame(&[KeyCode::Escape], &[], &[(KeyCode::Escape, "\u{1b}", false)]);
        assert_eq!(front.screen(), Screen::Campaign(Step::Profile), "Esc is B");
        front.tap(KeyCode::KeyY, "y");
        asked_sounds();
        front.frame(&[KeyCode::Backspace], &[], &[(KeyCode::Backspace, "\u{8}", false)]);
        assert_eq!((front.name(), asked_sounds()), ((String::new(), false), vec![SND_SELECT]), "the whole default at once");
        front.frame(&[KeyCode::Enter], &[], &[(KeyCode::Enter, "\r", false)]);
        assert_eq!(front.screen(), Screen::Campaign(Step::ProfileBox));
        assert_eq!(front.refusal().map(|r| r.0), Some(Some(S_EMPTY_NAME)));
        assert_eq!(asked_sounds(), vec![SND_ERROR], "an empty name: menu_error");

        // (the PC's Space is no first character: the default stays as it was; its leading spaces are dropped)
        front.enter_name(Step::ProfileName, "PLAYER001");
        asked_sounds();
        front.tap(KeyCode::Space, " ");
        assert_eq!((front.name(), asked_sounds()), (("PLAYER001".to_string(), true), vec![SND_ERROR]), "a first space");
        front.tap(KeyCode::KeyV, "  a");
        assert_eq!((front.name(), asked_sounds()), (("A".to_string(), false), vec![SND_ERROR]), "its leading spaces dropped");
        // (SPACE's key, on a default standing selected, clears it, and adds none to an empty name)
        front.enter_name(Step::ProfileName, "PLAYER001");
        front.world.resource_mut::<Menu>().path.key = 38;
        front.pad_a();
        assert_eq!((front.name(), asked_sounds()), ((String::new(), false), vec![SND_ERROR]), "the game's SPACE on the default");
        front.pad_a();
        front.tap(KeyCode::Space, " ");
        assert_eq!((front.name(), asked_sounds()), ((String::new(), false), vec![SND_ERROR, SND_ERROR]), "an empty name takes none");
        front.tap(KeyCode::KeyA, "a");
        front.pad_a();
        assert_eq!((front.name(), asked_sounds()), (("A ".to_string(), false), vec![SND_SELECT, SND_SELECT]), "after a character");
    }

    /// The default names pass over the other kind's (Reloaded's own), made this run or a file in the saves
    /// folder, so that QUICK CAMPAIGN, New Campaign and New Profile are never refused for one.
    #[test]
    fn default_names_pass_over_the_other_kinds() {
        let cm = test_menus();
        let made = Profiles::for_test(&["QUICK001", "CAMP001"], None);
        let state = type_state(&cm, Some(&mut no_folder()), None, Some(&made), &HashMap::new());
        assert_eq!(state.quick.as_deref(), Some("QUICK002"), "QUICK CAMPAIGN, past a profile made");
        let mut front = Front::new(Screen::Campaign(Step::Slot), made, no_folder());
        // (the harness has no string table: the word New Campaign numbers, h_eedaa81e)
        front.world.resource_mut::<super::super::Assets2>().strings.insert(S_CAMP, "CAMP".into());
        front.frame(&[KeyCode::Enter], &[], &[]);
        assert_eq!((front.screen(), front.name()), (Screen::Campaign(Step::Name), ("CAMP002".to_string(), true)), "New Campaign");

        // (the files in the folder, in any case)
        let dir = std::env::temp_dir().join(format!("bf_campaign_menus_test_{}_defaults", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for (folder, file) in [("profiles", "quick001.toml"), ("campaigns", "Player001.toml")] {
            std::fs::create_dir_all(dir.join(folder)).unwrap();
            std::fs::write(dir.join(folder).join(file), "version = 1\n").unwrap();
        }
        let saves = || Saves::new(&super::super::super::settings::Env::of(&[("BF_CAPTURE", "c:/caps"), (saves::DIR_HOOK, dir.to_str().unwrap())], None));
        let state = type_state(&cm, Some(&mut saves()), None, None, &HashMap::new());
        assert_eq!(state.quick.as_deref(), Some("QUICK002"), "QUICK CAMPAIGN, past a profile's file");
        let mut front = Front::new(Screen::Campaign(Step::Profile), Profiles::for_test(&[], None), saves());
        front.tap(KeyCode::KeyY, "y");
        assert_eq!((front.screen(), front.name()), (Screen::Campaign(Step::ProfileName), ("PLAYER002".to_string(), true)), "New Profile");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A campaign can't take a made profile's name, nor a profile a campaign's, in any case (#774): refused in
    /// the game's words under the select sound the keyboard's DONE sends; a fresh name is taken.
    #[test]
    fn profiles_and_campaigns_share_names_on_enter_name() {
        let taken = (Some(0x1D9B_D84C), "A saved game by that name already exists.".to_string());
        let mut front = Front::new(Screen::Campaign(Step::Slot), Profiles::for_test(&["Tex"], None), no_folder());
        front.enter_name(Step::Name, "CAMP001");
        for (key, text) in [(KeyCode::KeyT, "t"), (KeyCode::KeyE, "e"), (KeyCode::KeyX, "x")] {
            front.tap(key, text);
        }
        asked_sounds();
        front.frame(&[KeyCode::Enter], &[], &[]);
        assert_eq!((front.screen(), front.refusal()), (Screen::Campaign(Step::CampaignBox), Some(taken.clone())), "TEX is Tex's");
        assert_eq!(asked_sounds(), vec![SND_SELECT]);
        front.enter_name(Step::Name, "CAMP001");
        front.frame(&[KeyCode::Enter], &[], &[]);
        assert_eq!(front.screen(), Screen::Campaign(Step::Difficulty), "a free name");
        // (the profile's side: the campaign's file in the folder, whatever its case)
        let dir = std::env::temp_dir().join(format!("bf_campaign_menus_test_{}_names", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("campaigns")).unwrap();
        std::fs::write(dir.join("campaigns").join("Camp.toml"), "version = 1\n[campaign]\nname = \"Camp\"\n").unwrap();
        let saves = Saves::new(&super::super::super::settings::Env::of(&[("BF_CAPTURE", "c:/caps"), (saves::DIR_HOOK, dir.to_str().unwrap())], None));
        let mut front = Front::new(Screen::Campaign(Step::Profile), Profiles::for_test(&[], None), saves);
        front.enter_name(Step::ProfileName, "PLAYER001");
        for (key, text) in [(KeyCode::KeyC, "c"), (KeyCode::KeyA, "a"), (KeyCode::KeyM, "m"), (KeyCode::KeyP, "p")] {
            front.tap(key, text);
        }
        asked_sounds();
        front.frame(&[KeyCode::Enter], &[], &[]);
        assert_eq!((front.screen(), front.refusal()), (Screen::Campaign(Step::ProfileBox), Some(taken)));
        assert_eq!(asked_sounds(), vec![SND_SELECT]);
        assert!(!dir.join("profiles").exists(), "nothing made");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
