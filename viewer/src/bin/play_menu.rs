//! The front end, after the game's own (todo/ video): the title (START, DEMOS), the main menu
//! (CAMPAIGN, the demo's MULTIPLAYER and EDITOR, OPTIONS, CREDITS) and SELECT MISSION, a
//! carousel of the chosen mode's maps from the game's level list (campaign-bf.xmb `Type`: the
//! deathmatch arenas mp*, the squad deathmatch maps sdm_*) with each one's name, planet and
//! description.
//! Over the menu's background movie (data/movies/menuBack.bik, as frames in movies/menuBack of
//! game\converted beside the exe or a developer's decompiled/: bf_viewer::game_dir), with the
//! game's logo, title bar, fonts, button icons, strings, style colours
//! (common/game-options-en.xmb), menu music (menu_dub1) and menu sounds (the global-sounds of
//! game-options, played from the common sound bank).
//!
//! The title's DEMOS opens the Xbox "Game Demos" launcher (demos.xbe, Microsoft's CDX disc
//! launcher): its Demos and Videos menus, previews, descriptions and videos, from its own
//! files converted once (play_demos.rs, tools/convert_demos.py, docs/menu.md).
//!
//! CAMPAIGN leads on to the campaign path (CAMPAIGN TYPE to JOIN CAMPAIGN, then a new campaign's
//! first mission: play_campaign_menus.rs, #226). MULTIPLAYER (#310, Reloaded's own entry: the game
//! lists DEATHMATCH and SQUAD DEATHMATCH on its main menu) opens a submenu drawn like CAMPAIGN
//! TYPE (play_multiplayer_menu.rs) with those two; each opens the game's panel for its mode (#785:
//! DEATHMATCH TYPE, SQUAD DEATHMATCH TYPE), whose local match goes on to its maps, HOST SESSION to the
//! host's path (#788, play_host_menu.rs: SELECT PROFILE, Reloaded's SESSION NAME, the maps, the rules,
//! WAITING FOR PEERS, where it stops: the network is a stub) and JOIN SESSION to the session list
//! (#789, play_join_menu.rs: the sessions, Reloaded's ENTER CODE, WAITING FOR PEERS as a client, each
//! ending at a "not available yet" box); CAMPAIGN TYPE's HOST SESSION and JOIN SESSION run the same
//! pages for the campaign.
//! Choosing a map goes through the mode's rules
//! page and join page, then shows the LOADING screen while the map loads on a thread, then plays it
//! in the same window (deathmatch alone, without the radar). A match's end comes back here, to the
//! map it left: SELECT MISSION, and Back from it the mode's panel, Back from that the submenu on
//! that mode, and Back from the submenu the main menu on MULTIPLAYER.
//! EDITOR (#193, the demo's own entry) opens the map editor's menu (#309, play_editor_menu.rs, drawn
//! like CAMPAIGN TYPE): CREATE LEVEL (a new map on the test floor, its ground's size and texture chosen
//! first), LOAD LEVEL (a saved map, which can be renamed or deleted there too), IMPORT LEVEL (a game
//! level to build on) and TEST LEVEL (the test map). Each shows LOADING too, then opens the map editor
//! (play_editor.rs) in its edit mode, as `--edit` does; leaving it (Backspace twice) comes back to
//! that menu, and Back from it to the main menu on EDITOR.
//! A map that doesn't load (its files can't be read, #1063, or its loading thread stops on an error,
//! #1062) leaves LOADING for its mode's menu, with why in the log: SELECT MISSION on it, CAMPAIGN TYPE
//! for a campaign's zone, the editor's menu (`finish_loading`); a run with nobody at its menus
//! (`unattended`) ends with 1 instead.
//!
//! OPTIONS (#507) opens the settings screen (play_settings_menu.rs): tabs of rows that read and
//! write `Settings` (play_settings.rs), each change saved at once; Back comes back here on OPTIONS.
//! The pause menu's SETTINGS row opens the same screen over the paused game (#514,
//! play_pause_settings.rs), which reads the keys as this does (`read_keys`).
//!
//! Keys: arrows / WASD / d-pad move, Enter / Space / A select, Esc / Backspace / B back (Esc at
//! the title quits), the pad's START is START (JOIN CAMPAIGN); a held direction repeats on every
//! screen, on the menu's timer (#882, play_menu_repeat.rs); on OPTIONS also R / the pad's X
//! (reset the tab) and Q / E, LB / RB (the tabs); on a
//! deathmatch's BOTS page Q / E, LB / RB its columns (#809, play_multiplayer_menu.rs `bots_input`),
//! and on the editor's CREATE LEVEL a level's grounds at a time (#309); on the editor's
//! LOAD LEVEL Delete / the pad's X (delete; R isn't, the product owner's call) and Y / the pad's Y
//! (rename), its question's Y and N, and the rename's and CREATE LEVEL's name's typing (play_editor_menu.rs), and
//! HOST SESSION's SESSION NAME's typing (#788: letters, Backspace, Enter, Esc), and ENTER NAME's, the campaign's
//! and the profile's (#878: the same keys, its START as A, its letters capitals); on JOIN SESSION's list Y /
//! the pad's Y (Enter Code) and its ENTER CODE's typing (#789); the mouse picks and clicks (the main menu, the
//! MULTIPLAYER submenu, the mode's panel and its SELECT MISSION carousel, the campaign path's screens, OPTIONS,
//! the editor's menu, and, #874, the BOTS page and DEATHMATCH RULES' BOTS row), and its wheel scrolls SELECT
//! MISSION's carousel (up previous, down next)
//! and the editor's lists. Each press carries its device (#787, play_menu_devices.rs): the keyboard
//! and the mouse are one, each pad another. The pages before the match join pages take any device's,
//! as one; the join pages take each device's on a quadrant of its own (play_multiplayer_menu.rs
//! `join_input`), where A, START and the keyboard's Enter wake a free one.
//!
//! Test hook BF_MENU_PRESS=<key>@<s>[:<held s>][;...] presses keys (a, b, x, up, down, left, right,
//! start, tab_prev, tab_next; the editor's menu's y, n, delete, erase, done, and type=<text>, its
//! letters typed as they are: no `;`, `,` or `@` in it; erase, done and type= on SESSION NAME too,
//! #788, and on ENTER NAME, #878, and y, erase, done and type= on JOIN SESSION's list and ENTER CODE,
//! #789) that many seconds
//! after the menu first opens,
//! a direction with a held time staying down that long (and repeating: `right@2.0:1.5`); a press
//! with `p<n>:` before it (n 1 to 4, `p2:start@9.5`) is device n's, a simulated pad, and one without
//! is device 1's (#787: the join pages give each device its quadrant; the devices there are those the
//! hook names, no others, so runs on any machine see the same; play_menu_devices.rs); `point=<x>:<y>`
//! and `click=<x>:<y>` (#874) point and click the mouse at that pixel of the window, as of a captured
//! frame (1280 x 720), on the topmost target there, as the mouse's own do (BF_BACKGROUND drops the
//! mouse's events; OPTIONS takes its mouse itself, so they don't reach it); with BF_CAPTURE=<dir>
//! each menu frame is saved as menu_NNN.png (a fixed 1/15 s step a frame), and the run goes on
//! through a briefing (its brief_NNN.png) into the map (its frame_NNN.png, BF_CAPTURE_FRAMES of
//! them, then it quits); BF_MENU_FRAMES=<n> quits after n menu frames.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use bevy::{
    asset::RenderAssetUsages,
    audio::{AudioPlayer, AudioSource, PlaybackSettings},
    image::{CompressedImageFormats, ImageSampler, ImageType},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    window::PrimaryWindow,
};

use bf_viewer::bf::boot_screen::{self, Pulse};
use bf_viewer::bf::character::{Game, GameCharacter, LEVEL_DEATHMATCH, LEVEL_SQUAD_DEATHMATCH};
use bf_viewer::bf::gameflags::GameFlags;
// (the game's data folder and the files made from the disc, the movies: the lib's lookup, #762)
use bf_viewer::game_dir::{self, converted, Trouble};

use super::sound_classes::{self, SoundClass, Voice};

/// The game's menus are laid out on a 640 x 480 screen; this one is scaled to fit the window.
const SCREEN: Vec2 = Vec2::new(640.0, 480.0);

/// Strings (common string table) the menu shows.
const S_START: u32 = 0xF768_BB5F;
const S_DEMOS: u32 = 0xFB27_0AD2;
/// The title's copyright line ("© & (P) 2003 Microsoft Corporation.  All rights reserved."):
/// game-options' static text at (50, 418), 542 x 20, style h_e76e1577 (centred, 153 209 251 at
/// alpha 200, black outline, body font 12 pt), fading in with the title.
const S_COPYRIGHT: u32 = 0xE360_3AE4;
const COPYRIGHT_BOX: Vec2 = Vec2::new(50.0, 418.0);
const COPYRIGHT_SIZE: Vec2 = Vec2::new(542.0, 20.0);
const COPYRIGHT_CAP: f32 = 8.5;
const COPYRIGHT_COLOR: Color = Color::srgba(153.0 / 255.0, 209.0 / 255.0, 251.0 / 255.0, 200.0 / 255.0);
/// Reloaded's version on the title (#765, play_release.rs `VERSION`): the right end and the top of its
/// line on the 640 x 480 screen, the bottom-right corner under the copyright line's box (Reloaded's own
/// place, the first-run setup's pages' too, #801: play_setup_look.rs `draw`). Drawn as the copyright line
/// is: the body font at `COPYRIGHT_CAP`, `COPYRIGHT_COLOR`, outlined. A newer release's line goes under it
/// (#770, `update_notice`).
pub(super) const VERSION_CORNER: Vec2 = Vec2::new(600.0, 444.0);
const S_SELECT_MISSION: u32 = 0xE7B4_FD5A;
const S_PLANET: u32 = 0xFA56_34C8;
const S_RECOMMENDED: u32 = 0x1512_A125;
const S_LOADING: u32 = 0x0F28_682D;
const S_SELECT: u32 = 0x15A0_733A;
const S_BACK: u32 = 0xF1E0_6461;
/// The main menu's CAMPAIGN (its words' string): the campaign path (play_campaign_menus.rs).
const S_CAMPAIGN: u32 = 0xEA6C_B1B3;
/// A main menu entry's words: a string of the game's string table, or the demo's own (EDITOR,
/// which the game hasn't: #193; MULTIPLAYER, its own grouping of the game's two deathmatch
/// modes: #310).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Say {
    Game(u32),
    Demo(&'static str),
}

impl Say {
    /// The words: the string table's, or the demo's.
    fn text(self, strings: &HashMap<u32, String>) -> String {
        match self {
            Say::Game(id) => strings.get(&id).cloned().unwrap_or_default(),
            Say::Demo(s) => s.to_string(),
        }
    }
}

/// The main menu's MULTIPLAYER (#310): the demo's own entry, second after CAMPAIGN. The game
/// lists DEATHMATCH and SQUAD DEATHMATCH on its main menu; the demo groups them under this one,
/// which opens a submenu of the two (play_multiplayer_menu.rs). Its word is the demo's (the game's
/// own "Multiplayer", h_eb279513, is a debug-config label), drawn as the game's entries are.
const MULTIPLAYER: Say = Say::Demo("MULTIPLAYER");
/// MULTIPLAYER's description line: the demo's own text, shown where the game's entries show theirs.
const MULTIPLAYER_ABOUT: Say = Say::Demo("Play a deathmatch in an arena, or lead your squad in a squad deathmatch.");
/// The main menu's EDITOR (#193): the demo's own entry, after MULTIPLAYER. It opens the map
/// editor's menu (#309, play_editor_menu.rs), whose entries open the map editor (play_editor.rs).
/// Its word is the demo's (the game has no editor), drawn as the game's entries are.
const EDITOR: Say = Say::Demo("EDITOR");
/// EDITOR's description line: the demo's own text, shown where the game's entries show theirs.
const EDITOR_ABOUT: Say = Say::Demo("Build your own maps: start a new one, open one you saved, or build on one of the game's levels, then play it with your squad.");
/// The main menu's OPTIONS (#507): the game's word (h_1eb07ca1). It opens the settings screen
/// (play_settings_menu.rs).
const OPTIONS: Say = Say::Game(0x1EB0_7CA1);
/// OPTIONS' description line: the demo's own (the spec's finding 12). The game's own line,
/// h_fb1175b6 "Create and edit profiles, view profile stats, or download new content.", is about
/// its profile pages, which the demo's screen isn't.
const OPTIONS_ABOUT: Say = Say::Demo("Change audio, video, gameplay and control settings.");
/// The main menu: label and description. CAMPAIGN opens the campaign path, MULTIPLAYER its
/// submenu (DEATHMATCH and SQUAD DEATHMATCH, which lead on to their maps), EDITOR the map editor,
/// OPTIONS the settings (#507) and CREDITS the credits.
const MAIN: [(Say, Say); 5] = [
    (Say::Game(0xEA6C_B1B3), Say::Game(0xF35A_957D)), // CAMPAIGN
    (MULTIPLAYER, MULTIPLAYER_ABOUT),                 // MULTIPLAYER (the demo's)
    (EDITOR, EDITOR_ABOUT),                           // EDITOR (the demo's)
    (OPTIONS, OPTIONS_ABOUT),                         // OPTIONS (the description the demo's)
    (Say::Game(0xE94A_3EF6), Say::Game(0x0CEB_37E1)), // CREDITS
];
/// The description line under the main menu's entry `entry` (`MAIN`): its words, its line breaks made
/// spaces and its Xbox words Reloaded's (`multiplayer::reloaded_words`, the product owner's D2):
/// CAMPAIGN's h_f35a957d, "... host/join a session over a System Link network, ...", reads "... over a
/// network, ..." (#793).
fn main_about(entry: usize, strings: &HashMap<u32, String>) -> String {
    multiplayer::reloaded_words(&paragraph(&MAIN[entry].1.text(strings)))
}
/// Layout (game-options, 640 x 480): the menu words are right-aligned in boxes ending at
/// x 279 (main) / 278 (title), centred in them: (top, height) of each box. The game's tops are
/// 100, 160, 220 (SQUAD DEATHMATCH, two lines, 80 tall), 320 and 380 (OPTIONS, CREDITS): a
/// one-line entry's box is 40 tall, 60 from its neighbour's. The demo's five entries (#310) are
/// all one line, so they take that 60 pitch from the game's first top, evenly: 100, 160, 220, 280,
/// 340. CAMPAIGN, MULTIPLAYER (where DEATHMATCH was) and EDITOR (where SQUAD DEATHMATCH began) sit
/// at the game's tops; OPTIONS and CREDITS at 280 and 340, not the game's 320 and 380: the game's
/// 20-unit gap under SQUAD DEATHMATCH's second line is gone with it, and keeping 320 and 380 would
/// leave the entries unevenly spaced (or start CAMPAIGN at 140). CREDITS' box ends at 380, 100
/// above the screen's bottom edge (#193 had pushed it to 440-480, where its echo was clipped).
const MAIN_BOXES: [(f32, f32); 5] = [(100.0, 40.0), (160.0, 40.0), (220.0, 40.0), (280.0, 40.0), (340.0, 40.0)];
const TITLE_BOXES: [(f32, f32); 2] = [(194.0, 40.0), (246.0, 40.0)];

/// The title's entries: START, and DEMOS when the Game Demos launcher is there (play_demos.rs
/// `Demos::ready`). The game's title leaves DEMOS out, neither shown nor selectable, when the launcher
/// isn't on the disc: its menu controller's set-up (0xf88e0) asks `_access("d:\demos.xbe", 0)`
/// (0x2ead9b) for DEMOS' item (h_16f9270e) and, when the file isn't there, clears the item's enabled
/// and shown bits (0xf8a6f: FUN_00101680 and FUN_00101650, bits 1 and 2 of its +0x28 flags). Reloaded
/// leaves it out so without the converted launcher (#790: an import without ffmpeg, a developer who
/// hasn't run tools/convert_demos.py).
fn title_items(demos: Option<&demos::Demos>) -> usize {
    if demos.is_some_and(|d| d.ready) { 2 } else { 1 }
}
const MAIN_RIGHT: f32 = 279.0;
const TITLE_RIGHT: f32 = 278.0;
/// The logo, drawn at its own size (512 x 256): on the title, and on the main menu (it slides
/// up from the title's place, translation-anim h_0ba62894).
const LOGO_SIZE: Vec2 = Vec2::new(512.0, 256.0);
const LOGO_TITLE: Vec2 = Vec2::new(194.0, 106.0);
const LOGO_MAIN: Vec2 = Vec2::new(194.0, 18.0);
/// The description box (static-text, style h_15405823).
const ABOUT_AT: Vec2 = Vec2::new(312.0, 240.0);
const ABOUT_WIDTH: f32 = 270.0;
/// Menu animations (game-options): items slide in from y 240 (translation-anim h_e2027fa6)
/// and fade in (color-anim h_17494bb2) as a menu opens; the selected word's echo
/// (select-anim h_e150ead3) grows to 1.7x and fades, in its colour; panel titles type out
/// (menu-style h_189b1ae9, 0.125 s a letter).
const SLIDE_FROM: f32 = 240.0;
const SLIDE_TIME: f32 = 0.25;
const FADE_TIME: f32 = 0.5;
const ECHO_TIME: f32 = 0.5;
const ECHO_SCALE: f32 = 1.7;
/// The echo repeats while the word stays selected (or hovered), each repeat this long, back
/// to back (the first one takes the game's ECHO_TIME).
const ECHO_PULSE: f32 = 0.3;
const ECHO_COLOR: [u8; 4] = [50, 185, 250, 150];
const TYPE_TIME: f32 = 0.125;
/// Text outline (the styles' h_ed70ff4f: black) and drop shadow, in screen units.
const STROKE: f32 = 1.0;
const SHADOW: f32 = 1.5;
/// The opening animations' sounds (splash_screen bank): the first item sliding in, the logo
/// sliding up.
const SND_SLIDE: u32 = 0xE8AC_E091;
const SND_LOGO: u32 = 0xE1AB_D007;

/// Textures: the logo (splash_screen), the title bar of a panel, and (common) the fonts: the
/// "heading" font (menu words, titles), the body font (descriptions; glyphs from `!` on in
/// reading order, in two sizes, the first used) and the controller button icons.
const LOGO: u32 = 0xF1E0_AC39;
/// The panel (game-options h_1544c137 h_e462c760), drawn at (66, 50): its pieces (splash_screen
/// textures) at their places, at their own size unless given, all at alpha 180.
const PANEL_AT: Vec2 = Vec2::new(66.0, 50.0);
const PANEL: [(u32, f32, f32, Option<(f32, f32)>); 7] = [
    (0x190A_4EA7, 2.0, 0.0, None),               // title bar
    (0xFA67_B919, 2.0, 43.0, None),              // the strip under it
    (0x05D9_9DF9, 2.0, 65.0, Some((467.0, 260.0))), // body
    (0x1529_2AE1, 0.0, 325.0, None),             // bottom
    (0x1EE5_9403, 471.0, 0.0, None),             // top right corner
    (0x0D56_02E0, 471.0, 51.0, None),            // right side
    (0x15C6_FB99, 469.0, 65.0, None),            // its edge
];
const PANEL_ALPHA: f32 = 180.0 / 255.0;
/// The carousel (h_f619981e, style h_03268196): 3 pictures of 128 in (106, 102)-(500, 242),
/// the middle one outlined, between the style's arrow (texture-1, h_158f87c1, stretched to the
/// pictures' height; the right one mirrored).
const CAROUSEL_X: [f32; 3] = [106.0, 239.0, 372.0];
const CAROUSEL_Y: f32 = 108.0;
const ARROW: u32 = 0x158F_87C1;
const ARROW_X: [f32; 2] = [76.0, 509.0];
const ARROW_SIZE: Vec2 = Vec2::new(20.0, 128.0);
/// The texts (static-texts of that menu): title (90, 50) 484 x 38 (style h_189b1ae9: 153 209
/// 251, the heading font, no outline, typed); the map's name (74, 245) (h_0e3b5974: 153 209
/// 251, body font 16 pt); recommended players (74, 270), planet (74, 295) and description
/// (75, 317) 450 wide (h_12c208b8: 148 198 149, 14 pt).
const NAME_CAP: f32 = 12.0;
const INFO_CAP: f32 = 10.0;
const INFO: Color = Color::srgb_u8(148, 198, 149);
/// The LOADING menu (game-options h_f6551df5): a 256 x 256 ring at (192, 112) on black (no
/// movie, no music), drawn as four mirrored quarters of a 128 x 128 texture (data flags: flip x
/// h_e3e50283, flip y h_06712921, the latter inverted for our decoded rows), twice: h_06477be9
/// and h_1ec0f086: the same ring with its big blocks on the diagonals / on the axes, shown in
/// turn every 0.1 s (a capture). "LOADING" (h_0f28682d) centred at (0, 118)
/// 256 x 20 in it (style h_f5cbc6f0: the heading font, outlined).
const RING_AT: Vec2 = Vec2::new(192.0, 112.0);
const RING: [u32; 2] = [0x0647_7BE9, 0x1EC0_F086];
const RING_QUARTERS: [(f32, f32, bool, bool); 4] = [(0.0, 0.0, false, true), (128.0, 0.0, true, true), (0.0, 128.0, false, false), (128.0, 128.0, true, false)];
const RING_FRAME: f32 = 0.1;
const FONT_ATLAS: u32 = 0xE0AF_CD52;
const BODY_FONT: u32 = 0xE4E4_D2F4;
pub(crate) const BUTTONS: u32 = 0x0B63_0034;
/// The button icons' row on BUTTONS (atlas y range): A, B, X, Y, L, R.
pub(crate) const BUTTON_ROW: (u32, u32) = (66, 98);
/// The atlas's glyph rows (in ASCII order; row 6 goes on past `~`), and in each the glyph
/// whose foot is the row's baseline.
const FONT_ROWS: [(&str, usize); 7] = [("./0123456789:;", 2), ("<=>?@ABCDEF", 5), ("GHIJKLMNOPQ", 0), ("RSTUVWXYZ[", 0),
                                       ("\\]^_`abcdefghij", 5), ("klmnopqrstuvw", 0), ("xyz{|}~", 0)];

/// Menu sounds: game-options' global-sounds (event -> sound object in sounds-common), with the
/// events the menu code (default.xbe) sends: 0x1038e0 sends h_ebf26601 (h_1dffc5a1) when a list
/// moves, h_f06bc0ab when A selects, menu_error when it can't; 0x100250 sends h_e29fd995
/// (h_ed2b5e99); FUN_0010a880 h_f97ceaf0 for each letter a typing text shows (read as "a menu
/// opens" before #507: the analyst's 507-code-answers.md). A capture settles which plays when
/// the main menu's selection moves: h_ed2b5e99 (at both moves, 0.75 correlation; h_1dffc5a1
/// isn't heard). The carousel's scrolling matched nothing clearly; it keeps h_1dffc5a1.
/// Going back plays no sound of its own: the menu it returns to plays its opening sounds (a
/// capture: the main menu's item slide h_e8ace091 and logo slide h_e1abd007; h_e78073da, the
/// sound of event h_1d899c36, isn't heard).
/// the menu words' selection moving (heard in the capture)
const SND_MOVE: u32 = 0xED2B_5E99;
const SND_SELECT: u32 = 0xE6B8_BF54;
const SND_ERROR: u32 = 0xE476_68BC;
/// the carousel scrolling (not confirmed); the options pages' slider and spinner changes: a
/// slider's step sends h_19a23a18 (0x109e20, at 0x109e99) and a spinner's h_ebf26601 (0x10c410, at
/// 0x10c460), both this sound (FUN_0010c7d0, which sets the spinner's value, sends nothing)
const SND_CHANGE: u32 = 0x1DFF_C5A1;
/// The typing click (h_f97ceaf0's sound): play_campaign_menus.rs `animate` plays it for each
/// letter of a typed title; this module's own screens still play it once as they open (the
/// game's typing on those isn't done yet).
const SND_OPEN: u32 = 0xF3A5_B12B;
/// The music player's track (splash_screen sound h_fa71a2f8, streamed from the language bank).
const MUSIC: &str = "menu_dub1";
/// The track's own volume: its sound entry's `volume` (h_eff0deab, sounds-splash_screen.xml: 0.5 for
/// h_fa71a2f8). The voice plays at it times the music setting (`Settings::music`, the game's music class
/// volume, 1 by default) and Master, as the game's voice volume is its own times its class's
/// (FUN_001827b0), so the default is the 0.5 the menu played at before the settings (#506); the
/// sliders reach it as they move (play_sound_classes.rs, #508).
const MUSIC_OWN_VOLUME: f32 = 0.5;

/// Body text's capital height and the button icons' height (screen units).
const BODY_CAP: f32 = 9.0;
const BUTTON_SIZE: f32 = 20.0;

/// Background movie frame rate (the frames were made at 15 per second).
const MOVIE_FPS: f32 = 15.0;

/// game-options menu-style colours: normal, selected (main menu words), selected (others)
const TEAL: Color = Color::srgb_u8(30, 110, 150);
const SELECTED: Color = Color::srgb_u8(215, 236, 251);
/// description text (style h_15405823)
const ABOUT: Color = Color::srgb_u8(153, 209, 251);
const WHITE: Color = Color::WHITE;
const OUTLINE: Color = Color::srgb(0.62, 0.86, 1.0);

/// One map: archive, name, recommended players (deathmatch), planet, description, preview, and the
/// most players its level record recommends (dm-data h_0398b8bf's second number, `CampaignLevel::
/// players`; 0 on the squad deathmatch maps), which a deathmatch's bots default to less one (#852).
struct Map {
    file: String,
    title: String,
    players: String,
    planet: String,
    text: String,
    preview: Option<Handle<Image>>,
    most: usize,
}

/// The front end's screens.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Screen {
    #[default]
    Title,
    Main,
    Missions,
    /// the map is loading (bf_play starting on it): game-options' LOADING menu
    Loading,
    /// a screen of the campaign path (play_campaign_menus.rs)
    Campaign(campaign::Step),
    /// the MULTIPLAYER submenu (#310, play_multiplayer_menu.rs): DEATHMATCH and SQUAD DEATHMATCH
    Multiplayer,
    /// the mode's panel (#785, play_multiplayer_menu.rs `build_panel`): the game's DEATHMATCH TYPE
    /// or SQUAD DEATHMATCH TYPE, the local match, HOST SESSION and JOIN SESSION
    MatchType,
    /// the mode's rules page (#420, #785, play_multiplayer_menu.rs `Setup`): the game's DEATHMATCH
    /// RULES or SQUAD DEATHMATCH RULES, its score and time limits (and Reloaded's BOTS in
    /// deathmatch), after SELECT MISSION (the map first)
    Setup,
    /// Reloaded's BOTS page (#809, play_multiplayer_menu.rs `BotPage`): each bot's character, team
    /// and difficulty, opened from DEATHMATCH RULES' BOTS row (#874), on to JOIN DEATHMATCH
    Bots,
    /// SELECT SQUAD (play_multiplayer_menu.rs `Teams`): the two teams' squads, the game's page
    Teams,
    /// the join page (#786, #787, play_multiplayer_menu.rs `build_join`): JOIN DEATHMATCH or JOIN SQUAD
    /// DEATHMATCH, JOIN CAMPAIGN's four quadrants, each a device's on Select Profile, Select Team, Select
    /// Character and the ready line, or asleep (`Teams::seats`)
    Members,
    /// the join page's box when two to four players are ready (#787, play_multiplayer_menu.rs
    /// `build_players_box`): the game's message box h_0ec41ef2 with Reloaded's "not available yet" line
    MembersBox,
    /// the settings (#507, play_settings_menu.rs): OPTIONS' tabs and their rows
    Options,
    /// the map editor's menu (#309, play_editor_menu.rs): the menu, CREATE LEVEL, LOAD LEVEL (and a
    /// saved map's rename), IMPORT LEVEL
    Editor(editor_menu::Page),
    /// the Xbox "Game Demos" launcher (play_demos.rs): demos.xbe's CDX screen
    Demos,
    /// HOST SESSION's own pages (#788, play_host_menu.rs): SESSION NAME, WAITING FOR PEERS, its box and
    /// the host's leave question
    Host(host::Page),
    /// JOIN SESSION's pages (#789, play_join_menu.rs): the session list, ENTER CODE, WAITING FOR PEERS
    /// as a client, their boxes and the client's leave question
    Join(join::Page),
}

/// The front end's state: the screen, the main menu's selection, the MULTIPLAYER submenu's,
/// SELECT MISSION's level kind and its map per kind, and the campaign path's choices. Compared with
/// itself (`input`, #882): a held direction's repeat that changes nothing leaves it unmarked, so the
/// screen isn't laid out again.
#[derive(Resource, Default, Clone, PartialEq)]
struct Menu {
    screen: Screen,
    /// the title's selected entry: 0 START, 1 DEMOS
    title: usize,
    main: usize,
    /// the MULTIPLAYER submenu's entry (`multiplayer::MODES`: 0 DEATHMATCH, 1 SQUAD DEATHMATCH)
    multi: usize,
    /// the mode's panel's button (#785: `multiplayer::PANEL_LOCAL`, `PANEL_HOST`, `PANEL_JOIN`)
    match_type: usize,
    /// the rules page's choices (#420, #785), kept across screens and, until Reloaded quits, across
    /// matches (#883: `open_menu` carries them into each new `Menu`)
    setup: multiplayer::Setup,
    /// the BOTS page's rows and the bot and column it is on (#809); its rows are kept until changed or
    /// Reloaded quits (`open_menu` carries them into each new `Menu`), its bot and column aren't
    bot_page: multiplayer::BotPage,
    /// SELECT SQUAD's and the join page's choices (#420, #786, #787), kept across screens
    teams: multiplayer::Teams,
    /// the players of the last join page that had two to four ready (#787, play_multiplayer_menu.rs
    /// `Player`): each one's quadrant, device, profile, team and character, kept for the play on one PC
    /// to come (#597, #607)
    roster: Vec<multiplayer::Player>,
    kind: u32,
    pick: HashMap<u32, usize>,
    path: campaign::Path,
    /// the OPTIONS screen's open tab, selected row and first row shown (#507); a change lays the
    /// screen out again
    options: options::Page,
    /// the map editor's menu's entry and its screens' choices (#309), kept while a session opened
    /// from it runs, for the way back
    editor: editor_menu::State,
    /// the Game Demos launcher's list, picks and popup (play_demos.rs)
    demos: demos::State,
    /// the session HOST SESSION sets up (#788, play_host_menu.rs): what it's of (none: not hosting),
    /// its name and whether WAITING FOR PEERS has opened
    host: host::Host,
    /// JOIN SESSION's list, its pick, the code typed and the session asked to join (#789,
    /// play_join_menu.rs)
    join: join::Join,
    /// OPTIONS' Game Folder (#801): the first-run setup over the menu (`change_folder`)
    folder: FolderSetup,
}

/// OPTIONS' Game Folder (#801, play_settings_menu.rs `Leave::GameFolder`): the first-run setup over the menu,
/// copying the game's files into another folder (play_setup.rs `open_change`), which `change_folder` runs
/// each frame while it is up, the OPTIONS screen's input and making held (`input`, `build`) till it closes.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
enum FolderSetup {
    /// not up
    #[default]
    Off,
    /// asked for by the OPTIONS screen: `change_folder` puts it up
    Asked,
    /// up: the menu's clear colour, put back as it closes (the setup has its own: play_setup_look.rs
    /// `BACKDROP`)
    Up(Color),
}

impl Menu {
    /// The rules a map started from the multiplayer screens plays by (play_match.rs): the limits
    /// the rules page set (and, in a local deathmatch, its bots: a host's page has no BOTS row,
    /// #788; each bot's character, team and difficulty from the BOTS page's rows, #809, a row whose
    /// difficulty was never changed playing the STANDARD the page shows, #874), the character the
    /// player plays as (`Rules::character`, and in deathmatch its picked character's own type from
    /// `characters`: a game-options character's `mp_*` type or a Reloaded class's type key,
    /// `Rules::character_type`, and the team it joined, `Rules::color`, #852), and, in squad
    /// deathmatch, the two teams' squads (play_bots.rs reads them off the game's squad list when the
    /// map starts).
    fn rules(&self, characters: &[GameCharacter]) -> crate::match_rules::Rules {
        let mut rules = self.setup.rules(multiplayer::mode_of(self.kind), self.host.mode.is_none());
        if self.kind == LEVEL_DEATHMATCH && self.host.mode.is_none() {
            rules.bot_list = self.bot_page.rows;
            // (a front-end bot always has a level of its own: an unset row's is the page's STANDARD,
            // n -4 (#874), whatever BF_DIFFICULTY makes the match's n; only BF_MATCH / BF_BOTS bots
            // play the match's)
            for bot in &mut rules.bot_list {
                bot.difficulty.get_or_insert(Default::default());
            }
        }
        let t = &self.teams;
        rules.character = Some(t.member % multiplayer::CHARACTERS.len());
        // (deathmatch picks one character and puts no squad up against the player: its choice is a
        // place in the character list: the four squad slots 0..3, game-options' place 4..19 (whose
        // `<character>` archetype the match plays) or Reloaded's own 20..33 (its deathmatch type's key,
        // own_types.rs `DEATHMATCH`: a class's own, a tuned one's, #832, #843);
        // squad deathmatch gives the player's team's squad
        // first, the other team's second, and the team joined, whose start points the squads take,
        // #798)
        rules.squads = if self.kind == LEVEL_DEATHMATCH {
            rules.character_type = multiplayer::deathmatch_character(t.member, characters);
            // (the team the player joined, which its side is, #852: play_damage.rs `deathmatch_side`)
            rules.color = Some(t.color);
            [None, None]
        } else {
            rules.team = t.team % 2;
            let (mine, other) = if t.team % 2 == 1 { (t.squads[1], t.squads[0]) } else { (t.squads[0], t.squads[1]) };
            [Some(mine), Some(other)]
        };
        rules
    }
}

#[derive(Resource)]
pub(crate) struct Assets2 {
    maps: HashMap<u32, Vec<Map>>,
    strings: HashMap<u32, String>,
    font: AtlasFont,
    body: AtlasFont,
    /// the A and B button icons (on `buttons`)
    buttons: Handle<Image>,
    button_rects: Vec<Rect>,
    logo: Option<Handle<Image>>,
    /// the squad page's squads (#420: game-options' five, then Reloaded's thirteen, #795)
    squads: Vec<multiplayer::SquadRow>,
    /// the panel's pieces: picture, place, size
    panel: Vec<(Handle<Image>, Vec2, Vec2)>,
    arrow: Option<Handle<Image>>,
    ring: Vec<Handle<Image>>,
}

/// The menu sounds (`play`): each id's wave and its library entry's volume (`gather`).
#[derive(Resource, Default)]
struct Sfx(HashMap<u32, (Handle<AudioSource>, f32)>);

/// A movie's frames (JPEG): held, or read from their files as they're shown (the credits: 163 MB,
/// so they start at once).
enum Frames {
    Held(Vec<Vec<u8>>),
    Files(Vec<std::path::PathBuf>),
}

impl Frames {
    fn len(&self) -> usize {
        match self {
            Frames::Held(f) => f.len(),
            Frames::Files(f) => f.len(),
        }
    }

    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn image(&self, i: usize) -> Option<Image> {
        match self {
            Frames::Held(f) => f.get(i).and_then(|b| decode_jpeg(b)),
            Frames::Files(f) => f.get(i).and_then(|p| std::fs::read(p).ok()).and_then(|b| decode_jpeg(&b)),
        }
    }
}

/// The background movie: its frames (JPEG), the shown one and the image they go into.
#[derive(Resource)]
struct Movie {
    frames: Arc<Frames>,
    clock: f32,
    shown: usize,
    image: Handle<Image>,
    /// frames a second; round and round (the menu's) or once (the intro)
    fps: f32,
    looping: bool,
}

/// The 640 x 480 screen everything is placed on, and the movie behind it.
#[derive(Resource)]
struct Ui {
    screen: Entity,
    movie: Entity,
}

/// Something to point at: a main menu entry, an entry of the MULTIPLAYER submenu (its index in
/// `multiplayer::MODES`), a button of the mode's panel (#785), a map of the carousel (offset from
/// the middle), something of the map editor's menu (#309: an entry, a row, an arrow, a legend, a
/// key), or something of the campaign path's screens (play_campaign_menus.rs `Target`: a button, a
/// row, an arrow, a legend, a key, the mission carousel, the ready quadrant).
#[derive(Component, Clone, Copy)]
enum Item {
    Main(usize),
    Mode(usize),
    MatchType(usize),
    Carousel(i32),
    Editor(editor_menu::Target),
    Campaign(campaign::Target),
    /// a row of the Game Demos launcher's current list (its index in that list)
    Demos(usize),
    /// the full-screen target that closes the Game Demos launcher's popup
    DemosPopup,
    /// something of HOST SESSION's pages (#788, play_host_menu.rs `Target`): a key of SESSION NAME's
    /// keyboard, a legend
    Host(host::Target),
    /// something of JOIN SESSION's pages (#789, play_join_menu.rs `Target`): a row of the session
    /// list, a key of ENTER CODE's keyboard, a legend
    Join(join::Target),
    /// something of the match's join page (#787, play_multiplayer_menu.rs `JoinTarget`): a quadrant, a
    /// quadrant's spinner arrow, a legend
    JoinSeat(multiplayer::JoinTarget),
    /// DEATHMATCH RULES' BOTS row (#874, its label's box: play_multiplayer_menu.rs `click_bots_row`)
    BotsRow,
    /// something of the BOTS page (#874, play_multiplayer_menu.rs `BotsTarget`): a bot's value, a legend
    Bots(multiplayer::BotsTarget),
}

/// The front end's data, gathered from the game data (on the boot thread, or before a map
/// started straight away): pictures, strings, sounds, music and the background movie.
pub struct MenuData {
    maps: HashMap<u32, Vec<Row>>,
    strings: HashMap<u32, String>,
    logo: Option<Rgba>,
    atlas: Option<Rgba>,
    arrow: Option<Rgba>,
    ring: Vec<Rgba>,
    panel: Vec<(Rgba, Vec2, Option<(f32, f32)>)>,
    body: Option<Rgba>,
    buttons: Option<Rgba>,
    /// the menu sounds' waves, each with its library entry's volume (see `gather`)
    waves: HashMap<u32, (Vec<u8>, f32)>,
    music: Option<Vec<u8>>,
    frames: Vec<Vec<u8>>,
    /// the squad page's squads (#420: game-options' `<squad>` list, then Reloaded's thirteen, #795),
    /// gathered with their pictures as textures (`install` makes them images)
    squads: Vec<multiplayer::SquadData>,
    /// the campaign path's menus and pictures (play_campaign_menus.rs)
    campaign: campaign::CampaignData,
    /// the map editor's menu's levels and the Game its ground textures are read from (#309,
    /// play_editor_menu.rs)
    editor: editor_menu::EditorData,
    /// the Xbox Game Demos launcher's raw assets (play_demos.rs)
    demos: demos::DemosData,
}
type Rgba = (u32, u32, Vec<u8>);
/// a map of the menu: file, title, players, planet, text, preview, the most players recommended
type Row = (String, String, String, String, String, Option<Rgba>, usize);

/// Gather the front end's data (see MenuData).
pub fn gather(game: &mut Game, data_dir: &Path) -> MenuData {
    let rgba = |game: &mut Game, t: u32| game.texture_rgba(t);
    let s = |game: &Game, id: u32| game.strings.get(&id).cloned().unwrap_or_default();
    // the maps of each kind, in the game's order
    let mut maps: HashMap<u32, Vec<Row>> = HashMap::new();
    let levels: Vec<_> = game.campaign.iter().filter(|l| l.kind == LEVEL_DEATHMATCH || l.kind == LEVEL_SQUAD_DEATHMATCH)
        .map(|l| (l.kind, l.file.clone(), l.name, l.planet, l.description, l.preview, l.players)).collect();
    for (kind, file, name, planet, about, preview, (lo, hi)) in levels {
        let title = Some(s(game, name)).filter(|t| !t.is_empty()).unwrap_or(file.clone());
        let planet = s(game, S_PLANET).replace("%s", &s(game, planet));
        // "Recommended for %d - %d players." (none on the squad deathmatch maps: 0 0)
        let players = if hi > 0 { s(game, S_RECOMMENDED).replacen("%d", &lo.to_string(), 1).replacen("%d", &hi.to_string(), 1) } else { String::new() };
        let px = rgba(game, preview);
        maps.entry(kind).or_default().push((file, title, players, planet, s(game, about).trim().to_string(), px, hi.max(0) as usize));
    }
    let (logo, atlas, arrow) = (rgba(game, LOGO), rgba(game, FONT_ATLAS), rgba(game, ARROW));
    let ring: Vec<_> = RING.iter().filter_map(|&t| rgba(game, t)).collect();
    let panel: Vec<_> = PANEL.iter().filter_map(|&(t, x, y, size)| rgba(game, t).map(|p| (p, Vec2::new(x, y), size))).collect();
    let (body, buttons) = (rgba(game, BODY_FONT), rgba(game, BUTTONS));
    let strings = game.strings.clone();
    let _ = game.load_extra_sounds(data_dir, "splash_screen");
    // each with its library entry's volume (h_eff0deab: the move 0.75, the change 0.85, the select
    // 0.65, the error 1, the typing click 0.55, the item slide 0.75, the logo slide 0.8), which the
    // event player plays it at (the session's 0x81200, as play_pause_menu.rs `play`)
    let waves: HashMap<u32, (Vec<u8>, f32)> = [SND_MOVE, SND_SELECT, SND_ERROR, SND_CHANGE, SND_OPEN, SND_SLIDE, SND_LOGO].into_iter()
        .filter_map(|id| game.sounds.wav(id).map(|w| (id, (w, game.sounds.params(id).map_or(1.0, |p| p.volume))))).collect();
    if waves.len() < 7 {
        eprintln!("menu: {} of the 7 menu sounds found", waves.len());
    }
    let music = Game::load_language_waves(data_dir, "splash_screen", "en").ok()
        .and_then(|m| m.into_iter().find(|(n, _)| n == MUSIC)).map(|m| m.1);
    match &music {
        Some(m) => eprintln!("menu: music {MUSIC} ({} KB)", m.len() / 1024),
        None => eprintln!("menu: no music ({MUSIC} not in ml-sounds/en/splash_screen-en.tgz)"),
    }
    let frames = movie_frames("menuBack");
    if frames.is_empty() {
        eprintln!("menu: no background movie frames of movies/menuBack in game\\converted or decompiled (see docs/menu.md)");
    }
    // the squad page's squads (#420): game-options' squad deathmatch squads in the file's order
    // (Brute Force, Feral Hunting Pack, Shrike Raiders, Seer Coven, Ferguson Platoon), each member
    // named by the character its `<squad>` entry names, with that character's picture, and each
    // squad with its picture, the entry's `<squad image>` (a texture of common's); then Reloaded's
    // thirteen (character_class::RELOADED_SQUADS, #795: the four squads of classes, Terrorist Cell,
    // Kingman Posse, Mutant Horde and V-Squad, then the nine presets), each member named by its
    // class or its preset (`SquadMember::name`: the menu's data hasn't the campaign types the
    // classes are made from, so their labels aren't there) with its select picture, and each squad
    // with its picture (`ReloadedSquad::picture`: the Kingman Posse's the cut squad's group picture,
    // the other twelve Reloaded's own, which `Game::texture_rgba` makes from the select pictures of
    // splash_screen, loaded here first: `Game::load_picture_sources`). Each keeps the game deathmatch
    // characters its members are, whose unlocks open it (#740: a game squad's four, a Reloaded squad's
    // members made from the game's, `multiplayer::own_seat_characters`)
    game.load_picture_sources(data_dir);
    let (option, option_squads) = (game.option_characters.clone(), game.option_squads.clone());
    let character_of = |a: u32| option.iter().find(|c| c.archetype == a);
    let mut squads: Vec<multiplayer::SquadData> = option_squads.iter().map(|squad| {
        let name = strings.get(&squad.name).cloned().unwrap_or_default();
        let name = if name.is_empty() { format!("squad h_{:08x}", squad.name) } else { name };
        let members = squad.members.iter().map(|&a| character_of(a).map_or_else(String::new, |c| strings.get(&c.name).cloned().unwrap_or_default())).collect();
        let portraits = squad.members.iter().map(|&a| character_of(a).map(|c| c.picture).filter(|&p| p != 0)).collect();
        let characters = squad.members.iter().map(|&a| Some(a)).collect();
        multiplayer::SquadData { name, members, portraits, picture: rgba(game, squad.image), characters }
    }).collect();
    for s in &bf_viewer::bf::character_class::RELOADED_SQUADS {
        let members = s.members();
        squads.push(multiplayer::SquadData {
            name: s.name(&strings),
            members: members.iter().map(|m| m.name.to_string()).collect(),
            portraits: members.iter().map(|m| Some(m.picture)).collect(),
            picture: rgba(game, s.picture()),
            characters: multiplayer::own_seat_characters(s, &option),
        });
    }
    let campaign = campaign::gather(game);
    let editor = editor_menu::gather(game);
    let demos = demos::gather();
    MenuData { maps, strings, logo, atlas, arrow, ring, panel, body, buttons, waves, music, frames, squads, campaign, editor, demos }
}

/// Put the front end's data in the world (its pictures and sounds as assets).
pub fn install(world: &mut World, data: MenuData) {
    let MenuData { maps, strings, logo, atlas, arrow, ring, panel, body, buttons, mut waves, mut music, frames, squads, campaign, editor, demos } = data;
    campaign::install(world, campaign);
    editor_menu::install(world, editor);
    let mut images = world.resource_mut::<Assets<Image>>();
    let image = |images: &mut Assets<Image>, (w, h, px): (u32, u32, Vec<u8>)| images.add(Image::new(
        Extent3d { width: w, height: h, depth_or_array_layers: 1 }, TextureDimension::D2, px,
        TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::default()));
    let maps = maps.into_iter().map(|(k, v)| (k, v.into_iter().map(|(file, title, players, planet, text, px, most)| Map {
        file, title, players, planet, text, preview: px.map(|p| image(&mut images, p)), most,
    }).collect())).collect();
    let font = match atlas {
        Some((w, h, px)) => {
            let glyphs = AtlasFont::glyphs(w, h, &px);
            AtlasFont::new(image(&mut images, (w, h, px)), glyphs)
        }
        None => AtlasFont::new(Handle::default(), HashMap::new()),
    };
    let body = match body {
        Some((w, h, px)) => {
            let glyphs = AtlasFont::sequential(w, h, &px);
            AtlasFont::new(image(&mut images, (w, h, px)), glyphs)
        }
        None => AtlasFont::new(Handle::default(), HashMap::new()),
    };
    let (buttons, button_rects) = match buttons {
        Some((w, h, px)) => {
            let rects = AtlasFont::runs(w, &px, BUTTON_ROW.0, BUTTON_ROW.1);
            (image(&mut images, (w, h, px)), rects)
        }
        None => (Handle::default(), vec![]),
    };
    // (the squads' portraits as images, fitted to the squad page's picture box)
    let squads = squads.into_iter().map(|s| {
        let size = s.picture.as_ref().map_or(Vec2::ZERO, |&(w, h, _)| {
            let k = (multiplayer::SQUAD_PICTURE.x / w as f32).min(multiplayer::SQUAD_PICTURE.y / h as f32);
            Vec2::new(w as f32 * k, h as f32 * k)
        });
        multiplayer::SquadRow { name: s.name, members: s.members, portraits: s.portraits, picture: s.picture.map(|p| image(&mut images, p)), picture_size: size,
                                characters: s.characters }
    }).collect();
    let assets = Assets2 {
        squads, maps, strings, font, body, buttons, button_rects,
        logo: logo.map(|p| image(&mut images, p)),
        panel: panel.into_iter().map(|((w, h, px), at, size)| {
            let size = size.map_or(Vec2::new(w as f32, h as f32), |(sw, sh)| Vec2::new(sw, sh));
            (image(&mut images, (w, h, px)), PANEL_AT + at, size)
        }).collect(),
        arrow: arrow.map(|p| image(&mut images, p)),
        ring: ring.into_iter().map(|p| image(&mut images, p)).collect(),
    };
    let mut sources = world.resource_mut::<Assets<AudioSource>>();
    let sfx = Sfx(waves.drain().map(|(id, (w, volume))| (id, (sources.add(AudioSource { bytes: Arc::from(w.into_boxed_slice()) }), volume))).collect());
    let music = music.take().map(|m| sources.add(AudioSource { bytes: Arc::from(m.into_boxed_slice()) }));
    world.insert_resource(assets);
    world.insert_resource(sfx);
    world.insert_resource(MenuMedia { music, frames: Arc::new(Frames::Held(frames)) });
    let demos = demos::install(world, demos);
    world.insert_resource(demos);
}

/// The front end, in bf_play's app: starting up (AppState::Boot: the loading screen at once,
/// the game data read on a thread), the intro (AppState::Intro) and the menu (Menu, Loading).
/// Its data is installed by the boot (or, starting a map straight away, by `install`).
pub fn plugin(app: &mut App) {
    let in_menu = in_state(super::AppState::Menu).or(in_state(super::AppState::Loading));
    app.init_resource::<Clock>()
        // screenshots (BF_MENU_SHOT) step a fixed 1/60 s a frame, so a frame number is a moment
        // of the animations; a capture driven by BF_MENU_PRESS the capture's step (1/15 s)
        .insert_resource(if std::env::var("BF_MENU_SHOT").is_ok() {
            bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f32(1.0 / 60.0))
        } else if menu_capture() {
            bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f32(super::capture_step()))
        } else {
            bevy::time::TimeUpdateStrategy::Automatic
        })
        .insert_resource(Presses::read())
        // (whether a map that doesn't load has anyone to go back to the menu for: `finish_loading`, #1062)
        .insert_resource(Unattended(unattended(&super::settings::Env::current())))
        .add_systems(OnEnter(super::AppState::Boot), start_boot)
        .init_resource::<Opening>()
        .add_systems(Update, (fit, finish_boot, pulse_emblem, leave_boot).chain().run_if(in_state(super::AppState::Boot)))
        .add_systems(Update, (fit, play_movie, end_intro).chain().run_if(in_state(super::AppState::Intro)))
        .add_systems(OnEnter(super::AppState::Menu), (close_boot, open_menu).chain())
        .add_systems(OnExit(super::AppState::Loading), close_menu)
        // (a briefing's movies take the screen: what the boot or the menu put up goes)
        .add_systems(OnEnter(super::AppState::Briefing), (close_boot, close_menu))
        .init_resource::<options::Clocks>()
        .init_resource::<demos::PreviewClock>()
        .init_resource::<campaign::Clicked>()
        .add_systems(Update, (fit, play_movie, input, change_folder, join_refresh, build, update_notice, demos::animate, animate, campaign::animate, host::animate, join::animate,
                              options::animate, finish_loading,
                              finish_credits, demos::finish_video, demos::preview).chain()
            .run_if(in_menu.clone()))
        // (the screenshot hook runs on into a map, to see it)
        .add_systems(Update, shot.after(finish_loading))
        .add_systems(Update, capture.after(options::animate).run_if(in_menu.or(early_capture)))
        .add_systems(Update, end_capture.run_if(resource_exists::<CaptureEnd>));
    // (the map editor's menu's ground textures, and its choices' making in the session they open: #309)
    editor_menu::plugin(app);
    // (the OPTIONS screen over the paused game, from the pause menu's SETTINGS row: #514)
    pause_settings::plugin(app);
}

/// BF_MENU_PRESS's typing key (#309): `type=<text>` types the text, as the keyboard's letters do on
/// the pages that type (the map editor menu's rename, SESSION NAME, ENTER CODE and ENTER NAME).
const TYPE: &str = "type=";

/// One of BF_MENU_PRESS's presses (see the module notes): the hook's device that presses it (#787: 1
/// for a press without a prefix, 2 .. 4 for `p2:` .. `p4:`, `p1:` naming 1 too), its key, when (s from
/// the menu's first opening) and how long it is held (0 for a press alone).
#[derive(Clone, Debug, PartialEq)]
struct Press {
    device: u8,
    key: String,
    at: f32,
    held: f32,
}

/// BF_MENU_PRESS's presses (see the module notes): those to come, in the hook's order; the directions
/// held now, each with its device and until when; the clock since the menu's first opening (the menu's:
/// real time, or the capture's steps); the devices the hook presses with (#787: 1, and each device
/// its prefixes name), which stand for the devices plugged in on the join page (`devices::present`); and
/// this frame's `point=` or `click=` (#874), for `input` to take: where, in window pixels, and whether
/// it clicks.
#[derive(Resource, Default)]
struct Presses {
    left: std::collections::VecDeque<Press>,
    holding: Vec<(u8, String, f32)>,
    clock: Option<f32>,
    devices: Vec<u8>,
    pointer: Option<(Vec2, bool)>,
}

impl Presses {
    /// BF_MENU_PRESS read (none without it).
    fn read() -> Presses {
        let Ok(hook) = std::env::var("BF_MENU_PRESS") else { return Presses::default() };
        let left = Presses::parse(&hook);
        let devices = Presses::devices_of(&left);
        Presses { left, devices, ..Presses::default() }
    }

    /// The hook's text as its presses: `key@at` or, held, `key@at:secs`, apart by `;` or `,`, each with
    /// a device's prefix or not (`p2:start@3`, #787); an entry that doesn't read is left out. A key is
    /// read in any case, but `type=<text>`'s text, which is typed as it is (the editor menu's rename,
    /// #309).
    fn parse(v: &str) -> std::collections::VecDeque<Press> {
        v.split([';', ',']).filter_map(|e| {
            let (device, e) = Presses::device_of(e.trim());
            let (k, at) = e.split_once('@')?;
            let (at, held) = match at.split_once(':') {
                Some((at, held)) => (at, held.trim().parse::<f32>().ok()?),
                None => (at, 0.0),
            };
            let k = k.trim();
            let key = match k.get(..TYPE.len()) {
                Some(word) if word.eq_ignore_ascii_case(TYPE) => format!("{TYPE}{}", &k[TYPE.len()..]),
                _ => k.to_ascii_lowercase(),
            };
            Some(Press { device, key, at: at.trim().parse::<f32>().ok()?, held: held.max(0.0) })
        }).collect()
    }

    /// An entry's device and the press after its prefix: `p<n>:` (any case) for n of 1 ..
    /// `devices::HOOK_DEVICES`, else device 1 and the entry as it is.
    fn device_of(e: &str) -> (u8, &str) {
        let b = e.as_bytes();
        if b.len() > 3 && b[0].eq_ignore_ascii_case(&b'p') && b[2] == b':' {
            if let Some(n) = (b[1] as char).to_digit(10).filter(|&n| (1..=devices::HOOK_DEVICES as u32).contains(&n)) {
                return (n as u8, e[3..].trim_start());
            }
        }
        (1, e)
    }

    /// The devices `left`'s presses are of: 1 always (the menus' own), then the others in order.
    fn devices_of(left: &std::collections::VecDeque<Press>) -> Vec<u8> {
        let mut devices = vec![1];
        for p in left {
            if !devices.contains(&p.device) {
                devices.push(p.device);
            }
        }
        devices.sort_unstable();
        devices
    }

    /// A `point=<x>:<y>` or `click=<x>:<y>` press's place, in window pixels, and whether it clicks
    /// (#874); None where it isn't one or doesn't read.
    fn pointed(key: &str) -> Option<(Vec2, bool)> {
        let (what, at) = key.split_once('=')?;
        let click = match what {
            "point" => false,
            "click" => true,
            _ => return None,
        };
        let (x, y) = at.split_once(':')?;
        Some((Vec2::new(x.trim().parse().ok()?, y.trim().parse().ok()?), click))
    }

    /// The presses due by the clock this frame, as their devices' asks in the frame (one press a
    /// frame, as a pad's come), and the directions the hook's devices hold down now (a press with a
    /// time held: from its frame for that long).
    fn due(&mut self, dt: f32, frame: &mut devices::Frame) {
        let Some(clock) = self.clock.as_mut() else {
            self.clock = Some(0.0);
            return;
        };
        *clock += dt;
        let now = *clock;
        while self.left.front().is_some_and(|p| p.at <= now) {
            let Some(Press { device, key: k, at, held: hold }) = self.left.pop_front() else { break };
            let (asked, _) = frame.of(devices::Device::Hook(device));
            match k.as_str() {
                "a" => asked.select = true,
                "b" => asked.back = true,
                "x" => asked.x = true,
                "up" => asked.up = true,
                "down" => asked.down = true,
                "left" => asked.left = true,
                "right" => asked.right = true,
                "start" => asked.start = true,
                "tab_prev" => asked.tab_prev = true,
                "tab_next" => asked.tab_next = true,
                // (the map editor's menu's, #309: LOAD LEVEL's Y (rename) and its question's Y and
                // N, the Delete key, and the rename's Backspace, Enter and typing)
                "y" => asked.y = true,
                "n" => asked.n = true,
                "delete" => asked.delete = true,
                "erase" => asked.erase = true,
                "done" => asked.done = true,
                text if text.starts_with(TYPE) => asked.typed.push_str(&text[TYPE.len()..]),
                text if text.starts_with("point=") || text.starts_with("click=") => match Presses::pointed(text) {
                    Some(at) => self.pointer = Some(at),
                    None => eprintln!("menu: BF_MENU_PRESS: no place \"{text}\""),
                },
                other => eprintln!("menu: BF_MENU_PRESS: no key \"{other}\""),
            }
            if hold > 0.0 {
                self.holding.push((device, k, at + hold));
            }
            // (one a frame, as a pad's presses come)
            break;
        }
        self.holding.retain(|(_, _, until)| *until > now);
        for (device, k, _) in &self.holding {
            let (_, held) = frame.of(devices::Device::Hook(*device));
            match k.as_str() {
                "up" => held.up = true,
                "down" => held.down = true,
                "left" => held.left = true,
                "right" => held.right = true,
                // (only a direction repeats)
                _ => {}
            }
        }
    }
}

/// A capture of the front end (BF_CAPTURE with BF_MENU_PRESS): see the module notes.
fn menu_capture() -> bool {
    std::env::var("BF_CAPTURE").is_ok() && std::env::var("BF_MENU_PRESS").is_ok()
}

/// A front end capture with BF_SHOT_EARLY saves the boot screen and the opening movies too (#381):
/// `capture` runs in those states as well as the menu's.
fn early_capture(state: Res<State<super::AppState>>) -> bool {
    matches!(state.get(), super::AppState::Boot | super::AppState::Intro) && std::env::var("BF_SHOT_EARLY").is_ok()
}

/// The front end opened under a capture that doesn't capture it (BF_CAPTURE without BF_MENU_PRESS), to
/// stay: the frames it has stood through. A capture saves nothing in the front end, so leaving the
/// map for it (BF_TEST_BACK, the end screen's QUIT, a pause menu's QUIT, the last mission's
/// post-movies: all end in `open_menu` with no `LoadNext`) would idle there for ever (#448); the run
/// ends after `CAPTURE_IDLE_FRAMES` instead, as `capture` (play.rs) does after its last frame.
#[derive(Resource)]
struct CaptureEnd(u32);

/// The idle frames a capture runs on for before it quits: `capture`'s (play.rs) `frames + 20`, the
/// frame after it being the quit's, 21 in all.
const CAPTURE_IDLE_FRAMES: u32 = 21;

/// `CaptureEnd` counts its frames and quits the app at the last.
fn end_capture(mut end: ResMut<CaptureEnd>, mut exit: EventWriter<AppExit>) {
    end.0 += 1;
    if end.0 == CAPTURE_IDLE_FRAMES {
        println!("capture: back in the front end, which a capture without BF_MENU_PRESS doesn't save: the run ends here");
        exit.write(AppExit::Success);
    }
}

/// BF_CAPTURE with BF_MENU_PRESS: each menu frame saved as menu_NNN.png (numbered on through the
/// menu's later visits: the LOADING screen after a briefing), after a few frames' warm-up; with
/// BF_MENU_FRAMES=<n> the app quits after n of them. With BF_SHOT_EARLY (`early_capture`) from the
/// app's first frame, with no warm-up: the boot screen's and the opening movies' frames too (#381,
/// to see the boot screen's pulse frame by frame).
fn capture(mut commands: Commands, mut frame: Local<usize>, mut warm: Local<usize>, mut exit: EventWriter<AppExit>) {
    if !menu_capture() {
        return;
    }
    let Ok(dir) = std::env::var("BF_CAPTURE") else { return };
    super::make_capture_dir(&dir);
    if *warm < 10 && std::env::var("BF_SHOT_EARLY").is_err() {
        *warm += 1;
        return;
    }
    let most: Option<usize> = std::env::var("BF_MENU_FRAMES").ok().and_then(|v| v.parse().ok());
    if most.is_some_and(|m| *frame >= m) {
        if *frame > most.unwrap_or(0) + 20 {
            exit.write(AppExit::Success);
        }
        *frame += 1;
        return;
    }
    commands.spawn(bevy::render::view::screenshot::Screenshot::primary_window())
        .observe(bevy::render::view::screenshot::save_to_disk(format!("{dir}/menu_{:03}.png", *frame)));
    *frame += 1;
}

/// A movie's frames (movies/<name>/*.jpg, in `game\converted` beside the exe or a developer's
/// decompiled/: `converted`), if they've been made (see docs/menu.md).
fn movie_frames(name: &str) -> Vec<Vec<u8>> {
    movie_files(name).iter().filter_map(|f| std::fs::read(f).ok()).collect()
}

/// A movie's frame files, in order.
pub(crate) fn movie_files(name: &str) -> Vec<std::path::PathBuf> {
    let Some(dir) = converted(&format!("movies/{name}")).filter(|d| d.is_dir()) else { return vec![] };
    let mut files: Vec<_> = std::fs::read_dir(dir).map(|r| r.flatten().map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("jpg"))).collect()).unwrap_or_default();
    files.sort();
    files
}

/// A converted movie's frame (JPEG) as an image.
pub(crate) fn decode_jpeg(bytes: &[u8]) -> Option<Image> {
    Image::from_buffer(bytes, ImageType::Extension("jpg"), CompressedImageFormats::NONE, true, ImageSampler::Default,
                       RenderAssetUsages::default()).ok()
}

/// Scale the 640 x 480 screen to the window, and let the movie cover the window (4:3).
fn fit(window: Query<&Window, With<PrimaryWindow>>, mut scale: ResMut<UiScale>, ui: Option<Res<Ui>>, mut nodes: Query<&mut Node>,
       state: Res<State<super::AppState>>) {
    let (Ok(w), Some(ui)) = (window.single(), ui) else { return };
    let size = w.size();
    let k = (size.x / SCREEN.x).min(size.y / SCREEN.y).max(0.01);
    if (scale.0 - k).abs() > 1e-4 {
        scale.0 = k;
    }
    let (sw, sh) = (size.x / k, size.y / k);
    // (the menu's background covers the window; a movie played on its own fits inside it, whole,
    // between black bars)
    let bw = if *state.get() == super::AppState::Intro { sw.min(sh * 4.0 / 3.0) } else { sw.max(sh * 4.0 / 3.0) };
    let bh = bw * 0.75;
    if let Ok(mut n) = nodes.get_mut(ui.movie) {
        let (l, t) = (Val::Px((sw - bw) * 0.5), Val::Px((sh - bh) * 0.5));
        if n.width != Val::Px(bw) || n.left != l || n.top != t {
            (n.width, n.height, n.left, n.top) = (Val::Px(bw), Val::Px(bh), l, t);
        }
    }
}

/// The menu's background when menuBack has no frames (not converted: no ffmpeg at the import, #764):
/// one black pixel, so the menu shows on black as docs/menu.md says (Bevy's default image, which it
/// had before, is white).
fn no_movie() -> Image {
    Image::new_fill(Extent3d { width: 1, height: 1, depth_or_array_layers: 1 }, TextureDimension::D2, &[0, 0, 0, 255],
                    TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::default())
}

fn play_movie(time: Res<Time>, movie: Option<ResMut<Movie>>, mut images: ResMut<Assets<Image>>) {
    let Some(mut movie) = movie else { return };
    if movie.frames.is_empty() {
        return;
    }
    movie.clock += time.delta_secs();
    let at = (movie.clock * movie.fps) as usize;
    let at = if movie.looping { at % movie.frames.len() } else { at.min(movie.frames.len() - 1) };
    if at != movie.shown {
        movie.shown = at;
        if let Some(img) = movie.frames.image(at) {
            let _ = images.insert(&movie.image, img);
        }
    }
}

/// What the player asked for this frame (`start`: the pad's START, which JOIN CAMPAIGN tells from
/// A; elsewhere it selects; `x`, `tab_prev`, `tab_next`: the OPTIONS screen's reset and tabs, #507,
/// the two tab keys also the BOTS page's columns, #809, and CREATE LEVEL's grounds, #309; `wheel`:
/// the mouse wheel's turns, SELECT MISSION's carousel), and on which device (#787).
#[derive(Default, PartialEq, Clone, Debug)]
struct Asked {
    /// the device that asked (#787, play_menu_devices.rs): the first this frame that asked something
    /// (the join page opens with its quadrant for it); None for asks made by no device's press (the
    /// mouse's clicks are the keyboard's: `input`)
    device: Option<devices::Device>,
    up: bool,
    down: bool,
    left: bool,
    right: bool,
    /// the mouse wheel's turns this frame (up positive, down negative): SELECT MISSION's carousel
    wheel: i32,
    select: bool,
    back: bool,
    start: bool,
    /// the pad's X, R on the keys (D5): the OPTIONS screen's "Reset to defaults"; on the map editor's
    /// menu the pad's X alone (LOAD LEVEL's delete, whose key is Delete: `delete`, #309)
    x: bool,
    /// the pad's LB / RB, Q / E on the keys: the OPTIONS screen's tab before / after, the BOTS page's
    /// column before / after (#809, play_multiplayer_menu.rs `bots_input`) and CREATE LEVEL's level of
    /// grounds before / after (#309, play_editor_menu.rs)
    tab_prev: bool,
    tab_next: bool,
    /// the map editor's menu's (#309, play_editor_menu.rs): the pad's Y and the Y key (LOAD LEVEL's
    /// rename, its question's yes), the N key (its no), the Delete key (its delete, as X)
    y: bool,
    n: bool,
    delete: bool,
    /// the rename's and the other typing pages' Backspace (a letter off), Enter (the name taken: the
    /// pad's START too, but on ENTER NAME) and the letters typed
    erase: bool,
    done: bool,
    typed: String,
    /// the directions are a held key's repeats, not a press (#882, play_menu_repeat.rs): a repeat that has
    /// nothing to do is silent where a press gives the error sound (SELECT MISSION with no maps, CREATE LEVEL's
    /// Name row, the DEMOS launcher's list's ends), and one that changes nothing leaves the screen as it is
    /// (`input`)
    repeat: bool,
}

impl Asked {
    /// Nothing asked: no key, no wheel's turn, no letter, whichever device (the screens take a frame of
    /// it as no press: `input`).
    fn is_empty(&self) -> bool {
        Asked { device: None, ..self.clone() } == Asked::default()
    }
}

/// The directions held down this frame (the keys, the d-pad, BF_MENU_PRESS's holds), which step on the
/// menu's repeat timer: OPTIONS' in play_settings_menu.rs `input`, the other screens' in
/// play_menu_repeat.rs (#882).
#[derive(Default, Clone, Copy, PartialEq, Debug)]
struct Held {
    up: bool,
    down: bool,
    left: bool,
    right: bool,
}

/// The keys and the pad's buttons as the front end's screens take them (see the module notes): what
/// was pressed this frame (the typed letters apart) and the directions held down. `typing`: the map
/// editor menu's rename takes the letters, so its keys are the arrows, Enter (the name taken),
/// Backspace (a letter off) and Esc, and the pad's; `editor`: a page of the map editor's menu, where
/// R isn't X (LOAD LEVEL's delete is the pad's X and the Delete key: the product owner's call). The
/// OPTIONS screen over the paused game reads them so too (play_pause_settings.rs, #514), every pad's
/// with the keys' (`read_from`).
fn read_keys(keys: &ButtonInput<KeyCode>, pads: &Query<&Gamepad>, typing: bool, editor: bool) -> (Asked, Held) {
    let pads: Vec<&Gamepad> = pads.iter().collect();
    read_from(Some(keys), &pads, typing, editor)
}

/// The keys and the pads' buttons as `read_keys` reads them, from the keyboard (if `keys`) and the
/// `pads` given: all of them together (`read_keys`), or one device's alone (#787: the keyboard, or one
/// pad, `input`'s `devices::Frame`). A direction held reads its keys as a press does: while typing the
/// arrows alone, the letters being the name's (#882: a held direction repeats).
fn read_from(keys: Option<&ButtonInput<KeyCode>>, pads: &[&Gamepad], typing: bool, editor: bool) -> (Asked, Held) {
    let any = |k: &[KeyCode], b: &[GamepadButton]| keys.is_some_and(|keys| keys.any_just_pressed(k.iter().copied()))
        || pads.iter().any(|p| p.any_just_pressed(b.iter().copied()));
    let down = |k: &[KeyCode], b: &[GamepadButton]| keys.is_some_and(|keys| keys.any_pressed(k.iter().copied()))
        || pads.iter().any(|p| p.any_pressed(b.iter().copied()));
    const UP: [KeyCode; 2] = [KeyCode::ArrowUp, KeyCode::KeyW];
    const DOWN: [KeyCode; 2] = [KeyCode::ArrowDown, KeyCode::KeyS];
    const LEFT: [KeyCode; 2] = [KeyCode::ArrowLeft, KeyCode::KeyA];
    const RIGHT: [KeyCode; 2] = [KeyCode::ArrowRight, KeyCode::KeyD];
    let keys_if = |k: &'static [KeyCode]| -> &'static [KeyCode] { if typing { &[] } else { k } };
    let asked = Asked {
        device: None,
        up: any(if typing { &UP[..1] } else { &UP[..] }, &[GamepadButton::DPadUp]),
        down: any(if typing { &DOWN[..1] } else { &DOWN[..] }, &[GamepadButton::DPadDown]),
        left: any(if typing { &LEFT[..1] } else { &LEFT[..] }, &[GamepadButton::DPadLeft]),
        right: any(if typing { &RIGHT[..1] } else { &RIGHT[..] }, &[GamepadButton::DPadRight]),
        wheel: 0,
        select: any(keys_if(&[KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Space]), &[GamepadButton::South]),
        back: any(if typing { &[KeyCode::Escape][..] } else { &[KeyCode::Escape, KeyCode::Backspace][..] }, &[GamepadButton::East]),
        // (START selects, as A does, but on JOIN CAMPAIGN, where it begins, and the rename, where it's DONE: `input`)
        start: any(&[], &[GamepadButton::Start]),
        x: any(if editor { &[][..] } else { &[KeyCode::KeyR][..] }, &[GamepadButton::West]),
        tab_prev: any(keys_if(&[KeyCode::KeyQ]), &[GamepadButton::LeftTrigger]),
        tab_next: any(keys_if(&[KeyCode::KeyE]), &[GamepadButton::RightTrigger]),
        y: any(keys_if(&[KeyCode::KeyY]), &[GamepadButton::North]),
        n: any(keys_if(&[KeyCode::KeyN]), &[]),
        delete: any(keys_if(&[KeyCode::Delete]), &[]),
        erase: typing && any(&[KeyCode::Backspace], &[]),
        done: typing && any(&[KeyCode::Enter, KeyCode::NumpadEnter], &[]),
        typed: String::new(),
        repeat: false,
    };
    let held = Held {
        up: down(if typing { &UP[..1] } else { &UP[..] }, &[GamepadButton::DPadUp]),
        down: down(if typing { &DOWN[..1] } else { &DOWN[..] }, &[GamepadButton::DPadDown]),
        left: down(if typing { &LEFT[..1] } else { &LEFT[..] }, &[GamepadButton::DPadLeft]),
        right: down(if typing { &RIGHT[..1] } else { &RIGHT[..] }, &[GamepadButton::DPadRight]),
    };
    (asked, held)
}

/// The carousel's pick after Left / Right or a turn of the wheel (up previous, down next),
/// wrapping round `n` as the game's carousel does (0x1038e0 steps its value by one): `None` when
/// nothing moved it. A key wins over the wheel if both come in one frame; a frame's wheel turns
/// make one step (`options::OptionsParams::wheel_turns` sums them to one direction).
fn carousel_step(at: usize, n: usize, left: bool, right: bool, wheel: i32) -> Option<usize> {
    if n == 0 || !(left || right || wheel != 0) {
        return None;
    }
    let back = if left { true } else if right { false } else { wheel > 0 };
    Some(if back { (at + n - 1) % n } else { (at + 1) % n })
}

/// SELECT MISSION's presses for the mode's maps: Left / Right or the wheel (up previous, down
/// next) scroll the carousel (wrapping) with its sound; A goes on to the mode's rules page, on its
/// first row (0x100d10: a menu opens on its first selectable item), with the select sound (its
/// title's letters click as they type: campaign::animate); B goes back to the mode's panel, or on
/// HOST SESSION's path (#788) to SESSION NAME, or once the session is up the host's leave question
/// (play_host_menu.rs `back_from_missions`).
fn missions_input(commands: &mut Commands, menu: &mut Menu, asked: &Asked, sfx: &Sfx, assets: &Assets2) {
    let n = assets.maps.get(&menu.kind).map_or(0, |m| m.len());
    if n == 0 {
        return;
    }
    let kind = menu.kind;
    let at = menu.pick.get(&kind).copied().unwrap_or(0) % n;
    if let Some(to) = carousel_step(at, n, asked.left, asked.right, asked.wheel) {
        menu.pick.insert(kind, to);
        play(commands, sfx, SND_CHANGE);
    } else if asked.select {
        // (the map picked: on to its rules page, then its squads: #420, #785; a deathmatch's BOTS row
        // at the map's own count, or at the player's once they've changed it: #852, #883,
        // play_multiplayer_menu.rs `Setup::map_picked`)
        play(commands, sfx, SND_SELECT);
        menu.setup.row = 0;
        if kind == LEVEL_DEATHMATCH {
            if let Some(m) = assets.maps.get(&kind).and_then(|m| m.get(at)) {
                menu.setup.map_picked(m.most);
            }
        }
        menu.screen = Screen::Setup;
    } else if asked.back {
        // (the mode's panel these maps are of, but on the host's path)
        if !host::back_from_missions(menu) {
            multiplayer::back_to(menu);
        }
    }
}

/// The mouse target under the window pixel `at`, for BF_MENU_PRESS's `point=` and `click=` (#874:
/// BF_BACKGROUND drops the mouse's events, and the window's cursor isn't the hook's to move): of the
/// targets whose box holds it (the node's size about its `GlobalTransform`, both in window pixels) the
/// one drawn on top (`ComputedNode::stack_index`), as the UI's focus finds the mouse's
/// (bevy_ui's `ui_focus_system`): the join page's arrows over its quadrants.
fn target_under<'a>(targets: impl Iterator<Item = (&'a Item, &'a ComputedNode, &'a GlobalTransform)>, at: Vec2) -> Option<Item> {
    targets.filter(|(_, node, transform)| Rect::from_center_size(transform.translation().truncate(), node.size()).contains(at))
        .max_by_key(|(_, node, _)| node.stack_index())
        .map(|(item, _, _)| *item)
}

/// The frame's presses (keys, pads, the mouse, BF_MENU_PRESS) on the screen shown: every device's
/// together, but on the match's join page, which takes each device's apart (#787,
/// play_menu_devices.rs).
#[allow(clippy::too_many_arguments)]
fn input(mut commands: Commands, keys: Res<ButtonInput<KeyCode>>, pads: Query<(Entity, &Gamepad)>, menu: Option<ResMut<Menu>>,
         assets: Option<Res<Assets2>>, sfx: Option<Res<Sfx>>,
         // (the mouse's targets, grouped: `input` is at Bevy's 16-parameter limit; the second query is the
         // hook's `point=` and `click=`, `target_under`)
         (items, targets): (Query<(&Interaction, &Item), Changed<Interaction>>, Query<(&Item, &ComputedNode, &GlobalTransform), With<Button>>),
         mut cursor: EventReader<CursorMoved>, mut exit: EventWriter<AppExit>, mut next: ResMut<NextState<super::AppState>>,
         time: Res<Time>, mut presses: ResMut<Presses>, mut path: campaign::PathParams, mut opts: options::OptionsParams,
         // (the two grouped: `input` is at Bevy's 16-parameter limit)
         mut editor: editor_menu::EditorParams,
         // (and the held directions' repeat timers, #882)
         (demos, unlocks, mut repeats): (Option<Res<demos::Demos>>, Option<Res<super::unlocks::Unlocks>>, Local<repeat::Repeats>)) {
    let (Some(mut menu), Some(assets), Some(sfx)) = (menu, assets, sfx) else { return };
    // (the versus pages' locks, #740: a game deathmatch character still locked, by its type, unless the
    // character cheat is on, SELECT PROFILE's GARNER; nothing without the unlocks)
    let cheat = *opts.profiles().0.cheat;
    let locked = |a: u32| cheat.locks(unlocks.as_deref(), a);
    // the map editor's menu (#309): the rename types (`read_keys`); the letters typed are its own (none
    // kept from a screen before it). Its ground textures come in for CREATE LEVEL; the wheel scrolls its lists.
    // HOST SESSION's SESSION NAME (#788) and JOIN SESSION's ENTER CODE (#789) type as the rename does, and so
    // does ENTER NAME, the campaign's and the profile's (#878)
    let page = match menu.screen {
        Screen::Editor(p) => Some(p),
        _ => None,
    };
    let typing = page.is_some_and(editor_menu::typing) || host::typing(menu.screen) || join::typing(menu.screen)
        || campaign::typing(menu.screen);
    let typed = if typing { editor.typed(&keys) } else { editor.skip_typing(); String::new() };
    if editor.scan(page == Some(editor_menu::Page::Create)) && page == Some(editor_menu::Page::Create) {
        menu.set_changed();
    }
    let notches = editor.wheel(page);
    // (the wheel scrolls SELECT MISSION's carousel; the editor's lists and OPTIONS read it themselves)
    let wheel = match menu.screen {
        Screen::Missions | Screen::Campaign(campaign::Step::SelectMission) => opts.wheel_turns(),
        _ => 0,
    };
    let join = menu.screen == Screen::Campaign(campaign::Step::Join);
    // each device's presses (#787): the keyboard's (with the letters typed), each pad's, the hook's
    // devices'; the screens take them all together but the match's join page
    let editor_keys = page.is_some() || typing;
    let mut frame = devices::Frame::default();
    *frame.of(Device::Keys) = read_from(Some(&keys), &[], typing, editor_keys);
    frame.of(Device::Keys).0.typed = typed;
    for (e, pad) in &pads {
        *frame.of(Device::Pad(e)) = read_from(None, &[pad], typing, editor_keys);
    }
    presses.due(time.delta_secs(), &mut frame);
    // (a direction is held only once the menu has seen it pressed as a direction, a device at a time: not
    // the letter that ended a typed name, nor a key that skipped a movie, #882's review: play_menu_repeat.rs
    // `Repeats::arm`)
    repeats.arm(&mut frame, time.elapsed(), time.delta());
    let (mut asked, held) = frame.merged();
    asked.wheel = wheel;
    // (the pad's START is DONE on the pages that type, but ENTER NAME, where it presses the key selected as A
    // does, as before its field typed: #878)
    if asked.start && typing && !campaign::typing(menu.screen) {
        asked.start = false;
        asked.done = true;
    }
    if asked.start && !join {
        asked.start = false;
        asked.select = true;
    }
    asked.up |= notches > 0;
    asked.down |= notches < 0;
    // the mouse: pointing picks (when it moves), clicking selects; BF_MENU_PRESS's `point=` and
    // `click=` are both, at the target under their place (#874), with a line where there is none
    let hooked = presses.pointer.take().and_then(|(at, click)| {
        let item = target_under(targets.iter(), at);
        if item.is_none() {
            eprintln!("menu: BF_MENU_PRESS: no target under {}={}:{}", if click { "click" } else { "point" }, at.x, at.y);
        }
        item.map(|item| (item, click))
    });
    let moved = cursor.read().count() > 0 || matches!(hooked, Some((_, false)));
    let mouse = items.iter().filter_map(|(interaction, item)| {
        let click = *interaction == Interaction::Pressed;
        (click || (moved && *interaction == Interaction::Hovered)).then_some((*item, click))
    });
    // (a click on the join page's quadrants, arrows and legends: the keyboard and mouse's, #787)
    let mut join_click = None;
    for (item, click) in mouse.chain(hooked) {
        if let (Item::Editor(t), Screen::Editor(_)) = (item, menu.screen) {
            // (the map editor's menu's own: what a point or a click does there, #309)
            editor_menu::point(&mut commands, &mut menu, &sfx, t, click, &mut asked);
            continue;
        }
        if let (Item::Campaign(t), Screen::Campaign(_)) = (item, menu.screen) {
            // (the campaign path's screens: what a point or a click does there,
            // play_campaign_menus.rs `point`)
            let cm = path.cm();
            let (keep, _) = opts.profiles();
            let profiles: &super::profiles::Profiles = &keep.profiles;
            campaign::point(&mut commands, &mut menu, &sfx, t, click, &mut asked, cm, Some(profiles));
            campaign::follow_slot(&mut menu, &path);
            continue;
        }
        if let (Item::JoinSeat(t), Screen::Members) = (item, menu.screen) {
            // (the matches' join page, #786, #787: a click on a quadrant, a spinner's arrows or the
            // legends, the keyboard and mouse's press there: play_multiplayer_menu.rs `join_input`)
            if click {
                join_click = Some(t);
            }
            continue;
        }
        if let (Item::BotsRow, Screen::Setup) = (item, menu.screen) {
            // (DEATHMATCH RULES' BOTS row, #874: a click picks it and, with bots, is A)
            if click {
                multiplayer::click_bots_row(&mut commands, &mut menu, &sfx, &mut asked, menu_clock(&time));
            }
            continue;
        }
        if let (Item::Bots(t), Screen::Bots) = (item, menu.screen) {
            // (the BOTS page's values and legends, #874: play_multiplayer_menu.rs `bots_point`; a hover
            // on the value picked already leaves the menu as it is)
            if click || !multiplayer::bots_still(&menu, t) {
                multiplayer::bots_point(&mut commands, &mut menu, &sfx, path.cm(), t, click, &mut asked);
            }
            continue;
        }
        if let (Item::Host(_) | Item::Campaign(_), Screen::Host(_)) = (item, menu.screen) {
            // (HOST SESSION's pages, #788: SESSION NAME's keys, the legends, the boxes' legends:
            // play_host_menu.rs `point`)
            host::point(&mut commands, &mut menu, &sfx, item, click, &mut asked, path.cm());
            continue;
        }
        if let (Item::Join(_) | Item::Campaign(_), Screen::Join(_)) = (item, menu.screen) {
            // (JOIN SESSION's pages, #789: the list's rows, ENTER CODE's keys, the legends, the boxes'
            // legends: play_join_menu.rs `point`)
            join::point(&mut commands, &mut menu, &sfx, item, click, &mut asked, path.cm());
            continue;
        }
        if let (Item::Demos(i), Screen::Demos) = (item, menu.screen) {
            if let Some(d) = demos.as_deref() {
                demos::point(&mut commands, &mut menu, d, i, click, moved, &mut asked, menu_clock(&time));
            }
            continue;
        }
        if let (Item::DemosPopup, Screen::Demos) = (item, menu.screen) {
            if click {
                asked.select = true;
            }
            continue;
        }
        match (item, menu.screen) {
            (Item::Main(i), Screen::Main) if i != menu.main => {
                menu.main = i;
                play(&mut commands, &sfx, SND_MOVE);
            }
            (Item::Main(i), Screen::Title) if i != menu.title => {
                menu.title = i;
                play(&mut commands, &sfx, SND_MOVE);
            }
            (Item::Mode(i), Screen::Multiplayer) if i != menu.multi => {
                menu.multi = i;
                play(&mut commands, &sfx, SND_MOVE);
            }
            (Item::MatchType(i), Screen::MatchType) if i != menu.match_type => {
                menu.match_type = i;
                play(&mut commands, &sfx, SND_MOVE);
            }
            (Item::Carousel(d), Screen::Missions) if click && d != 0 => {
                asked.left = d < 0;
                asked.right = d > 0;
                continue;
            }
            _ => {}
        }
        asked.select |= click;
    }
    // (the directions held down step again on the menu's ramp, after the presses and the clicks, which take
    // the frame: another screen than the last starts the timers again; on the match's join page each
    // device's steps apart, which `frame.pressed` reads, and on the others but OPTIONS' the screen's, once
    // the keys it doesn't take are dropped below: play_menu_repeat.rs, #882)
    repeats.screen(menu.screen);
    if menu.screen == Screen::Members {
        // the match's join page (#787): each device's presses on its own quadrant, START as A (the
        // quadrants' buttons take both: 0x1096f0); its devices there are `join_refresh`'s
        repeats.add_join(&mut frame, &menu.teams, join_click.is_some(), time.delta_secs());
        let mut pressed = frame.pressed();
        for (_, a) in &mut pressed {
            a.select |= a.start;
            a.start = false;
        }
        if pressed.is_empty() && join_click.is_none() {
            return;
        }
        let squad = menu.kind != LEVEL_DEATHMATCH;
        // (repeats alone that change nothing leave the menu unmarked, as below)
        let kept = (join_click.is_none() && pressed.iter().all(|(_, a)| a.repeat)).then(|| menu.clone());
        let m = if kept.is_some() { menu.bypass_change_detection() } else { &mut *menu };
        multiplayer::join_input(&mut commands, m, (&pressed, join_click), &sfx, &assets, path.cm(), opts.profiles(), &mut next, squad, &locked);
        if kept.is_some_and(|k| k != *menu) {
            menu.set_changed();
        }
        return;
    }
    if menu.screen == Screen::Options {
        // (OPTIONS' Game Folder's setup over the screen reads the keys, the pads and the mouse itself, #801)
        if menu.folder != FolderSetup::Off {
            return;
        }
        // (every frame, a press or not: a held direction repeats there, a drag goes on; the page is
        // written back only when it changed, as a change makes the screen again)
        let mut page = menu.options;
        let left = options::input(&mut commands, &mut page, &asked, &held, &sfx, &mut opts, options::Fit::Menu, moved, time.delta_secs(),
                                  menu_clock(&time));
        if page != menu.options {
            menu.options = page;
        }
        if left == options::Leave::Back {
            // Back: the main menu, on OPTIONS (its opening sounds play as it opens; Back has none of its
            // own: take02 91.4)
            menu.screen = Screen::Main;
            menu.main = MAIN.iter().position(|m| m.0 == OPTIONS).unwrap_or(0);
        }
        // Game Folder's A (#801): the setup over the screen, from `change_folder` this frame
        if left == options::Leave::GameFolder {
            menu.folder = FolderSetup::Asked;
        }
        // PROFILE OPTIONS' A (#771): SELECT PROFILE without the built-ins (only with game-options' data, which
        // drew the screen)
        if left == options::Leave::Profiles {
            if let Some(cm) = path.cm() {
                let (keep, _) = opts.profiles();
                campaign::open_profile_list(&mut commands, &sfx, &mut menu, cm, &keep.profiles);
            }
        }
        return;
    }
    if menu.screen == Screen::Campaign(campaign::Step::ProfileOptions) {
        // PROFILE OPTIONS (#744): the OPTIONS screen's page, so every frame as OPTIONS (play_campaign_menus.rs
        // `sheet_input`)
        campaign::sheet_input(&mut commands, &mut menu, &asked, &held, &sfx, &mut path, &mut opts, moved, time.delta_secs(), menu_clock(&time),
                              &assets.strings);
        return;
    }
    opts.skip_wheel();
    if page.is_none() {
        // (the OPTIONS screen's and the editor's menu's own buttons do nothing elsewhere; SELECT PROFILE takes
        // X, Delete Profile, and Y, New Profile: #744; SELECT CAMPAIGN X, Delete Campaign: #741; SESSION NAME
        // the typing, #788; JOIN SESSION's list Y, Enter Code, and ENTER CODE the typing, #789; the BOTS
        // page Q / E, LB / RB, its columns: #809)
        let profile = menu.screen == Screen::Campaign(campaign::Step::Profile);
        let slot = menu.screen == Screen::Campaign(campaign::Step::Slot);
        // (the DEL key deletes on SELECT PROFILE / SELECT CAMPAIGN too: it is X, Delete Profile /
        // Delete Campaign there, as the mouse legend's X is; the editor's menus keep delete)
        delete_as_x(profile, slot, &mut asked);
        (asked.x, asked.tab_prev, asked.tab_next) =
            (asked.x && (profile || slot), asked.tab_prev && menu.screen == Screen::Bots, asked.tab_next && menu.screen == Screen::Bots);
        let y = profile || join::takes_y(menu.screen);
        (asked.y, asked.n, asked.delete, asked.erase, asked.done) = (asked.y && y, false, false, asked.erase && typing, asked.done && typing);
        if !typing {
            asked.typed.clear();
        }
    }
    // (the held directions' repeat, once the keys the screen doesn't take are dropped: R, Q / E, Y, N or
    // Delete pressed while a direction is held mustn't take a step's frame, #882)
    repeats.add(&mut asked, held, time.delta_secs());
    // (the client's WAITING FOR PEERS, #789: its "not available yet" box comes by itself, unpressed)
    if let Some(mode) = join::waited(&menu, menu_clock(&time)) {
        join::give_up(&mut menu, mode);
    }
    if asked.is_empty() {
        return;
    }
    // (the screen takes the frame. A press is taken on the menu itself, each screen marking it changed as it
    // writes, which lays the screen out again (`build`); a held direction's repeat is written past the change
    // detection, the menu marked only if the repeat changed it: one that changes nothing, at a listbox's or a
    // limit's end or in a direction the screen doesn't take, would else lay the screen out again at every step
    // and start its echo over, #882)
    let mut take = |mut menu: &mut dyn std::ops::DerefMut<Target = Menu>| match menu.screen {
        Screen::Title => {
            // (DEMOS only with the launcher there: `title_items`)
            let items = title_items(demos.as_deref());
            if menu.title >= items {
                menu.title = items - 1;
            }
            let mut pick = menu.title;
            if campaign::step_pick(&mut commands, &sfx, &mut pick, items, &asked) {
                // (with START alone there nothing moves, and the title isn't laid out again)
                if pick != menu.title {
                    menu.title = pick;
                }
            } else if asked.select && menu.title == 1 {
                demos::open(&mut menu);
                play(&mut commands, &sfx, SND_SELECT);
            } else if asked.select {
                menu.screen = Screen::Main;
                play(&mut commands, &sfx, SND_SELECT);
                play(&mut commands, &sfx, SND_OPEN);
            } else if asked.back {
                exit.write(AppExit::Success);
            }
        }
        Screen::Main => {
            let mut pick = menu.main;
            if campaign::step_pick(&mut commands, &sfx, &mut pick, MAIN.len(), &asked) {
                menu.main = pick;
            } else if asked.select && MAIN[menu.main].0 == Say::Game(S_CREDITS) {
                play(&mut commands, &sfx, SND_SELECT);
                start_credits(&mut commands);
            } else if asked.select && MAIN[menu.main].0 == EDITOR {
                // the map editor's menu, on its first entry (#309, play_editor_menu.rs); its title types
                // in with campaign::animate's clicks
                editor_menu::open(&mut menu);
                play(&mut commands, &sfx, SND_SELECT);
            } else if asked.select && MAIN[menu.main].0 == Say::Game(S_CAMPAIGN) {
                // the campaign path (play_campaign_menus.rs)
                // (no open sound: the title's letters click as they type, campaign::animate)
                let (screen, p) = campaign::open();
                menu.screen = screen;
                menu.path = p;
                play(&mut commands, &sfx, SND_SELECT);
            } else if asked.select && MAIN[menu.main].0 == MULTIPLAYER {
                // the submenu of the two deathmatch modes, on its first (play_multiplayer_menu.rs);
                // its title types in with campaign::animate's clicks
                multiplayer::open(&mut menu);
                play(&mut commands, &sfx, SND_SELECT);
            } else if asked.select && MAIN[menu.main].0 == OPTIONS {
                // the settings (#507, play_settings_menu.rs), with the select sound; the title's
                // letters click as they type (campaign::animate)
                menu.options = options::open(opts.clocks(), menu_clock(&time), None);
                menu.screen = Screen::Options;
                play(&mut commands, &sfx, SND_SELECT);
            } else if asked.select {
                // (an entry without a screen: none since OPTIONS has one)
                play(&mut commands, &sfx, SND_ERROR);
            } else if asked.back {
                menu.screen = Screen::Title;
                menu.title = 0;
            }
        }
        Screen::Multiplayer => multiplayer::input(&mut commands, &mut menu, &asked, &sfx),
        Screen::MatchType => {
            // (HOST SESSION opens SELECT PROFILE on the profile in force: #788)
            let (keep, _) = opts.profiles();
            multiplayer::panel_input(&mut commands, &mut menu, &asked, &sfx, &assets, path.cm(), &keep.profiles)
        }
        Screen::Bots => multiplayer::bots_input(&mut commands, &mut menu, &asked, &sfx, path.cm()),
        Screen::Setup => multiplayer::setup_input(&mut commands, &mut menu, &asked, &sfx, &assets, menu_clock(&time), &locked),
        Screen::Teams => {
            // (its A's refusal goes on the status line, #740)
            let (keep, _) = opts.profiles();
            multiplayer::teams_input(&mut commands, &mut menu, &asked, &sfx, &assets, menu_clock(&time), &mut keep.console, &locked)
        }
        // (taken above, a device at a time: #787)
        Screen::Members => {}
        Screen::MembersBox => multiplayer::players_box_input(&mut commands, &mut menu, &asked, &sfx),
        Screen::Missions => missions_input(&mut commands, &mut menu, &asked, &sfx, &assets),
        Screen::Loading => {}
        Screen::Campaign(_) => campaign::input(&mut commands, &mut menu, &asked, &sfx, &mut path, &mut opts, &assets.strings, &mut next, menu_clock(&time)),
        Screen::Editor(_) => editor_menu::input(&mut commands, &mut menu, &asked, &sfx, &mut next, &editor, &assets.strings),
        Screen::Host(page) => host::input(&mut commands, &mut menu, &asked, &sfx, &assets, page, &mut path, &mut opts),
        Screen::Join(page) => join::input(&mut commands, &mut menu, &asked, &sfx, &assets, page, path.cm(), menu_clock(&time)),
        // (taken above)
        Screen::Options => {}
        Screen::Demos => {
            if let Some(d) = demos.as_deref() {
                demos::input(&mut commands, &mut menu, &asked, d, menu_clock(&time));
            }
        }
    };
    if asked.repeat {
        let kept = menu.clone();
        take(&mut menu.bypass_change_detection());
        if *menu != kept {
            menu.set_changed();
        }
    } else {
        take(&mut menu);
    }
}

/// The match's join page's devices each frame (#787), after `input` and before `build`: a quadrant whose
/// pad is gone asleep and the free quadrants lit for the devices there without one
/// (play_multiplayer_menu.rs `join_devices`: BF_MENU_PRESS's devices under the hook, else the keyboard
/// and the pads plugged in, play_menu_devices.rs `present`). The page is written only when it changes,
/// as a change makes it again: so in the frame it opens, before it is first drawn.
fn join_refresh(menu: Option<ResMut<Menu>>, pads: Query<Entity, With<Gamepad>>, presses: Res<Presses>) {
    let Some(mut menu) = menu else { return };
    if menu.screen != Screen::Members {
        return;
    }
    let pads: Vec<Entity> = pads.iter().collect();
    let hooked = (!presses.devices.is_empty()).then_some(&presses.devices[..]);
    if let Some(t) = multiplayer::join_devices(&menu.teams, &devices::present(hooked, &pads), &pads) {
        menu.teams = t;
    }
}

/// Maps the DEL key (`asked.delete`) to X on the campaign path's lists (SELECT PROFILE and
/// SELECT CAMPAIGN), where the game's X button is Delete Profile / Delete Campaign: the keyboard
/// DEL does the same as the mouse's X legend and the pad's X there. The editor's menus keep their
/// own delete (`asked.delete`), and other screens don't take it.
fn delete_as_x(profile: bool, slot: bool, asked: &mut Asked) {
    if asked.delete && (profile || slot) {
        asked.x = true;
    }
    if profile || slot {
        asked.delete = false;
    }
}

/// The menu music (stopped for the loading screen).
#[derive(Component)]
struct Music;

/// The menu's own entities: its camera, screens and music, removed when a map starts.
#[derive(Component)]
struct MenuPart;

/// The menu's lasting data: its music and the movie's frames.
#[derive(Resource)]
struct MenuMedia {
    music: Option<Handle<AudioSource>>,
    frames: Arc<Frames>,
}

/// Coming back from a map: which, so SELECT MISSION shows it; or (`main`, the end screen's Quit,
/// #226) the main menu, on CAMPAIGN (take10 at 228 s); or (`editor`, leaving the map editor
/// opened from EDITOR, #193) the main menu, on EDITOR.
#[derive(Resource, Default)]
pub struct Return {
    pub map: Option<String>,
    pub deathmatch: bool,
    pub main: bool,
    pub editor: bool,
}

/// What a map's load is for, which says where one that doesn't load goes back to (#1062, #1063:
/// `finish_loading`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum For {
    /// a match on a map SELECT MISSION lists: from the match's screens, or its restart or replay
    Match,
    /// a campaign's zone (`load_next`: a briefing's end, a Clone Squad)
    Campaign,
    /// the map editor's session (EDITOR's menu, #193, #309)
    Editor,
}

/// A campaign's zone didn't load: the menu opens again on CAMPAIGN TYPE (`open_menu`), the campaign's
/// own menu, from which it is taken up again (#1063).
#[derive(Resource)]
struct FromCampaign;

/// Whether nobody can press anything in this run's menus (`unattended`), worked out as the app is
/// built: a map that doesn't load then ends the run instead of going back to a menu (#1062).
#[derive(Resource)]
struct Unattended(bool);

/// Whether nobody is at this run's menus, `env` its environment: no BF_MENU_PRESS to press anything in them,
/// and a run made to go by itself: a test run (play_settings.rs `test_run`: a capture, a background run, a
/// test hook) or BF_SETTINGS=none, an agent's sound or input check (the two are `place`'s reasons for the
/// plain defaults), or a BF_EDITOR_ hook, which drives the map editor. A file BF_SETTINGS names is none of
/// these: a player's shortcut sets it too (the product owner's do), and there a map that doesn't load comes
/// back to the menu. (The start's own failure asks more of a run, that it may use the player's folders:
/// play_game_files.rs `screen_wanted`, #1027.)
fn unattended(env: &super::settings::Env) -> bool {
    env.get("BF_MENU_PRESS").is_none() && (super::settings::place(env).1.is_some() || super::settings::editor_hook(env))
}

/// A zone to load behind the LOADING screen as the menu opens (the mission flow's, #226: after a
/// briefing's movies, a restart): the menu opens straight onto LOADING (`open_menu`). `deathmatch`
/// is the single-character deathmatch (`Mode`), `rules` the match rules to play it by where
/// they are kept (a match's restart, #40), else the screen's own (none), and `what` whose load it is
/// (a campaign's zone or a match's restart).
#[derive(Resource)]
struct LoadNext {
    map: String,
    deathmatch: bool,
    rules: Option<crate::match_rules::Rules>,
    what: For,
}

/// The front end as a match's results screen leaves for it (#217, play_results.rs): its pages keep the
/// match's choices (the rules page, the join page's seats, the picks), as they are kept for a match's
/// restart too; with `join` it opens on the join page, the player on Select Character (Change
/// Characters), for the device that pressed it (a pad's entity, None the keyboard).
#[derive(Resource, Clone, Copy)]
pub struct Resume {
    /// Change Characters: the join page, and the pad whose Y it was
    pub join: Option<Option<Entity>>,
}

/// Load the zone in archive `map` behind the front end's LOADING screen and play it (from a
/// briefing, or from a map: its state ends first).
pub fn load_next(commands: &mut Commands, next: &mut NextState<super::AppState>, map: &str) {
    commands.insert_resource(LoadNext { map: map.to_string(), deathmatch: false, rules: None, what: For::Campaign });
    next.set(super::AppState::Menu);
}

/// The pause menu's RESTART MISSION in a match (#40; FUN_00084da0 with no campaign steps: take06's
/// black, LOADING, fade in at the spawn, no movies) and the results screen's A Replay (#217): the same
/// map again as the same kind of match (`deathmatch`: one character, else the squads) and by the same
/// `rules`, which the front end's LOADING would otherwise reset to the default's no limit. A deathmatch
/// that drew its bots draws them with the last match's seed, so it has the same ones, those left to
/// chance too (the product owner's decision of 2026-12-22; play_bots.rs `replay_draw`).
pub fn restart_match(commands: &mut Commands, next: &mut NextState<super::AppState>, map: &str, deathmatch: bool, rules: crate::match_rules::Rules) {
    // (only a match that draws bots, `begin_play`'s condition: else the next one to draw would take it)
    if crate::damage::slots() && rules.bots > 0 {
        crate::play_bots::replay_draw();
    }
    commands.insert_resource(LoadNext { map: map.to_string(), deathmatch, rules: Some(rules), what: For::Match });
    next.set(super::AppState::Menu);
}

/// The map loading on a thread (its result arrives here), which it is and what for (`For`).
#[derive(Resource)]
struct Pending {
    result: std::sync::Mutex<std::sync::mpsc::Receiver<Result<super::LoadedMap, String>>>,
    map: String,
    deathmatch: bool,
    what: For,
}

/// The words a thread panicked with, when they are text, as `panic!`'s are.
fn panic_words(panic: &(dyn std::any::Any + Send)) -> Option<String> {
    panic.downcast_ref::<&str>().map(ToString::to_string).or_else(|| panic.downcast_ref::<String>().cloned())
}

/// A thread running `work`, its answer on a channel (`testworld::poll`): a map's loading thread (`Pending`,
/// which `finish_loading` reads), and the test tools' list of skies and music banks (play_testworld.rs
/// `start_map`). One that stops on an error it didn't expect (a panic) answers with that error's words, as the
/// boot's does (`spawn_boot`, #1027), so nothing waits for a thread that has gone (#1062).
pub(super) fn answering_thread<T: Send + 'static>(work: impl FnOnce() -> Result<T, String> + Send + 'static)
                                                  -> std::sync::mpsc::Receiver<Result<T, String>> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)).unwrap_or_else(|panic| {
            let words = panic_words(panic.as_ref()).unwrap_or_else(|| "it didn't say why".into());
            Err(format!("the loading thread stopped: {words}"))
        });
        let _ = tx.send(done);
    });
    rx
}

/// Show the loading screen and load `map` on a thread (the game data, the level, its collision);
/// `finish_loading` plays it once it's there. `what` says whose load it is (`For`): the map editor's
/// session (EDITOR's menu) has the test map's data on top as `--test` loads it (play_testmap.rs
/// `load_weapon_data`: every weapon, grenade and character type its tools offer), by no match's rules,
/// and a deathmatch arena played alone, as `--edit` with BF_MAP plays one (play.rs `main`,
/// play_testworld.rs `arena`).
fn start_loading(commands: &mut Commands, menu: &mut Menu, next: &mut NextState<super::AppState>, map: &str, deathmatch: bool, what: For,
                 cm: Option<&campaign::CampaignMenus>) {
    menu.screen = Screen::Loading;
    next.set(super::AppState::Loading);
    let editor = what == For::Editor;
    // (the match screens' rules, which this match plays by: play_match.rs; a start that didn't
    // come from the front end takes the default, no limit; so does the editor's session, #309: the
    // match screens' default, a 5-minute limit and the squads, would end a squad deathmatch map
    // being built on)
    if editor {
        commands.insert_resource(crate::match_rules::Rules::default());
    } else {
        commands.insert_resource(menu.rules(cm.map_or(&[], |cm| cm.characters.as_slice())));
    }
    let name = map.to_string();
    let rx = answering_thread(move || {
        // (BF_TEST_LEVEL_FAIL: a panic on purpose, play_testworld.rs, #1062)
        super::testworld::fail_if_asked(&name);
        super::load_game().map(|mut game| {
            let level = super::load_map(&mut game, &name);
            if editor {
                super::testmap::load_weapon_data(&mut game);
            }
            let deathmatch = deathmatch || (editor && super::testworld::arena(&game, &name));
            super::LoadedMap { game, level, deathmatch, map: name, test: editor }
        })
    });
    commands.insert_resource(Pending { result: std::sync::Mutex::new(rx), map: map.to_string(), deathmatch, what });
}

/// BF_MENU_GO on the main menu's EDITOR (#193): the editor menu's TEST LEVEL (#309,
/// play_editor_menu.rs `test_level`), the LOADING screen and the map editor's test map (the flat
/// floor, as `--edit` opens it) loading behind it; `finish_loading` opens the editor on it
/// (play_editor.rs `open_from_menu`).
fn start_editor(commands: &mut Commands, menu: &mut Menu, next: &mut NextState<super::AppState>) {
    editor_menu::test_level(commands, menu, next);
}

/// What the boot's thread says (`boot_thread`), in turn.
enum BootSays {
    /// where it looked for the game's files, and the boot screen's blocks from the default.xbe beside them
    Looked(Looked),
    /// the game data (and the menu's, and the opening movies) read, or what stopped it (no files, or files
    /// that didn't read: play_game_files.rs, #762) with the folder an import writes into
    /// (`import::offered`, which reads folders too)
    Read(Result<Booted, (Trouble, Option<PathBuf>)>),
    /// no message of the thread's: it stopped before the answer it owed, with an error in these words
    /// (#1027: `hear` says so when the channel has closed)
    Stopped(String),
}

/// The thread's look for the game's files (`boot_thread`'s first word).
struct Looked {
    /// the folder of the copy found (the one its data folder is in), None when there is none
    present: Option<PathBuf>,
    /// default.xbe beside the data folder, found or not
    xbe: PathBuf,
    /// the boot screen's block at each of the pulse's frames (None: no file, or no pictures in it)
    blocks: Option<Vec<Vec<u8>>>,
}

/// Starting up: the boot's thread under way, and what it has said so far.
#[derive(Resource)]
struct Booting {
    /// what it says (`BootSays`), as it says it
    says: std::sync::Mutex<std::sync::mpsc::Receiver<BootSays>>,
    /// when it started
    since: std::time::Instant,
    /// its look's answer once there is one (`Looked::present`)
    found: Option<Option<PathBuf>>,
    /// what the boot screen says while the look takes long (`waiting`)
    words: Option<Entity>,
    /// `boot_thread`'s `load`: the thread owes a `Read` after its `Looked`
    load: bool,
    /// the words of the error the thread stopped with, kept before its channel closes (`spawn_boot`)
    why: Arc<std::sync::Mutex<Option<String>>>,
}

/// An image named first on the command line (an .iso dropped on the exe, play_import.rs `named`,
/// #763): `finish_boot` puts the first-run setup up with it (play_setup.rs, #801) once the boot's thread
/// has looked for the files, and before the boot reads anything.
#[derive(Resource)]
struct ImportFirst(std::path::PathBuf);

struct Booted {
    menu: MenuData,
    movies: Vec<Clip>,
    /// the campaign's movie lists (play_briefing.rs)
    briefing: super::briefing::BriefingData,
    /// the font records' atlases (play_fonts.rs)
    fonts: super::fonts::FontData,
    /// the DNA unlocks' defaults, common's (play_unlocks.rs `install`)
    unlocks: Result<GameFlags, String>,
}

/// How long `start_boot` waits for its thread's look before the window goes on without it (#872;
/// Reloaded's own): a local folder answers in milliseconds, so the boot screen's pictures are up in the
/// first frame as before, and an unreachable network folder, which answers after some 21 s, holds the
/// window no longer than this.
const LOOK_WAIT: std::time::Duration = std::time::Duration::from_millis(250);
/// How long the look is out before the boot screen says what it waits for (#872; Reloaded's own).
const LOOK_WORDS_AFTER: std::time::Duration = std::time::Duration::from_secs(1);

/// An opening movie: its frames and its sound.
struct Clip {
    frames: Frames,
    audio: Option<Vec<u8>>,
    /// its sound's own volume (the opening movies and credits 1.0; a demo video's
    /// FullScreenVolume from cdx.inx)
    volume: f32,
}

/// What the boot and the opening movies put up (gone as the menu opens), and the boot screen
/// itself (gone as the data is in).
#[derive(Component)]
struct BootPart;
#[derive(Resource)]
struct BootScreen(Entity);

/// The boot screen's pulse (#381, docs/menu.md "Starting up"): FUN_00068290's counter
/// (bf/boot_screen.rs `Pulse`) and the calls the game's loader makes to it, on the app's clock;
/// the block it draws at each frame and the node that shows it.
#[derive(Resource)]
struct BootPulse {
    /// FUN_00068290's frame and ms
    pulse: Pulse,
    /// the app's time since the boot screen went up
    clock: std::time::Duration,
    /// when the next call is due, in ms of `clock`
    next: u64,
    /// the block at frames 0 to 7 (`boot_screen::block`)
    frames: Vec<Handle<Image>>,
    /// the node that shows it at `boot_screen::AT[0]`, hidden till the first step
    picture: Entity,
}

/// The data is in: the boot screen goes, and the movies still to play start.
#[derive(Resource)]
struct BootDone;
#[derive(Resource, Default)]
struct Opening(std::collections::VecDeque<Clip>);

/// The opening movies, in order (data/movies/*.bik, converted: see docs/menu.md), and their rate.
/// Each is skipped on its own (any key, click or button), as in a capture.
const OPENING: [&str; 3] = ["MGS_Logo_Final", "DA_Logo_Final1", "Intro_Montage"];
const OPENING_FPS: f32 = 30.0;

/// Whether to play the opening movies: not with BF_NO_INTRO or BF_MOVIES (a briefing's list
/// plays instead), nor under the menu's screenshot and press hooks (unless BF_SHOT_EARLY: they
/// then count frames from the start, to see the boot and movies).
fn intro_wanted() -> bool {
    std::env::var("BF_NO_INTRO").is_err() && std::env::var("BF_MOVIES").is_err()
        && (std::env::var("BF_SHOT_EARLY").is_ok()
            || (std::env::var("BF_MENU_SHOT").is_err() && std::env::var("BF_MENU_GO").is_err() && std::env::var("BF_MENU_PRESS").is_err()))
}

/// Start up: the boot screen straight away, and the game data, the menu's and the opening
/// movies read on a thread, which looks for them first.
fn start_boot(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    commands.insert_resource(ClearColor(Color::BLACK));
    commands.spawn((Camera2d, BootPart));
    let back = commands.spawn((Node { width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }, BootPart)).id();
    // (the movies' picture, covering the window as the menu's movie does: hidden till they play)
    let movie = commands.spawn((ImageNode::default(), Node { position_type: PositionType::Absolute, ..default() }, Visibility::Hidden,
                                ChildOf(back))).id();
    let front = commands.spawn((Node {
        position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0),
        justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default()
    }, ZIndex(1), BootPart)).id();
    let screen = commands.spawn((Node { width: Val::Px(SCREEN.x), height: Val::Px(SCREEN.y), ..default() }, ChildOf(front))).id();
    commands.insert_resource(Ui { screen, movie });
    let boot = commands.spawn((Node { position_type: PositionType::Absolute, width: Val::Px(SCREEN.x), height: Val::Px(SCREEN.y), ..default() },
                               ChildOf(screen))).id();
    commands.insert_resource(BootScreen(boot));
    // (an image named on the command line goes to the first-run setup first, #763, #801, once the thread has
    // looked for the files, which its first page names: `finish_boot`)
    let named = super::import::named();
    let mut booting = boot_thread(named.is_none());
    if let Some(source) = named {
        commands.insert_resource(ImportFirst(source));
    }
    // (a look at a local folder answers at once, and the boot screen goes up with its pictures in the first
    // frame, as before; one at a folder that can't be reached takes some 21 s, on the thread, while the window
    // shows: #872)
    if let Some(BootSays::Looked(looked)) = booting.says.get_mut().ok().and_then(|says| says.recv_timeout(LOOK_WAIT).ok()) {
        booting.found = Some(looked.present.clone());
        boot_pictures(&mut commands, &mut images, boot, &looked);
    }
    commands.insert_resource(booting);
}

/// The boot screen's pictures put up on `boot` from the thread's look (#381): default.xbe's own, the block
/// drawn at each of the pulse's eight frames, 1:1 on the 640 x 480 screen; without the file, or its
/// pictures, the screen stays black.
fn boot_pictures(commands: &mut Commands, images: &mut Assets<Image>, boot: Entity, looked: &Looked) {
    let Some(blocks) = &looked.blocks else {
        eprintln!("menu: no boot screen: {} isn't there or has no boot pictures (see docs/menu.md)", game_dir::shown(&looked.xbe));
        return;
    };
    let (w, h) = boot_screen::BLOCK;
    let frames: Vec<Handle<Image>> = blocks.iter().map(|block| {
        let mut image = Image::new(Extent3d { width: w, height: h, depth_or_array_layers: 1 }, TextureDimension::D2, block.clone(),
                                   TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::default());
        image.sampler = ImageSampler::nearest();
        images.add(image)
    }).collect();
    let (x, y) = boot_screen::AT[0];
    let picture = commands.spawn((ImageNode::new(frames[0].clone()), Node {
        position_type: PositionType::Absolute, left: Val::Px(x as f32), top: Val::Px(y as f32),
        width: Val::Px(w as f32), height: Val::Px(h as f32), ..default()
    }, Visibility::Hidden, ChildOf(boot))).id();
    commands.insert_resource(BootPulse { pulse: Pulse::default(), clock: std::time::Duration::ZERO, next: 0, frames, picture });
}

/// The boot's thread, started (`start_boot`; again once an import has put the files in, or for Look again,
/// `finish_boot`): the lookup, said at once with the boot screen's pictures (`Looked`), then, with `load`, the
/// game data, the menu's, the DNA unlocks' defaults and the opening movies read (`Read`). All of it off the
/// window's thread, since a game folder on a network share that can't be reached holds each look some 21 s
/// (#872, #873). With nobody listening (a look not waited for), it stops.
fn boot_thread(load: bool) -> Booting {
    spawn_boot(load, move |tx| {
        super::setup::fail_if_asked("boot-look");
        let found = game_dir::find();
        let data = found.as_ref().map_or_else(|missing| missing.expected.clone(), Clone::clone);
        // (the boot screen's pictures: default.xbe's own, beside the data folder as on the disc, #381)
        let xbe = data.join("..").join("default.xbe");
        let blocks = std::fs::read(&xbe).ok().and_then(|file| boot_screen::pictures(&file, boot_screen::ENGLISH))
            .map(|pictures| (0..boot_screen::FRAMES).map(|frame| boot_screen::block(&pictures, frame)).collect());
        let present = found.is_ok().then(|| data.parent().map_or_else(|| data.clone(), Path::to_path_buf));
        if tx.send(BootSays::Looked(Looked { present, xbe, blocks })).is_err() {
            // (Look again given up before the folder answered: play_setup.rs `abandon_look`, #873)
            println!("menu: the look for the game's files answered after it was given up: not used");
            return;
        }
        if !load {
            return;
        }
        super::setup::fail_if_asked("boot-read");
        // (a player's run, whose check `main` left to this look: play_game_files.rs `check`)
        if let Ok(dir) = &found {
            if super::game_files::screen_wanted(true) {
                super::game_files::say_gaps(dir);
            }
        }
        // (no data folder, or one that didn't read: what `booted` says, #762)
        let booted = found.map_err(Trouble::Missing).and_then(|dir| Game::load(&dir).map(|mut game| {
            let menu = gather(&mut game, &dir);
            let briefing = super::briefing::gather(&mut game);
            let fonts = super::fonts::gather(&mut game);
            let movies = if intro_wanted() {
                OPENING.iter().filter_map(|&name| {
                    let frames = movie_frames(name);
                    if frames.is_empty() {
                        eprintln!("menu: no frames of movies/{name} in game\\converted or decompiled (see docs/menu.md)");
                        return None;
                    }
                    Some(Clip { frames: Frames::Held(frames), audio: converted(&format!("movies/{name}/audio.wav")).and_then(|p| std::fs::read(p).ok()), volume: 1.0 })
                }).collect()
            } else {
                vec![]
            };
            Booted { menu, movies, briefing, fonts, unlocks: super::saves::SaveDefaults::unlocks(&dir) }
        }).map_err(|error| Trouble::Unreadable { data: dir, error }));
        let _ = tx.send(BootSays::Read(booted.map_err(|trouble| (trouble, super::import::offered()))));
    })
}

/// `boot_thread`'s thread, running `work` with the channel it answers on. The words of an error it stops
/// with (a panic) are kept before the channel closes, for `hear` to say once it finds it closed (#1027: the
/// window's thread took a thread that had stopped for one with nothing to say yet, and the boot screen
/// stayed up for good).
fn spawn_boot(load: bool, work: impl FnOnce(&std::sync::mpsc::Sender<BootSays>) + Send + 'static) -> Booting {
    let (tx, rx) = std::sync::mpsc::channel();
    let why = Arc::new(std::sync::Mutex::new(None));
    let kept = why.clone();
    std::thread::spawn(move || {
        if let Err(panic) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| work(&tx))) {
            *kept.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = panic_words(panic.as_ref());
        }
        // (the channel closes only now, with the words in place)
        drop(tx);
    });
    Booting { says: std::sync::Mutex::new(rx), since: std::time::Instant::now(), found: None, words: None, load, why }
}

/// The boot each frame: what its thread has said, its look (`heard_look`) then what it read (`booted`).
/// Nothing is read on this thread, so the window keeps drawing and taking input while a look takes long
/// (#872, #873). While the first-run setup is up (#801, play_setup.rs) it runs here too (its input and the
/// drops read each frame: `wait`), and once its copy is in and the player presses Play (#763's import, its
/// front the setup's), the boot runs again behind it (`Screen::Boot`); the setup goes once it has read the
/// files (`take_down`). An image named on the command line (`ImportFirst`) puts the setup up with it before
/// the boot reads anything. A BF_MISSING_SHOT run whose files read has no setup to save, and exits with 1
/// (`files_read`).
fn finish_boot(world: &mut World) {
    // (an image named first: the setup with it, once the thread has looked for the files, which its first
    // page names)
    if world.contains_resource::<ImportFirst>() {
        match hear(world) {
            Some(BootSays::Looked(looked)) => heard_look(world, looked),
            Some(BootSays::Stopped(why)) => {
                stopped(world, &why);
                return;
            }
            _ => {}
        }
        let Some(present) = world.get_resource::<Booting>().and_then(|b| b.found.clone()) else {
            waiting(world);
            return;
        };
        let Some(ImportFirst(source)) = world.remove_resource::<ImportFirst>() else { return };
        world.remove_resource::<Booting>();
        drop_boot_screen(world);
        let screen = world.resource::<Ui>().screen;
        super::game_files::import_first(world, screen, source, present);
        return;
    }
    use super::game_files::Screen as Files;
    match super::game_files::wait(world) {
        // (up, and no boot asked for: a Look again given up for Next or a drop, its thread's answer not waited
        // for, so that it can't undo what was chosen since, #873)
        Files::Up => {
            world.remove_resource::<Booting>();
            return;
        }
        // (`Start`: the image named first didn't import and the files are there, the screen gone)
        Files::Boot | Files::Start => {
            world.insert_resource(boot_thread(true));
            return;
        }
        Files::Off | Files::Booting => {}
    }
    while let Some(said) = hear(world) {
        match said {
            BootSays::Looked(looked) => heard_look(world, looked),
            BootSays::Read(read) => {
                world.remove_resource::<Booting>();
                booted(world, read);
                return;
            }
            BootSays::Stopped(why) => {
                stopped(world, &why);
                return;
            }
        }
    }
    waiting(world);
}

/// What the boot's thread has said next, if it has, or `Stopped` once it has ended without the answer it
/// owed (#1027). A look alone (`load` false) owes its `Looked` and no more.
fn hear(world: &World) -> Option<BootSays> {
    let booting = world.get_resource::<Booting>()?;
    let heard = booting.says.lock().ok()?.try_recv();
    match heard {
        Ok(said) => Some(said),
        Err(std::sync::mpsc::TryRecvError::Disconnected) if booting.load || booting.found.is_none() => {
            let why = booting.why.lock().ok().and_then(|mut why| why.take());
            Some(BootSays::Stopped(why.unwrap_or_else(|| "it ended without saying why".into())))
        }
        Err(_) => None,
    }
}

/// The boot's thread has stopped without its answer (#1027): the boot screen goes, and the setup's page that
/// says what went wrong, with Quit, comes up in its place (play_game_files.rs `stopped`).
fn stopped(world: &mut World, why: &str) {
    world.remove_resource::<Booting>();
    world.remove_resource::<ImportFirst>();
    drop_boot_screen(world);
    let screen = world.resource::<Ui>().screen;
    super::game_files::stopped(world, screen, why);
}

/// The thread's look has answered: the words that said it was looking gone, and the boot screen's pictures
/// up if the screen is still there (`start_boot` had them when the look was quick).
fn heard_look(world: &mut World, looked: Looked) {
    let words = world.get_resource_mut::<Booting>().and_then(|mut booting| {
        booting.found = Some(looked.present.clone());
        booting.words.take()
    });
    if let Some(words) = words {
        if let Ok(words) = world.get_entity_mut(words) {
            words.despawn();
        }
    }
    // (Look again's look: the setup's page goes on to "Starting the game..." when it found the files, #873)
    super::setup::looked(world, looked.present.is_some());
    if let Some(boot) = world.get_resource::<BootScreen>().map(|b| b.0) {
        world.resource_scope(|world, mut images: Mut<Assets<Image>>| boot_pictures(&mut world.commands(), &mut images, boot, &looked));
        world.flush();
    }
}

/// While the look takes long (`LOOK_WORDS_AFTER`), the boot screen says what it waits for (#872: a folder on
/// a network share that can't be reached holds it some 21 s, on a black screen without default.xbe's
/// pictures).
fn waiting(world: &mut World) {
    let Some(boot) = world.get_resource::<BootScreen>().map(|b| b.0) else { return };
    if world.get_resource::<Booting>().is_none_or(|b| b.found.is_some() || b.words.is_some() || b.since.elapsed() < LOOK_WORDS_AFTER) {
        return;
    }
    // (the folder looked in first that can take this long: BF_DATA_DIR's, else the player's copy's)
    let lookup = game_dir::Lookup::current();
    let folder = lookup.hook.clone().or_else(|| lookup.home());
    let words = super::setup_look::waiting_words(world, boot, folder.as_deref());
    if let Some(mut booting) = world.get_resource_mut::<Booting>() {
        booting.words = Some(words);
    }
}

/// The boot's read is in: the menu's installed, the DNA unlocks over their defaults (play_unlocks.rs
/// `install`), and the boot screen goes (`leave_boot`). Or it isn't (#762, play_game_files.rs): a run with
/// no screen for a player (`screen_wanted`: a test run, BF_SETTINGS set, a BF_EDITOR_ hook) says so and
/// exits with 1, a player's gets the first-run setup (#801, play_setup.rs) in the boot screen's place.
fn booted(world: &mut World, read: Result<Booted, (Trouble, Option<PathBuf>)>) {
    let booted = match read {
        Ok(booted) => booted,
        Err((trouble, offered)) => {
            if !super::game_files::screen_wanted(true) {
                super::game_files::fail(&trouble);
            }
            drop_boot_screen(world);
            let screen = world.resource::<Ui>().screen;
            super::game_files::show(world, screen, &trouble, offered.as_deref());
            return;
        }
    };
    // (BF_MISSING_SHOT with files that read: no screen to save, so it says so and exits, #762's review;
    // the import's screen, if there was one, goes as the menu comes in)
    super::game_files::files_read(world);
    super::game_files::take_down(world);
    super::unlocks::install(world, booted.unlocks);
    install(world, booted.menu);
    super::briefing::install(world, booted.briefing);
    super::fonts::install(world, booted.fonts);
    world.insert_resource(Opening(booted.movies.into()));
    world.insert_resource(BootDone);
}

/// OPTIONS' Game Folder (#801, `FolderSetup`): asked for, the OPTIONS screen taken off the front end's
/// screen and the first-run setup put up there (play_setup.rs `open_change`: the game's files copied from
/// the disc into another folder); up, its frame (play_setup.rs `run`, with the keys, the pads, the mouse and
/// the drops); once it says it is done (`Screen::Off`: "Back to OPTIONS", or Back from its first page), it
/// goes, the menu's clear colour comes back, and so does the OPTIONS screen, on the row it was on (`build`).
fn change_folder(world: &mut World) {
    let Some(state) = world.get_resource::<Menu>().map(|m| m.folder) else { return };
    match state {
        FolderSetup::Off => {}
        FolderSetup::Asked => {
            let screen = world.resource::<Ui>().screen;
            let clear = world.get_resource::<ClearColor>().map_or(Color::BLACK, |c| c.0);
            world.entity_mut(screen).despawn_related::<Children>();
            let up = super::setup::open_change(world, screen);
            world.resource_mut::<Menu>().folder = if up { FolderSetup::Up(clear) } else { FolderSetup::Off };
        }
        FolderSetup::Up(clear) => {
            if super::setup::run(world) == super::game_files::Screen::Off {
                super::setup::close(world);
                world.insert_resource(ClearColor(clear));
                world.resource_mut::<Menu>().folder = FolderSetup::Off;
            }
        }
    }
}

/// The boot screen taken off, for the first-run setup in its place (#762, #763, #801).
fn drop_boot_screen(world: &mut World) {
    world.remove_resource::<BootPulse>();
    if let Some(Ok(boot)) = world.remove_resource::<BootScreen>().map(|b| world.get_entity_mut(b.0)) {
        boot.despawn();
    }
}

/// The boot screen's pulse (#381): FUN_00068290 called as the game's loader calls it while it waits
/// on a file read, every `boot_screen::POLL_MS` of the app's time (Reloaded reads the data on a
/// thread, which calls nothing back, so the calls are made here); at a step the block at the new
/// frame is shown. Nothing is drawn before the first step: 200 ms of black, then frame 1, a step
/// each 200 ms. The console's stalls (its loader not calling back for a while, the frame held)
/// aren't made: they are its loading's pace, not a rule.
fn pulse_emblem(time: Res<Time>, boot: Option<ResMut<BootPulse>>, mut pictures: Query<(&mut ImageNode, &mut Visibility)>) {
    let Some(mut boot) = boot else { return };
    let boot = &mut *boot;
    boot.clock += time.delta();
    let now = boot.clock.as_millis() as u64;
    let mut drawn = None;
    while boot.next <= now {
        // (the call's GetTickCount: ms that wrap as the console's do, which the counter allows for)
        if boot.pulse.call(boot.next as u32) {
            drawn = Some(boot.pulse.frame);
        }
        boot.next += boot_screen::POLL_MS as u64;
    }
    if let (Some(frame), Ok((mut image, mut shown))) = (drawn, pictures.get_mut(boot.picture)) {
        image.image = boot.frames[frame as usize].clone();
        *shown = Visibility::Inherited;
    }
}

/// The data is in (`BootDone`): the boot screen goes at once, with no fade (FUN_00068340 clears the
/// callback after the engine init and the game session's init, 0x684c5, and the screen holds its
/// last picture until the first movie's), and the opening movies play (or the menu opens).
fn leave_boot(mut commands: Commands, done: Option<Res<BootDone>>,
              screen: Option<Res<BootScreen>>, mut opening: ResMut<Opening>, mut next: ResMut<NextState<super::AppState>>,
              mut images: ResMut<Assets<Image>>, mut sources: ResMut<Assets<AudioSource>>, ui: Res<Ui>) {
    if done.is_none() {
        return;
    }
    commands.remove_resource::<BootDone>();
    commands.remove_resource::<BootPulse>();
    if let Some(s) = screen {
        commands.entity(s.0).despawn();
        commands.remove_resource::<BootScreen>();
    }
    // test hook BF_MOVIES: a briefing's list instead of the opening movies and the menu
    if let Some(r) = super::briefing::requested() {
        super::briefing::start(&mut commands, &mut next, r.mission, r.zone, r.list, r.then);
        return;
    }
    let playing = next_movie(&mut commands, &mut opening, &mut images, &mut sources, &ui, "opening movie sound");
    next.set(if playing { super::AppState::Intro } else { super::AppState::Menu });
}

/// Play the next opening movie with its sound (the last one's sound stops); false if none is left.
/// `what` names the sound in `BF_SOUND_LOG` ("opening movie sound", or the credits').
fn next_movie(commands: &mut Commands, opening: &mut Opening, images: &mut Assets<Image>, sources: &mut Assets<AudioSource>, ui: &Ui, what: &str) -> bool {
    let Some(clip) = opening.0.pop_front() else { return false };
    let Clip { frames, audio, volume } = clip;
    let Some(first) = frames.image(0) else { return false };
    let image = images.add(first);
    commands.entity(ui.movie).insert((ImageNode::new(image.clone()), Visibility::Inherited));
    if let Some(a) = audio {
        let sound = sources.add(AudioSource { bytes: Arc::from(a.into_boxed_slice()) });
        if sound_started(&format!("{what} [{}]", sound_classes::describe_now(SoundClass::Movie, volume))) {
            // (a movie's sound: under Master alone, #508)
            commands.spawn((AudioPlayer::new(sound), PlaybackSettings::DESPAWN, Voice::new(SoundClass::Movie, volume), BootPart, OpeningSound));
        }
    }
    commands.insert_resource(Movie { frames: Arc::new(frames), clock: 0.0, shown: 0, image, fps: OPENING_FPS, looping: false });
    true
}

#[derive(Component)]
struct OpeningSound;

/// A movie ends at its last frame, or at any key, click or button: the next plays, or the menu opens.
fn end_intro(mut commands: Commands, keys: Res<ButtonInput<KeyCode>>, mouse: Res<ButtonInput<MouseButton>>, pads: Query<&Gamepad>,
             movie: Option<Res<Movie>>, mut opening: ResMut<Opening>, mut next: ResMut<NextState<super::AppState>>,
             mut images: ResMut<Assets<Image>>, mut sources: ResMut<Assets<AudioSource>>, ui: Res<Ui>,
             sounds: Query<Entity, With<OpeningSound>>) {
    let skip = keys.get_just_pressed().next().is_some() || mouse.get_just_pressed().next().is_some()
        || pads.iter().any(|p| p.digital().get_just_pressed().next().is_some());
    let done = movie.is_none_or(|m| m.clock * m.fps >= m.frames.len() as f32);
    if !(skip || done) {
        return;
    }
    for e in &sounds {
        commands.entity(e).despawn();
    }
    if !next_movie(&mut commands, &mut opening, &mut images, &mut sources, &ui, "opening movie sound") {
        next.set(super::AppState::Menu);
    }
}

/// The main menu's CREDITS (its words' string) and the movie it plays (data/movies/credits.bik,
/// converted: see docs/menu.md).
const S_CREDITS: u32 = 0xE94A_3EF6;
const CREDITS: &str = "credits";

/// CREDITS was selected (the movie starts this frame), and the menu to come back to after it.
#[derive(Resource)]
struct CreditsAsked;
#[derive(Resource)]
struct FromCredits;
/// A Game Demos launcher video was playing: the menu opens again on the launcher (play_demos.rs).
#[derive(Resource)]
struct FromDemos;

/// CREDITS: the movie starts (finish_credits, after the input).
fn start_credits(commands: &mut Commands) {
    commands.insert_resource(CreditsAsked);
}

/// CREDITS: the menu goes and the credits play as the opening movies do (their frames read from
/// disk as they're shown; any key, click or button stops them), then the menu opens again on
/// CREDITS.
#[allow(clippy::too_many_arguments)]
fn finish_credits(mut commands: Commands, asked: Option<Res<CreditsAsked>>, parts: Query<Entity, With<MenuPart>>,
                  mut opening: ResMut<Opening>, mut next: ResMut<NextState<super::AppState>>, mut images: ResMut<Assets<Image>>,
                  mut sources: ResMut<Assets<AudioSource>>) {
    if asked.is_none() {
        return;
    }
    commands.remove_resource::<CreditsAsked>();
    let files = movie_files(CREDITS);
    let clip = (!files.is_empty()).then(|| Clip {
        frames: Frames::Files(files), audio: converted(&format!("movies/{CREDITS}/audio.wav")).and_then(|p| std::fs::read(p).ok()), volume: 1.0,
    });
    for e in &parts {
        commands.entity(e).despawn();
    }
    commands.remove_resource::<Movie>();
    commands.insert_resource(FromCredits);
    commands.spawn((Camera2d, BootPart));
    let back = commands.spawn((Node { width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }, BootPart)).id();
    let movie = commands.spawn((ImageNode::default(), Node { position_type: PositionType::Absolute, ..default() }, Visibility::Hidden,
                                ChildOf(back))).id();
    let ui = Ui { screen: movie, movie };
    match clip {
        Some(clip) => {
            opening.0.push_back(clip);
            next_movie(&mut commands, &mut opening, &mut images, &mut sources, &ui, "credits movie sound");
        }
        // (none: the menu opens again straight away)
        None => eprintln!("menu: no frames of movies/{CREDITS} in game\\converted or decompiled (see docs/menu.md)"),
    }
    commands.insert_resource(ui);
    next.set(super::AppState::Intro);
}

/// The menu opens: what the boot and the movies put up goes (their sound with it).
fn close_boot(mut commands: Commands, parts: Query<Entity, With<BootPart>>) {
    for e in &parts {
        commands.entity(e).despawn();
    }
    commands.remove_resource::<BootScreen>();
    commands.remove_resource::<BootPulse>();
}

/// The map has loaded: play it, or (EDITOR) open the map editor on it. One that couldn't goes back to
/// its mode's menu: SELECT MISSION on the map, CAMPAIGN TYPE (a campaign's zone) or EDITOR's menu.
///
/// The answer is taken only once `Loading` is the state. One that is there in the frame the load was
/// asked for (the game's folder gone, #1063) would ask for the menu before `Loading` was entered: Menu
/// to Menu, an identity transition, which runs no `OnEnter` (Bevy 0.16), so `open_menu` never drew the
/// menu again and LOADING stayed up for good. A thread that stopped with no answer is an error too
/// (#1062). A run with nobody at its menus (`Unattended`) ends with 1 in place of the menu.
fn finish_loading(mut commands: Commands, pending: Option<Res<Pending>>, state: Res<State<super::AppState>>,
                  mut next: ResMut<NextState<super::AppState>>, mut mode: ResMut<NextState<super::editor::EditorMode>>,
                  rules: Option<Res<crate::match_rules::Rules>>, unattended: Option<Res<Unattended>>, mut exit: EventWriter<AppExit>) {
    let Some(pending) = pending else { return };
    if *state.get() != super::AppState::Loading {
        return;
    }
    let Some(got) = super::testworld::poll(&pending.result) else { return };
    commands.remove_resource::<Pending>();
    match got {
        Ok(map) => {
            if pending.what == For::Editor {
                super::editor::open_from_menu(&mut commands, &mut mode);
            }
            let rules = rules.as_deref().copied().unwrap_or_default();
            super::begin_play(&mut commands, map, rules);
            next.set(super::AppState::Playing);
        }
        Err(e) => {
            eprintln!("menu: couldn't load {}: {e}", pending.map);
            // (a restart or a replay that didn't load: the next match draws its own bots, #217)
            crate::play_bots::forget_replay();
            if unattended.is_some_and(|u| u.0) {
                eprintln!("menu: nobody is at this run's menus (no BF_MENU_PRESS; a test run, BF_SETTINGS=none or a BF_EDITOR_ hook): it ends here");
                exit.write(AppExit::error());
                return;
            }
            if pending.what == For::Campaign {
                commands.insert_resource(FromCampaign);
            } else {
                let editor = pending.what == For::Editor;
                let map = (!editor).then(|| pending.map.clone());
                commands.insert_resource(Return { map, deathmatch: pending.deathmatch, main: false, editor });
            }
            next.set(super::AppState::Menu);
        }
    }
}

/// Open the menu: its camera, the movie behind, the 640 x 480 screen in front, the music; the
/// title, or (back from a map) that map's SELECT MISSION, or the main menu, or (`FromCampaign`)
/// CAMPAIGN TYPE; or, a zone to load (`LoadNext`), the LOADING screen at once, with no music.
#[allow(clippy::too_many_arguments)]
fn open_menu(mut commands: Commands, mut images: ResMut<Assets<Image>>, media: Res<MenuMedia>, assets: Res<Assets2>,
             ret: Option<Res<Return>>, credits: Option<Res<FromCredits>>, load: Option<Res<LoadNext>>, mut next: ResMut<NextState<super::AppState>>,
             old: Option<Res<Menu>>, from_demos: Option<Res<FromDemos>>, cm: Option<Res<campaign::CampaignMenus>>, resume: Option<Res<Resume>>,
             from_campaign: Option<Res<FromCampaign>>) {
    commands.insert_resource(ClearColor(Color::BLACK));
    commands.remove_resource::<Resume>();
    let from_demos = from_demos.is_some();
    // (an editor menu's choice not made, its session not having started: play_editor_menu.rs `Then`)
    commands.remove_resource::<editor_menu::Then>();
    // (a front end that is the way to a zone, `LoadNext`, goes straight on into LOADING and the map)
    if load.is_none() && std::env::var("BF_CAPTURE").is_ok() && std::env::var("BF_MENU_PRESS").is_err() {
        commands.insert_resource(CaptureEnd(0));
    }
    if !from_demos {
        if let (Some(m), None) = (&media.music, &load) {
            if sound_started(&format!("menu music [{}]", sound_classes::describe_now(SoundClass::Music, MUSIC_OWN_VOLUME))) {
                // (the music player plays the default block: the voice is class 1, under Music, FUN_00103250)
                commands.spawn((AudioPlayer::new(m.clone()), PlaybackSettings::LOOP, Voice::new(SoundClass::Music, MUSIC_OWN_VOLUME), Music, MenuPart));
            }
        }
    }
    let first = media.frames.image(0).unwrap_or_else(no_movie);
    let movie_image = images.add(first);
    commands.spawn((Camera2d, MenuPart));
    let back = commands.spawn((Node { width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }, MenuPart)).id();
    let movie = commands.spawn((ImageNode::new(movie_image.clone()), Node { position_type: PositionType::Absolute, ..default() },
                                ChildOf(back))).id();
    let front = commands.spawn((Node {
        position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0),
        justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default()
    }, ZIndex(1), MenuPart)).id();
    let screen = commands.spawn((Node { width: Val::Px(SCREEN.x), height: Val::Px(SCREEN.y), ..default() }, ChildOf(front))).id();
    commands.insert_resource(Ui { screen, movie });
    commands.insert_resource(Movie { frames: media.frames.clone(), clock: 0.0, shown: 0, image: movie_image, fps: MOVIE_FPS, looping: true });
    // (the main menu opens on its first entry, CAMPAIGN: take01 at 2 s)
    let mut menu = Menu { screen: Screen::Title, main: 0, kind: LEVEL_SQUAD_DEATHMATCH, pick: HashMap::new(), ..default() };
    if let Some(old) = old.as_deref() {
        // (the BOTS page's rows are kept until changed or Reloaded quits: the product owner's decision of
        // 2026-12-20 on #809)
        menu.bot_page.rows = old.bot_page.rows;
        // (and so are the rules page's limits and BOTS' count, on every way back, one record for both
        // modes, until Reloaded quits: #883. Reloaded's own rule, the product owner's of 2026-12-20 and
        // 2026-12-22: the game doesn't keep them, as each open of a rules page writes NO LIMIT and 5:00
        // back into its match rules (the fills FUN_000efe40 / FUN_000eff50, through the change handlers
        // FUN_000efcd0 at 0xefd28 and FUN_000efd40 at 0xefd98). Nothing saves them: a run's first menu
        // has the defaults)
        menu.setup = old.setup;
        // (a match's results screen and its restarts keep the match's other choices too, #217: the game's
        // session keeps them)
        if resume.is_some() || load.as_deref().is_some_and(|l| l.rules.is_some()) {
            (menu.teams, menu.kind, menu.multi, menu.match_type) = (old.teams, old.kind, old.multi, old.match_type);
            menu.pick = old.pick.clone();
            menu.roster = old.roster.clone();
        }
    }
    if let Some(Return { map: Some(map), deathmatch, .. }) = ret.as_deref() {
        // back from a map: its SELECT MISSION (Back from there goes to the mode's panel, #785, then
        // the MULTIPLAYER submenu on that map's mode, then the main menu on MULTIPLAYER: #310). The
        // match screens' choices start again from their defaults (a new `Menu`), but for the rules
        // page's choices, the BOTS page's rows and a results screen's `Resume` (above). It's spent: a
        // later way into the menu that leaves nothing (a campaign's last briefing, play_briefing.rs
        // `Then::Menu`) must open on the title, not on this map's list again
        commands.remove_resource::<Return>();
        menu.screen = Screen::Missions;
        menu.kind = if *deathmatch { LEVEL_DEATHMATCH } else { LEVEL_SQUAD_DEATHMATCH };
        menu.main = multiplayer::main_entry();
        menu.multi = multiplayer::mode_of(menu.kind);
        let at = assets.maps.get(&menu.kind).and_then(|m| m.iter().position(|x| &x.file == map)).unwrap_or(0);
        menu.pick.insert(menu.kind, at);
    }
    if let Some(pad) = resume.and_then(|r| r.join) {
        // the results screen's Change Characters: the join page, on Select Character (D6b Y)
        menu.screen = Screen::Members;
        let device = pad.map_or_else(|| devices::menus_device(std::env::var("BF_MENU_PRESS").is_ok()), Device::Pad);
        menu.teams.open_join_on_character(device);
    }
    if ret.as_deref().is_some_and(|r| r.main) {
        // the end screen's Quit: the main menu, on CAMPAIGN
        commands.remove_resource::<Return>();
        menu.screen = Screen::Main;
        menu.main = 0;
    }
    if ret.as_deref().is_some_and(|r| r.editor) {
        // back from the map editor opened from EDITOR (#193): the editor's menu (#309), on the entry
        // it was opened from, the main menu's selection on EDITOR for its Back
        commands.remove_resource::<Return>();
        editor_menu::back_to(&mut menu, old.as_deref().map(|m| &m.editor));
    }
    if from_campaign.is_some() {
        // a campaign's zone that didn't load (`finish_loading`): CAMPAIGN TYPE on its first button, the
        // campaign's own menu, its B to the main menu on CAMPAIGN (#1063)
        commands.remove_resource::<FromCampaign>();
        (menu.screen, menu.path) = campaign::open();
        menu.main = 0;
    }
    if credits.is_some() {
        // back from the credits: the main menu, on CREDITS
        commands.remove_resource::<FromCredits>();
        menu.screen = Screen::Main;
        menu.main = MAIN.iter().position(|m| m.0 == Say::Game(S_CREDITS)).unwrap_or(0);
    }
    if from_demos {
        // back from a Game Demos video: the launcher again on its list, with its state
        commands.remove_resource::<FromDemos>();
        menu.screen = Screen::Demos;
        if let Some(d) = old.as_deref().map(|m| m.demos.clone()) {
            menu.demos = d;
        }
    }
    if let Some(LoadNext { map, deathmatch, rules, what }) = load.as_deref() {
        // a zone to load: LOADING at once (a match's restart keeps its rules: `start_loading`
        // puts the screen's, whose insert this one follows)
        commands.remove_resource::<LoadNext>();
        start_loading(&mut commands, &mut menu, &mut next, map, *deathmatch, *what, cm.as_deref());
        if let Some(rules) = rules {
            commands.insert_resource(*rules);
        }
    }
    commands.insert_resource(menu);
}

/// A map starts: the menu goes (its UI scale with it: the HUD lays itself out), and the profile in force's saved
/// options are in force, whatever PROFILE OPTIONS left without its A or B (#771: `Profiles::end_edit`; no way off
/// the page needs it today).
fn close_menu(mut commands: Commands, parts: Query<Entity, With<MenuPart>>, mut scale: ResMut<UiScale>,
              profiles: Option<ResMut<super::profiles::Profiles>>, settings: Option<ResMut<super::Settings>>) {
    for e in &parts {
        commands.entity(e).despawn();
    }
    scale.0 = 1.0;
    if let (Some(mut profiles), Some(mut settings)) = (profiles, settings) {
        profiles.end_edit(&mut settings);
    }
}

/// Whether a front-end sound starts: false under `BF_MUTE` (#447: the front end didn't read it, so a
/// muted agent run that reached the menus played the menu music on the PC). `BF_SOUND_LOG=1`
/// prints each one, as the in-game sound's log does (play.rs `play_sounds`), and whether it played.
fn sound_started(what: &str) -> bool {
    let muted = std::env::var("BF_MUTE").is_ok();
    if std::env::var("BF_SOUND_LOG").is_ok() {
        println!("menu sound: {what}{}", if muted { " (BF_MUTE: not played)" } else { "" });
    }
    !muted
}

#[cfg(test)]
thread_local! {
    /// The menu sounds `play` was asked for on this thread, in order, whatever `BF_MUTE` says (under it
    /// nothing spawns): the tests' view of what a press sounds (`asked_sounds`; #882's review).
    static ASKED_SOUNDS: std::cell::RefCell<Vec<u32>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// The menu sounds asked for on this thread since the last call (`ASKED_SOUNDS`).
#[cfg(test)]
fn asked_sounds() -> Vec<u32> {
    ASKED_SOUNDS.with(|asked| std::mem::take(&mut *asked.borrow_mut()))
}

/// Play a menu sound (`sound` an id in the menu's `Sfx` table) at its library entry's volume; none
/// under `BF_MUTE`. A menu voice (play_pause_menu.rs `MenuVoice`), which the pause menu's sound pause
/// lets play: the OPTIONS screen over the paused game plays its sounds through it (#514), as the
/// pause menu's own (the game's sound pause holds the voices playing as it starts, FUN_001824e0, and
/// the menus' sounds, which the session's `<global-sounds>` player 0x81200 starts after it, play).
fn play(commands: &mut Commands, sfx: &Sfx, sound: u32) {
    #[cfg(test)]
    ASKED_SOUNDS.with(|asked| asked.borrow_mut().push(sound));
    if let Some((s, volume)) = sfx.0.get(&sound) {
        if sound_started(&format!("{sound:08x} vol {volume:.2} [{}]", sound_classes::describe_now(SoundClass::Menu, *volume))) {
            commands.spawn((AudioPlayer::new(s.clone()), PlaybackSettings::DESPAWN, Voice::new(SoundClass::Menu, *volume), super::pause_menu::MenuVoice));
        }
    }
}

/// The title's line about a newer release (#770, play_update.rs `UpdateCheck::notice`): under the version
/// line, right-aligned at its corner (`VERSION_CORNER`), drawn as it is (the body font at `COPYRIGHT_CAP`,
/// `COPYRIGHT_COLOR`, outlined). Reloaded's own place and words.
#[derive(Component)]
struct UpdateNotice;

/// Puts the newer release's line on the title, or takes it away (#770): it is there while the title is up,
/// the check has named a newer release and Check for Updates is on. After `build`, which takes it with the
/// title's other nodes when it lays the title out again, so that it is back in the same frame, and before
/// `animate`: it fades in with the title's words (`Tint`), or shows at once when the answer comes later.
fn update_notice(mut commands: Commands, menu: Option<Res<Menu>>, ui: Option<Res<Ui>>, assets: Option<Res<Assets2>>,
                 check: Option<Res<super::update::UpdateCheck>>, settings: Option<Res<super::Settings>>, shown: Query<Entity, With<UpdateNotice>>) {
    let (Some(menu), Some(ui), Some(assets)) = (menu, ui, assets) else { return };
    let on = menu.screen == Screen::Title && menu.folder == FolderSetup::Off && settings.is_some_and(|s| s.check_updates);
    match (check.and_then(|c| c.notice()).filter(|_| on), shown.iter().next()) {
        (Some(words), None) => {
            let top = VERSION_CORNER.y + assets.body.height(super::release::VERSION, COPYRIGHT_CAP);
            let line = assets.body.text(&mut commands, &words, COPYRIGHT_CAP, Look::outlined(COPYRIGHT_COLOR), true,
                Node { position_type: PositionType::Absolute, right: Val::Px(SCREEN.x - VERSION_CORNER.x), top: Val::Px(top), ..default() });
            commands.entity(line).insert((UpdateNotice, ChildOf(ui.screen)));
        }
        (None, Some(line)) => commands.entity(line).despawn(),
        _ => {}
    }
}

/// Lay the current screen out again when the menu changes (and the OPTIONS screen and PROFILE
/// OPTIONS when the settings do: their rows show them; the match's join page when the unlocks do, #740).
/// SELECT PROFILE's rows and JOIN CAMPAIGN's profile name are the profiles' (#744, play_profiles.rs), and
/// SELECT PROFILE's stats panel the selected profile's saved stats (#745, play_profile_stats.rs: read here
/// as the screen opens and as the selection moves); SELECT SQUAD's and the join page's locks the unlocks'
/// (play_unlocks.rs `Unlocks::locked`), open with the character cheat (`CharacterCheat::locks`).
#[allow(clippy::too_many_arguments)]
fn build(mut commands: Commands, menu: Option<Res<Menu>>, assets: Option<Res<Assets2>>, ui: Option<Res<Ui>>, sfx: Option<Res<Sfx>>,
         time: Res<Time>, mut clock: ResMut<Clock>, mut last: Local<Option<(Screen, usize)>>,
         music: Query<Entity, With<Music>>, cm: Option<Res<campaign::CampaignMenus>>, settings: Option<Res<super::Settings>>,
         video: Option<Res<super::video::Video>>,
         // (the four grouped: `build` is at Bevy's 16-parameter limit)
         (clocks, preview_clock, unlocks, cheat): (Res<options::Clocks>, Option<Res<demos::PreviewClock>>, Option<Res<super::unlocks::Unlocks>>,
                                                   Option<Res<super::unlocks::CharacterCheat>>),
         (ed, grounds): (Option<Res<editor_menu::EditorMenus>>, Res<editor_menu::Grounds>),
         (mut saves, global, profiles, mut type_state, mut panel): (Option<ResMut<super::saves::Saves>>, Option<Res<super::saves::GlobalData>>,
                                                                   Option<Res<super::profiles::Profiles>>, Local<Option<campaign::TypeState>>,
                                                                   Option<ResMut<super::profile_stats::ProfilePanel>>),
         (mut images, demos, media, demos_music): (ResMut<Assets<Image>>, Option<Res<demos::Demos>>, Option<Res<MenuMedia>>,
                                                     Query<Entity, With<demos::Ambient>>)) {
    let (Some(menu), Some(assets), Some(ui), Some(sfx)) = (menu, assets, ui, sfx) else { return };
    // (OPTIONS' Game Folder's setup has the screen, #801: nothing is laid out under it, and the OPTIONS
    // screen comes back as it was once it closes, `change_folder`)
    if menu.folder != FolderSetup::Off {
        return;
    }
    // (the Video tab's rows and its box also show what `Video` holds: the staged choices, the countdown's seconds)
    let settings_changed = settings.as_ref().is_some_and(|s| s.is_changed()) || video.as_ref().is_some_and(|v| v.is_changed());
    let sheet = matches!(menu.screen, Screen::Options | Screen::Campaign(campaign::Step::ProfileOptions));
    // (the match's join page shows the unlocks and the character cheat as they are, #740: the game redraws
    // Select Character's locks every frame, FUN_000f2560; neither changes while the page is up, the cheat
    // only on SELECT PROFILE's A, so this is for when something does)
    let unlocked = menu.screen == Screen::Members
        && (unlocks.as_ref().is_some_and(|u| u.is_changed()) || cheat.as_ref().is_some_and(|c| c.is_changed()));
    if !menu.is_changed() && !(sheet && settings_changed) && !unlocked {
        return;
    }
    let cheat = cheat.as_deref().copied().unwrap_or_default();
    let locked = |a: u32| cheat.locks(unlocks.as_deref(), a);
    // a new screen opens (its items slide and fade in)
    let was_demos = last.is_some_and(|l| l.0 == Screen::Demos);
    let came_from = last.map(|l| l.0);
    let opened = came_from != Some(menu.screen);
    *last = Some((menu.screen, menu.main));
    clock.now = menu_clock(&time);
    if opened {
        clock.opened = clock.now;
        clock.back = stepped_back(came_from, menu.screen);
    }
    // the launcher's looping ambient bed plays while it is shown, in place of the game menu's
    // music; leaving it brings the game menu's music back. Its 4:3 screen stands on black, not
    // over the menu's background movie
    if menu.screen == Screen::Demos {
        commands.entity(ui.movie).insert(Visibility::Hidden);
        for e in &music {
            commands.entity(e).despawn();
        }
        if demos_music.is_empty() {
            if let Some(ambient) = demos.as_deref().and_then(|d| d.ambient.as_ref()) {
                if sound_started(&format!("cdx ambient [{}]", sound_classes::describe_now(SoundClass::Music, 1.0))) {
                    commands.spawn((AudioPlayer::new(ambient.clone()), PlaybackSettings::LOOP, Voice::new(SoundClass::Music, 1.0),
                                    demos::Ambient, MenuPart));
                }
            }
        }
    } else {
        commands.entity(ui.movie).insert(Visibility::Inherited);
        for e in &demos_music {
            commands.entity(e).despawn();
        }
        if was_demos && music.is_empty() {
            if let Some(m) = media.as_deref().and_then(|m| m.music.as_ref()) {
                if sound_started(&format!("menu music [{}]", sound_classes::describe_now(SoundClass::Music, MUSIC_OWN_VOLUME))) {
                    commands.spawn((AudioPlayer::new(m.clone()), PlaybackSettings::LOOP, Voice::new(SoundClass::Music, MUSIC_OWN_VOLUME), Music, MenuPart));
                }
            }
        }
    }
    commands.entity(ui.screen).despawn_related::<Children>();
    let s = |id: u32| assets.strings.get(&id).cloned().unwrap_or_default();
    let at = |x: f32, y: f32| Node { position_type: PositionType::Absolute, left: Val::Px(x), top: Val::Px(y), ..default() };
    let screen = ui.screen;
    match menu.screen {
        Screen::Campaign(campaign::Step::ProfileOptions) => {
            // (PROFILE OPTIONS is the OPTIONS screen's page: play_settings_menu.rs `PROFILE_TAB`, #744)
            if let (Some(cm), Some(settings), Some(video)) = (cm.as_deref(), settings.as_deref(), video.as_deref()) {
                options::build(&mut commands, screen, cm, &assets.strings, &menu.path.sheet(), settings, video, &clocks, options::Fit::Menu);
            }
        }
        Screen::Campaign(step) => {
            if let Some(cm) = cm.as_deref() {
                // (#743: CAMPAIGN TYPE's QUICK CAMPAIGN and RESUME LAST tests, read when the screen opens
                // and kept while its selection moves)
                let state = if step == campaign::Step::Type {
                    if opened || type_state.is_none() {
                        *type_state = Some(campaign::type_state(cm, saves.as_deref_mut(), global.as_deref(), profiles.as_deref(), &assets.strings));
                    }
                    type_state.clone().unwrap_or_default()
                } else {
                    campaign::TypeState::default()
                };
                // (#745: SELECT PROFILE's stats panel, the selected profile's read as the screen opens, by a step
                // forward or back, and as the selection moves)
                if let (campaign::Step::Profile, Some(panel)) = (step, panel.as_deref_mut()) {
                    campaign::profile_panel_select(panel, &menu.path, profiles.as_deref(), saves.as_deref_mut(), opened, clock.back);
                }
                campaign::build(&mut commands, screen, cm, &assets.strings, &sfx, step, &menu.path, profiles.as_deref(), &state, clock.now, opened,
                                panel.as_deref());
            }
        }
        Screen::Multiplayer => {
            if let Some(cm) = cm.as_deref() {
                multiplayer::build(&mut commands, screen, cm, &assets.strings, &sfx, menu.multi, clock.now, opened);
            }
        }
        Screen::MatchType => {
            if let Some(cm) = cm.as_deref() {
                multiplayer::build_panel(&mut commands, screen, cm, &assets.strings, &sfx, multiplayer::mode_of(menu.kind), menu.match_type,
                                         clock.now, opened);
            }
        }
        Screen::Bots => {
            if let Some(cm) = cm.as_deref() {
                multiplayer::build_bots(&mut commands, screen, cm, &assets.strings, &menu.bot_page, menu.setup.bots);
            }
        }
        Screen::Setup => {
            if let Some(cm) = cm.as_deref() {
                // (the selected row's echo runs from when it was selected or the page opened; a host's
                // DEATHMATCH RULES has no BOTS row, #788)
                multiplayer::build_setup(&mut commands, screen, cm, &assets.strings, &sfx, &menu.setup, multiplayer::mode_of(menu.kind),
                                         menu.host.mode.is_none(), menu.setup.since.max(clock.opened), opened);
            }
        }
        Screen::Host(page) => {
            if let Some(cm) = cm.as_deref() {
                host::build(&mut commands, screen, cm, &assets.strings, &sfx, &menu.host, page, opened);
            }
        }
        Screen::Join(page) => {
            if let Some(cm) = cm.as_deref() {
                join::build(&mut commands, screen, cm, &assets, &sfx, &menu.join, page, opened);
            }
        }
        Screen::Editor(page) => {
            if let Some(cm) = cm.as_deref() {
                editor_menu::build(&mut commands, screen, cm, &assets, &sfx, &menu.editor, page, ed.as_deref(), Some(&*grounds), clock.now, opened);
            }
        }
        Screen::Teams => {
            if let Some(cm) = cm.as_deref() {
                // (#786: drawn from its record as the rules pages are; the selected row's echo runs from
                // when it was selected or the page opened)
                multiplayer::build_teams(&mut commands, screen, cm, &assets, &menu.teams, &sfx, menu.teams.since.max(clock.opened), opened, &locked);
            }
        }
        Screen::Members => {
            if let Some(cm) = cm.as_deref() {
                multiplayer::build_join(&mut commands, screen, cm, &assets, &menu.teams, menu.kind != LEVEL_DEATHMATCH, profiles.as_deref(), &locked);
            }
        }
        Screen::MembersBox => {
            if let Some(cm) = cm.as_deref() {
                multiplayer::build_players_box(&mut commands, screen, cm, &assets.strings);
            }
        }
        Screen::Options => {
            if let (Some(cm), Some(settings), Some(video)) = (cm.as_deref(), settings.as_deref(), video.as_deref()) {
                options::build(&mut commands, screen, cm, &assets.strings, &menu.options, settings, video, &clocks, options::Fit::Menu);
            }
        }
        Screen::Title | Screen::Main => {
            let main = menu.screen == Screen::Main;
            if let Some(logo) = &assets.logo {
                let home = if main { LOGO_MAIN } else { LOGO_TITLE };
                let from = if main { LOGO_TITLE.y } else { home.y };
                commands.spawn((ImageNode { flip_y: true, ..ImageNode::new(logo.clone()) }, Tint::new(WHITE),
                                Node { width: Val::Px(LOGO_SIZE.x), height: Val::Px(LOGO_SIZE.y), ..at(home.x, home.y) },
                                Slide { from, home: home.y }, ChildOf(screen)));
            }
            let (words, boxes, right): (Vec<(String, bool)>, &[(f32, f32)], f32) = if main {
                (MAIN.iter().enumerate().map(|(i, m)| (m.0.text(&assets.strings), i == menu.main)).collect(), &MAIN_BOXES, MAIN_RIGHT)
            } else {
                // (DEMOS left out without the launcher, `title_items`; START keeps its place)
                let title = [(s(S_START), menu.title == 0), (s(S_DEMOS), menu.title == 1)];
                (title.into_iter().take(title_items(demos.as_deref())).collect(), &TITLE_BOXES, TITLE_RIGHT)
            };
            let cap = assets.font.cap;
            for (i, ((word, on), &(top, h))) in words.iter().zip(boxes).enumerate() {
                let y = top + (h - assets.font.height(word, cap)) * 0.5;
                let look = Look::outlined(if *on { SELECTED } else { TEAL });
                let w = assets.font.text(&mut commands, word, cap, look, true,
                    Node { position_type: PositionType::Absolute, right: Val::Px(SCREEN.x - right), top: Val::Px(y), ..default() });
                commands.entity(w).insert((Button, Item::Main(i), ZIndex(1), Slide { from: y + SLIDE_FROM - top, home: y }, ChildOf(screen)));
                if *on {
                    // the selected word's echo: grows from its middle and fades
                    commands.spawn((Echo { word: word.clone(), right, centre: top + h * 0.5, cap, born: clock.now, shown: None, pulsing: false },
                                    Node { position_type: PositionType::Absolute, width: Val::Px(SCREEN.x), height: Val::Px(SCREEN.y), ..default() },
                                    ChildOf(screen)));
                }
            }
            if !main {
                // the copyright line, centred in its box
                let line = s(S_COPYRIGHT);
                let (w, h) = (assets.body.width(&line, COPYRIGHT_CAP), assets.body.height(&line, COPYRIGHT_CAP));
                let c = assets.body.text(&mut commands, &line, COPYRIGHT_CAP, Look::outlined(COPYRIGHT_COLOR), false,
                    at(COPYRIGHT_BOX.x + (COPYRIGHT_SIZE.x - w) * 0.5, COPYRIGHT_BOX.y + (COPYRIGHT_SIZE.y - h) * 0.5));
                commands.entity(c).insert(ChildOf(screen));
                // Reloaded's version in the corner under it (#765, play_release.rs)
                let v = assets.body.text(&mut commands, super::release::VERSION, COPYRIGHT_CAP, Look::outlined(COPYRIGHT_COLOR), true,
                    Node { position_type: PositionType::Absolute, right: Val::Px(SCREEN.x - VERSION_CORNER.x), top: Val::Px(VERSION_CORNER.y), ..default() });
                commands.entity(v).insert(ChildOf(screen));
            }
            if main {
                let about = assets.body.paragraph(&mut commands, &main_about(menu.main, &assets.strings), BODY_CAP, Look::outlined(ABOUT), ABOUT_WIDTH,
                                                  at(ABOUT_AT.x, ABOUT_AT.y));
                commands.entity(about).insert(ChildOf(screen));
            }
            if opened {
                play(&mut commands, &sfx, SND_SLIDE);
                if main {
                    play(&mut commands, &sfx, SND_LOGO);
                }
            }
        }
        Screen::Loading => {
            // black: the movie and the music stop
            commands.entity(ui.movie).insert(Visibility::Hidden);
            for e in &music {
                commands.entity(e).despawn();
            }
            spawn_loading_art(&mut commands, &assets, screen, 1.0);
        }
        Screen::Demos => {
            if let Some(d) = demos.as_deref() {
                demos::build(&mut commands, screen, d, &menu.demos, &mut images, preview_clock.as_deref());
            }
        }
        Screen::Missions => {
            let maps = assets.maps.get(&menu.kind).map(|v| v.as_slice()).unwrap_or_default();
            let n = maps.len().max(1);
            let pick = menu.pick.get(&menu.kind).copied().unwrap_or(0) % n;
            if opened {
                play(&mut commands, &sfx, SND_SLIDE);
            }
            // the panel
            for (picture, place, size) in &assets.panel {
                commands.spawn((ImageNode { flip_y: true, ..ImageNode::new(picture.clone()) }, Tint::new(WHITE.with_alpha(PANEL_ALPHA)),
                                Node { width: Val::Px(size.x), height: Val::Px(size.y), ..at(place.x, place.y) }, ChildOf(screen)));
            }
            let title_look = Look { color: ABOUT, outline: None, typed: true };
            let title = assets.font.text(&mut commands, &s(S_SELECT_MISSION), assets.font.cap, title_look, false,
                                         at(90.0, 50.0 + (38.0 - assets.font.height("A", assets.font.cap)) * 0.5));
            commands.entity(title).insert(ChildOf(screen));
            // the carousel: the previous map, this one (outlined), the next, between the arrows
            for (d, x) in (-1..=1i32).zip(CAROUSEL_X) {
                let Some(m) = maps.get((pick as i32 + d).rem_euclid(n as i32) as usize) else { continue };
                let mut img = ImageNode { flip_y: true, ..default() };
                if let Some(p) = &m.preview {
                    img.image = p.clone();
                }
                let edge = if d == 0 { 2.0 } else { 0.0 };
                let frame = commands.spawn((Node { border: UiRect::all(Val::Px(edge)), ..at(x - edge, CAROUSEL_Y - edge) }, BorderColor(OUTLINE),
                                            Button, Item::Carousel(d), ChildOf(screen))).id();
                commands.spawn((img, Tint::new(WHITE), Node { width: Val::Px(128.0), height: Val::Px(128.0), ..default() }, ChildOf(frame)));
            }
            if let Some(arrow) = &assets.arrow {
                for (d, x) in [(-1, ARROW_X[0]), (1, ARROW_X[1])] {
                    commands.spawn((ImageNode { flip_x: d > 0, ..ImageNode::new(arrow.clone()) }, Tint::new(WHITE),
                                    Node { width: Val::Px(ARROW_SIZE.x), height: Val::Px(ARROW_SIZE.y), ..at(x, CAROUSEL_Y) },
                                    Button, Item::Carousel(d), ChildOf(screen)));
                }
            }
            if let Some(m) = maps.get(pick) {
                let plain = |color| Look { color, outline: None, typed: false };
                let line = |y: f32, h: f32, cap: f32| at(74.0, y + (h - assets.body.height("A", cap)) * 0.5);
                let name = assets.body.text(&mut commands, &m.title, NAME_CAP, plain(ABOUT), false, line(245.0, 22.0, NAME_CAP));
                let players = assets.body.text(&mut commands, &m.players, INFO_CAP, plain(INFO), false, line(270.0, 20.0, INFO_CAP));
                let planet = assets.body.text(&mut commands, &m.planet, INFO_CAP, plain(INFO), false, line(295.0, 20.0, INFO_CAP));
                let about = assets.body.paragraph(&mut commands, &m.text, INFO_CAP, plain(INFO), 450.0, at(75.0, 317.0));
                for e in [name, players, planet, about] {
                    commands.entity(e).insert(ChildOf(screen));
                }
            }
            // the buttons (style h_e35bb628): the game's A and B icons and their words
            for (x, button, label) in [(86.0, 0, S_SELECT), (242.0, 1, S_BACK)] {
                let row = commands.spawn((Node { align_items: AlignItems::Center, column_gap: Val::Px(4.0), ..at(x, 410.0) }, ChildOf(screen))).id();
                if let Some(&r) = assets.button_rects.get(button) {
                    let k = BUTTON_SIZE / r.height();
                    commands.spawn((ImageNode { rect: Some(r), ..ImageNode::new(assets.buttons.clone()) }, Tint::new(WHITE),
                                    Node { width: Val::Px(r.width() * k), height: Val::Px(BUTTON_SIZE), ..default() }, ChildOf(row)));
                }
                let word = assets.body.text(&mut commands, &s(label), INFO_CAP, Look::outlined(ABOUT), false, Node::default());
                commands.entity(word).insert(ChildOf(row));
            }
        }
    }
}

/// A string's lines (the string table breaks them with "\r\n", "\n" or "\r").
fn lines(text: &str) -> impl Iterator<Item = &str> {
    text.split(['\r', '\n']).filter(|l| !l.is_empty())
}

/// One paragraph of a string: its line breaks made spaces.
fn paragraph(text: &str) -> String {
    lines(text).map(str::trim).collect::<Vec<_>>().join(" ")
}

/// The game's font: glyphs cut from its atlas (white, alpha-shaped), set on a baseline.
pub(crate) struct AtlasFont {
    pub(crate) image: Handle<Image>,
    glyphs: HashMap<char, Glyph>,
    /// atlas pixels: capital height, rise above and drop below the baseline
    pub(crate) cap: f32,
    pub(crate) rise: f32,
    pub(crate) drop: f32,
}

#[derive(Clone, Copy)]
pub(crate) struct Glyph {
    pub(crate) rect: Rect,
    /// the baseline (atlas y)
    pub(crate) base: f32,
}

impl AtlasFont {
    pub(crate) fn new(image: Handle<Image>, glyphs: HashMap<char, Glyph>) -> AtlasFont {
        let cap = glyphs.get(&'A').map_or(20.0, |g| g.rect.height());
        let rise = glyphs.values().map(|g| g.base - g.rect.min.y).fold(cap, f32::max);
        let drop = glyphs.values().map(|g| g.rect.max.y - g.base).fold(0.0, f32::max);
        AtlasFont { image, glyphs, cap, rise, drop }
    }

    /// The glyphs of the atlas: rows cut at empty lines, glyphs at empty columns (the rows of
    /// FONT_ROWS), each trimmed to its ink.
    fn glyphs(w: u32, h: u32, px: &[u8]) -> HashMap<char, Glyph> {
        let solid = |x: u32, y: u32| px[((y * w + x) * 4 + 3) as usize] > 40;
        let runs = |n: u32, ink: &dyn Fn(u32) -> bool| {
            let mut out = vec![];
            let mut i = 0;
            while i < n {
                if ink(i) {
                    let i0 = i;
                    while i < n && ink(i) {
                        i += 1;
                    }
                    out.push((i0, i));
                }
                i += 1;
            }
            out
        };
        let bands = runs(h, &|y| (0..w).any(|x| solid(x, y)));
        let mut out = HashMap::new();
        for (&(y0, y1), (chars, foot)) in bands.iter().zip(FONT_ROWS) {
            let cols = runs(w, &|x| (y0..y1).any(|y| solid(x, y)));
            if cols.len() < chars.chars().count() {
                continue;
            }
            let rects: Vec<Rect> = cols.iter().map(|&(x0, x1)| {
                let ys: Vec<u32> = (y0..y1).filter(|&y| (x0..x1).any(|x| solid(x, y))).collect();
                Rect::new(x0 as f32, ys[0] as f32, x1 as f32, (ys[ys.len() - 1] + 1) as f32)
            }).collect();
            let base = rects[foot].max.y;
            for (c, rect) in chars.chars().zip(rects) {
                out.insert(c, Glyph { rect, base });
            }
        }
        out
    }

    /// The ink runs (glyph columns) of the atlas rows y0..y1, each trimmed to its ink.
    pub(crate) fn runs(w: u32, px: &[u8], y0: u32, y1: u32) -> Vec<Rect> {
        let solid = |x: u32, y: u32| px[((y * w + x) * 4 + 3) as usize] > 40;
        let mut out = vec![];
        let mut x = 0;
        while x < w {
            if (y0..y1).any(|y| solid(x, y)) {
                let x0 = x;
                while x < w && (y0..y1).any(|y| solid(x, y)) {
                    x += 1;
                }
                let ys: Vec<u32> = (y0..y1).filter(|&y| (x0..x).any(|x| solid(x, y))).collect();
                out.push(Rect::new(x0 as f32, ys[0] as f32, x as f32, (ys[ys.len() - 1] + 1) as f32));
            }
            x += 1;
        }
        out
    }

    /// A font whose glyphs run from `!` on in reading order across the rows (the body fonts),
    /// the atlas's first size only (rows until a wide gap); each row's baseline is where most
    /// of its glyphs end.
    pub(crate) fn sequential(w: u32, h: u32, px: &[u8]) -> HashMap<char, Glyph> {
        let solid = |x: u32, y: u32| px[((y * w + x) * 4 + 3) as usize] > 40;
        let mut bands: Vec<(u32, u32)> = vec![];
        let mut y = 0;
        while y < h {
            if (0..w).any(|x| solid(x, y)) {
                let y0 = y;
                while y < h && (0..w).any(|x| solid(x, y)) {
                    y += 1;
                }
                if bands.last().is_some_and(|b| y0 - b.1 > 20) {
                    break;
                }
                bands.push((y0, y));
            }
            y += 1;
        }
        let mut all = vec![];
        for (y0, y1) in bands {
            let rects = Self::runs(w, px, y0, y1);
            let mut feet: HashMap<i32, usize> = HashMap::new();
            for r in &rects {
                *feet.entry(r.max.y as i32).or_default() += 1;
            }
            let base = feet.into_iter().max_by_key(|f| (f.1, -f.0)).map_or(y1 as f32, |f| f.0 as f32);
            all.extend(rects.into_iter().map(|rect| Glyph { rect, base }));
        }
        // '!' to '~' first; then boxes (the codes without a glyph); the set ends with Latin-1's
        // printable half, '¡' (0xA1) to 'ÿ' (0xFF): counted back from the last glyph
        let mut out: HashMap<char, Glyph> = ('!'..='~').zip(all.iter().copied()).collect();
        let latin = 0xFF - 0xA1 + 1;
        if all.len() >= 94 + latin {
            out.extend((0xA1u8..=0xFF).map(char::from).zip(all[all.len() - latin..].iter().copied()));
        }
        out
    }

    /// `text` as one paragraph (its line breaks made spaces), wrapped at `width`.
    fn paragraph(&self, commands: &mut Commands, text: &str, cap: f32, look: Look, width: f32, node: Node) -> Entity {
        let k = cap / self.cap;
        let advance = |c: char| self.glyph(c).map_or(self.cap * 0.4, |g| g.rect.width() + 2.0) * k;
        let wide = |l: &str| l.chars().map(advance).sum::<f32>();
        let mut lines: Vec<String> = vec![];
        let mut line = String::new();
        for word in paragraph(text).split(' ').filter(|w| !w.is_empty()) {
            let candidate = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if !line.is_empty() && wide(&candidate) > width {
                lines.push(std::mem::replace(&mut line, word.to_string()));
            } else {
                line = candidate;
            }
        }
        lines.push(line);
        self.text(commands, &lines.join("\n"), cap, look, false, node)
    }

    pub(crate) fn glyph(&self, c: char) -> Option<Glyph> {
        self.glyphs.get(&c).or_else(|| self.glyphs.get(&c.to_ascii_uppercase())).copied()
    }

    /// The height of `text` (its lines) with capitals `cap` units tall.
    fn height(&self, text: &str, cap: f32) -> f32 {
        let k = cap / self.cap;
        lines(text).count().max(1) as f32 * (self.rise + self.drop) * k
    }

    /// The width of `text` (its widest line) with capitals `cap` units tall.
    fn width(&self, text: &str, cap: f32) -> f32 {
        let k = cap / self.cap;
        lines(text).map(|l| l.chars().map(|c| self.glyph(c).map_or(self.cap * 0.4, |g| g.rect.width() + 2.0) * k).sum::<f32>())
            .fold(0.0, f32::max)
    }

    /// `text` (lines; right-aligned or left) with capitals `cap` units tall, as a UI node placed
    /// by `node`, drawn by `look`: each glyph over its black outline and drop shadow.
    fn text(&self, commands: &mut Commands, text: &str, cap: f32, look: Look, right: bool, node: Node) -> Entity {
        let k = cap / self.cap;
        let block = commands.spawn(Node { flex_direction: FlexDirection::Column,
                                          align_items: if right { AlignItems::FlexEnd } else { AlignItems::FlexStart }, ..node }).id();
        let mut letter = 0;
        for line in lines(text) {
            let row = commands.spawn((Node { height: Val::Px((self.rise + self.drop) * k), ..default() }, ChildOf(block))).id();
            for c in line.chars() {
                let appear = if look.typed { letter as f32 * TYPE_TIME } else { 0.0 };
                letter += 1;
                let Some(g) = self.glyph(c) else {
                    commands.spawn((Node { width: Val::Px(self.cap * 0.4 * k), ..default() }, ChildOf(row)));
                    continue;
                };
                let (w, h) = (g.rect.width() * k, g.rect.height() * k);
                let cell = commands.spawn((Node { width: Val::Px(w), height: Val::Px(h),
                                                  margin: UiRect { top: Val::Px((self.rise - (g.base - g.rect.min.y)) * k), right: Val::Px(2.0 * k), ..default() },
                                                  ..default() }, ChildOf(row))).id();
                let mut layer = |dx: f32, dy: f32, color: Color| {
                    commands.spawn((ImageNode { rect: Some(g.rect), color, ..ImageNode::new(self.image.clone()) },
                                    Tint { base: color, appear },
                                    Node { position_type: PositionType::Absolute, left: Val::Px(dx), top: Val::Px(dy),
                                           width: Val::Px(w), height: Val::Px(h), ..default() },
                                    ChildOf(cell)));
                };
                if let Some(edge) = look.outline {
                    layer(SHADOW, SHADOW, edge);
                    for (dx, dy) in [(-STROKE, 0.0), (STROKE, 0.0), (0.0, -STROKE), (0.0, STROKE)] {
                        layer(dx, dy, edge);
                    }
                }
                layer(0.0, 0.0, look.color);
            }
        }
        block
    }
}

/// How text is drawn: its colour, outline (and drop shadow) colour, and whether it types out.
#[derive(Clone, Copy)]
struct Look {
    color: Color,
    outline: Option<Color>,
    typed: bool,
}

impl Look {
    fn outlined(color: Color) -> Look {
        Look { color, outline: Some(Color::BLACK), typed: false }
    }
}

/// The animation clock: now, when the shown screen opened, and whether it opened by a step back.
#[derive(Resource, Default)]
struct Clock {
    now: f32,
    opened: f32,
    /// the shown screen opened by a step back (`stepped_back`: B up the menu tree): its typed title
    /// shows whole from its first frame, with no typing and no clicks (#507 spec finding 4: B back to
    /// OPTIONS has "OPTIONS" complete in its first frame, take02 91.4 and take01b 16.5, while its
    /// buttons slide and fade in again; the title types only on a step forward).
    /// play_campaign_menus.rs `animate`
    back: bool,
}

/// The screen B goes back to from `screen`, the menu tree's parent: each screen's own B (`input`,
/// play_campaign_menus.rs `input` and `name_input`, play_multiplayer_menu.rs, play_settings_menu.rs).
/// SELECT PROFILE's own screens (#744: ENTER NAME, PROFILE OPTIONS, the message box) go back to it, and
/// SELECT CAMPAIGN's message box (#741) to SELECT CAMPAIGN. None for the title (its B quits) and LOADING
/// (no input). The mode's panel (#785) goes back to the MULTIPLAYER submenu and its box to it, SELECT
/// MISSION to the panel. JOIN SQUAD DEATHMATCH's B goes to SELECT SQUAD in a squad deathmatch, and in a
/// deathmatch (it has no squad page) straight to the rules page, with bots too (#874); its parent here
/// is SELECT SQUAD, whose own is the rules page, so the rules page is an ancestor either way. Reloaded's
/// BOTS page's B goes to the rules page.
/// HOST SESSION's pages
/// (#788) have theirs in play_host_menu.rs (`host::b_target`; the shared screens' second parents on
/// that path are `host::parent`'s, which `stepped_back` walks too), JOIN SESSION's (#789) in
/// play_join_menu.rs (`join::b_target`).
fn b_target(screen: Screen) -> Option<Screen> {
    use campaign::Step;
    Some(match screen {
        Screen::Title | Screen::Loading => return None,
        Screen::Main => Screen::Title,
        Screen::Demos => Screen::Title,
        Screen::Multiplayer | Screen::Options | Screen::Campaign(Step::Type) => Screen::Main,
        Screen::Campaign(Step::Profile) => Screen::Campaign(Step::Type),
        Screen::Campaign(Step::Slot | Step::ProfileName | Step::ProfileOptions | Step::ProfileBox) => Screen::Campaign(Step::Profile),
        Screen::Campaign(Step::Name | Step::Difficulty | Step::CampaignBox) => Screen::Campaign(Step::Slot),
        Screen::Campaign(Step::SelectMission) => Screen::Campaign(Step::Difficulty),
        Screen::Campaign(Step::MissionBox) => Screen::Campaign(Step::SelectMission),
        Screen::Campaign(Step::Join) => Screen::Campaign(Step::Difficulty),
        Screen::MatchType => Screen::Multiplayer,
        Screen::Missions => Screen::MatchType,
        Screen::Setup => Screen::Missions,
        Screen::Bots => Screen::Setup,
        Screen::Teams => Screen::Setup,
        Screen::Members => Screen::Teams,
        Screen::MembersBox => Screen::Members,
        Screen::Editor(page) => editor_menu::b_target(page),
        Screen::Host(page) => host::b_target(page),
        Screen::Join(page) => join::b_target(page),
    })
}

/// Whether opening `to` from `from` (the screen shown before, none at the menu's first) is a step
/// back: `to` is an ancestor of `from` through the B targets (`b_target`). It is decided from the
/// menu tree, not from the screens opened so far, so a front end entered part-way down (a run
/// started in a map and backed out to SELECT MISSION, or BF_MENU_SCREEN's jump) steps back and
/// forward as one entered at the title does: B there is a step back, and A on the main menu
/// afterwards a step forward. On HOST SESSION's path (#788) some screens have a second parent
/// (`host::parent`: SELECT PROFILE's the mode's panel, SELECT MISSION's and SELECT CAMPAIGN's
/// SESSION NAME), and SELECT PROFILE opened from OPTIONS has OPTIONS (`options_parent`), so the ancestors
/// are every tree's (a screen is seen once).
fn stepped_back(from: Option<Screen>, to: Screen) -> bool {
    let mut left: Vec<Screen> = from.into_iter().collect();
    let mut seen: Vec<Screen> = vec![];
    while let Some(at) = left.pop() {
        for up in [b_target(at), host::parent(at), options_parent(at)].into_iter().flatten() {
            if up == to {
                return true;
            }
            if !seen.contains(&up) {
                seen.push(up);
                left.push(up);
            }
        }
    }
    false
}

/// SELECT PROFILE's other parent: OPTIONS, whose PROFILE tab opens it without the built-ins (#771,
/// play_campaign_menus.rs `open_profile_list`), B going back there.
fn options_parent(screen: Screen) -> Option<Screen> {
    (screen == Screen::Campaign(campaign::Step::Profile)).then_some(Screen::Options)
}

/// The app's time for the menus' animations (s): `time.elapsed_secs()`, or under `BF_CAPTURE` the
/// time since the first frame that asked for it (the menu's first). The app's own time counts the
/// frames the boot takes, whose number differs from run to run (the game's data is read on a
/// thread), and an animation works out its progress as `now - opened` in f32: with the clock at
/// 10 s or at 14 s the two roundings differ in the last bits, which moved the sliding items and
/// the fading texts by a fraction of a pixel, and the edges of their quads by 1-2 levels, from one
/// run of a capture to the next (#240). The difference of two exact times is taken here, in
/// nanoseconds, and only then made an f32.
pub(crate) fn menu_clock(time: &Time) -> f32 {
    static ORIGIN: std::sync::OnceLock<std::time::Duration> = std::sync::OnceLock::new();
    if std::env::var("BF_CAPTURE").is_err() {
        return time.elapsed_secs();
    }
    let origin = *ORIGIN.get_or_init(|| time.elapsed());
    time.elapsed().saturating_sub(origin).as_secs_f32()
}

/// A picture's own colour, faded in as its screen opens (and, typed text, shown from `appear`
/// seconds in).
#[derive(Component)]
struct Tint {
    base: Color,
    appear: f32,
}

impl Tint {
    fn new(base: Color) -> Tint {
        Tint { base, appear: 0.0 }
    }
}

/// One of the loading ring's two pictures (shown in turn).
#[derive(Component)]
pub(crate) struct RingFrame(usize);

/// The LOADING screen's ring and word under `screen`, every length x `k` (1.0 in the menu, whose
/// UI scale does the fitting; the cover over a level that is still getting ready, play_warmup.rs,
/// #311, has no scale of its own and gives the window's fit). The game's LOADING menu: see RING_AT.
pub(crate) fn spawn_loading_art(commands: &mut Commands, assets: &Assets2, screen: Entity, k: f32) {
    let at = |x: f32, y: f32| Node { position_type: PositionType::Absolute, left: Val::Px(x * k), top: Val::Px(y * k), ..default() };
    for (layer, ring) in assets.ring.iter().enumerate() {
        for (x, y, flip_x, flip_y) in RING_QUARTERS {
            let mut quarter = commands.spawn((ImageNode { flip_x, flip_y: !flip_y, ..ImageNode::new(ring.clone()) },
                                              Node { width: Val::Px(128.0 * k), height: Val::Px(128.0 * k), ..at(RING_AT.x + x, RING_AT.y + y) },
                                              ChildOf(screen)));
            quarter.insert(RingFrame(layer));
        }
    }
    let word = assets.strings.get(&S_LOADING).cloned().unwrap_or_default();
    let cap = assets.font.cap * k;
    let w = assets.font.text(commands, &word, cap, Look::outlined(SELECTED), false,
        at(RING_AT.x + (256.0 - assets.font.width(&word, assets.font.cap)) * 0.5, RING_AT.y + 118.0 + (20.0 - assets.font.height(&word, assets.font.cap)) * 0.5));
    commands.entity(w).insert(ChildOf(screen));
}

/// The loading ring's two pictures shown in turn, every RING_FRAME s (what `animate` does in the
/// menu; the cover has to run it itself, play_warmup.rs).
pub(crate) fn animate_ring(time: Res<Time>, mut ring: Query<(&RingFrame, &mut Visibility)>) {
    let shown = (menu_clock(&time) / RING_FRAME) as usize % 2;
    for (frame, mut vis) in &mut ring {
        let v = if frame.0 == shown { Visibility::Inherited } else { Visibility::Hidden };
        if *vis != v {
            *vis = v;
        }
    }
}

/// An item sliding in as its screen opens: from `from` to `home` (its top, screen units).
#[derive(Component)]
struct Slide {
    from: f32,
    home: f32,
}

/// The selected word's echo (redrawn each frame at its size, centred on the word): the word, its
/// box's right edge and centre, its size, when it began and the text now shown.
#[derive(Component)]
struct Echo {
    word: String,
    right: f32,
    centre: f32,
    cap: f32,
    born: f32,
    shown: Option<Entity>,
    /// past its first echo: repeating at ECHO_PULSE
    pulsing: bool,
}

/// Run the menu animations (see SLIDE_FROM ..).
fn animate(mut commands: Commands, time: Res<Time>, clock: Res<Clock>, assets: Option<Res<Assets2>>,
           mut tints: Query<(&Tint, &mut ImageNode)>, mut slides: Query<(&Slide, &mut Node)>,
           mut echoes: Query<(Entity, &mut Echo)>, mut ring: Query<(&RingFrame, &mut Visibility)>) {
    let now = menu_clock(&time);
    let shown = (now / RING_FRAME) as usize % 2;
    for (frame, mut vis) in &mut ring {
        let v = if frame.0 == shown { Visibility::Inherited } else { Visibility::Hidden };
        if *vis != v {
            *vis = v;
        }
    }
    let t = now - clock.opened;
    let fade = (t / FADE_TIME).clamp(0.0, 1.0);
    for (tint, mut img) in &mut tints {
        let a = if t < tint.appear { 0.0 } else { tint.base.alpha() * fade };
        if (img.color.alpha() - a).abs() > 1e-3 {
            img.color = tint.base.with_alpha(a);
        }
    }
    let k = (t / SLIDE_TIME).clamp(0.0, 1.0);
    let ease = 1.0 - (1.0 - k) * (1.0 - k);
    for (slide, mut node) in &mut slides {
        let top = Val::Px(slide.from + (slide.home - slide.from) * ease);
        if node.top != top {
            node.top = top;
        }
    }
    let Some(assets) = assets else { return };
    for (e, mut echo) in &mut echoes {
        if let Some(old) = echo.shown.take() {
            commands.entity(old).despawn();
        }
        // it repeats while its word stays selected (the screen is rebuilt, and the echo with
        // it, when the selection moves)
        let length = if echo.pulsing { ECHO_PULSE } else { ECHO_TIME };
        if now - echo.born >= length {
            echo.born = now;
            echo.pulsing = true;
        }
        let k = (now - echo.born) / if echo.pulsing { ECHO_PULSE } else { ECHO_TIME };
        if k >= 1.0 {
            continue;
        }
        let cap = echo.cap * (1.0 + (ECHO_SCALE - 1.0) * k);
        let [r, g, b, a] = ECHO_COLOR;
        let color = Color::srgba_u8(r, g, b, a).with_alpha(a as f32 / 255.0 * (1.0 - k));
        // centred on the word: it grows out from the word's middle
        let top = echo.centre - assets.font.height(&echo.word, cap) * 0.5;
        let middle = echo.right - assets.font.width(&echo.word, echo.cap) * 0.5;
        let right = middle + assets.font.width(&echo.word, cap) * 0.5;
        let shown = assets.font.text(&mut commands, &echo.word, cap, Look { color, outline: None, typed: false }, true,
            Node { position_type: PositionType::Absolute, right: Val::Px(SCREEN.x - right), top: Val::Px(top), ..default() });
        commands.entity(shown).insert(ChildOf(e));
        echo.shown = Some(shown);
    }
}

/// Test hooks: BF_MENU_SHOT=<file.png> saves the menu and quits; BF_MENU_SCREEN=title | main |
/// multiplayer | dm_type | sdm_type | setup | bots | teams | members | dm | sdm | editor | options (or the
/// campaign path's campaign | profile | slot | name | difficulty | join) shows that screen and
/// BF_MENU_PICK=<n> selects entry n of it first (`dm_type` and `sdm_type`, the mode's panel, #785: 0
/// the local match, 1 HOST SESSION, 2 JOIN SESSION; `setup`, `teams` and `members`, the match's
/// screens: 0 DEATHMATCH's, 1 SQUAD DEATHMATCH's, `members` on member n, and BF_MENU_SQUAD=<n> team
/// 1's squad; `bots`, the BOTS page of a local deathmatch (#809): n bots, 1 to 7, 7 by default, its rows
/// as they start; `main`: 0 CAMPAIGN, 1 MULTIPLAYER, 2 EDITOR, 3 OPTIONS, 4 CREDITS; `multiplayer`, the
/// submenu: 0 DEATHMATCH, 1 SQUAD DEATHMATCH; `dm` and `sdm`, SELECT MISSION: the map; `editor`: the main
/// menu on EDITOR; `options`, the settings: the tab, 0 AUDIO .. 4 LANGUAGE, 5 GAME FILES, 6 PROFILE, a tab
/// without rows giving the first with; the map editor's menu's (#309, play_editor_menu.rs `for_shot`):
/// `editor_menu` its entry, `editor_create` its ground choice (0 the checker), `editor_name` the same
/// with its Name row's keyboard open (#690), `editor_load`,
/// `editor_delete` (the question up) and `editor_rename` the saved map, `editor_import` the level;
/// HOST SESSION's (#788, play_host_menu.rs `for_shot`): `host_name` SESSION NAME and `peers` WAITING
/// FOR PEERS, hosting the mode n, 0 deathmatch, 1 squad deathmatch, 2 the campaign, and BF_HOST_CODE
/// a join code shown there; JOIN SESSION's (#789, play_join_menu.rs `for_shot`): `sessions` the
/// session list, `join_code` ENTER CODE and `join_peers` WAITING FOR PEERS as a client of the list's
/// first session, for the mode n as HOST SESSION's, and BF_TEST_SESSIONS the list's sessions).
/// BF_MENU_GO plays the selected map (on `multiplayer`, `dm_type`, `sdm_type` or `setup`: the mode's
/// first, through its rules page and the join page, the BOTS page left as it is, #874; on `bots`: on
/// from that page through the join page), or, on EDITOR, opens the map editor on the test map (the
/// editor menu's TEST LEVEL). Once a run, or under BF_TEST_AGAIN (play_memory.rs) each time the front
/// end opens again after a match, for as many maps.
#[allow(clippy::too_many_arguments)]
fn shot(mut commands: Commands, mut frames: Local<u32>, mut up: Local<bool>, menu: Option<ResMut<Menu>>, assets: Option<Res<Assets2>>,
        mut exit: EventWriter<AppExit>, mut next: ResMut<NextState<super::AppState>>, state: Res<State<super::AppState>>,
        cm: Option<Res<campaign::CampaignMenus>>, mut clocks: ResMut<options::Clocks>, time: Res<Time>,
        ed: Option<Res<editor_menu::EditorMenus>>, demos: Option<Res<demos::Demos>>, profiles: Option<Res<super::profiles::Profiles>>) {
    let go = std::env::var("BF_MENU_GO").is_ok();
    let file = std::env::var("BF_MENU_SHOT").ok();
    if file.is_none() && !go {
        return;
    }
    // frames count from the menu (the boot takes however long it takes; then on through a movie
    // it plays), or with BF_SHOT_EARLY from the start
    if *state.get() == super::AppState::Boot && std::env::var("BF_SHOT_EARLY").is_err() {
        return;
    }
    // (a front end that is the way to a zone, `LoadNext`, is on LOADING already)
    let opened = *state.get() == super::AppState::Menu && !*up;
    *up = *state.get() == super::AppState::Menu;
    if opened && super::memory::plays_again() && menu.as_ref().is_some_and(|m| m.screen != Screen::Loading) {
        *frames = 0;
    }
    *frames += 1;
    if let (Some(mut menu), Some(assets)) = (menu, assets) {
        if *frames == 2 {
            let pick = std::env::var("BF_MENU_PICK").ok().and_then(|v| v.parse::<usize>().ok());
            match std::env::var("BF_MENU_SCREEN").as_deref() {
                Ok("title") => {
                    menu.screen = Screen::Title;
                    if let Some(p) = pick {
                        menu.title = p.min(title_items(demos.as_deref()) - 1);
                    }
                }
                Ok("main") => {
                    menu.screen = Screen::Main;
                    menu.main = pick.unwrap_or(menu.main).min(MAIN.len() - 1);
                }
                Ok("loading") => menu.screen = Screen::Loading,
                Ok("credits") => {
                    menu.screen = Screen::Main;
                    menu.main = MAIN.iter().position(|m| m.0 == Say::Game(S_CREDITS)).unwrap_or(0);
                    start_credits(&mut commands);
                }
                // the main menu on EDITOR (#193; BF_MENU_GO chooses it)
                Ok("editor") => {
                    menu.screen = Screen::Main;
                    menu.main = MAIN.iter().position(|m| m.0 == EDITOR).unwrap_or(0);
                }
                // the MULTIPLAYER submenu (#310) on its entry BF_MENU_PICK
                Ok("multiplayer") => {
                    menu.screen = Screen::Multiplayer;
                    menu.main = multiplayer::main_entry();
                    menu.multi = pick.unwrap_or(0).min(multiplayer::MODES.len() - 1);
                }
                // the mode's panel (#785), DEATHMATCH TYPE or SQUAD DEATHMATCH TYPE, on its button
                // BF_MENU_PICK (0 the local match, 1 HOST SESSION, 2 JOIN SESSION)
                Ok(which @ ("dm_type" | "sdm_type")) => {
                    menu.screen = Screen::MatchType;
                    menu.main = multiplayer::main_entry();
                    menu.multi = if which == "dm_type" { 0 } else { 1 };
                    menu.kind = multiplayer::MODES[menu.multi].kind;
                    menu.match_type = pick.unwrap_or(0).min(multiplayer::PANEL_JOIN);
                }
                // the mode's rules page (#420, #785) on the submenu's entry BF_MENU_PICK
                Ok("setup") => {
                    menu.screen = Screen::Setup;
                    menu.main = multiplayer::main_entry();
                    menu.multi = pick.unwrap_or(0).min(multiplayer::MODES.len() - 1);
                    menu.kind = multiplayer::MODES[menu.multi].kind;
                }
                // the BOTS page (#809) of a local deathmatch with BF_MENU_PICK bots (7, the most, by default)
                Ok("bots") => {
                    menu.screen = Screen::Bots;
                    menu.main = multiplayer::main_entry();
                    menu.multi = 0;
                    menu.kind = multiplayer::MODES[0].kind;
                    menu.setup.bots = pick.unwrap_or(crate::play_bots::BOTS_MOST).clamp(1, crate::play_bots::BOTS_MOST);
                }
                // SELECT SQUAD and the join page (#420, #786)
                Ok(shot @ ("teams" | "members")) => {
                    menu.screen = if shot == "members" { Screen::Members } else { Screen::Teams };
                    menu.main = multiplayer::main_entry();
                    menu.multi = pick.unwrap_or(0).min(multiplayer::MODES.len() - 1);
                    menu.kind = multiplayer::MODES[menu.multi].kind;
                    menu.teams.member = pick.unwrap_or(menu.teams.member);
                    // (BF_MENU_SQUAD: team 1's squad, a place in the list)
                    if let Some(s) = std::env::var("BF_MENU_SQUAD").ok().and_then(|v| v.parse::<usize>().ok()) {
                        menu.teams.squads[0] = s;
                    }
                    // (the join page opens with the first quadrant the menus' device's, #787: BF_MENU_PRESS's
                    // device 1 under the hook, else the keyboard's)
                    let hooked = std::env::var("BF_MENU_PRESS").is_ok();
                    menu.teams.open_join(devices::menus_device(hooked));
                }
                Ok(kind @ ("dm" | "sdm")) => {
                    menu.screen = Screen::Missions;
                    menu.kind = if kind == "dm" { LEVEL_DEATHMATCH } else { LEVEL_SQUAD_DEATHMATCH };
                    let k = menu.kind;
                    menu.pick.insert(k, pick.unwrap_or(0));
                }
                // HOST SESSION's pages (#788, play_host_menu.rs): SESSION NAME on the profile in force's
                // session name, or WAITING FOR PEERS with that session up, hosting the mode BF_MENU_PICK
                // (0 deathmatch, 1 squad deathmatch, 2 the campaign)
                Ok(which @ ("host_name" | "peers")) => {
                    let profile = profiles.as_deref().map(|p| super::profiles::Profiles::shown_name(p.current(), &assets.strings)).unwrap_or_default();
                    host::for_shot(&mut menu, which, pick, &assets.strings, cm.as_deref(), &profile);
                }
                // JOIN SESSION's pages (#789, play_join_menu.rs): the session list (its rows
                // BF_TEST_SESSIONS'), ENTER CODE or WAITING FOR PEERS as a client of the first session,
                // for the mode BF_MENU_PICK (0 deathmatch, 1 squad deathmatch, 2 the campaign)
                Ok(which @ ("sessions" | "join_code" | "join_peers")) => join::for_shot(&mut menu, which, pick, cm.as_deref(), menu_clock(&time)),
                // the campaign path's screens (play_campaign_menus.rs)
                Ok(step @ ("campaign" | "profile" | "slot" | "name" | "difficulty" | "join")) => {
                    let (screen, path) = campaign::for_shot(step, &assets.strings, cm.as_deref());
                    menu.screen = screen;
                    menu.path = path;
                }
                // the OPTIONS screen (#507) on the tab BF_MENU_PICK, the main menu's selection on
                // OPTIONS for its Back
                Ok("options") => {
                    menu.main = MAIN.iter().position(|m| m.0 == OPTIONS).unwrap_or(0);
                    menu.options = options::open(&mut clocks, menu_clock(&time), pick);
                    menu.screen = Screen::Options;
                }
                // the map editor's menu's screens (#309)
                Ok(which) if which.starts_with("editor_") => editor_menu::for_shot(&mut menu, which, pick, cm.as_deref(), ed.as_deref()),
                // the Xbox Game Demos launcher (play_demos.rs)
                Ok(which @ ("demos" | "demos_menu" | "demos_videos")) => {
                    if let Some(d) = demos.as_deref() {
                        demos::for_shot(&mut menu, which, pick, d);
                    }
                }
                _ => {}
            }
        }
        if *frames == 3 && go && matches!(menu.screen, Screen::Multiplayer | Screen::MatchType | Screen::Setup) {
            // (BF_MENU_GO on the submenu, the mode's panel or the rules page chooses its entry: that
            // mode's maps, whose first the next step plays)
            menu.kind = multiplayer::MODES[menu.multi.min(multiplayer::MODES.len() - 1)].kind;
            menu.screen = Screen::Missions;
        }
        // (then the map's limits, its squads and its member: #420's order)
        if *frames == 4 && go && menu.screen == Screen::Missions {
            menu.screen = Screen::Setup;
        }
        // (the join page opens with its first quadrant the menus' device's: #787)
        let device = devices::menus_device(std::env::var("BF_MENU_PRESS").is_ok());
        if *frames == 5 && go && matches!(menu.screen, Screen::Setup | Screen::Bots) {
            // (deathmatch has no squad page: its join page's one character is the pick; BF_MENU_SCREEN=bots'
            // BOTS page, a deathmatch's, goes on from here too)
            menu.screen = if menu.kind == LEVEL_DEATHMATCH { Screen::Members } else { Screen::Teams };
            if menu.screen == Screen::Members {
                menu.teams.open_join(device);
            }
        }
        if *frames == 6 && go && menu.screen == Screen::Teams {
            menu.screen = Screen::Members;
            menu.teams.open_join(device);
        }
        if *frames == 7 && go && menu.screen == Screen::Members {
            match assets.maps.get(&menu.kind).and_then(|v| v.get(menu.pick.get(&menu.kind).copied().unwrap_or(0) % v.len().max(1))) {
                Some(m) => {
                    let (file, solo) = (m.file.clone(), menu.kind == LEVEL_DEATHMATCH);
                    start_loading(&mut commands, &mut menu, &mut next, &file, solo, For::Match, cm.as_deref());
                }
                None => {
                    exit.write(AppExit::Success);
                }
            }
        }
        if *frames == 4 && go && menu.screen == Screen::Main && MAIN[menu.main].0 == EDITOR {
            start_editor(&mut commands, &mut menu, &mut next);
        }
    }
    let Some(file) = file else { return };
    let at: u32 = std::env::var("BF_MENU_SHOT_FRAME").ok().and_then(|v| v.parse().ok()).unwrap_or(40);
    if *frames == at {
        commands.spawn(bevy::render::view::screenshot::Screenshot::primary_window())
            .observe(bevy::render::view::screenshot::save_to_disk(file));
    } else if *frames > at + 20 {
        exit.write(AppExit::Success);
    }
}

/// Whether to show the menu: no map chosen and no test hook running, or BF_MENU_PRESS driving it
/// (with BF_CAPTURE: the menu's capture).
pub fn wanted() -> bool {
    const TESTS: [&str; 11] = ["BF_MAP", "BF_CAPTURE", "BF_SCREENSHOT", "BF_TEST_GOTO", "BF_AUTOPILOT", "BF_DUMP_SOUND_IDS",
                               "BF_DUMP_MUSIC", "BF_FIND_STEEP", "BF_ANIM_PROBE", "BF_DUMP_TEXTURE", "BF_NO_MENU"];
    (std::env::var("BF_MENU_PRESS").is_ok() && std::env::var("BF_MAP").is_err()) || TESTS.iter().all(|k| std::env::var(k).is_err())
}

/// The campaign path's screens (CAMPAIGN TYPE to JOIN CAMPAIGN).
#[path = "play_campaign_menus.rs"]
mod campaign;

/// The MULTIPLAYER submenu (#310): DEATHMATCH and SQUAD DEATHMATCH, drawn like CAMPAIGN TYPE.
#[path = "play_multiplayer_menu.rs"]
mod multiplayer;

/// The OPTIONS screen (#507): its tabs of settings rows. Where its 640 x 480 is in the window is the
/// pause menu's too (#760: its cursor over the game, `on_screen` with `Fit::Game`).
#[path = "play_settings_menu.rs"]
mod options;
pub(crate) use options::{on_screen, Fit};

/// The OPTIONS screen over the paused game (#514): the pause menu's SETTINGS row opens it, and its input
/// reads the frame from the pause menu's own (`ScreenInput`).
#[path = "play_pause_settings.rs"]
mod pause_settings;
pub(crate) use pause_settings::{PauseSettings, ScreenInput};

/// The map editor's menu (#309): CREATE LEVEL, LOAD LEVEL, IMPORT LEVEL, TEST LEVEL, drawn like CAMPAIGN
/// TYPE.
#[path = "play_editor_menu.rs"]
mod editor_menu;

/// The Xbox "Game Demos" launcher (demos.xbe, Microsoft's CDX disc launcher): the title's DEMOS
/// screen, its Demos and Videos menus, previews, descriptions and videos.
#[path = "play_demos.rs"]
mod demos;

/// HOST SESSION's pages (#788): SESSION NAME, WAITING FOR PEERS and the host's boxes, on the matches'
/// and the campaign's System Link paths.
#[path = "play_host_menu.rs"]
mod host;

/// JOIN SESSION's pages (#789): the session list, ENTER CODE and WAITING FOR PEERS as a client.
#[path = "play_join_menu.rs"]
mod join;

/// A line of text typed on ENTER NAME's keyboard (#788's SESSION NAME; #789's join code).
#[path = "play_text_entry.rs"]
mod text_entry;

/// The front end's input devices, each read on its own (#787: the keyboard and mouse, each pad,
/// BF_MENU_PRESS's `p2:` .. `p4:`), for the match's join page.
#[path = "play_menu_devices.rs"]
mod devices;
use devices::Device;

/// The held directions' repeat on every screen but OPTIONS' own (#882), and on the pause menu's rows (#950:
/// `HeldRows`).
#[path = "play_menu_repeat.rs"]
mod repeat;
pub(crate) use repeat::{HeldRows, UpDown};

#[cfg(test)]
mod tests {
    use super::*;

    /// A boot thread that stops without its answer is heard as `Stopped`, with its error's words, not taken for
    /// one with nothing to say yet (#1027: the boot screen stayed up for good). A thread still at work says
    /// nothing, and a look alone (`load` false) owes its look's answer and no more.
    #[test]
    fn a_boot_thread_that_stops_is_heard() {
        fn looked() -> BootSays {
            BootSays::Looked(Looked { present: None, xbe: PathBuf::from("default.xbe"), blocks: None })
        }
        /// The next thing the thread says, waited for.
        fn next(world: &World) -> BootSays {
            let since = std::time::Instant::now();
            loop {
                if let Some(said) = hear(world) {
                    return said;
                }
                assert!(since.elapsed() < std::time::Duration::from_secs(10), "the thread said nothing");
                std::thread::yield_now();
            }
        }
        let stopped_with = |said: BootSays, words: &str| matches!(said, BootSays::Stopped(why) if why == words);
        let mut world = World::new();
        // (still at work: nothing yet; then it ends without a word)
        let (go, held) = std::sync::mpsc::channel::<()>();
        world.insert_resource(spawn_boot(true, move |_| {
            let _ = held.recv();
        }));
        assert!(hear(&world).is_none(), "a thread at work has nothing to say yet");
        drop(go);
        assert!(stopped_with(next(&world), "it ended without saying why"));
        // (an error before any answer: its words, a literal's and a formatted one's)
        world.insert_resource(spawn_boot(true, |_| panic!("a panic on purpose, for a test")));
        assert!(stopped_with(next(&world), "a panic on purpose, for a test"));
        world.insert_resource(spawn_boot(true, |_| panic!("a panic on purpose, number {}", 7)));
        assert!(stopped_with(next(&world), "a panic on purpose, number 7"));
        // (an error after the look's answer: the answer first, then the stop)
        world.insert_resource(spawn_boot(true, |tx| {
            let _ = tx.send(looked());
            panic!("after the look");
        }));
        assert!(matches!(next(&world), BootSays::Looked(_)));
        world.resource_mut::<Booting>().found = Some(None);
        assert!(stopped_with(next(&world), "after the look"));
        // (a look alone that has answered has said its all, its thread gone)
        world.insert_resource(spawn_boot(false, |tx| {
            let _ = tx.send(looked());
        }));
        assert!(matches!(next(&world), BootSays::Looked(_)));
        world.resource_mut::<Booting>().found = Some(None);
        while Arc::strong_count(&world.resource::<Booting>().why) > 1 {
            std::thread::yield_now();
        }
        assert!(hear(&world).is_none(), "not a stop");
    }

    /// A map's loading thread that stops on an error answers with that error's words, a literal's and a
    /// formatted one's (`answering_thread`, #1062); one that ends answers with what it found.
    #[test]
    fn a_loading_thread_that_stops_says_why() {
        fn answer(rx: std::sync::mpsc::Receiver<Result<(), String>>) -> Result<(), String> {
            rx.recv_timeout(std::time::Duration::from_secs(10)).expect("no answer")
        }
        assert_eq!(answer(answering_thread(|| Ok(()))), Ok(()));
        assert_eq!(answer(answering_thread(|| Err("no files".into()))), Err("no files".into()));
        assert_eq!(answer(answering_thread(|| panic!("a panic on purpose, for a test"))), Err("the loading thread stopped: a panic on purpose, for a test".into()));
        assert_eq!(answer(answering_thread(|| panic!("number {}", 7))), Err("the loading thread stopped: number 7".into()));
    }

    /// How often the menu was entered, in `failed_load`'s app.
    #[derive(Resource, Default)]
    struct Entered(usize);

    /// The app's ends `failed_load`'s app asked for.
    #[derive(Resource, Default)]
    struct Exits(Vec<AppExit>);

    /// An app with the real states in which a load is asked for from the menu, its thread's answer there
    /// before LOADING is entered: `answer`'s error, or (None) a thread that stopped with no answer.
    /// `finish_loading` then has its frames to take it in.
    fn failed_load(what: For, answer: Option<&'static str>, unattended: bool) -> App {
        use super::super::AppState;
        use bevy::state::app::StatesPlugin;
        let ask = move |mut commands: Commands, mut next: ResMut<NextState<AppState>>, mut asked: Local<bool>| {
            if std::mem::replace(&mut *asked, true) {
                return;
            }
            // as `start_loading` does, its channel answered, or closed, already
            let (tx, rx) = std::sync::mpsc::channel();
            if let Some(words) = answer {
                tx.send(Err(words.to_string())).expect("send");
            }
            next.set(AppState::Loading);
            commands.insert_resource(Pending { result: std::sync::Mutex::new(rx), map: "mp1".into(), deathmatch: true, what });
        };
        let mut app = App::new();
        app.add_plugins(StatesPlugin)
            .insert_state(AppState::Menu)
            .init_resource::<Entered>()
            .init_resource::<Exits>()
            .init_resource::<NextState<super::super::editor::EditorMode>>()
            .insert_resource(Unattended(unattended))
            .add_systems(OnEnter(AppState::Menu), |mut n: ResMut<Entered>| n.0 += 1)
            .add_systems(Update, (ask, finish_loading).chain())
            .add_systems(Last, |mut said: EventReader<AppExit>, mut exits: ResMut<Exits>| exits.0.extend(said.read().cloned()));
        for _ in 0..6 {
            app.update();
        }
        app
    }

    /// A load that fails goes back to its mode's menu, which is entered again to draw it: also when the error is
    /// there in the frame the load was asked for, before LOADING is entered (#1063, the game's folder gone: the
    /// menu was asked for from the menu, and Menu to Menu enters nothing), and when its thread stopped with no
    /// answer (#1062). A match comes back on its map, a campaign's zone to CAMPAIGN TYPE, the editor to its
    /// menu.
    #[test]
    fn a_load_that_fails_goes_back_to_its_menu() {
        use super::super::AppState;
        for (why, answer) in [("its files can't be read", Some("no files here")), ("its thread stopped", None)] {
            for what in [For::Match, For::Campaign, For::Editor] {
                let app = failed_load(what, answer, false);
                let world = app.world();
                let which = format!("{why}, {what:?}");
                assert_eq!(world.resource::<State<AppState>>().get(), &AppState::Menu, "{which}");
                assert_eq!(world.resource::<Entered>().0, 2, "{which}: the menu entered again");
                assert!(!world.contains_resource::<Pending>(), "{which}");
                assert!(world.resource::<Exits>().0.is_empty(), "{which}");
                let back = world.get_resource::<Return>().map(|r| (r.map.clone(), r.deathmatch, r.main, r.editor));
                match what {
                    For::Match => assert_eq!(back, Some((Some("mp1".into()), true, false, false)), "{which}"),
                    For::Campaign => assert_eq!(back, None, "{which}"),
                    For::Editor => assert_eq!(back, Some((None, true, false, true)), "{which}"),
                }
                assert_eq!(world.contains_resource::<FromCampaign>(), what == For::Campaign, "{which}");
            }
        }
    }

    /// A run with nobody at its menus ends with 1 on a load that fails, where it would stand in the menu for
    /// ever (#1062).
    #[test]
    fn a_load_that_fails_unattended_ends_the_run() {
        for answer in [Some("no files here"), None] {
            let app = failed_load(For::Match, answer, true);
            assert_eq!(app.world().resource::<Exits>().0, [AppExit::error()], "{answer:?}");
            assert!(!app.world().contains_resource::<Return>(), "{answer:?}");
        }
    }

    /// A campaign's zone that didn't load opens the menu on CAMPAIGN TYPE, once (#1063).
    #[test]
    fn a_failed_campaign_zone_opens_campaign_type() {
        use bevy::ecs::system::RunSystemOnce;
        let font = || AtlasFont::new(Handle::default(), HashMap::new());
        let mut world = World::new();
        world.insert_resource(Assets::<Image>::default());
        world.insert_resource(NextState::<super::super::AppState>::default());
        world.insert_resource(MenuMedia { music: None, frames: Arc::new(Frames::Held(vec![])) });
        world.insert_resource(Assets2 { maps: HashMap::new(), strings: HashMap::new(), font: font(), body: font(), buttons: Handle::default(),
                                        squads: vec![], button_rects: vec![], logo: None, panel: vec![], arrow: None, ring: vec![] });
        world.insert_resource(FromCampaign);
        world.run_system_once(open_menu).expect("open_menu");
        let menu = world.resource::<Menu>();
        assert_eq!((menu.screen, menu.main), (Screen::Campaign(campaign::Step::Type), 0));
        assert!(!world.contains_resource::<FromCampaign>());
        // (the next way in is the title as ever)
        world.run_system_once(open_menu).expect("open_menu");
        assert_eq!(world.resource::<Menu>().screen, Screen::Title);
    }

    /// Nobody is at the menus of a run that goes by itself: a test run, BF_SETTINGS=none or a BF_EDITOR_ hook,
    /// with no BF_MENU_PRESS. A player's run has someone there, one with a shortcut's BF_SETTINGS=<file> too: a
    /// map that doesn't load comes back to its menu there (#1062).
    #[test]
    fn who_is_at_the_menus() {
        use super::super::settings::Env;
        // the product owner's shortcut: settings, saves and maps folders of its own, and no hook
        let shortcut = [("BF_SETTINGS", "C:/play/settings.toml"), ("BF_SAVES_DIR", "C:/play/saves"), ("BF_MAPS_DIR", "C:/maps"),
                        ("BF_DATA_DIR", "C:/game/data"), ("BF_SCENERY_BREAKS", "1")];
        let rows: [(&[(&str, &str)], bool); 16] = [
            // someone is there
            (&[], false),
            (&shortcut, false),
            (&[("BF_SETTINGS", "C:/play/settings.toml"), ("BF_MAP", "sdm_e40")], false),
            (&[("BF_SETTINGS", "  ")], false),
            (&[("BF_MAP", "flat"), ("BF_MUTE", "1")], false),
            // BF_MENU_PRESS presses the keys, whatever else the run is
            (&[("BF_MENU_PRESS", "a@0.5")], false),
            (&[("BF_MENU_PRESS", "a@0.5"), ("BF_CAPTURE", "c:/caps"), ("BF_SETTINGS", "none")], false),
            // nobody is there
            (&[("BF_SETTINGS", "none")], true),
            (&[("BF_SETTINGS", "None"), ("BF_MUTE", "1")], true),
            (&[("BF_CAPTURE", "c:/caps")], true),
            (&[("BF_BACKGROUND", "1"), ("BF_SETTINGS", "C:/t/settings.toml")], true),
            (&[("BF_MENU_GO", "1")], true),
            (&[("BF_TEST_LEVEL_FAIL", "mp1")], true),
            (&[("BF_STATE_LOG", "state.log")], true),
            (&[("BF_EDITOR_TOOL", "0.3,scenery")], true),
            (&[("BF_EDITOR_TOOL", "0.3,scenery"), ("BF_SETTINGS", "C:/t/settings.toml")], true),
        ];
        for (vars, nobody) in rows {
            assert_eq!(unattended(&Env::of(vars, Some("C:/app/BruteForceReloaded"))), nobody, "{vars:?}");
        }
    }

    /// Walks `steps` from `start` (the screen shown before the first, none at the menu's first),
    /// asserting each open's step back (true) or forward (false).
    fn walk(start: Option<Screen>, steps: &[(Screen, bool)]) {
        let mut from = start;
        for &(to, back) in steps {
            assert_eq!(stepped_back(from, to), back, "{from:?} to {to:?}");
            from = Some(to);
        }
    }

    /// The steps back (#507 finding 4, the review's round 3): B up the menu tree is a step back,
    /// any other open a step forward. Along the campaign path and back; the deathmatch pages, whose
    /// JOIN goes back to the rules page past the squad page, with bots too (#874: the BOTS row's A to
    /// BOTS and BOTS' A to JOIN forward, BOTS' B to the rules page back); SELECT MISSION back to the
    /// mode's panel (#785), the MULTIPLAYER submenu and the main menu, then the submenu again forward;
    /// JOIN SESSION's list a step forward, B from it a step back (#789).
    #[test]
    fn b_up_the_menu_tree_is_a_step_back() {
        use campaign::Step;
        let list = Screen::Join(join::Page::List(host::Mode::Deathmatch));
        walk(None, &[(Screen::Title, false), (Screen::Main, false), (Screen::Campaign(Step::Type), false), (Screen::Campaign(Step::Profile), false),
                     (Screen::Campaign(Step::Slot), false), (Screen::Campaign(Step::Name), false), (Screen::Campaign(Step::Slot), true),
                     (Screen::Campaign(Step::Difficulty), false), (Screen::Campaign(Step::Join), false), (Screen::Campaign(Step::Difficulty), true),
                     (Screen::Campaign(Step::Slot), true), (Screen::Campaign(Step::Profile), true), (Screen::Campaign(Step::Type), true),
                     (Screen::Campaign(Step::Profile), false), (Screen::Campaign(Step::Type), true), (Screen::Main, true),
                     (Screen::Multiplayer, false), (Screen::MatchType, false), (Screen::Missions, false), (Screen::Setup, false),
                     (Screen::Bots, false), (Screen::Setup, true), (Screen::Bots, false), (Screen::Members, false), (Screen::Setup, true),
                     (Screen::Members, false), (Screen::Setup, true), (Screen::Teams, false),
                     (Screen::Members, false), (Screen::Teams, true), (Screen::Members, false), (Screen::Setup, true), (Screen::Missions, true),
                     (Screen::MatchType, true), (list, false), (Screen::MatchType, true), (Screen::Multiplayer, true),
                     (Screen::Main, true), (Screen::Options, false), (Screen::Main, true), (Screen::Multiplayer, false)]);
        assert_eq!(b_target(Screen::Bots), Some(Screen::Setup));
    }

    /// SELECT PROFILE's own screens (#744): New Profile's ENTER NAME and PROFILE OPTIONS each a step forward,
    /// and on to SELECT CAMPAIGN (take01 18.1 and 23.6 s: their titles type in); the message box a step forward,
    /// and from it back to SELECT PROFILE a step back (take03 6.7 s, take04: the title whole); B on ENTER NAME
    /// and on PROFILE OPTIONS a step back.
    #[test]
    fn the_profiles_screens_step_from_select_profile() {
        use campaign::Step;
        let c = Screen::Campaign;
        walk(Some(c(Step::Type)), &[(c(Step::Profile), false), (c(Step::ProfileName), false), (c(Step::ProfileOptions), false), (c(Step::Slot), false),
                                    (c(Step::Profile), true), (c(Step::ProfileBox), false), (c(Step::Profile), true), (c(Step::ProfileName), false),
                                    (c(Step::Profile), true), (c(Step::ProfileName), false), (c(Step::ProfileBox), false), (c(Step::Profile), true),
                                    (c(Step::ProfileName), false), (c(Step::ProfileOptions), false), (c(Step::Profile), true)]);
        // (OPTIONS' list, #771: A on OPTIONS a step forward, its pages as the campaign path's, B back to OPTIONS)
        walk(Some(Screen::Options), &[(c(Step::Profile), false), (c(Step::ProfileOptions), false), (c(Step::Profile), true), (Screen::Options, true),
                                      (c(Step::Profile), false), (c(Step::ProfileName), false), (c(Step::ProfileOptions), false), (c(Step::Profile), true),
                                      (Screen::Options, true), (Screen::Main, true)]);
    }

    /// The review's round 3 failing path: a front end entered part-way down. A run started in a map
    /// (BF_MAP, BF_TEST_BACK to SELECT MISSION; the menu had shown nothing, or LOADING) then B, B, B
    /// and A on MULTIPLAYER: three steps back (the mode's panel since #785), then Main to MULTIPLAYER
    /// a step forward (the trail of screens opened so far had it a step back for the rest of the run).
    /// And BF_MENU_SCREEN's jump from the title part-way down the campaign path: B there is a step
    /// back.
    #[test]
    fn a_front_end_entered_part_way_down_steps_as_from_the_title() {
        use campaign::Step;
        for start in [None, Some(Screen::Loading)] {
            walk(start, &[(Screen::Missions, false), (Screen::MatchType, true), (Screen::Multiplayer, true), (Screen::Main, true),
                          (Screen::Multiplayer, false), (Screen::MatchType, false), (Screen::Missions, false), (Screen::MatchType, true)]);
        }
        walk(Some(Screen::Title), &[(Screen::Campaign(Step::Slot), false), (Screen::Campaign(Step::Profile), true),
                                    (Screen::Campaign(Step::Slot), false), (Screen::Campaign(Step::Profile), true)]);
        walk(Some(Screen::Title), &[(Screen::Options, false), (Screen::Main, true), (Screen::Options, false)]);
    }

    /// The map editor's menu (#309): its screens a step forward from it and back to it, the rename a step
    /// back to LOAD LEVEL, CREATE LEVEL's name (#690) a step forward from it and back to it, the menu a step
    /// back to the main menu; and back from a session (the front end opened afresh on the menu) B is a step
    /// back.
    #[test]
    fn the_editor_menu_steps_back_up_its_tree() {
        use editor_menu::Page;
        walk(None, &[(Screen::Title, false), (Screen::Main, false), (Screen::Editor(Page::Menu), false), (Screen::Editor(Page::Create), false),
                     (Screen::Editor(Page::Name), false), (Screen::Editor(Page::Create), true), (Screen::Editor(Page::Menu), true), (Screen::Editor(Page::Load), false), (Screen::Editor(Page::Rename), false),
                     (Screen::Editor(Page::Load), true), (Screen::Editor(Page::Menu), true), (Screen::Editor(Page::Import), false),
                     (Screen::Editor(Page::Menu), true), (Screen::Main, true)]);
        walk(None, &[(Screen::Editor(Page::Menu), false), (Screen::Main, true), (Screen::Editor(Page::Menu), false)]);
    }

    /// HOST SESSION's path (#788): from the mode's panel SELECT PROFILE, SESSION NAME, SELECT MISSION, the
    /// rules page and WAITING FOR PEERS each a step forward, its box too and closing it a step back; B back
    /// down the same way a step back each, SELECT MISSION's leave question a step forward and its B a step
    /// back, then SESSION NAME, SELECT PROFILE and the panel each a step back (their second parents on this
    /// path, `host::parent`). The campaign's through SELECT CAMPAIGN, SELECT DIFFICULTY and SELECT MISSION
    /// the same way.
    #[test]
    fn the_host_path_steps_back_up_its_pages() {
        use campaign::Step;
        use host::{Mode, Page};
        let (c, h) = (Screen::Campaign, Screen::Host);
        let dm = Mode::Deathmatch;
        walk(Some(Screen::Multiplayer), &[(Screen::MatchType, false), (c(Step::Profile), false), (h(Page::Name), false), (Screen::Missions, false),
                                          (Screen::Setup, false), (h(Page::Peers(dm)), false), (h(Page::Box(dm)), false), (h(Page::Peers(dm)), true),
                                          (Screen::Setup, true), (Screen::Missions, true), (h(Page::Leave(dm)), false), (Screen::Missions, true),
                                          (h(Page::Name), true), (c(Step::Profile), true), (Screen::MatchType, true), (Screen::Multiplayer, true)]);
        let sdm = Mode::SquadDeathmatch;
        walk(Some(Screen::Setup), &[(Screen::Teams, false), (h(Page::Peers(sdm)), false), (Screen::Teams, true), (Screen::Setup, true)]);
        let camp = Mode::Campaign;
        walk(Some(Screen::Main), &[(c(Step::Type), false), (c(Step::Profile), false), (h(Page::Name), false), (c(Step::Slot), false),
                                   (c(Step::Difficulty), false), (c(Step::SelectMission), false), (h(Page::Peers(camp)), false),
                                   (c(Step::SelectMission), true), (c(Step::Difficulty), true), (c(Step::Slot), true), (h(Page::Leave(camp)), false),
                                   (c(Step::Slot), true), (h(Page::Name), true), (c(Step::Profile), true), (c(Step::Type), true), (Screen::Main, true)]);
        // (a campaign that passed SELECT MISSION: WAITING FOR PEERS' B goes to SELECT DIFFICULTY, a step back too)
        walk(Some(c(Step::Difficulty)), &[(h(Page::Peers(camp)), false), (c(Step::Difficulty), true)]);
        // (the leave question's A: the main menu, a step back)
        walk(Some(h(Page::Leave(dm))), &[(Screen::Main, true)]);
    }

    /// JOIN SESSION's pages (#789): from the mode's panel (or CAMPAIGN TYPE) the session list, ENTER CODE,
    /// its box and WAITING FOR PEERS as a client each a step forward; closing the code's box, B on ENTER
    /// CODE and the leave question's B each a step back; the client's box and the leave question's A back
    /// to the list a step back, then B to the panel (CAMPAIGN TYPE) and the submenu (the main menu).
    #[test]
    fn the_join_path_steps_back_up_its_pages() {
        use campaign::Step;
        use join::Page;
        let j = Screen::Join;
        for (mode, parent, above) in [(host::Mode::Deathmatch, Screen::MatchType, Screen::Multiplayer),
                                      (host::Mode::SquadDeathmatch, Screen::MatchType, Screen::Multiplayer),
                                      (host::Mode::Campaign, Screen::Campaign(Step::Type), Screen::Main)] {
            walk(Some(above), &[(parent, false), (j(Page::List(mode)), false), (j(Page::Code(mode)), false), (j(Page::CodeBox(mode)), false),
                                (j(Page::Code(mode)), true), (j(Page::List(mode)), true), (j(Page::Peers(mode)), false), (j(Page::Leave(mode)), false),
                                (j(Page::Peers(mode)), true), (j(Page::PeersBox(mode)), false), (j(Page::List(mode)), true),
                                (j(Page::Peers(mode)), false), (j(Page::Leave(mode)), false), (j(Page::List(mode)), true), (parent, true),
                                (above, true)]);
        }
    }

    /// The editor menu's presses (#309): its keys read, `type=`'s text kept as it was written (its key in
    /// any case), and made into the frame's asks, the text typed.
    #[test]
    fn editor_presses_read_and_type() {
        let left = Presses::parse("Y@1;n@1.5,DELETE@2;erase@2.5;done@3;type=Fort Knox 2@3.5;TYPE=abC@4");
        let keys: Vec<&str> = left.iter().map(|p| p.key.as_str()).collect();
        assert_eq!(keys, ["y", "n", "delete", "erase", "done", "type=Fort Knox 2", "type=abC"]);
        let mut p = Presses { left, ..Presses::default() };
        let mut typed = String::new();
        let (mut y, mut n, mut delete, mut erase, mut done) = (0, 0, 0, 0, 0);
        for _ in 0..40 {
            let mut frame = devices::Frame::default();
            p.due(0.125, &mut frame);
            let (asked, _) = frame.merged();
            typed.push_str(&asked.typed);
            y += asked.y as i32;
            n += asked.n as i32;
            delete += asked.delete as i32;
            erase += asked.erase as i32;
            done += asked.done as i32;
        }
        assert_eq!((y, n, delete, erase, done), (1, 1, 1, 1, 1));
        assert_eq!(typed, "Fort Knox 2abC");
    }

    /// DEL is Delete Profile / Delete Campaign (X) on SELECT PROFILE and SELECT CAMPAIGN, and stays
    /// the editor menus' Delete elsewhere.
    #[test]
    fn delete_acts_as_x_on_the_campaign_lists() {
        let mut asked = Asked { delete: true, ..default() };
        delete_as_x(true, false, &mut asked);
        assert!(asked.x && !asked.delete, "SELECT PROFILE takes DEL as X");
        let mut asked = Asked { delete: true, ..default() };
        delete_as_x(false, true, &mut asked);
        assert!(asked.x && !asked.delete, "SELECT CAMPAIGN takes DEL as X");
        let mut asked = Asked { delete: true, ..default() };
        delete_as_x(false, false, &mut asked);
        assert!(!asked.x && asked.delete, "other screens keep delete (the editor's menus)");
        let mut asked = Asked { x: true, ..default() };
        delete_as_x(true, true, &mut asked);
        assert!(asked.x && !asked.delete, "X itself is kept");
    }

    /// #793: CAMPAIGN's description, the game's h_f35a957d with its line breaks as the table has
    /// them, reads in Reloaded's words (D2): "over a network", not "over a System Link network" nor the
    /// "a a network network" the other words alone would make. The other entries' descriptions, the
    /// game's CREDITS among them, are as they were, and none says Xbox or System Link.
    #[test]
    fn the_main_menu_says_reloaded_words() {
        let strings: HashMap<u32, String> = [
            (0xF35A_957D, "Create a campaign, start an \ninstant-action campaign, resume \nan in-progress campaign, or \nhost/join a session over a System \n\
                           Link network, of up to 4 players.".to_string()),
            (0x0CEB_37E1, "See the roster of the 23rd Special Forces.".to_string()),
        ].into();
        assert_eq!(main_about(0, &strings), "Create a campaign, start an instant-action campaign, resume an in-progress campaign, or \
                                             host/join a session over a network, of up to 4 players.");
        assert_eq!(main_about(4, &strings), "See the roster of the 23rd Special Forces.");
        for entry in 0..MAIN.len() {
            let text = main_about(entry, &strings);
            assert!(!text.contains("Xbox") && !text.contains("System Link"), "entry {entry}: {text}");
        }
        for (entry, about) in [(1, MULTIPLAYER_ABOUT), (2, EDITOR_ABOUT), (3, OPTIONS_ABOUT)] {
            assert_eq!(main_about(entry, &strings), about.text(&strings));
        }
    }

    /// The main menu's entries (#193, #310): CAMPAIGN first (the menu opens on it), then the demo's
    /// MULTIPLAYER and EDITOR, then the game's OPTIONS and CREDITS.
    #[test]
    fn main_menu_order() {
        assert_eq!(MAIN.len(), MAIN_BOXES.len());
        let words: Vec<Say> = MAIN.iter().map(|m| m.0).collect();
        assert_eq!(words, [Say::Game(S_CAMPAIGN), MULTIPLAYER, EDITOR, Say::Game(0x1EB0_7CA1), Say::Game(S_CREDITS)]);
        assert_eq!(MAIN[3], (OPTIONS, OPTIONS_ABOUT));
    }

    /// BF_MENU_PRESS's entries (#507): a press, a press held for a time, the new keys; an entry
    /// that doesn't read is left out. A held direction is down from its frame for its time, a press
    /// a frame at a time; only directions are held.
    #[test]
    fn menu_presses_read_and_hold() {
        let left = Presses::parse("a@0.5; right@2.0:1.5,x@3, tab_next@3.5;tab_prev@4;bad;up@;down@1:x");
        let keys: Vec<(&str, f32, f32)> = left.iter().map(|p| (p.key.as_str(), p.at, p.held)).collect();
        assert_eq!(keys, [("a", 0.5, 0.0), ("right", 2.0, 1.5), ("x", 3.0, 0.0), ("tab_next", 3.5, 0.0), ("tab_prev", 4.0, 0.0)]);
        let mut p = Presses { left: Presses::parse("right@0.25:0.5;a@0.375:2"), ..Presses::default() };
        let (mut rights, mut held_frames, mut selects) = (0, 0, 0);
        for _ in 0..30 {
            let mut frame = devices::Frame::default();
            p.due(0.125, &mut frame);
            let (asked, held) = frame.merged();
            rights += asked.right as i32;
            held_frames += held.right as i32;
            selects += asked.select as i32;
            assert!(!held.up && !held.down && !held.left);
        }
        // (the first frame starts the clock; the right is down in the frames at 0.25, 0.375, 0.5
        // and 0.625, up at 0.75; the A pressed once and not held)
        assert_eq!((rights, held_frames, selects), (1, 4, 1));
    }

    /// BF_MENU_PRESS's `point=` and `click=` (#874): their places read as window pixels, a place that
    /// doesn't read none; a press's place is kept for the frame it comes due in, a key's none.
    #[test]
    fn the_hooks_points_and_clicks() {
        assert_eq!(Presses::pointed("point=425:254"), Some((Vec2::new(425.0, 254.0), false)));
        assert_eq!(Presses::pointed("click= 12.5 : 7 "), Some((Vec2::new(12.5, 7.0), true)));
        assert_eq!(["click=425", "click=a:b", "tap=1:2", "click", "a"].map(Presses::pointed), [None; 5]);
        let mut p = Presses { left: Presses::parse("point=10:20@0.25;a@0.5;click=30:40@0.75;click=x@1"), ..Presses::default() };
        let mut taken = vec![];
        for _ in 0..12 {
            let mut frame = devices::Frame::default();
            p.due(0.125, &mut frame);
            taken.extend(p.pointer.take());
        }
        assert_eq!(taken, [(Vec2::new(10.0, 20.0), false), (Vec2::new(30.0, 40.0), true)]);
    }

    /// The target the hook's pixel is on (#874, `target_under`): the topmost of those whose box holds it,
    /// none outside them all.
    #[test]
    fn the_hooks_pixel_finds_the_top_target() {
        let node = |w: f32, h: f32, stack_index: u32| ComputedNode { size: Vec2::new(w, h), stack_index, ..default() };
        let at = |x: f32, y: f32| GlobalTransform::from_translation(Vec3::new(x, y, 0.0));
        // (a quadrant with an arrow on top of its left edge, as the join page's)
        let targets = [(Item::JoinSeat(multiplayer::JoinTarget::Quadrant(0)), node(200.0, 100.0, 1), at(100.0, 50.0)),
                       (Item::JoinSeat(multiplayer::JoinTarget::Arrow(0, true)), node(20.0, 20.0, 2), at(10.0, 50.0))];
        let under = |x: f32, y: f32| target_under(targets.iter().map(|(i, n, t)| (i, n, t)), Vec2::new(x, y));
        assert!(matches!(under(10.0, 50.0), Some(Item::JoinSeat(multiplayer::JoinTarget::Arrow(0, true)))), "the arrow, on top");
        assert!(matches!(under(120.0, 90.0), Some(Item::JoinSeat(multiplayer::JoinTarget::Quadrant(0)))));
        assert!(under(250.0, 50.0).is_none() && under(100.0, 120.0).is_none());
    }

    /// BF_MENU_PRESS's devices (#787): `p2:` .. `p4:` before a press (in any case) name its device, none
    /// or `p1:` device 1; another prefix names none (left in the key, which doesn't read). The hook's
    /// devices are 1 and those its presses name. Each press, and each held direction, is its own device's
    /// in the frame.
    #[test]
    fn presses_name_their_devices() {
        let left = Presses::parse("a@1;p2:start@2;P3:b@2.5:0;p1:left@3:0.25;p5:a@4;p4:type=x:y@4.5");
        let got: Vec<(u8, &str, f32, f32)> = left.iter().map(|p| (p.device, p.key.as_str(), p.at, p.held)).collect();
        assert_eq!(got, [(1, "a", 1.0, 0.0), (2, "start", 2.0, 0.0), (3, "b", 2.5, 0.0), (1, "left", 3.0, 0.25), (1, "p5:a", 4.0, 0.0),
                         (4, "type=x:y", 4.5, 0.0)]);
        assert_eq!(Presses::devices_of(&left), [1, 2, 3, 4]);
        assert_eq!(Presses::devices_of(&Presses::parse("a@1;b@2")), [1]);
        let mut p = Presses { left: Presses::parse("p2:right@0.25:0.5;start@0.375"), ..Presses::default() };
        let mut frames = vec![];
        for _ in 0..5 {
            let mut frame = devices::Frame::default();
            p.due(0.125, &mut frame);
            let held = frame.of(Device::Hook(2)).1.right;
            let pressed: Vec<(Device, bool, bool)> = frame.pressed().into_iter().map(|(d, a)| (d, a.right, a.start)).collect();
            frames.push((pressed, held));
        }
        // (the first frame starts the clock: the frames at 0, 0.125, 0.25, 0.375 and 0.5 s)
        assert_eq!(frames[1], (vec![], false));
        assert_eq!(frames[2], (vec![(Device::Hook(2), true, false)], true));
        assert_eq!(frames[3], (vec![(Device::Hook(1), false, true)], true), "device 2 holds Right on");
        assert_eq!(frames[4], (vec![], true));
    }

    /// The menus' lists (`campaign::step_pick`) go round at their ends, as the game's menus do (0x100250 through
    /// FUN_000ffca0 and FUN_000ffc40; #950), with the move sound, on a press and on a held direction's repeat
    /// alike; a list of one, or of none, moves and sounds nothing. A press of neither isn't the list's. The
    /// sounds are those asked of `play` (`asked_sounds`), so the test says the same under BF_MUTE, which spawns
    /// none.
    #[test]
    fn a_list_goes_round_at_its_ends() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.insert_resource(Sfx([SND_ERROR, SND_MOVE].map(|s| (s, (Handle::default(), 1.0))).into_iter().collect()));
        asked_sounds();
        // (whether a step was taken from `from` in a list of `n`, the pick after it and the sounds it asked for)
        let mut step = |from: usize, n: usize, asked: Asked| -> (bool, usize, Vec<u32>) {
            let (taken, pick) = world.run_system_once(move |mut commands: Commands, sfx: Res<Sfx>| {
                let mut pick = from;
                (campaign::step_pick(&mut commands, &sfx, &mut pick, n, &asked), pick)
            }).expect("step_pick");
            (taken, pick, asked_sounds())
        };
        for repeat in [false, true] {
            let (up, down) = (Asked { up: true, repeat, ..default() }, Asked { down: true, repeat, ..default() });
            assert_eq!(step(0, 3, down.clone()), (true, 1, vec![SND_MOVE]), "down the list");
            assert_eq!(step(2, 3, up.clone()), (true, 1, vec![SND_MOVE]), "up the list");
            assert_eq!(step(2, 3, down.clone()), (true, 0, vec![SND_MOVE]), "from the last to the first");
            assert_eq!(step(0, 3, up.clone()), (true, 2, vec![SND_MOVE]), "from the first to the last");
            for n in [0, 1] {
                assert_eq!(step(0, n, down.clone()), (true, 0, vec![]), "no other item among {n}");
                assert_eq!(step(0, n, up.clone()), (true, 0, vec![]), "no other item among {n}");
            }
        }
        assert_eq!(step(1, 3, Asked { select: true, ..default() }), (false, 1, vec![]));
    }

    /// A listbox (SELECT PROFILE's, SELECT CAMPAIGN's and the editor's lists: `campaign::step_listbox`)
    /// takes Up and Down as the game's listbox input does (0x102820): a step moves with the move sound, a
    /// press at an end or in an empty list is taken and moves and sounds nothing, on a press and on a held
    /// direction's repeat alike (#797). The sounds as `asked_sounds` has them.
    #[test]
    fn a_listbox_is_silent_at_its_ends() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.insert_resource(Sfx([SND_ERROR, SND_MOVE].map(|s| (s, (Handle::default(), 1.0))).into_iter().collect()));
        asked_sounds();
        // (the pick after one press, from `from` in a list of `n`, and the sounds it asked for)
        let mut step = |from: usize, n: usize, up: bool, repeat: bool| -> (usize, Vec<u32>) {
            let pick = world.run_system_once(move |mut commands: Commands, sfx: Res<Sfx>| {
                let mut pick = from;
                let asked = Asked { up, down: !up, repeat, ..default() };
                assert!(campaign::step_listbox(&mut commands, &sfx, &mut pick, n, &asked), "Up and Down are always taken");
                pick
            }).expect("step_listbox");
            (pick, asked_sounds())
        };
        assert_eq!(step(0, 3, false, false), (1, vec![SND_MOVE]), "down the list");
        assert_eq!(step(2, 3, true, false), (1, vec![SND_MOVE]), "up the list");
        assert_eq!(step(1, 3, false, true), (2, vec![SND_MOVE]), "a repeat moves, with its sound");
        for repeat in [false, true] {
            assert_eq!(step(0, 3, true, repeat), (0, vec![]), "at the top");
            assert_eq!(step(2, 3, false, repeat), (2, vec![]), "at the bottom");
            assert_eq!(step(0, 1, false, repeat), (0, vec![]), "a list of one row");
            assert_eq!(step(0, 0, true, repeat), (0, vec![]), "no rows");
            assert_eq!(step(0, 0, false, repeat), (0, vec![]), "no rows");
        }
        // (a press that asks no step is not the list's)
        let taken = world.run_system_once(|mut commands: Commands, sfx: Res<Sfx>| {
            campaign::step_listbox(&mut commands, &sfx, &mut 0, 3, &Asked { select: true, ..default() })
        }).expect("step_listbox");
        assert!(!taken && asked_sounds().is_empty());
    }

    /// The menu compares with itself (`input`, #882's review): a copy is equal until one of its screens'
    /// choices moves, deep in the campaign path's state too, so a repeat that changes nothing leaves the
    /// menu unmarked and one that moves a choice marks it.
    #[test]
    fn a_menu_compares_with_itself() {
        let menu = Menu::default();
        let mut copy = menu.clone();
        assert!(copy == menu);
        copy.setup.time = 60;
        assert!(copy != menu, "TIME LIMIT moved");
        let mut copy = menu.clone();
        copy.bot_page.rows[3].color = 2;
        assert!(copy != menu, "a bot's team moved");
        let mut copy = menu.clone();
        copy.teams.seats[1].page = multiplayer::JoinPage::Character;
        assert!(copy != menu, "a quadrant's page");
    }

    /// SELECT MISSION's carousel steps with Left / Right and the mouse wheel (up previous, down
    /// next), wrapping round the list; a key wins over the wheel in the same frame.
    #[test]
    fn the_carousel_steps_with_the_keys_and_the_wheel() {
        assert_eq!(carousel_step(0, 3, false, false, 0), None);
        assert_eq!(carousel_step(0, 0, true, false, 0), None);
        assert_eq!(carousel_step(0, 3, true, false, 0), Some(2));
        assert_eq!(carousel_step(2, 3, false, true, 0), Some(0));
        assert_eq!(carousel_step(0, 3, false, false, 1), Some(2), "wheel up goes back");
        assert_eq!(carousel_step(2, 3, false, false, -1), Some(0), "wheel down goes on");
        assert_eq!(carousel_step(1, 1, false, false, -1), Some(0), "one item stays");
        assert_eq!(carousel_step(0, 3, false, true, 1), Some(1), "a key wins over the wheel");
        assert_eq!(carousel_step(0, 3, true, false, -1), Some(2), "a key wins over the wheel");
    }

    /// SELECT MISSION's map carousel (deathmatch and squad deathmatch): the wheel down goes to
    /// the next map, up to the previous, wrapping round the list; A goes on to the rules page, on its
    /// first row; B back to the mode's panel.
    #[test]
    fn the_map_carousel_takes_the_wheel() {
        fn assets() -> Assets2 {
            let map = |file: &str| Map { file: file.into(), title: file.into(), players: String::new(), planet: String::new(),
                                          text: String::new(), preview: None, most: 4 };
            let maps: HashMap<u32, Vec<Map>> = [(LEVEL_DEATHMATCH, vec![map("mp1"), map("mp2"), map("mp3")]),
                                                (LEVEL_SQUAD_DEATHMATCH, vec![map("sdm_e34"), map("sdm_e10")])].into();
            let font = || AtlasFont::new(Handle::default(), HashMap::new());
            Assets2 { maps, strings: HashMap::new(), font: font(), body: font(), buttons: Handle::default(),
                      button_rects: vec![], logo: None, squads: vec![], panel: vec![], arrow: None, ring: vec![] }
        }
        let run = |kind: u32, pick: usize, asked: Asked| {
            use bevy::ecs::system::RunSystemOnce;
            let mut world = World::new();
            let mut menu = Menu::default();
            menu.screen = Screen::Missions;
            menu.kind = kind;
            menu.pick.insert(kind, pick);
            menu.setup.row = 2;
            world.insert_resource(menu);
            world.insert_resource(Sfx::default());
            world.insert_resource(assets());
            world.run_system_once(move |mut commands: Commands, mut menu: ResMut<Menu>, sfx: Res<Sfx>, assets: Res<Assets2>| {
                missions_input(&mut commands, &mut menu, &asked, &sfx, &assets);
            }).expect("missions_input");
            let menu = world.resource::<Menu>();
            (menu.pick.get(&kind).copied(), menu.screen, menu.setup.row)
        };
        assert_eq!(run(LEVEL_DEATHMATCH, 0, Asked { wheel: -1, ..default() }), (Some(1), Screen::Missions, 2), "wheel down");
        assert_eq!(run(LEVEL_DEATHMATCH, 2, Asked { wheel: -1, ..default() }).0, Some(0), "wheel down wraps");
        assert_eq!(run(LEVEL_DEATHMATCH, 0, Asked { wheel: 1, ..default() }).0, Some(2), "wheel up wraps");
        assert_eq!(run(LEVEL_SQUAD_DEATHMATCH, 0, Asked { wheel: 1, ..default() }).0, Some(1), "the squad maps scroll too");
        assert_eq!(run(LEVEL_SQUAD_DEATHMATCH, 1, Asked { wheel: -1, ..default() }).0, Some(0), "wheel down wraps");
        assert_eq!(run(LEVEL_DEATHMATCH, 0, Asked { select: true, ..default() }), (Some(0), Screen::Setup, 0), "A goes on to the rules page's first row");
        assert_eq!(run(LEVEL_SQUAD_DEATHMATCH, 1, Asked { back: true, ..default() }).1, Screen::MatchType, "B back to the mode's panel");
    }

    /// DEATHMATCH RULES' A (#874): on the BOTS row of a local deathmatch with BOTS at 1 or more, on to the
    /// BOTS page on BOT 1's character, its rows as they were and no quadrant woken yet; on the other
    /// rows, or with NONE, straight to the join page, its first quadrant the pressing device's; squad
    /// deathmatch to SELECT SQUAD as before.
    #[test]
    fn only_the_bots_rows_a_opens_the_bots_page() {
        use crate::match_rules::Pick;
        let run = |kind: u32, bots: usize, row: usize| {
            use bevy::ecs::system::RunSystemOnce;
            let map = |file: &str| Map { file: file.into(), title: file.into(), players: String::new(), planet: String::new(),
                                          text: String::new(), preview: None, most: 4 };
            let maps: HashMap<u32, Vec<Map>> = [(LEVEL_DEATHMATCH, vec![map("mp1")]), (LEVEL_SQUAD_DEATHMATCH, vec![map("sdm_e34")])].into();
            let font = || AtlasFont::new(Handle::default(), HashMap::new());
            let mut world = World::new();
            let mut menu = Menu { screen: Screen::Setup, kind, ..default() };
            (menu.setup.bots, menu.setup.row) = (bots, row);
            (menu.bot_page.row, menu.bot_page.column) = (2, 1);
            menu.bot_page.rows[0].pick = Pick::Place(5);
            world.insert_resource(menu);
            world.insert_resource(Sfx::default());
            world.insert_resource(Assets2 { maps, strings: HashMap::new(), font: font(), body: font(), buttons: Handle::default(),
                                            button_rects: vec![], logo: None, squads: vec![], panel: vec![], arrow: None, ring: vec![] });
            let asked = Asked { select: true, device: Some(Device::Hook(2)), ..default() };
            world.run_system_once(move |mut commands: Commands, mut menu: ResMut<Menu>, sfx: Res<Sfx>, assets: Res<Assets2>| {
                multiplayer::setup_input(&mut commands, &mut menu, &asked, &sfx, &assets, 0.0, &|_| false);
            }).expect("setup_input");
            let menu = world.resource::<Menu>();
            (menu.screen, (menu.bot_page.row, menu.bot_page.column), menu.bot_page.rows[0].pick, menu.teams.seats[0].device)
        };
        assert_eq!(run(LEVEL_DEATHMATCH, 3, 2), (Screen::Bots, (0, 0), Pick::Place(5), None), "the BOTS page on BOT 1's character, its rows kept");
        for row in 0..2 {
            assert_eq!(run(LEVEL_DEATHMATCH, 3, row), (Screen::Members, (2, 1), Pick::Place(5), Some(Device::Hook(2))), "row {row}: the join page");
        }
        assert_eq!(run(LEVEL_DEATHMATCH, 0, 2), (Screen::Members, (2, 1), Pick::Place(5), Some(Device::Hook(2))), "NONE: the join page");
        assert_eq!(run(LEVEL_SQUAD_DEATHMATCH, 3, 2).0, Screen::Teams, "squad deathmatch: SELECT SQUAD");
    }

    /// The match's bots from the BOTS page (#809, `Menu::rules`): a local deathmatch hands on the rows
    /// BOTS shows, a set difficulty as set and an unset one as the STANDARD the page shows (n -4, #874,
    /// whatever BF_DIFFICULTY makes the match's); a host's deathmatch has no bots, and its rows aren't
    /// filled.
    #[test]
    fn the_bots_pages_rows_are_the_matchs_bots() {
        use crate::match_rules::{Bot, BotDifficulty, Pick};
        let brutal = Bot { pick: Pick::Place(3), color: 1, difficulty: Some(BotDifficulty::Brutal) };
        let mut menu = Menu { kind: LEVEL_DEATHMATCH, ..default() };
        menu.setup.bots = 2;
        menu.bot_page.rows[0] = brutal;
        let rules = menu.rules(&[]);
        assert_eq!(rules.bots, 2);
        assert_eq!(rules.bot_list[0], brutal);
        assert_eq!(rules.bot_list[1], Bot { difficulty: Some(BotDifficulty::Standard), ..Bot::default() }, "unset: STANDARD");
        assert!(rules.bot_list.iter().all(|b| b.difficulty.is_some()), "every row has a level of its own");
        assert_eq!(menu.bot_page.rows[1].difficulty, None, "the page's row itself stays unset");
        menu.host.mode = Some(host::Mode::Deathmatch);
        let host = menu.rules(&[]);
        assert_eq!((host.bots, host.bot_list[0].difficulty), (0, None), "a host's match: no bots (#788)");
    }

    /// The main menu's five one-line entries (#310) sit at the game's 60-unit pitch from its first
    /// top, 100, with its one-line boxes' 40 height, and CREDITS' box ends well above the screen's
    /// bottom edge, where #193's pushed it.
    #[test]
    fn main_menu_is_evenly_spaced() {
        assert_eq!(MAIN_BOXES, [(100.0, 40.0), (160.0, 40.0), (220.0, 40.0), (280.0, 40.0), (340.0, 40.0)]);
        assert!(MAIN_BOXES.windows(2).all(|w| w[1].0 - w[0].0 == 60.0));
        let (top, height) = MAIN_BOXES[MAIN_BOXES.len() - 1];
        assert!(top + height <= SCREEN.y - 100.0);
    }

    /// The deathmatch rules carry the picked character's own type (`character_type`): a game-options
    /// character's is the `mp_*` type of its `<character>`'s `archetype` (the four squad slots 0..3
    /// resolve to their `mp_<name>` types, a choice from 4 on to its game-options place), and a
    /// choice from `CLASS_CHOICE_FIRST` on is Reloaded's own deathmatch character's type key
    /// (own_types.rs `DEATHMATCH`: a class's own, `Class::type_key`, but the V-Squad's Confed
    /// Marine's, whose deathmatch character is the game's, #843; then the Feral Meancast's, the
    /// Lesser Priest's and the Seer Slave's); a
    /// game-options character the data doesn't have, or a squad deathmatch, leaves the type none.
    #[test]
    fn the_deathmatch_rules_carry_the_picked_characters_type() {
        use bf_viewer::bf::own_types::DEATHMATCH;
        use bf_viewer::bf::hash::h;
        let c = |archetype: u32| bf_viewer::bf::character::GameCharacter { archetype, ..default() };
        let characters = [c(h("mp_tex")), c(h("mp_flint")), c(h("mp_brutus")), c(h("mp_hawk")),
                          c(0x048B_8580), c(0x055A_CB5F), c(0x1DC1_AA6D), c(0x1E04_E3D4)];
        let mut menu = Menu::default();
        menu.kind = LEVEL_DEATHMATCH;
        for (member, want) in [(3, Some(h("mp_tex"))), (0, Some(h("mp_brutus"))), (1, Some(h("mp_flint"))), (2, Some(h("mp_hawk"))),
                               (4, Some(0x048B_8580)), (7, Some(0x1E04_E3D4)), (8, None)] {
            menu.teams.member = member;
            let rules = menu.rules(&characters);
            assert_eq!(rules.character_type, want, "deathmatch member {member}");
            assert_eq!(rules.character, Some(member % 4));
            assert_eq!(rules.squads, [None, None]);
            assert_eq!(rules.bots, 1, "the rules page's default bots");
        }
        menu.teams.member = 7;
        assert_eq!(menu.rules(&[]).character_type, None, "no data: the slot's campaign type");
        for (k, own) in DEATHMATCH.iter().enumerate() {
            menu.teams.member = multiplayer::CLASS_CHOICE_FIRST + k;
            let rules = menu.rules(&characters);
            assert_eq!(rules.character_type, Some(own.type_key()), "Reloaded's {k}: {}", own.name());
            assert_eq!(rules.squads, [None, None]);
            assert_eq!(menu.rules(&[]).character_type, Some(own.type_key()), "Reloaded's {k} with no character list");
        }
        menu.teams.member = multiplayer::CLASS_CHOICE_FIRST + 11;
        assert_eq!(menu.rules(&characters).character_type, Some(h("mp_feral_meancast")), "the Feral Meancast, after the classes");
        menu.teams.member = multiplayer::CLASS_CHOICE_FIRST + 13;
        assert_eq!(menu.rules(&characters).character_type, Some(h("mp_seer_slave")), "the Seer Slave, the last");
        menu.kind = LEVEL_SQUAD_DEATHMATCH;
        menu.teams.member = 3;
        let rules = menu.rules(&characters);
        assert_eq!((rules.character, rules.character_type), (Some(3), None), "squad deathmatch: the member's place, no dm type");
        assert_eq!(rules.squads, [Some(0), Some(1)]);
        assert_eq!(rules.team, 0, "Team 1");
        // (#798: Team 2's squad first, and its team carried, whose start points it takes)
        menu.teams.team = 1;
        let rules = menu.rules(&characters);
        assert_eq!((rules.squads, rules.team), ([Some(1), Some(0)], 1));
        // (a deathmatch has no squad team: its colour is its team)
        menu.kind = LEVEL_DEATHMATCH;
        assert_eq!(menu.rules(&characters).team, 0);
    }

    /// A map's `Return` is spent as the menu opens on it (#310 review): a later way into the menu
    /// that leaves nothing behind (a campaign's last briefing, play_briefing.rs `Then::Menu`)
    /// opens on the title, not on that map's SELECT MISSION again.
    #[test]
    fn a_return_is_spent_once_the_menu_has_opened_on_it() {
        use bevy::ecs::system::RunSystemOnce;
        let font = || AtlasFont::new(Handle::default(), HashMap::new());
        let mut world = World::new();
        world.insert_resource(Assets::<Image>::default());
        world.insert_resource(NextState::<super::super::AppState>::default());
        // (open_menu reads the music volume, #506)
        world.insert_resource(super::super::Settings::default());
        world.insert_resource(MenuMedia { music: None, frames: Arc::new(Frames::Held(vec![])) });
        world.insert_resource(Assets2 { maps: HashMap::new(), strings: HashMap::new(), font: font(), body: font(), buttons: Handle::default(),
                                        squads: vec![], button_rects: vec![], logo: None, panel: vec![], arrow: None, ring: vec![] });
        world.insert_resource(Return { map: Some("mp1".into()), deathmatch: true, main: false, editor: false });
        world.run_system_once(open_menu).expect("open_menu");
        let menu = world.resource::<Menu>();
        assert_eq!((menu.screen, menu.kind, menu.main), (Screen::Missions, LEVEL_DEATHMATCH, multiplayer::main_entry()));
        assert!(world.get_resource::<Return>().is_none());
        // (the next way in leaves nothing behind)
        world.run_system_once(open_menu).expect("open_menu");
        assert_eq!(world.resource::<Menu>().screen, Screen::Title);
    }

    /// #883: A on a deathmatch map sets BOTS to the map's own count until the player has changed it,
    /// then keeps theirs, NONE included (play_multiplayer_menu.rs `Setup::map_picked`); a squad
    /// deathmatch map leaves BOTS as it was.
    #[test]
    fn a_map_pick_takes_the_maps_bots_until_they_are_changed() {
        use bevy::ecs::system::RunSystemOnce;
        let run = |kind: u32, bots: usize, changed: bool| {
            let map = |file: &str| Map { file: file.into(), title: file.into(), players: String::new(), planet: String::new(),
                                          text: String::new(), preview: None, most: 4 };
            let maps: HashMap<u32, Vec<Map>> = [(LEVEL_DEATHMATCH, vec![map("mp1")]), (LEVEL_SQUAD_DEATHMATCH, vec![map("sdm_e34")])].into();
            let font = || AtlasFont::new(Handle::default(), HashMap::new());
            let mut world = World::new();
            let mut menu = Menu { screen: Screen::Missions, kind, ..default() };
            (menu.setup.bots, menu.setup.bots_changed) = (bots, changed);
            world.insert_resource(menu);
            world.insert_resource(Sfx::default());
            world.insert_resource(Assets2 { maps, strings: HashMap::new(), font: font(), body: font(), buttons: Handle::default(),
                                            button_rects: vec![], logo: None, squads: vec![], panel: vec![], arrow: None, ring: vec![] });
            let asked = Asked { select: true, ..default() };
            world.run_system_once(move |mut commands: Commands, mut menu: ResMut<Menu>, sfx: Res<Sfx>, assets: Res<Assets2>| {
                missions_input(&mut commands, &mut menu, &asked, &sfx, &assets);
            }).expect("missions_input");
            let menu = world.resource::<Menu>();
            assert_eq!(menu.screen, Screen::Setup);
            menu.setup.bots
        };
        assert_eq!(run(LEVEL_DEATHMATCH, 1, false), 3, "mp1's own: its recommended four less the player");
        assert_eq!(run(LEVEL_DEATHMATCH, 6, true), 6, "the player's number, past the map's own");
        assert_eq!(run(LEVEL_DEATHMATCH, 0, true), 0, "NONE kept");
        assert_eq!(run(LEVEL_SQUAD_DEATHMATCH, 6, false), 6, "no BOTS in squad deathmatch");
    }

    /// #883: the rules page's limits and BOTS' count are kept until Reloaded quits, through every way
    /// back to the front end: each one's new `Menu` has the last one's (the BOTS page's rows too,
    /// #809), and a match started then plays them. A run's first `Menu` has the game's defaults.
    #[test]
    fn the_rules_are_kept_from_menu_to_menu() {
        use bevy::ecs::system::RunSystemOnce;
        use crate::match_rules::Pick;
        let font = || AtlasFont::new(Handle::default(), HashMap::new());
        let mut world = World::new();
        world.insert_resource(Assets::<Image>::default());
        world.insert_resource(NextState::<super::super::AppState>::default());
        world.insert_resource(super::super::Settings::default());
        world.insert_resource(MenuMedia { music: None, frames: Arc::new(Frames::Held(vec![])) });
        world.insert_resource(Assets2 { maps: HashMap::new(), strings: HashMap::new(), font: font(), body: font(), buttons: Handle::default(),
                                        squads: vec![], button_rects: vec![], logo: None, panel: vec![], arrow: None, ring: vec![] });
        world.run_system_once(open_menu).expect("open_menu");
        assert_eq!(world.resource::<Menu>().setup, multiplayer::Setup::default(), "a run's first menu");
        // (what the rules page and the BOTS page set)
        {
            let mut menu = world.resource_mut::<Menu>();
            menu.setup = multiplayer::Setup { score: 25, time: 15, bots: 5, bots_changed: true, ..default() };
            menu.bot_page.rows[0].pick = Pick::Place(3);
        }
        let map = || Some("mp1".into());
        type Way = fn(&mut World, Option<String>);
        let ways: [(&str, Way); 8] = [
            ("a QUIT, to SELECT MISSION", |w, map| w.insert_resource(Return { map, deathmatch: true, main: false, editor: false })),
            ("the results' B and the end screen's Quit", |w, _| w.insert_resource(Return { map: None, deathmatch: true, main: true, editor: false })),
            ("the results' X", |w, map| {
                w.insert_resource(Resume { join: None });
                w.insert_resource(Return { map, deathmatch: true, main: false, editor: false });
            }),
            ("the results' Y", |w, map| {
                w.insert_resource(Resume { join: Some(None) });
                w.insert_resource(Return { map, deathmatch: true, main: false, editor: false });
            }),
            ("the map editor", |w, _| w.insert_resource(Return { map: None, deathmatch: false, main: false, editor: true })),
            ("the credits", |w, _| w.insert_resource(FromCredits)),
            ("a Game Demos video", |w, _| w.insert_resource(FromDemos)),
            ("a briefing's end, nothing left behind", |_, _| {}),
        ];
        for (way, leave) in ways {
            leave(&mut world, map());
            world.run_system_once(open_menu).expect("open_menu");
            let menu = world.resource::<Menu>();
            assert_eq!((menu.setup.score, menu.setup.time, menu.setup.bots, menu.setup.bots_changed), (25, 15, 5, true), "{way}");
            assert_eq!(menu.bot_page.rows[0].pick, Pick::Place(3), "{way}");
        }
        let mut menu = world.resource_mut::<Menu>();
        menu.kind = LEVEL_DEATHMATCH;
        let rules = menu.rules(&[]);
        assert_eq!((rules.score_limit, rules.time_limit, rules.bots), (Some(25), Some(900.0), 5), "the next match plays them");
    }

    /// #883: and through a front end that is only the way to a map (`LoadNext`): a match's restart (the
    /// results screen's Replay, the pause menu's RESTART; `restart_match`), whose match plays the rules it
    /// brings, and a load that brings none (`load_next`: a briefing's end, a Clone Squad). The map named
    /// isn't one. Each load thread is left to itself and its result is never read: without the
    /// game's data it fails at once; with it, it reads common's and the default level's data, clears
    /// the shared arena (which no test installs) and hands back the flat floor.
    #[test]
    fn the_rules_are_kept_through_a_load() {
        use bevy::ecs::system::RunSystemOnce;
        use crate::match_rules::{Pick, Rules};
        let font = || AtlasFont::new(Handle::default(), HashMap::new());
        let mut world = World::new();
        world.insert_resource(Assets::<Image>::default());
        world.insert_resource(NextState::<super::super::AppState>::default());
        world.insert_resource(MenuMedia { music: None, frames: Arc::new(Frames::Held(vec![])) });
        world.insert_resource(Assets2 { maps: HashMap::new(), strings: HashMap::new(), font: font(), body: font(), buttons: Handle::default(),
                                        squads: vec![], button_rects: vec![], logo: None, panel: vec![], arrow: None, ring: vec![] });
        let restart = Rules { score_limit: Some(5), time_limit: Some(60.0), ..default() };
        for (way, rules, what) in [("a restart", Some(restart), For::Match), ("a load with no rules", None, For::Campaign)] {
            let mut menu = Menu { kind: LEVEL_DEATHMATCH, ..default() };
            menu.setup = multiplayer::Setup { score: 25, time: 15, bots: 5, bots_changed: true, ..default() };
            menu.bot_page.rows[0].pick = Pick::Place(3);
            menu.pick.insert(LEVEL_DEATHMATCH, 2);
            world.insert_resource(menu);
            world.insert_resource(LoadNext { map: "no_such_map".into(), deathmatch: rules.is_some(), rules, what });
            world.run_system_once(open_menu).expect("open_menu");
            let menu = world.resource::<Menu>();
            assert_eq!(menu.screen, Screen::Loading, "{way}");
            assert_eq!((menu.setup.score, menu.setup.time, menu.setup.bots, menu.setup.bots_changed), (25, 15, 5, true), "{way}");
            assert_eq!(menu.bot_page.rows[0].pick, Pick::Place(3), "{way}");
            // (the match's other choices are a restart's alone, #217)
            let others = (menu.kind, menu.pick.get(&LEVEL_DEATHMATCH).copied());
            assert_eq!(others, if rules.is_some() { (LEVEL_DEATHMATCH, Some(2)) } else { (LEVEL_SQUAD_DEATHMATCH, None) }, "{way}");
            // (the rules the map is loaded with: a restart's own, else the front end's screens')
            assert_eq!(*world.resource::<Rules>(), rules.unwrap_or_else(|| menu.rules(&[])), "{way}");
        }
    }
}
