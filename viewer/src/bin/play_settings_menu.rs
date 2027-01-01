//! The OPTIONS screen (#507, Settings 2 of the settings epic #8; viewer/docs/menu.md § OPTIONS):
//! OPTIONS on the main menu opens it. It is the demo's own screen of settings, drawn with the
//! pieces of the game's OPTIONS pages (todo/settings-epic/507-spec.md; leads.md §2-§3):
//!  * OPTIONS' own (game-options h_fdbbd519): the panel h_e462c760, the title "OPTIONS" typing out
//!    (style h_189b1ae9), the legends A "Select" and B "Back";
//!  * the rows of PROFILE OPTIONS (h_edfe1721) and AUDIO PREFERENCES (h_03046cea): a label (style
//!    h_f0430e46, right-aligned in (80, y) 200 x 20) and its control (style h_f6c52bd1 in (300, y)
//!    180 x 20), y = 130 + 30 k; the description line of the selected row and value at (74, 308)
//!    456 x 64; the legend X "Reset to defaults";
//!  * the controls: the game's slider (FUN_00109bd0: 20 segments in two pulsing colour blocks) and
//!    its text-spinner (h_fbe6d17c, 0x10c410: the value centred, the arrows on the selected row). A
//!    toggle is an ON / OFF spinner: the game has no checkbox.
//!
//! The demo's own (the product owner's decisions D1-D8 in the spec, 2026-12-06): the tabs (the
//! game goes a page deeper instead: a strip in OPTIONS' button style at y 100; a tab without rows
//! isn't shown, nor the strip with fewer than two), the value beside a slider ("50%" at x 488), the
//! mouse, one Back (every change is kept and saved at once, play_settings.rs; the game's A keeps a
//! page and its B throws the page's changes away, 0x1060d0), the keys for the tabs and for X, the
//! tabs' words, AIMING's descriptions (the game's speak of the right thumbstick; the demo's AIMING
//! turns the mouse's look: D4) and the main menu's OPTIONS line (play_menu.rs `OPTIONS_ABOUT`).
//!
//! The rows are `TABS`' (`Row`: a label, a control with its getter and setter on `Settings`, its
//! descriptions): Master, Sound FX, Music and Speech Volume (Audio, #508: AUDIO PREFERENCES' two
//! and the demo's own two, each heard as it moves, play_sound_classes.rs) and, on Gameplay (#510),
//! the game's AIMING and Look Sensitivity, the demo's Mouse Sensitivity (a slider of
//! twenty-one steps, x0.1 to x10, `MOUSE_STEPS`) and its First-Person View, HUD and Help Line
//! (ON / OFF spinners); and, on Video (#509, play_video.rs, the demo's own words: the game has no
//! video option), Window Mode, Resolution and Monitor (`Control::Video`: Left and Right only stage the
//! choice, A applies the three and asks "Keep these settings?" in the message box h_0ec41ef2, `keep_box`,
//! with a 15 s countdown: A keeps, B or the end puts the old window back), VSync (an ON / OFF
//! spinner), Frame Cap and Brightness (a slider of twenty steps, 0% to 200%), which apply at once;
//! Settings 5-8 (#511-#513) add theirs there. Gameplay's Subtitles
//! (`Settings::subtitles`) has no row yet: it waits until #382 has subtitles to show. And, on GAME FILES
//! (#801, Reloaded's own), Game Folder (`Control::Folder`): the folder the game's files are read from, A on
//! the front end's OPTIONS opening the first-run setup over the menu to copy them into another
//! (`Leave::GameFolder`; play_menu.rs `change_folder`, play_setup.rs `open_change`), and Check for Updates
//! (#770, an ON / OFF spinner: whether Reloaded asks GitHub for a newer release, play_update.rs). And, on
//! PROFILE (#771), the game's PROFILE OPTIONS (`Control::Profiles`): A on the front end's OPTIONS opens
//! SELECT PROFILE without the built-ins (`Leave::Profiles`; play_campaign_menus.rs `open_profile_list`), as
//! the game's OPTIONS button does (h_10905353, sequence h_f337967a), with the game's words and description. That
//! tab has nothing X resets, so its X legend is grey there (`resets`).
//!
//! What the takes show the game's settings pages do (507-spec.md), and so the screen does:
//!  * it opens at once, no slide and no fade but the title's typing (its first letter at +0.125 s)
//!    and the description's fade (0.5 s, its colour run up from black with its alpha:
//!    play_campaign_menus.rs `fade_level`), on its first row with every pulse at its peak; the tabs
//!    fade in with it (D8);
//!  * the selected row's label and value pulse between color-selected and half of it, a cycle a
//!    second (FUN_000b2070 / FUN_000b2110: play_pause_menu.rs `Pulse`), the others stand in
//!    color-normal; a row's pulse carries on when it's selected again (0x10071e); the spinner's
//!    arrows and the slider's blocks start again whenever their row is selected (0x10c600,
//!    0x109ec0), the blocks' alpha mixed with the panel in the stored values as the Xbox blends
//!    (`PANEL`), so the lit bar dims at the trough;
//!  * Up / Down move round the rows, the ends wrapping with the move sound (0x100250 through
//!    FUN_000ffca0 / FUN_000ffc40, every menu's; take01 18.4, 20.4); Left / Right step a value: a
//!    slider 0.05 within 0-1 (silent at its ends: 0x109e20 doesn't take the press, and nothing
//!    else does), a spinner round its choices both ways (FUN_0010c7d0), the change sound with each
//!    change; a held direction repeats on the menu's timer (`step_timer`: 0.25 s, then 0.025 s less
//!    each step down to 0.05; the front end's other screens run it too, play_menu_repeat.rs, #882);
//!  * the description swaps at once when the selection or the value changes (no new fade);
//!  * X resets every row of the tab at once, silent, no question, the selection kept (0x1063b0:
//!    take03 93.7-94.1);
//!  * B has no sound of its own (the main menu's opening sounds play as it comes back: take02 91.4);
//!  * the title clicks once a letter as it types (FUN_0010a880 sends h_f97ceaf0, the sound
//!    h_f3a5b12b: play_campaign_menus.rs `animate`); A on OPTIONS plays the select sound alone.
//!
//! The code's answers to the spec's questions are todo/settings-epic/507-code-answers.md (the
//! analyst's, read from default.xbe), which this follows where they and the spec differ.
//!
//! Keys: Up / Down (W / S, the d-pad), Left / Right (A / D), Enter / Space / A act (D1, the demo's
//! own: a spinner steps on, a slider gives the error sound; the game's A is Accept, keeping and
//! closing the page with the select sound, and its options pages never play the error sound), Q / E
//! and the pad's LB / RB change tab
//! (round, the move sound; a tab opens on its first row and its description fades in again: D6;
//! its repeat timer starts again, as each of the game's pages is a menu of its own), R
//! (D5) and the pad's X reset the tab, Esc / Backspace / B and the right mouse button go back to the
//! main menu on OPTIONS. The mouse (none under BF_BACKGROUND, play_background.rs): pointing at a row
//! selects it, a click on a spinner's arrow steps it (on its value: on), a click or a drag on a
//! slider sets it (`slider_at`), a click on a tab opens it, on a legend does what its button does;
//! the wheel scrolls a tab with more rows than fit.
//!
//! Test hooks: play_menu.rs's BF_MENU_PRESS (with `x`, `tab_next`, `tab_prev` and holds,
//! `right@2.0:1.5`) and BF_MENU_SCREEN=options with BF_MENU_PICK=<tab> (TABS' order: 0 AUDIO ..
//! 4 LANGUAGE, 5 GAME FILES, 6 PROFILE); play_settings.rs's BF_SETTINGS_LOG prints each change the screen makes, and
//! BF_VIDEO_LOG (play_video.rs) what the Video tab applies, asks and answers.
//!
//! **Two hosts, one screen** (#514): the front end's OPTIONS (play_menu.rs: `Menu::options` is the
//! page, Back the main menu on OPTIONS) and the pause menu's SETTINGS row over the paused game
//! (play_pause_settings.rs: its own page, Back the pause menu on SETTINGS). Each keeps a `Page`
//! and calls `open`, `input` (which says when Back left: `Leave`), `build` and `Frame::run`; `Fit`
//! says where the 640 x 480 screen is in the window, for the mouse.
//!
//! **The profile's options** (#744): AIMING and Look Sensitivity are the player profile's in force
//! (`Settings::profile`, play_profiles.rs), and a change of them on the Gameplay tab goes through the
//! profile's rule (`store`: saved into a made profile, "Saving..."; on DEFAULT or INVERTED, AIMING swaps
//! the two and Look Sensitivity is refused with the error sound). **PROFILE OPTIONS**, the game's own page
//! (h_edfe1721), is a third page of the screen, `PROFILE_TAB`, which the campaign path's New Profile and
//! OPTIONS' list open (#771: a row of it, or its New Profile; play_campaign_menus.rs, the host): its panel and
//! typed title "PROFILE OPTIONS", its five rows
//! (`PROFILE_ROWS`: AIMING, Trigger Setup, Thumbstick Setup, Look Sensitivity, Controller Vibration, with the
//! game's descriptions, FUN_00104fd0), no tab strip, the legends A "Accept", B "Back", X "Reset to defaults".
//! Its rows change the options in force as they are; its A is the game's Accept (`Leave::Accept`: the host
//! saves them into the profile edited, `Profiles::edited`, FUN_00105110), its B the game's (`Leave::Back`: the
//! host puts the one in force's saved ones back, 0x1060d0),
//! its X sets the five at DEFAULT's, silent (0x1063b0).

use std::collections::HashMap;

use bevy::ecs::system::SystemParam;
use bevy::input::mouse::MouseWheel;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bf_viewer::bf::hash::h;
use bf_viewer::bf::menus::{GameMenu, GameMenus, ItemKind, MenuItem, MenuStyle};

use super::super::fonts::{self, Record, RecordText};
use super::super::mission::endmenu;
use super::super::pause_menu::{row_colour, Pulse};
use super::super::profiles::ProfileParams;
use super::super::settings::{pad_look_factor, ThumbstickSetup, TriggerSetup, WindowMode};
use super::super::video::{self, Field, Requested, Shown, Video, MODES};
use super::super::Settings;
use super::campaign::{self, rgba, CampaignMenus, FadeIn};
use super::{menu_clock, play, Asked, Assets2, Held, Menu, Say, Screen, Sfx, SCREEN, SND_CHANGE, SND_ERROR, SND_MOVE, SND_SELECT};

/// The game-options menus the screen is drawn from (their textures are gathered with the campaign
/// path's, play_campaign_menus.rs `gather`): OPTIONS (h_fdbbd519: the panel, the typed title, the A
/// and B legends, its buttons' style for the tabs) and PROFILE OPTIONS (h_edfe1721: the rows'
/// grid and styles, the description line's box, the X legend).
const M_OPTIONS: u32 = 0xFDBB_D519;
const M_PROFILE_OPTIONS: u32 = 0xEDFE_1721;
/// The message box (h_0ec41ef2, play_endmenu.rs `confirm_box`), which the Video tab's "Keep these
/// settings?" is drawn from (#509): its frame, "Attention" and the A and B legends.
pub(super) const M_MESSAGE_BOX: u32 = 0x0EC4_1EF2;
pub(super) const MENUS: [u32; 3] = [M_OPTIONS, M_PROFILE_OPTIONS, M_MESSAGE_BOX];
/// The box's title, "Attention" (h_0cc05846: play_endmenu.rs `S_ATTENTION`).
pub(super) const S_ATTENTION: u32 = 0x0CC0_5846;
/// OPTIONS' items: its title (h_08e79db2: "OPTIONS" h_12cbd99c at (90, 50) 484 x 38, style
/// h_189b1ae9, typed) and its legends A "Select" (h_0499ce0b: button "A" h_1d3f3cb3, label
/// h_15a0733a, at (86, 410) 140 x 20) and B "Back" (h_0e8204a4: h_06366d09, h_f1e06461, at (242,
/// 410) 140 x 20), style h_e35bb628.
const I_TITLE: u32 = 0x08E7_9DB2;
const I_LEGEND_A: u32 = 0x0499_CE0B;
const I_LEGEND_B: u32 = 0x0E82_04A4;
/// PROFILE OPTIONS' X legend (h_e60f5016: button "C" h_17549473, the pad's X in the 12-point icon
/// font; label "Reset to defaults" h_e9ee7bf4; at (400, 410) 160 x 20) and its description line
/// (h_ff94ee41: (74, 308) 456 x 64, style h_15405823: body 12, 153 209 251, a black shadow).
const I_LEGEND_X: u32 = 0xE60F_5016;
const I_ABOUT: u32 = 0xFF94_EE41;
/// PROFILE OPTIONS' title (h_019282e9: "PROFILE OPTIONS" h_f9d3643f at (90, 50) 484 x 38, style h_189b1ae9,
/// typed), its page's (#744, `PROFILE_TAB`), whose legends are its own A "Accept" (h_0499ce0b: label
/// h_18291278), B "Back" (h_0e8204a4) and X (`I_LEGEND_X`), at OPTIONS' legends' places.
const I_PROFILE_TITLE: u32 = 0x0192_82E9;
/// The rows' styles (PROFILE OPTIONS' and AUDIO PREFERENCES'): a label's h_f0430e46 (body 14,
/// right-aligned and centred down; color-normal 30 110 150, color-selected 167 217 255, a black
/// shadow) and a control's h_f6c52bd1 (body 14, the same colours, its texture-1 h_158f87c1 the
/// spinner's arrow; its h_f679aef5 fill is the spinner's own, not drawn behind the value).
const STYLE_LABEL: u32 = 0xF043_0E46;
const STYLE_CONTROL: u32 = 0xF6C5_2BD1;
/// OPTIONS' buttons' style (h_ea5acf71: body 14, there being no font given; color-normal 30 110 150,
/// color-selected 215 236 251, no selection pulse, a black shadow) and their select-anim's echo:
/// the tabs' (D2).
const STYLE_TAB: u32 = 0xEA5A_CF71;
/// The rows' grid (PROFILE OPTIONS' items): a label's box at (80, y) 200 x 20, its control's at
/// (300, y) 180 x 20, y = 130 + 30 k (take03: the rows' text centres at 140.7, 170, 199.3, 230,
/// 260).
const LABEL_AT: Vec2 = Vec2::new(80.0, 130.0);
const LABEL_SIZE: Vec2 = Vec2::new(200.0, 20.0);
const CONTROL_X: f32 = 300.0;
const CONTROL_SIZE: Vec2 = Vec2::new(180.0, 20.0);
const PITCH: f32 = 30.0;
/// The description line's top (h_ff94ee41 at y 308) and the rows whose boxes fit above it: six (the
/// sixth's box is 280-300). A tab with more scrolls (the spec's guess, after the game's listbox).
const ABOUT_TOP: f32 = 308.0;
pub(super) const SHOWN: usize = ((ABOUT_TOP - LABEL_AT.y - LABEL_SIZE.y) / PITCH) as usize + 1;
/// The slider (FUN_00109bd0, its draw 0x109ce0): twenty segments, each (the box's width - 76) x
/// 0.05 wide (5.2 in a 180-unit box), 4 apart, the box's height; segment i lit while i x 0.05 < the
/// value (take02: the first segment at x 300.0, the last ending at 480.0, 130-150 high).
const SEGMENTS: usize = 20;
const SEGMENT_INSET: f32 = 76.0;
const SEGMENT_GAP: f32 = 4.0;
/// A slider's step (0x109e20: 0.05 a press, through FUN_00109f10's clamp to 0-1; take02b's log).
const STEP: f32 = 0.05;
/// The segments' colour blocks (FUN_00109bd0's constructor): lit 140 140 180 255 to 200 200 220
/// 100, unlit 60 60 80 255 to 90 90 110 160, each 0.5 s a way (FUN_000b2070's mode 0), running only
/// while the row is selected (0x109ec0). take02: the first colours (139, 140, 180) and (57, 58, 80),
/// the lit trough at alpha 0.39-0.42 over the panel.
const LIT: [[u8; 4]; 2] = [[140, 140, 180, 255], [200, 200, 220, 100]];
const UNLIT: [[u8; 4]; 2] = [[60, 60, 80, 255], [90, 90, 110, 160]];
/// The panel under a slider as the game's segments are blended over it, by the row's place on the
/// screen (its slot: 0 the first row shown): take02's gaps between Sound FX's segments (the first
/// row), 14.0-18.0 s, 21 68 114 on average (measured), and between Music's (the second), 15 57 107
/// (21.2 68.0 113.8 and 14.6 56.9 106.7 over 32 frames: the mean of the gap boxes, 306.4-308.0 of
/// each 9.2 along the bar, 133-147 down the row). The Xbox
/// blends the stored (sRGB) values, so a block's colour at its alpha is mixed with this in those
/// values and drawn whole (`segment_colour`): the lit trough comes to 91 120 156 (take02 16.53:
/// 95 119 153) and the unlit one to 64 82 111 (17.6, near its trough: 64 81 111). Bevy's own blend,
/// in linear light, put the lit trough at 134 147 184, hardly below the peak (#507's review).
/// The panel darkens down the page (the game's page has two sliders, so its panel under the others
/// isn't in a take): **the other slots are a fit**, the second slot's take-measured colour less the
/// steps between this demo's own panel under each slot (the same texture over the same movie: 125
/// capture frames of the OPTIONS screen, the same boxes in every slot; its first step, 0 to 1, comes to
/// -4.8 -11.1 -2.4 against the take's -6.6 -11.1 -7.1): -3.3 -11.8 -7.9, +1.8 -8.4 -3.0, +4.1 -2.9
/// +0.2 and -0.2 -4.9 -6.5 for the slots 2 to 5. With one colour for all, a fourth slider's lit
/// trough would be 19 levels too bright in green (#508's four rows were what showed it: #507's note
/// said the second row's would be 5 levels bright).
/// The limits of fixed colours (#507's third review): the movie behind the panel moves them ±5-15
/// levels under the bar (and the panel is about 10 levels brighter at the bar's left end), which
/// the game's segments show through at their alpha; these are opaque, so they don't shimmer with
/// it. Blending the segments over the panel in the stored values as they are drawn (a material of
/// their own) would settle that: a possible follow-up.
const PANEL: [[u8; 3]; SHOWN] = [[21, 68, 114], [15, 57, 107], [11, 45, 99], [13, 37, 96], [17, 34, 96], [17, 29, 90]];
/// The value beside a slider (the demo's own, D3: the game shows no number): left-aligned at x 488,
/// on the row, in the control's style and the row's colours.
const VALUE_AT: Vec2 = Vec2::new(488.0, 0.0);
const VALUE_WIDTH: f32 = 52.0;
/// The spinner's arrows (its style's texture-1, h_158f87c1, at its own 32 x 32; 0x10c490): at the
/// box's left edge and mirrored at its right, centred down, only on the selected row (take03: ink
/// at 302.7-313.3 and 466.7-477.3 on the first row). The pause menu's AIMING spinner drew its arrows
/// so until its row went (#760).
const ARROW_SIZE: f32 = 32.0;
/// The tab strip (the demo's own, D2): the tabs' words left-aligned from x 80, 20 apart, in a
/// 20-high box at y 100 (under the title bar, the panel's dark inside starting at about y 97; the
/// first row at 130).
const TAB_AT: Vec2 = Vec2::new(80.0, 100.0);
const TAB_GAP: f32 = 10.0;
const TAB_HEIGHT: f32 = 20.0;
/// The marks of a tab with more rows than fit (the demo's own; no tab has seven rows yet: Gameplay's
/// six are all `SHOWN`, its Subtitles row waits for #382, and Settings 4, 6 and 7's rows come after it):
/// the game's listbox arrow (SELECT PROFILE's style texture-1, h_1cc0d333, 64 x 32: take01b 16.43)
/// at half its size at the rows' left edge, pointing up on the first row shown when rows are above
/// it, down on the last when rows are below. Not centred over and under the rows as the listbox
/// has them: there the tab strip (above) and the description (below) are in the way.
const LIST_ARROW: u32 = 0x1CC0_D333;
const MARK_SIZE: Vec2 = Vec2::new(32.0, 16.0);

/// A row's control: the game's two (a toggle is an ON / OFF spinner: the game has no checkbox).
#[derive(Clone, Copy)]
pub(super) enum Control {
    /// the game's slider (FUN_00109bd0): a setting from 0 to 1 in 0.05 steps, and the words its
    /// value is shown in beside it (the demo's own: a percentage, or the row's own unit)
    Slider { get: fn(&Settings) -> f32, set: fn(&mut Settings, f32), show: fn(f32) -> String },
    /// a text-spinner (h_fbe6d17c, 0x10c410): its choices' words in order and the chosen one's place
    Spinner { choices: &'static [Say], get: fn(&Settings) -> usize, set: fn(&mut Settings, usize) },
    /// a spinner of the Video tab (#509) whose choices come from the window and the monitors, so they
    /// aren't one setting's: Window Mode, Resolution and Monitor stage a choice that A applies (play_video.rs
    /// `Video`), Frame Cap's own list acts at once. Drawn and stepped as a spinner is.
    Video(Field),
    /// Game Folder (#801, `GAME_FOLDER`): the folder the game's files are read from, shown as a spinner's
    /// value without its arrows (`folder_word`); A (or a click on it) opens the first-run setup over the menu
    /// to copy them into another (`folder_pressed`), Left and Right do nothing, X leaves it.
    Folder,
    /// the game's PROFILE OPTIONS button (#771, `PROFILE_LIST`), its words shown as a spinner's value without
    /// arrows; A (or a click on it) opens SELECT PROFILE (`profiles_pressed`), Left and Right do nothing, X
    /// leaves it.
    Profiles,
}

/// A row of the screen: its label, its control and its description (one for the row, or one for
/// each of a spinner's choices, as PROFILE OPTIONS' line follows the value: FUN_00104fd0).
pub(super) struct Row {
    label: Say,
    control: Control,
    about: &'static [Say],
}

/// A tab: its word (the demo's own) and its rows, in order. A tab without rows isn't shown.
pub(super) struct Tab {
    name: &'static str,
    rows: &'static [Row],
}

/// Master Volume (the demo's own row, #508: the game has no master volume): `Settings::master`, every
/// voice's multiplier, the menus' sounds and the movies' included (play_sound_classes.rs). The words are
/// the demo's, in the game's style ("Sound FX Volume:", "Increase or decrease ...").
const MASTER: Row = Row {
    label: Say::Demo("Master Volume:"),
    control: Control::Slider { get: |s| s.master, set: |s, v| s.master = v, show: percent },
    about: &[Say::Demo("Increase or decrease the volume of everything.")],
};
/// Sound FX Volume (AUDIO PREFERENCES' first row: label h_f8ae19b4 "Sound FX Volume:", its slider
/// h_f023ddf1, description h_18af5380 "Increase or decrease sound effect volume."):
/// `Settings::sound_effects`, the sound-effect and ambient classes (the game's slider also sets
/// speech, which has a row of its own here, #506's decision 3).
const SOUND_EFFECTS: Row = Row {
    label: Say::Game(0xF8AE_19B4),
    control: Control::Slider { get: |s| s.sound_effects, set: |s, v| s.sound_effects = v, show: percent },
    about: &[Say::Game(0x18AF_5380)],
};
/// Music Volume (AUDIO PREFERENCES' second row: label h_1c102f8f "Music Volume:", its slider
/// h_199fed29, description h_1dab957f "Increase or decrease music volume."): `Settings::music`.
const MUSIC: Row = Row {
    label: Say::Game(0x1C10_2F8F),
    control: Control::Slider { get: |s| s.music, set: |s, v| s.music = v, show: percent },
    about: &[Say::Game(0x1DAB_957F)],
};
/// Speech Volume (the demo's own row, #508: the game ties speech to Sound FX): `Settings::speech`,
/// the speech class (the squad's chatter, the dialog lines). The words are the demo's, in the game's style.
const SPEECH: Row = Row {
    label: Say::Demo("Speech Volume:"),
    control: Control::Slider { get: |s| s.speech, set: |s, v| s.speech = v, show: percent },
    about: &[Say::Demo("Increase or decrease the volume of voices.")],
};
/// AIMING (PROFILE OPTIONS' first row: label h_046fc94b "AIMING:", its spinner h_1463ddf4 with
/// STANDARD h_19b09350 and INVERTED h_fb3623f4): `Settings::profile`'s `aim_invert`, the profile in
/// force's (#744: a change goes through the profile's rule, `store`). Its descriptions are the
/// demo's own while AIMING turns the mouse's look (D4; the game's, h_145ef4b6 "Move Right
/// thumbstick Up to look up." and h_f6d84412 "... to look down.", are for the pad's look, #154, and
/// PROFILE OPTIONS' own page has them: `PROFILE_AIMING`).
const AIMING: Row = Row {
    label: Say::Game(0x046F_C94B),
    control: Control::Spinner { choices: &[Say::Game(0x19B0_9350), Say::Game(0xFB36_23F4)], get: |s| s.profile.aim_invert as usize,
                                set: |s, i| s.profile.aim_invert = i == 1 },
    about: &[Say::Demo("Move the mouse up to look up."), Say::Demo("Move the mouse up to look down.")],
};
/// Look Sensitivity (PROFILE OPTIONS' fourth row: label h_f4ca164e "Look Sensitivity:", its slider
/// h_ee20d49a, description h_127d0b7f "Increase or decrease look sensitivity."):
/// `Settings::profile`'s `look_sensitivity`, the profile's `aim-sensitivity` (h_097a1c2e), 0 to 1, the
/// game's default 0.5 (#744: the profile in force's; on the Gameplay tab a built-in's is refused,
/// `store`). The pad's look factor is the value plus 0.5 (FUN_001e7a40), which the number beside the
/// slider shows on the OPTIONS sheet (x0.5 to x1.5; PROFILE OPTIONS' slider has no number, take01 18.6 to
/// 23.5 s). It is the pad's (#506's decision 4): **nothing turns the view
/// by it until the pad's play lands (#154), so moving it changes nothing in play today**; the
/// mouse has the next row.
const LOOK_SENSITIVITY: Row = Row {
    label: Say::Game(0xF4CA_164E),
    control: Control::Slider { get: |s| s.profile.look_sensitivity, set: |s, v| s.profile.look_sensitivity = v, show: |v| factor_text(pad_look_factor(v)) },
    about: &[Say::Game(0x127D_0B7F)],
};
/// Mouse Sensitivity (the demo's own row, #510: the game has no mouse; #506's decision 4 gave it a
/// slider apart from the game's Look Sensitivity): `Settings::mouse_sensitivity`, the factor the
/// mouse look's 0.004 rad a pixel is multiplied by, on `MOUSE_STEPS`, x1 (today's) in the middle.
/// The words are the demo's, in the game's style.
const MOUSE_SENSITIVITY: Row = Row {
    label: Say::Demo("Mouse Sensitivity:"),
    control: Control::Slider { get: |s| mouse_position(s.mouse_sensitivity), set: |s, v| s.mouse_sensitivity = mouse_factor(v),
                               show: |v| factor_text(mouse_factor(v)) },
    about: &[Say::Demo("Increase or decrease mouse sensitivity.")],
};
/// An ON / OFF spinner's words: the game's ON h_fd00984f and OFF h_e064fd71, in the order its
/// Controller Vibration spinner lists them (ON first). The demo's toggles are these, the game having
/// no checkbox.
const ON_OFF: &[Say] = &[Say::Game(0xFD00_984F), Say::Game(0xE064_FD71)];
/// First-Person View (the demo's own, #268: P toggles the view; #510): `Settings::first_person`, the
/// view the demo starts in, set at once when it changes (play_first_person.rs `toggle`); P still
/// switches the view in play and leaves the setting alone.
const FIRST_PERSON: Row = Row {
    label: Say::Demo("First-Person View:"),
    control: Control::Spinner { choices: ON_OFF, get: |s| on_off(s.first_person), set: |s, i| s.first_person = i == 0 },
    about: &[Say::Demo("Look through the character's eyes. P switches the view in play."),
             Say::Demo("Look from behind the character, as the game does. P switches the view in play.")],
};
/// The two pilot layouts in #1006. The setting is shared by helicopters and large aircraft.
const FLIGHT: Row = Row {
    label: Say::Demo("Flight:"),
    control: Control::Spinner { choices: &[Say::Demo("Rifle aim"), Say::Demo("Classic")],
        get: |s| usize::from(s.classic_flight), set: |s, i| s.classic_flight = i == 1 },
    about: &[Say::Demo("Mouse / RS to steer. W/S or triggers for height. A/D or LS to slide. Hold V or RS to look. Ship throttle: wheel or Shift/Ctrl."),
             Say::Demo("W/S forward and back. A/D turn. Space climbs, Shift descends. On a pad use LS and the triggers.")],
};
/// #1006. Classic always keeps its original hover behavior.
const HOVER_ASSIST: Row = Row {
    label: Say::Demo("Hover Assist:"),
    control: Control::Spinner { choices: ON_OFF, get: |s| on_off(s.hover_assist), set: |s, i| s.hover_assist = i == 0 },
    about: &[Say::Demo("Rifle aim levels the nose when you stop aiming. Set ship throttle to zero to hover. Classic always uses assist."),
             Say::Demo("Rifle aim holds your pitch. Aim the other way to level the nose and slow down. Classic always uses assist.")],
};
/// HUD (the demo's own, #510): `Settings::hud`, what `BF_NO_HUD` turns off (which still wins):
/// the HUD is on or off for a level as it starts (`hud::no_hud`, kept in `hud::HudOff`), so a change
/// comes with the next level. Off hides what the description names, the widgets `no_hud` covers: the
/// radar, the health and stamina bars, the weapon and item boxes, the messages, the cash popups, the
/// special-use countdown ring, the turret's three rings, the targeting marker and the mission's title
/// card (and the scope's frame). It leaves the two menus that pause the game, the Squad Command menu
/// and the item list (the box with it), and the turret's two controls lines (a hint line, which
/// stays with the HUD off as the use prompt does: the product owner's choice at #478's review), which
/// the OFF description says. The OFF text is three lines, which is what the box has under the rows
/// (on a capture the frame's bottom edge is right under the third line): keep it to three.
const HUD: Row = Row {
    label: Say::Demo("HUD:"),
    control: Control::Spinner { choices: ON_OFF, get: |s| on_off(s.hud), set: |s, i| s.hud = i == 0 },
    about: &[Say::Demo("Show the HUD: radar, bars, weapon and item boxes, messages, cash, turret rings and title card. A change comes with the next level."),
             Say::Demo("Hide the HUD: radar, bars, weapon and item boxes, messages, cash, turret rings and title card. The Squad Command menu, item list and turret controls still show. A change comes with the next level.")],
};
/// Help Line (the demo's own, #510): `Settings::help_line`, the controls panel's start state, which
/// H toggles (`Player::show_help`). The panel is the test map's (`--test`): the main game doesn't
/// show one any more, and the description says so.
const HELP_LINE: Row = Row {
    label: Say::Demo("Help Line:"),
    control: Control::Spinner { choices: ON_OFF, get: |s| on_off(s.help_line), set: |s, i| s.help_line = i == 0 },
    about: &[Say::Demo("Start with the controls panel showing. H switches it in play. Only the test map (--test) has one."),
             Say::Demo("Start with the controls panel hidden. H switches it in play. Only the test map (--test) has one.")],
};

/// Window Mode (the Video tab's first row, the demo's own, #509): `Video::staged`'s `mode`, WINDOWED,
/// BORDERLESS or FULLSCREEN. Left and Right pick; A tries it with the other two rows' choices and asks
/// to keep it (`act`). Its description is made in `video_about`.
const WINDOW_MODE: Row = Row { label: Say::Demo("Window Mode:"), control: Control::Video(Field::Mode), about: &[] };
/// Resolution (#509): `Video::staged`'s `resolution`, a window's sizes or the monitor's video modes in
/// fullscreen (`Video::size_choices`); the monitor's own size, unchangeable, in borderless.
const RESOLUTION: Row = Row { label: Say::Demo("Resolution:"), control: Control::Video(Field::Size), about: &[] };
/// Monitor (#509): `Video::staged`'s `monitor`: AUTO first (the default: the monitor the window is on), then the monitors by
/// number and the system's name (`MonitorInfo::label`).
const MONITOR: Row = Row { label: Say::Demo("Monitor:"), control: Control::Video(Field::Monitor), about: &[] };
/// VSync (#509): `Settings::vsync`, applied at once (play_video.rs `present`).
const VSYNC: Row = Row {
    label: Say::Demo("VSync:"),
    control: Control::Spinner { choices: ON_OFF, get: |s| on_off(s.vsync), set: |s, i| s.vsync = i == 0 },
    about: &[Say::Demo("Wait for the screen's refresh before a frame is shown: no tearing. A change comes at once."),
             Say::Demo("Show each frame as soon as it is drawn: the picture may tear. A change comes at once.")],
};
/// Frame Cap (#509): `Settings::frame_cap`, OFF or 30 to 240 frames a second (play_video.rs `cap_choices`),
/// at once (the limiter, `limit`).
const FRAME_CAP: Row = Row {
    label: Say::Demo("Frame Cap:"),
    control: Control::Video(Field::Cap),
    about: &[Say::Demo("The most frames drawn a second; OFF has no limit. The console drew 30. A change comes at once.")],
};
/// The slider's whole length in `Settings::brightness` (0 to 2, 1 as drawn): the middle of the bar is the
/// picture as drawn, and its number beside it is the setting as a percentage (`percent`).
const BRIGHTNESS_SPAN: f32 = 2.0;
/// Brightness (#509): `Settings::brightness` on a slider of twenty steps, 0% to 200% in tens (the
/// setting's 0 to 2, `BRIGHTNESS_SPAN`), 100% in the middle, ten segments lit, as Mouse Sensitivity
/// has its x1; applied at once to the 3D view only (play_brightness.rs).
const BRIGHTNESS: Row = Row {
    label: Say::Demo("Brightness:"),
    control: Control::Slider { get: |s| s.brightness / BRIGHTNESS_SPAN, set: |s, v| s.brightness = v * BRIGHTNESS_SPAN, show: |v| percent(v * BRIGHTNESS_SPAN) },
    about: &[Say::Demo("Lighten or darken the 3D view; the HUD and the menus stay as they are. A change comes at once.")],
};

/// PROFILE OPTIONS' AIMING (#744, its page's first row): the Gameplay tab's control (`AIMING`) with the
/// game's own descriptions, the pad's, as FUN_00104fd0 fills the line by the value: h_145ef4b6 "Move Right
/// thumbstick Up to look up." (STANDARD: take01 at 23.3 s) and h_f6d84412 "... to look down." (INVERTED).
const PROFILE_AIMING: Row = Row { label: Say::Game(0x046F_C94B), control: AIMING.control, about: &[Say::Game(0x145E_F4B6), Say::Game(0xF6D8_4412)] };
/// Trigger Setup (PROFILE OPTIONS' second row: label h_e760c6e6, its spinner h_0a3423cf with DEFAULT
/// h_0a6de845 and LEFTY h_f6af1cdc): `Settings::profile`'s `trigger_setup`, its descriptions by the value
/// (FUN_00104fd0): h_f3605866 (DEFAULT, two lines) and h_0200426b (LEFTY). Nothing plays by it yet (#154).
const TRIGGER_SETUP: Row = Row {
    label: Say::Game(0xE760_C6E6),
    control: Control::Spinner {
        choices: &[Say::Game(0x0A6D_E845), Say::Game(0xF6AF_1CDC)],
        get: |s| (s.profile.trigger_setup == TriggerSetup::Lefty) as usize,
        set: |s, i| s.profile.trigger_setup = if i == 1 { TriggerSetup::Lefty } else { TriggerSetup::Default },
    },
    about: &[Say::Game(0xF360_5866), Say::Game(0x0200_426B)],
};
/// Thumbstick Setup's words in its spinner's order (h_0d5bfd5d: DEFAULT, LEFTY, LEGACY, LEGACY LEFT; take03
/// 39.7-45.1 of the settings epic's footage).
const THUMBSTICKS: [ThumbstickSetup; 4] = [ThumbstickSetup::Default, ThumbstickSetup::Lefty, ThumbstickSetup::Legacy, ThumbstickSetup::LegacyLeft];
/// Thumbstick Setup (PROFILE OPTIONS' third row: label h_e8e32532, its spinner h_0d5bfd5d with DEFAULT, LEFTY,
/// LEGACY h_e41469ad and LEGACY LEFT h_e754636a): `Settings::profile`'s `thumbstick_setup`, its descriptions by
/// the value (FUN_00104fd0): h_f7cee30a, h_e1f39968, h_f00f42bd and h_006ea961, two lines each. Nothing plays
/// by it yet (#154).
const THUMBSTICK_SETUP: Row = Row {
    label: Say::Game(0xE8E3_2532),
    control: Control::Spinner {
        choices: &[Say::Game(0x0A6D_E845), Say::Game(0xF6AF_1CDC), Say::Game(0xE414_69AD), Say::Game(0xE754_636A)],
        get: |s| THUMBSTICKS.iter().position(|&t| t == s.profile.thumbstick_setup).unwrap_or(0),
        set: |s, i| s.profile.thumbstick_setup = THUMBSTICKS[i % THUMBSTICKS.len()],
    },
    about: &[Say::Game(0xF7CE_E30A), Say::Game(0xE1F3_9968), Say::Game(0xF00F_42BD), Say::Game(0x006E_A961)],
};
/// Controller Vibration (PROFILE OPTIONS' fifth row: label h_17cb3b5a, its spinner h_fa5fb319 with ON and
/// OFF): `Settings::profile`'s `vibration`, its descriptions by the value (FUN_00104fd0): h_006bc884
/// "Controller vibration on." and h_1e2f8d19 "Controller vibration off.". Nothing rumbles by it yet (#149).
const VIBRATION: Row = Row {
    label: Say::Game(0x17CB_3B5A),
    control: Control::Spinner { choices: ON_OFF, get: |s| on_off(s.profile.vibration), set: |s, i| s.profile.vibration = i == 0 },
    about: &[Say::Game(0x006B_C884), Say::Game(0x1E2F_8D19)],
};

/// PROFILE OPTIONS' rows in the game's order (h_edfe1721: AIMING, Trigger Setup, Thumbstick Setup, Look
/// Sensitivity, Controller Vibration, at y 130 + 30 k as the tabs' rows; take01 23.3 s): its page's
/// (`PROFILE_TAB`, #744). The voice mask, the description item's own text (h_e458aa9a), isn't Reloaded's.
static PROFILE_ROWS: [Row; 5] = [PROFILE_AIMING, TRIGGER_SETUP, THUMBSTICK_SETUP, LOOK_SENSITIVITY, VIBRATION];

/// Game Folder (#801, Reloaded's own row and words: the game has no such option, its files being on the
/// disc): where the game's files are read from, and A to copy them from the disc into another folder through
/// the first-run setup's pages (play_setup.rs `open_change`). Its description is made in `folder_about`.
const GAME_FOLDER: Row = Row { label: Say::Demo("Game Folder:"), control: Control::Folder, about: &[] };
/// Check for Updates (#770, Reloaded's own row and words): `Settings::check_updates`, whether Reloaded asks
/// GitHub once a run for a newer release, which the title then names under its version (play_update.rs). On
/// asks at once if the run hasn't yet; off takes the title's line away.
const CHECK_UPDATES: Row = Row {
    label: Say::Demo("Check for Updates:"),
    control: Control::Spinner { choices: ON_OFF, get: |s| on_off(s.check_updates), set: |s, i| s.check_updates = i == 0 },
    about: &[Say::Demo("Ask GitHub once a run whether a newer release of Reloaded is out, and say so on the title screen. Only Reloaded's version is sent."),
             Say::Demo("Never ask whether a newer release of Reloaded is out.")],
};

/// PROFILE OPTIONS (#771): the game's OPTIONS button (h_10905353: its words h_f9d3643f "PROFILE OPTIONS" and its
/// buddy's text h_faf7819e "Create or edit Profiles and change controller preferences."), which runs SELECT
/// PROFILE then PROFILE OPTIONS (sequence h_f337967a). The label is Reloaded's own, as the tab is.
const PROFILE_LIST: Row = Row { label: Say::Demo("Profiles:"), control: Control::Profiles, about: &[Say::Game(0xFAF7_819E)] };

/// The tabs, in the order of the settings file's sections (play_settings.rs; the ticket's Audio,
/// Video, Gameplay, Controls, Language), with their rows, then GAME FILES (#801: Game Folder, which is no
/// setting of the file's but the saves' install file's, play_saves.rs `GameFiles`; and #770's Check for Updates,
/// the file's `game_files` section) and PROFILE (#771: the game's PROFILE OPTIONS, whose options are the
/// profiles' files', play_profiles.rs; last, so that the other tabs keep their places). The words are the demo's
/// own, in capitals as OPTIONS' buttons are (the game's "Audio" h_fa62c085 and "Controls" h_f403ec07 are
/// debug labels). Video's rows are the ticket's six (#509): Window Mode, Resolution, Monitor, VSync,
/// Frame Cap and Brightness. Gameplay's rows are the six the product owner picked (#506's decisions 4 and 5,
/// #510): the game's AIMING and Look Sensitivity, the demo's Mouse Sensitivity and its three toggles
/// (Subtitles waits for #382). Six rows fit without scrolling. CONTROLS holds the flight choice (#1006).
pub(super) static TABS: [Tab; 7] = [
    Tab { name: "AUDIO", rows: &[MASTER, SOUND_EFFECTS, MUSIC, SPEECH] },
    Tab { name: "VIDEO", rows: &[WINDOW_MODE, RESOLUTION, MONITOR, VSYNC, FRAME_CAP, BRIGHTNESS] },
    Tab { name: "GAMEPLAY", rows: &[AIMING, LOOK_SENSITIVITY, MOUSE_SENSITIVITY, FIRST_PERSON, HUD, HELP_LINE] },
    Tab { name: "CONTROLS", rows: &[FLIGHT, HOVER_ASSIST] },
    Tab { name: "LANGUAGE", rows: &[] },
    Tab { name: "GAME FILES", rows: &[GAME_FOLDER, CHECK_UPDATES] },
    Tab { name: "PROFILE", rows: &[PROFILE_LIST] },
];

/// The PROFILE tab's place in `TABS` (#771), where B from OPTIONS' SELECT PROFILE comes back.
pub(super) const PROFILE_LIST_TAB: usize = 6;

/// The page that is PROFILE OPTIONS (#744): a `Page::tab` past `TABS`' (a test holds it to their count), whose
/// rows are `PROFILE_ROWS`, drawn as the game's page (its panel, its typed title, no tab strip, its own
/// legends) for the campaign path's New Profile and OPTIONS' list (play_campaign_menus.rs).
pub(super) const PROFILE_TAB: usize = 7;

/// The rows of tab `tab`: `TABS`' own, or PROFILE OPTIONS' on `PROFILE_TAB`.
fn rows_of(tab: usize) -> &'static [Row] {
    if tab == PROFILE_TAB { &PROFILE_ROWS } else { TABS[tab.min(TABS.len() - 1)].rows }
}

/// A slider's value as the demo shows it beside it (D3): a percentage, "0%" to "100%".
fn percent(v: f32) -> String {
    format!("{}%", (v * 100.0).round() as i32)
}

/// A factor as the demo shows it beside a sensitivity slider: "x1", "x1.2", "x0.12" (two decimals at
/// most, the zeros at the end dropped). Two, not three: the value's box ends at the panel's inside
/// edge, 537 (`VALUE_AT` 488 and a 5-character word like "x1.05" or "x0.12" fit; the six of "x0.125"
/// ran onto the frame, seen in a capture).
fn factor_text(factor: f32) -> String {
    let text = format!("{factor:.2}");
    format!("x{}", text.trim_end_matches('0').trim_end_matches('.'))
}

/// The twenty-one factors Mouse Sensitivity's slider goes through, the first at the slider's left
/// end and the last at its right: 1, 1.2, 1.5, 2, 2.5, 3, 4, 5, 6, 8, 10 in each decade, x0.1 to x1
/// and x1 to x10, so that x1 (today's feel, `Settings::mouse_sensitivity`'s default) is the middle,
/// ten segments lit, as the game's slider sits at its default 0.5. **A fit, the demo's own choice:**
/// the game has no mouse. A sensitivity is felt by its ratio, so the steps are by ratio (each a fifth
/// to a third more than the one before: 1.2, 1.25 or 1.33, the 1-1.2-1.5-2-2.5-3-4-5-6-8 rounding of
/// the preferred numbers) and a hundredfold range takes a player from a fast mouse to a slow one;
/// each shows with two decimals at most (`factor_text`).
const MOUSE_STEPS: [f32; SEGMENTS + 1] = [0.1, 0.12, 0.15, 0.2, 0.25, 0.3, 0.4, 0.5, 0.6, 0.8, 1.0, 1.2, 1.5, 2.0, 2.5, 3.0, 4.0, 5.0, 6.0, 8.0, 10.0];

/// The factor Mouse Sensitivity's slider has at `position` (0 to 1, a step of 0.05 between them):
/// that step's in `MOUSE_STEPS`, exactly, at a place that is one (within a hair: a click's or a
/// step's); between two steps the geometric mean by how far along (the ratio between steps is what a
/// sensitivity is felt by), and below the first the first pair's ratio carries on: the inverse of
/// `mouse_position`, which gives a file's factor that is no step (x1.05, x0.05) its place, so the
/// number beside the slider is the factor it has and a step from it is to the step next that way.
fn mouse_factor(position: f32) -> f32 {
    let place = position * SEGMENTS as f32;
    let near = place.round();
    if (0.0..=SEGMENTS as f32).contains(&near) && (place - near).abs() < 1e-3 {
        return MOUSE_STEPS[near as usize];
    }
    let below = (place.floor().max(0.0) as usize).min(SEGMENTS - 1);
    let (a, b) = (MOUSE_STEPS[below], MOUSE_STEPS[below + 1]);
    a * (b / a).powf(place - below as f32)
}

/// Where Mouse Sensitivity's slider stands for `factor`: a step's own place (its index / 20) for a
/// factor that is one of `MOUSE_STEPS`, and between its neighbours' places, by ratio, for one that
/// isn't (the settings file takes x0.05 to x10: x1.05 stands a fifth of the way from x1 to x1.2, and
/// x0.05, under the first step, a little below the slider's left end, a negative place the bar
/// shows as none lit). So the slider steps from such a factor to the next step that way, as the
/// others step to the next twentieth (`slider_step`), and `mouse_factor` gives the factor back.
fn mouse_position(factor: f32) -> f32 {
    let below = MOUSE_STEPS.iter().rposition(|&s| s <= factor).unwrap_or(0).min(SEGMENTS - 1);
    let (a, b) = (MOUSE_STEPS[below], MOUSE_STEPS[below + 1]);
    (below as f32 + (factor / a).ln() / (b / a).ln()) / SEGMENTS as f32
}

/// An ON / OFF spinner's place for a switch: ON is the first word (`ON_OFF`).
fn on_off(on: bool) -> usize {
    if on { 0 } else { 1 }
}

/// Where the screen is (play_menu.rs `Menu::options`; over the paused game, play_pause_settings.rs
/// keeps its own): the open tab (its place in TABS), the selected row in it and the first row
/// shown. A change makes the screen again (play_menu.rs `build`, play_pause_settings.rs `draw`).
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Page {
    tab: usize,
    row: usize,
    top: usize,
}

impl Page {
    /// The open tab's word and the selected row's place, for a log line ("AUDIO row 2").
    pub(super) fn describe(&self) -> String {
        let name = if self.tab == PROFILE_TAB { "PROFILE OPTIONS" } else { TABS.get(self.tab).map_or("?", |t| t.name) };
        format!("{name} row {}", self.row)
    }
}

/// Where the screen's 640 x 480 is in the window, for the mouse (`cursor_on_screen`): each host
/// lays it out its own way. The pause menu reads its cursor with `Game` (#760).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Fit {
    /// the front end's: centred in the window and scaled by the UI scale (play_menu.rs `fit`)
    Menu,
    /// over the paused game (#514, play_pause_settings.rs): 4:3 at the window's height, centred
    /// across (play_endmenu.rs `root`, which the pause menu's own panel is in too)
    Game,
}

/// A direction of the pad's d-pad or the keys.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Dir {
    Up,
    Down,
    Left,
    Right,
}

/// The menu's repeat timer (a menu's +0x84, its count +0x88; 0x100510, FUN_000fff00, FUN_000ffeb0):
/// the time left before a held direction steps again (s), and the steps since nothing was held. OPTIONS
/// runs one (`input`), the front end's other screens theirs (play_menu_repeat.rs, #882).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct StepTimer {
    left: f32,
    steps: u32,
}

impl StepTimer {
    /// The timer as a direction's press leaves it: the press's own frame has made the first step
    /// (`step_timer`'s, the first wait set), so the next comes `repeat_wait(0)` on.
    pub(super) fn pressed() -> StepTimer {
        StepTimer { left: repeat_wait(0), steps: 1 }
    }
}

/// The screen's clocks and what its input keeps from one frame to the next. They change every
/// frame, so they're out of `Menu` (whose changes make the screen again).
#[derive(Resource)]
pub struct Clocks {
    /// the open tab's rows' selection pulses (0x10071e: a row's runs while it is selected and
    /// carries on when it is selected again; all at the start, the peak, as the tab opens: 0x100d10)
    pulses: Vec<Pulse>,
    /// the selected spinner's arrows' colour block (0x10c600: at its start while its row isn't
    /// selected)
    arrows: Pulse,
    /// the selected slider's two colour blocks, which run together (0x109ec0: at their start while
    /// its row isn't selected)
    bar: Pulse,
    /// when the open tab opened (the menu's clock): its description fades in and its echo runs from
    /// then
    since: f32,
    /// the directions' repeat timer (one for all four, as the menu's)
    timer: StepTimer,
    /// the open tab's echo as it ran last frame (`campaign::Echo`'s start and whether it's pulsing:
    /// `animate` keeps it), so the screen made again carries it on from there rather than from a
    /// start worked out anew, which a frame's rounding at each pulse put up to a frame away; none
    /// before the tab's first frame
    echo: Option<(f32, bool)>,
    /// the slider row a drag of the mouse sets (its left button held since it was pressed there)
    drag: Option<usize>,
    /// the tab under the mouse (drawn in the selected colour)
    hover: Option<usize>,
}

impl Default for Clocks {
    fn default() -> Self {
        Clocks { pulses: vec![], arrows: Pulse::START, bar: Pulse::START, since: 0.0, timer: StepTimer::default(), echo: None, drag: None, hover: None }
    }
}

impl Clocks {
    /// A tab opens at `now`: its rows' pulses, the arrows' and the bar's blocks all at their start
    /// (a page's open, 0x100d10), its echo anew, no drag, and the repeat timer set back (each tab is
    /// a page of its own, as each of the game's settings pages is a menu, and a menu's constructor
    /// FUN_000ff7b0 zeroes its timer, +0x84 and +0x88: a direction held through the change steps at
    /// once on the new tab).
    fn restart(&mut self, tab: usize, now: f32) {
        *self = Clocks { pulses: vec![Pulse::START; rows_of(tab).len()], since: now, ..Clocks::default() };
    }
}

/// What the screen's input needs besides the front end's own: the settings it changes, its clocks,
/// the mouse and the window (where the cursor is on the 640 x 480 screen), the campaign path's data
/// (the legends' boxes), and the profiles (#744: the profile's rule, `store`; the campaign path's profile
/// screens reach them through here too, `profiles`, the front end's input system having them once) with
/// the string table for their status line.
#[derive(SystemParam)]
pub struct OptionsParams<'w, 's> {
    settings: ResMut<'w, Settings>,
    video: ResMut<'w, Video>,
    clocks: ResMut<'w, Clocks>,
    mouse: Res<'w, ButtonInput<MouseButton>>,
    window: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    scale: Res<'w, UiScale>,
    wheel: EventReader<'w, 's, MouseWheel>,
    cm: Option<Res<'w, CampaignMenus>>,
    keep: ProfileParams<'w>,
    assets: Option<Res<'w, Assets2>>,
}

impl<'w> OptionsParams<'w, '_> {
    /// The profiles' store and the settings (the options in force), for the campaign path's profile screens
    /// (play_campaign_menus.rs: SELECT PROFILE, ENTER NAME, PROFILE OPTIONS' Accept and Back).
    pub(super) fn profiles(&mut self) -> (&mut ProfileParams<'w>, &mut ResMut<'w, Settings>) {
        (&mut self.keep, &mut self.settings)
    }
}

impl OptionsParams<'_, '_> {
    /// The wheel's turns this frame (up positive, down negative), read once. This param holds
    /// OPTIONS' and PROFILE OPTIONS' wheel reader; play_menu.rs `input` reads SELECT MISSION's
    /// carousel through it.
    pub(super) fn wheel_turns(&mut self) -> i32 {
        self.wheel.read().map(|w| w.y.signum() as i32).sum()
    }

    /// Forget the wheel's turns (the input of a screen that doesn't take them), so OPTIONS doesn't
    /// scroll by a turn made before it opened.
    pub(super) fn skip_wheel(&mut self) {
        self.wheel.clear();
    }

    /// The screen's clocks (for `open`, from the main menu).
    pub(super) fn clocks(&mut self) -> &mut Clocks {
        &mut self.clocks
    }
}

/// The tabs shown: those with rows (TABS' places), none when fewer than two have rows.
fn shown_tabs() -> Vec<usize> {
    let with: Vec<usize> = (0..TABS.len()).filter(|&t| !TABS[t].rows.is_empty()).collect();
    if with.len() < 2 { vec![] } else { with }
}

/// The tab strip's boxes: each shown tab's place in TABS, its left and its word's width (D2).
fn tab_boxes() -> Vec<(usize, f32, f32)> {
    let record = tab_record();
    let mut x = TAB_AT.x;
    shown_tabs().into_iter().map(|t| {
        let w = record.measure(TABS[t].name);
        let b = (t, x, w);
        x += w + TAB_GAP;
        b
    }).collect()
}

/// Six tabs use the smaller body record so CONTROLS fits alongside PROFILE.
fn tab_record() -> &'static Record {
    &fonts::BODY12
}

/// The screen opens (OPTIONS on the main menu, play_menu.rs `input`; SETTINGS on the pause menu,
/// play_pause_settings.rs): its page on the first tab with rows (or `tab`, if it has rows), that
/// tab's first row selected (0x100d10: a menu opens on its first selectable item), every clock at
/// its start. The host keeps the page.
pub(super) fn open(clocks: &mut Clocks, now: f32, tab: Option<usize>) -> Page {
    let first = TABS.iter().position(|t| !t.rows.is_empty()).unwrap_or(0);
    let tab = tab.filter(|&t| TABS.get(t).is_some_and(|t| !t.rows.is_empty())).unwrap_or(first);
    clocks.restart(tab, now);
    Page { tab, row: 0, top: 0 }
}

/// PROFILE OPTIONS opens (#744: the campaign path's New Profile, after ENTER NAME's DONE; #771: A on a row of
/// OPTIONS' list, or its New Profile's DONE): its page on its first row (AIMING: take01 opens on it at 18.6 s and
/// is still on it at A, 23.5 s), every clock at its start, as `open`. The host keeps the page.
pub(super) fn open_profile(clocks: &mut Clocks, now: f32) -> Page {
    clocks.restart(PROFILE_TAB, now);
    Page { tab: PROFILE_TAB, row: 0, top: 0 }
}

/// The selection a step up or down a tab's `n` rows, round at the ends (0x100250 through
/// FUN_000ffca0 / FUN_000ffc40, wrapping: take01 18.4 and 20.4 on OPTIONS, with the move sound). The front
/// end's other lists step by it too (play_campaign_menus.rs `step_pick`, #950).
pub(super) fn wrap(row: usize, n: usize, down: bool) -> usize {
    match n {
        0 => 0,
        _ if down => (row + 1) % n,
        _ => (row + n - 1) % n,
    }
}

/// The first row shown so that `row` is among the SHOWN from it: one row at a time past an edge, the
/// other end at once after a wrap; never past the last window of a tab of `n` rows.
fn scrolled(top: usize, row: usize, n: usize) -> usize {
    let top = if row < top {
        row
    } else if row >= top + SHOWN {
        row + 1 - SHOWN
    } else {
        top
    };
    top.min(n.saturating_sub(SHOWN))
}

/// A slider's value a step to the left (`dir` -1) or the right (+1): 0.05 within 0-1 (0x109e20,
/// FUN_00109f10's clamp), or None at that end (0x109e20 takes neither LEFT at 0 nor RIGHT at 1: no
/// change and no sound). **Always onto the twentieths**: from a value on one (within a hair: 0.65
/// summed from 0.05s is 0.65000004) the next one, 13 / 20 and not the sum, so the settings file
/// says 0.65; from a value between two (a file or a hook can give 0.33) the next one that way,
/// 0.35 or 0.30. The game adds 0.05 to the float as it is (0.33 would go to 0.38, which this demo's
/// file would write as 0.38000003): the snap is the demo's own (#510's tester).
fn slider_step(value: f32, dir: i32) -> Option<f32> {
    if (dir < 0 && value <= 0.0) || (dir > 0 && value >= 1.0) {
        return None;
    }
    let place = value * SEGMENTS as f32;
    let near = place.round();
    let to = if (place - near).abs() < 1e-3 {
        near + dir as f32
    } else if dir > 0 {
        place.ceil()
    } else {
        place.floor()
    };
    Some(to.clamp(0.0, SEGMENTS as f32) / SEGMENTS as f32)
}

/// The segments a value lights (0x109ce0, its test at 0x109d68-0x109d82: segment i while i x 0.05
/// < the value by more than 1e-6, 0x3a4fb8), so a value that is a sum of steps lights the steps it
/// is (ten 0.05s add up to a bit over 0.5: ten segments, not eleven; take02: 20 lit at 1.0, 10 at
/// 0.5, 1 at 0.05, none at 0).
fn lit(value: f32) -> usize {
    (0..SEGMENTS).filter(|&i| value - (i as f32) * STEP > 1e-6).count()
}

/// A segment's width in a slider box `width` units wide (0x109ce0: (width - 76) x 0.05; 5.2 in the
/// game's 180).
fn segment_width(width: f32) -> f32 {
    (width - SEGMENT_INSET) * STEP
}

/// The value a click or a drag at `x` (screen units) sets a slider to (the demo's own, 507-spec.md
/// section 6): the segment under the cursor, or the gap after it, lit with the ones before it; left
/// of the first segment none, right of the last all twenty.
fn slider_at(x: f32) -> f32 {
    let pitch = segment_width(CONTROL_SIZE.x) + SEGMENT_GAP;
    (((x - CONTROL_X) / pitch).floor() + 1.0).clamp(0.0, SEGMENTS as f32) / SEGMENTS as f32
}

/// A spinner's choice a step to the left (-1) or the right (+1) of `at` among `n`, round at the ends
/// (0x10c410 through FUN_0010c7d0: the text-spinner's +0x80 bit 0, set by its constructor; take03
/// 39.7-45.1: DEFAULT, LEFTY, LEGACY, LEGACY LEFT, DEFAULT).
fn spin(at: usize, n: usize, dir: i32) -> usize {
    if n == 0 {
        return 0;
    }
    ((at % n) as i32 + dir).rem_euclid(n as i32) as usize
}

/// The wait the menu's repeat timer is set to at a step, after `steps` steps since nothing was held
/// (FUN_000ffeb0: 0.25 - 0.025 x the count (0x3a5028, 0x3a502c), at least 0.05 (0x3a4f94)): 0.25,
/// 0.225, 0.2 ... 0.075, then 0.05 s for good. Take02's Music held LEFT from 20 lit to none steps at
/// 0.283, 0.234, 0.200, 0.200, 0.167 ... s, then every two frames (the 30 fps frames' whole
/// numbers: the analyst's check, 507-code-answers.md answer 1).
fn repeat_wait(steps: u32) -> f32 {
    let thousandths = 250u32.saturating_sub(25 * steps).max(50);
    thousandths as f32 / 1000.0
}

/// The direction this frame from the directions held (`x` -1 left, 1 right; `y` -1 up, 1 down; a
/// press is held in its frame), on the menu's repeat timer (0x100510 takes the frame's time off it,
/// then FUN_000fff00): nothing held sets it back (no direction); else a direction goes out once the
/// time is up, the press's own frame included (the timer stands at 0 then), and the timer is set to
/// the next wait (`repeat_wait`; set, not added to, so a wait ends on a whole frame). One timer
/// serves all four directions: a held Right turning into Down keeps the pace. Two held at once (an
/// exact diagonal, as keys and the d-pad always are) give none here, the wait still taken: Reloaded's
/// simplification. The game's FUN_000fff00 gives none only where its two axes are equal, up with left
/// and down with right, and the up or down step where they are opposite (up with right steps up, down
/// with left steps down: the larger axis wins, and y when they are the same size).
pub(super) fn step_timer(timer: &mut StepTimer, x: i32, y: i32, dt: f32) -> Option<Dir> {
    timer.left -= dt;
    if x == 0 && y == 0 {
        *timer = StepTimer::default();
        return None;
    }
    if timer.left > 0.0 {
        return None;
    }
    timer.left = repeat_wait(timer.steps);
    timer.steps += 1;
    match (x.signum(), y.signum()) {
        (0, -1) => Some(Dir::Up),
        (0, 1) => Some(Dir::Down),
        (-1, 0) => Some(Dir::Left),
        (1, 0) => Some(Dir::Right),
        _ => None,
    }
}

/// What a point of the screen is on: a tab, a part of a shown row (its place in the tab), a legend.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Hit {
    Tab(usize),
    Row(usize, Part),
    Legend(Legend),
}

/// A part of a row: its label; a spinner's left arrow, right arrow or value; a slider's bar at x.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Part {
    Label,
    Back,
    On,
    Value,
    Bar(f32),
}

/// The legends a click does the button of: A (act), B (back), X (reset).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Legend {
    Select,
    Back,
    Reset,
}

/// What the mouse is tested against: the tab strip's boxes (`tab_boxes`), the first row shown and
/// the tab's rows, and the legends' boxes (their data boxes).
struct Layout<'a> {
    tabs: Vec<(usize, f32, f32)>,
    top: usize,
    rows: &'a [Row],
    legends: Vec<(Legend, Vec2, Vec2)>,
}

/// What `at` (screen units) is on (see Hit): a tab's word box; a shown row's box (x 80-480, the
/// label's and the control's together), split by the control's parts (a spinner's arrow cells, its
/// value between them; a slider's bar); a legend's data box.
fn hit(at: Vec2, l: &Layout) -> Option<Hit> {
    let inside = |corner: Vec2, size: Vec2| at.x >= corner.x && at.x < corner.x + size.x && at.y >= corner.y && at.y < corner.y + size.y;
    if let Some(&(t, _, _)) = l.tabs.iter().find(|&&(_, x, w)| inside(Vec2::new(x, TAB_AT.y), Vec2::new(w, TAB_HEIGHT))) {
        return Some(Hit::Tab(t));
    }
    for k in 0..SHOWN {
        let row = l.top + k;
        let Some(r) = l.rows.get(row) else { break };
        let y = LABEL_AT.y + k as f32 * PITCH;
        if !inside(Vec2::new(LABEL_AT.x, y), Vec2::new(CONTROL_X + CONTROL_SIZE.x - LABEL_AT.x, LABEL_SIZE.y)) {
            continue;
        }
        let part = if at.x < CONTROL_X {
            Part::Label
        } else {
            match r.control {
                Control::Slider { .. } => Part::Bar(at.x),
                Control::Spinner { .. } | Control::Video(_) if at.x < CONTROL_X + ARROW_SIZE => Part::Back,
                Control::Spinner { .. } | Control::Video(_) if at.x >= CONTROL_X + CONTROL_SIZE.x - ARROW_SIZE => Part::On,
                Control::Spinner { .. } | Control::Video(_) | Control::Folder | Control::Profiles => Part::Value,
            }
        };
        return Some(Hit::Row(row, part));
    }
    l.legends.iter().find(|&&(_, corner, size)| inside(corner, size)).map(|&(g, _, _)| Hit::Legend(g))
}

/// The page's layout for the mouse (see Layout), the legends' boxes from game-options' items.
fn layout(page: &Page, cm: Option<&CampaignMenus>) -> Layout<'static> {
    let sheet = page.tab == PROFILE_TAB;
    let own = if sheet { M_PROFILE_OPTIONS } else { M_OPTIONS };
    let mut legends = vec![];
    if let Some(cm) = cm {
        for (menu, name, what) in [(own, I_LEGEND_A, Legend::Select), (own, I_LEGEND_B, Legend::Back), (M_PROFILE_OPTIONS, I_LEGEND_X, Legend::Reset)] {
            if let Some((m, item)) = item_of(&cm.menus, menu, name) {
                legends.push((what, m.at + item.at, item.size));
            }
        }
    }
    // (PROFILE OPTIONS has no tab strip)
    Layout { tabs: if sheet { vec![] } else { tab_boxes() }, top: page.top, rows: rows_of(page.tab), legends }
}

/// A menu and its item of that name, if game-options has them.
fn item_of(menus: &GameMenus, menu: u32, name: u32) -> Option<(&GameMenu, &MenuItem)> {
    let m = menus.menus.get(&menu)?;
    Some((m, m.items.iter().find(|i| i.name == name)?))
}

/// What `store` did with a change (#744: a change of the profile's options may be refused).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stored {
    /// nothing differed
    Same,
    /// the settings have it
    Changed,
    /// the profile's rule refused it (a built-in profile's own options: play_profiles.rs `options_changed`)
    Refused,
}

/// Puts `next` in the settings if it differs (a change the file saves at once: play_settings.rs;
/// the screen is made again with it, play_menu.rs `build`). On a tab of the OPTIONS sheet (`tab`), a change
/// of the profile's options (`Settings::profile`: AIMING, Look Sensitivity, a reset of the Gameplay tab)
/// goes through the profile's rule first (play_profiles.rs `ProfileParams::options_changed`: saved into a
/// made profile, DEFAULT and INVERTED swapped, or refused); PROFILE OPTIONS' page (`PROFILE_TAB`) changes
/// them as they are, its A saving them (`Leave::Accept`).
fn store(p: &mut OptionsParams, mut next: Settings, tab: usize) -> Stored {
    if *p.settings == next {
        return Stored::Same;
    }
    if tab != PROFILE_TAB && next.profile != p.settings.profile {
        let before = p.settings.profile;
        let none = HashMap::new();
        let strings = p.assets.as_deref().map_or(&none, |a| &a.strings);
        if !p.keep.options_changed(before, &mut next.profile, strings) {
            return Stored::Refused;
        }
        if *p.settings == next {
            return Stored::Same;
        }
    }
    *p.settings = next;
    Stored::Changed
}

/// The sound of what `store` did: the change sound for a change (0x109e20 and 0x10c410 send h_19a23a18 /
/// h_ebf26601: h_1dffc5a1), the error sound for a refusal (#744: a built-in's Look Sensitivity), none for
/// nothing.
fn stored_sound(commands: &mut Commands, sfx: &Sfx, stored: Stored) {
    match stored {
        Stored::Changed => play(commands, sfx, SND_CHANGE),
        Stored::Refused => play(commands, sfx, SND_ERROR),
        Stored::Same => {}
    }
}

/// A on Window Mode, Resolution or Monitor (`act`), and the reset's staging of the defaults (`reset`): applies the staged choice
/// (`Video::request`: the box asks to keep what moves the window), and puts a choice the window shows already (AUTO for the
/// monitor it is on, or that monitor by number: `Requested::Saved`) into `settings` at once, with no box. What `request` said.
fn confirm(video: &mut Video, settings: &mut Settings) -> Requested {
    let answer = video.request();
    if answer == Requested::Saved {
        video.write_to(settings);
    }
    answer
}

/// A row's value a step to the left or right (Left / Right, a spinner's arrows): the change sound
/// if it changed (0x109e20 and 0x10c410 send h_19a23a18 / h_ebf26601: h_1dffc5a1). The Video tab's
/// Window Mode, Resolution and Monitor only stage the choice (`Video::staged`: A applies it, `act`);
/// its Frame Cap changes the setting as the other rows do.
fn step_value(commands: &mut Commands, sfx: &Sfx, p: &mut OptionsParams, row: &Row, dir: i32, tab: usize) {
    let mut next = (*p.settings).clone();
    match row.control {
        Control::Slider { get, set, .. } => {
            let Some(v) = slider_step(get(&next), dir) else { return };
            set(&mut next, v);
        }
        Control::Spinner { choices, get, set } => {
            let at = spin(get(&next), choices.len(), dir);
            set(&mut next, at);
        }
        Control::Video(field) if field.is_tried() => {
            if let Some(staged) = p.video.staged_after(field, dir) {
                p.video.stage(staged);
                play(commands, sfx, SND_CHANGE);
            }
            return;
        }
        Control::Video(_) => next.frame_cap = video::cap_step(next.frame_cap, dir),
        // (a folder and PROFILE OPTIONS aren't stepped: A opens them, `folder_pressed`, `profiles_pressed`)
        Control::Folder | Control::Profiles => return,
    }
    let stored = store(p, next, tab);
    stored_sound(commands, sfx, stored);
}

/// A slider set to `value` (the mouse): the change sound if it changed, the error sound if the profile's
/// rule refused it (`store`). What `store` did.
fn set_slider(commands: &mut Commands, sfx: &Sfx, p: &mut OptionsParams, row: &Row, value: f32, tab: usize) -> Stored {
    let Control::Slider { set, .. } = row.control else { return Stored::Same };
    let mut next = (*p.settings).clone();
    set(&mut next, value);
    let stored = store(p, next, tab);
    stored_sound(commands, sfx, stored);
    stored
}

/// Select row `k` of the open tab (the move sound; its arrows' and bar's blocks start again:
/// 0x10c600, 0x109ec0), scrolling it into view.
fn select(commands: &mut Commands, sfx: &Sfx, page: &mut Page, clocks: &mut Clocks, k: usize) {
    let n = rows_of(page.tab).len();
    if k == page.row || k >= n {
        return;
    }
    *page = Page { row: k, top: scrolled(page.top, k, n), ..*page };
    clocks.arrows = Pulse::START;
    clocks.bar = Pulse::START;
    play(commands, sfx, SND_MOVE);
}

/// Open tab `tab` (the move sound): on its first row, its clocks at their start and its
/// description fading in again; the title doesn't type again (D6).
fn open_tab(commands: &mut Commands, sfx: &Sfx, page: &mut Page, clocks: &mut Clocks, tab: usize, now: f32) {
    if tab == page.tab {
        return;
    }
    *page = Page { tab, row: 0, top: 0 };
    clocks.restart(tab, now);
    play(commands, sfx, SND_MOVE);
}

/// Q / E, LB / RB: the shown tab before or after the open one, round at the ends; with no other
/// tab, the error sound (nothing to do).
fn next_tab(commands: &mut Commands, sfx: &Sfx, page: &mut Page, clocks: &mut Clocks, forward: bool, now: f32) {
    let tabs = shown_tabs();
    if tabs.len() < 2 {
        play(commands, sfx, SND_ERROR);
        return;
    }
    let at = tabs.iter().position(|&t| t == page.tab).unwrap_or(0);
    let to = if forward { (at + 1) % tabs.len() } else { (at + tabs.len() - 1) % tabs.len() };
    open_tab(commands, sfx, page, clocks, tabs[to], now);
}

/// X / R (the game's X on PROFILE OPTIONS, 0x1063b0: every row of the page back to its default at
/// once, no question, the selection where it was, nothing sliding again, and silent, no step of it
/// sending a sound event; take03 93.7-94.1): every row of the open tab at `Settings::default()`'s
/// value (not a hook's). Those are the demo's built-in defaults, right for every row so far; the
/// language rows (#512) need the run's own (the system's language: play_settings.rs `SettingsFile`'s
/// `defaults`), which have to come from somewhere every run has, as `SettingsFile` is a resource
/// only while there is a file to write or a log to keep.
fn reset(p: &mut OptionsParams, tab: usize) {
    let next = reset_tab(&p.settings, tab);
    store(p, next, tab);
    // (the Video tab's window rows are tried like any change: the defaults are staged and applied, and the
    // box asks to keep them; with nothing different from what the window shows, nothing happens, and a default
    // the window shows already, AUTO for the monitor it is on, is kept at once)
    if rows_of(tab).iter().any(|r| matches!(r.control, Control::Video(f) if f.is_tried())) {
        let defaults = Shown::of(&Settings::default());
        if p.video.staged != defaults {
            p.video.stage(defaults);
        }
        let mut next = (*p.settings).clone();
        confirm(&mut p.video, &mut next);
        store(p, next, tab);
    }
}

/// `settings` with every row of tab `tab` at `Settings::default()`'s value and the rest as they are
/// (`reset`). A row sets its control from the default's own place on it (a slider's position, a
/// spinner's choice), so Mouse Sensitivity comes back to its step x1 (`MOUSE_STEPS`' middle) exactly.
fn reset_tab(settings: &Settings, tab: usize) -> Settings {
    let defaults = Settings::default();
    let mut next = settings.clone();
    for row in rows_of(tab) {
        match row.control {
            Control::Slider { get, set, .. } => set(&mut next, get(&defaults)),
            Control::Spinner { get, set, .. } => set(&mut next, get(&defaults)),
            Control::Video(Field::Cap) => next.frame_cap = defaults.frame_cap,
            // (the window's three are staged, not settings: `reset` stages them; the game's folder is the
            // install file's, which X leaves alone, as it does the profiles)
            Control::Video(_) | Control::Folder | Control::Profiles => {}
        }
    }
    next
}

/// Whether X resets anything on tab `tab` (`reset_tab`): not where the rows are all buttons (the PROFILE tab's
/// one, #771), so that the X legend is grey there.
fn resets(tab: usize) -> bool {
    rows_of(tab).iter().any(|r| !matches!(r.control, Control::Folder | Control::Profiles))
}

/// A (D1, the demo's own): a spinner steps on (round), with the change sound; on a slider, the
/// error sound (h_e47668bc). The game has nothing like either: its A is Accept on every row (the
/// label button's FUN_00109660, the controller's FUN_00106020: the page kept and closed, the select
/// sound h_e6b8bf54 once), and its options pages never send the error event (507-code-answers.md
/// answer 2).
fn act(commands: &mut Commands, sfx: &Sfx, p: &mut OptionsParams, row: &Row, tab: usize, fit: Fit) -> Leave {
    match row.control {
        Control::Spinner { .. } => step_value(commands, sfx, p, row, 1, tab),
        // (Window Mode, Resolution and Monitor: A applies the three rows' choices and asks to keep them; a choice the
        // window shows already, AUTO for the monitor it is on, is kept at once, with no box; with nothing to do, the
        // error sound. Frame Cap steps on, as a spinner)
        Control::Video(field) if field.is_tried() => {
            let mut next = (*p.settings).clone();
            let answer = confirm(&mut p.video, &mut next);
            store(p, next, tab);
            play(commands, sfx, if answer == Requested::Nothing { SND_ERROR } else { SND_SELECT });
        }
        Control::Video(_) => step_value(commands, sfx, p, row, 1, tab),
        Control::Slider { .. } => play(commands, sfx, SND_ERROR),
        Control::Folder => return folder_pressed(commands, sfx, fit),
        Control::Profiles => return profiles_pressed(commands, sfx, fit),
    }
    Leave::Stay
}

/// PROFILE OPTIONS' A (#771): on the front end's OPTIONS (`Fit::Menu`) `Leave::Profiles`, its host opening
/// SELECT PROFILE, whose opening sounds the select sound; over the paused game (the game's pause menu has no
/// profile screens) the error sound.
fn profiles_pressed(commands: &mut Commands, sfx: &Sfx, fit: Fit) -> Leave {
    if fit == Fit::Menu {
        return Leave::Profiles;
    }
    play(commands, sfx, SND_ERROR);
    Leave::Stay
}

/// Game Folder's A (#801, Reloaded's own): on the front end's OPTIONS (`Fit::Menu`), with files the setup
/// can change (play_setup.rs `current_copy`: a player's copy), the select sound and `Leave::GameFolder`, its
/// host opening the setup over the menu (play_menu.rs `change_folder`); over the paused game (its files are
/// being read), or with files it can't change (a test hook's folder, the developers' copy), the error sound.
fn folder_pressed(commands: &mut Commands, sfx: &Sfx, fit: Fit) -> Leave {
    if fit == Fit::Menu && super::super::setup::current_copy().is_ok() {
        play(commands, sfx, SND_SELECT);
        return Leave::GameFolder;
    }
    play(commands, sfx, SND_ERROR);
    Leave::Stay
}

/// The "Keep these settings?" box's input (#509): A keeps the change (it goes into the settings, which
/// the file saves, and the select sound), B puts the old window back (no sound, as Back has none in the
/// OPTIONS screen); anything else waits. The countdown's end is play_video.rs `countdown`.
fn box_input(commands: &mut Commands, sfx: &Sfx, select: bool, back: bool, p: &mut OptionsParams, tab: usize) {
    if select {
        let mut next = (*p.settings).clone();
        p.video.keep(&mut next);
        store(p, next, tab);
        play(commands, sfx, SND_SELECT);
    } else if back {
        p.video.revert("the player pressed B");
    }
}

/// The cursor on the 640 x 480 screen as the host lays the screen out (`Fit`; none if the window has no
/// cursor position).
fn cursor_on_screen(p: &OptionsParams, fit: Fit) -> Option<Vec2> {
    p.window.single().ok().and_then(|w| w.cursor_position().map(|c| on_screen(c, w.size(), fit, p.scale.0)))
}

/// A point of the window (logical pixels, `window` its size) on the 640 x 480 screen: the screen is centred
/// in the window and scaled by `k`, the UI scale in the front end (play_menu.rs `fit`), the window's height
/// over 480 over the game (play_endmenu.rs `root`: 4:3 at its height, so centred across only; the pause
/// menu's own cursor too, play_pause_menu.rs `cursor_at`, #760).
pub(crate) fn on_screen(at: Vec2, window: Vec2, fit: Fit, ui_scale: f32) -> Vec2 {
    let k = match fit {
        Fit::Menu => ui_scale,
        Fit::Game => window.y / SCREEN.y,
    }.max(0.01);
    (at - (window - SCREEN * k) * 0.5) / k
}

/// The "Keep these settings?" box's two legends' boxes on the screen, from game-options' message box (h_0ec41ef2
/// at `endmenu::BOX_AT`): the item whose button is the one OPTIONS' own A legend carries is the box's A
/// Accept, and the one with B's is B Back. Empty without the data.
fn box_legends(menus: &GameMenus) -> Vec<(Legend, Vec2, Vec2)> {
    let Some(menu) = menus.menus.get(&M_MESSAGE_BOX) else { return vec![] };
    let button = |name: u32| match item_of(menus, M_OPTIONS, name)?.1.kind {
        ItemKind::Legend { button, .. } => Some(button),
        _ => None,
    };
    let (a, b) = (button(I_LEGEND_A), button(I_LEGEND_B));
    menu.items.iter().filter_map(|item| match item.kind {
        ItemKind::Legend { button, .. } if Some(button) == a => Some((Legend::Select, endmenu::BOX_AT + item.at, item.size)),
        ItemKind::Legend { button, .. } if Some(button) == b => Some((Legend::Back, endmenu::BOX_AT + item.at, item.size)),
        _ => None,
    }).collect()
}

/// The legend of the box `at` (screen units) is on, if any.
fn box_legend_at(legends: &[(Legend, Vec2, Vec2)], at: Vec2) -> Option<Legend> {
    legends.iter().find(|&&(_, corner, size)| at.x >= corner.x && at.x < corner.x + size.x && at.y >= corner.y && at.y < corner.y + size.y).map(|&(g, _, _)| g)
}

/// Back leaves the screen: what it leaves behind is put away (the host goes where its Back goes: the
/// main menu on OPTIONS, whose opening sounds play as it opens, Back having none of its own, take02
/// 91.4; the pause menu on SETTINGS, #514). `tab` is the page left: PROFILE OPTIONS' (`PROFILE_TAB`), whose A
/// leaves it as its B does, goes back to SELECT PROFILE's list or along the campaign path, not out of OPTIONS
/// (#771), so what the Video tab's rows staged stays until OPTIONS is left.
fn leave(clocks: &mut Clocks, video: &mut ResMut<Video>, tab: usize) {
    // (what the Video tab's rows staged and A never tried is dropped: the rows show the window again when the screen reopens)
    if tab != PROFILE_TAB {
        video.forget_staged();
    }
    clocks.timer = StepTimer::default();
    clocks.drag = None;
    clocks.hover = None;
}

/// What the screen's input did, for its host (`input`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Leave {
    /// the screen stays
    Stay,
    /// Back left it: the host goes where its Back goes (on PROFILE OPTIONS, the page's changes dropped by the
    /// host, 0x1060d0)
    Back,
    /// PROFILE OPTIONS' A, Accept (FUN_00106020: the page kept and closed, the select sound): the host saves
    /// the options and goes on (#744, play_campaign_menus.rs); the OPTIONS sheet's A acts on its row instead
    Accept,
    /// Game Folder's A (#801, `folder_pressed`): the front end's host puts the first-run setup up over the
    /// menu, and comes back to the screen as it was when it closes (play_menu.rs `change_folder`); the
    /// other hosts never get it
    GameFolder,
    /// PROFILE OPTIONS' A on the PROFILE tab (#771, `profiles_pressed`): the front end's host opens SELECT
    /// PROFILE without the built-ins (play_campaign_menus.rs `open_profile_list`); the other hosts never get it
    Profiles,
}

/// The screen's input this frame (its host calls it every frame the screen is up, a press or not,
/// so a held direction repeats and a drag goes on: play_menu.rs `input`, play_pause_settings.rs
/// `input`, play_campaign_menus.rs for PROFILE OPTIONS): the directions on the repeat timer, the tabs,
/// X, A, Back, then the mouse (where the host has the screen: `fit`). `now` is the host's clock, `dt`
/// the frame's time. Whether Back (or PROFILE OPTIONS' Accept) left the screen (`Leave`: the host then
/// goes where its Back goes).
#[allow(clippy::too_many_arguments)]
pub(super) fn input(commands: &mut Commands, page: &mut Page, asked: &Asked, held: &Held, sfx: &Sfx, p: &mut OptionsParams, fit: Fit, moved: bool,
                    dt: f32, now: f32) -> Leave {
    // (the "Keep these settings?" box takes the screen: only A and B count, and a direction held through
    // it steps from the start after)
    if p.video.asking() {
        p.clocks.timer = StepTimer::default();
        let (mut select, mut back) = (asked.select, asked.back);
        if !super::super::background::on() {
            // (the mouse: a click on the box's A Accept or B Back legend does that button's, the right button is B)
            if p.mouse.just_pressed(MouseButton::Left) {
                match cursor_on_screen(p, fit).zip(p.cm.as_deref()).and_then(|(at, cm)| box_legend_at(&box_legends(&cm.menus), at)) {
                    Some(Legend::Select) => select = true,
                    Some(Legend::Back) => back = true,
                    _ => {}
                }
            }
            back |= p.mouse.just_pressed(MouseButton::Right);
        }
        box_input(commands, sfx, select, back, p, page.tab);
        return Leave::Stay;
    }
    let sheet = page.tab == PROFILE_TAB;
    let rows = rows_of(page.tab);
    let n = rows.len();
    // (a press is held in its frame, though let go within it; on the front end the held directions are
    // those its menus saw pressed, play_menu_repeat.rs `Repeats::arm`. One timer for the four, as the game's:
    // a second direction pressed while one is held waits on it, the two a diagonal, where the front end's
    // other screens pass that press at once, Reloaded's own rule there, #882)
    let x = (asked.right || held.right) as i32 - (asked.left || held.left) as i32;
    let y = (asked.down || held.down) as i32 - (asked.up || held.up) as i32;
    if let Some(dir) = step_timer(&mut p.clocks.timer, x, y, dt) {
        match dir {
            Dir::Up | Dir::Down => {
                let to = wrap(page.row, n, dir == Dir::Down);
                select(commands, sfx, page, &mut p.clocks, to);
            }
            Dir::Left | Dir::Right => {
                if let Some(row) = rows.get(page.row) {
                    step_value(commands, sfx, p, row, if dir == Dir::Left { -1 } else { 1 }, page.tab);
                }
            }
        }
    }
    // (PROFILE OPTIONS is a page of its own: no tabs to change to)
    if (asked.tab_prev || asked.tab_next) && !sheet {
        next_tab(commands, sfx, page, &mut p.clocks, asked.tab_next, now);
    }
    let rows = rows_of(page.tab);
    if asked.x {
        reset(p, page.tab);
    }
    if asked.select {
        if sheet {
            leave(&mut p.clocks, &mut p.video, page.tab);
            return Leave::Accept;
        }
        if let Some(row) = rows.get(page.row) {
            let left = act(commands, sfx, p, row, page.tab, fit);
            if left != Leave::Stay {
                return left;
            }
        }
    }
    if asked.back {
        leave(&mut p.clocks, &mut p.video, page.tab);
        return Leave::Back;
    }
    if super::super::background::on() {
        return Leave::Stay;
    }
    mouse(commands, page, sfx, p, fit, moved, now)
}

/// The mouse on the screen (see the module notes): pointing at a row selects it (only in a frame the
/// cursor moved, as the main menu's, so a still cursor doesn't fight the keys), a click acts on what
/// it's on, a drag sets the slider it began on, the right button goes back, the wheel scrolls.
/// Whether it left the screen (its B legend, the right button; PROFILE OPTIONS' A legend: `Leave`).
fn mouse(commands: &mut Commands, page_now: &mut Page, sfx: &Sfx, p: &mut OptionsParams, fit: Fit, moved: bool, now: f32) -> Leave {
    // the cursor on the 640 x 480 screen, where the host has it
    let at = cursor_on_screen(p, fit);
    let page = *page_now;
    let layout = layout(&page, p.cm.as_deref());
    let on = at.and_then(|a| hit(a, &layout));
    p.clocks.hover = match on {
        Some(Hit::Tab(t)) => Some(t),
        _ => None,
    };
    let rows = rows_of(page.tab);
    let left = MouseButton::Left;
    if let Some(row) = p.clocks.drag {
        // a drag: the slider follows the cursor across, wherever it is up or down (a refusal ends it: one error
        // sound, not one a frame)
        match (p.mouse.pressed(left), at, rows.get(row)) {
            (true, Some(a), Some(r)) => {
                if set_slider(commands, sfx, p, r, slider_at(a.x), page.tab) == Stored::Refused {
                    p.clocks.drag = None;
                }
            }
            (true, _, _) => {}
            _ => p.clocks.drag = None,
        }
    } else if moved {
        if let Some(Hit::Row(row, _)) = on {
            select(commands, sfx, page_now, &mut p.clocks, row);
        }
    }
    if p.mouse.just_pressed(left) {
        match on {
            Some(Hit::Tab(t)) => {
                // (another tab's rows from here: what was read of this one is done with)
                open_tab(commands, sfx, page_now, &mut p.clocks, t, now);
                return Leave::Stay;
            }
            Some(Hit::Row(row, part)) => {
                select(commands, sfx, page_now, &mut p.clocks, row);
                let Some(r) = rows.get(row) else { return Leave::Stay };
                // (Game Folder's value is its button: a click on it is A)
                if matches!(r.control, Control::Folder) && part != Part::Label {
                    return folder_pressed(commands, sfx, fit);
                }
                if matches!(r.control, Control::Profiles) && part != Part::Label {
                    return profiles_pressed(commands, sfx, fit);
                }
                match part {
                    Part::Label => {}
                    Part::Back => step_value(commands, sfx, p, r, -1, page.tab),
                    Part::On | Part::Value => step_value(commands, sfx, p, r, 1, page.tab),
                    Part::Bar(x) => {
                        if set_slider(commands, sfx, p, r, slider_at(x), page.tab) != Stored::Refused {
                            p.clocks.drag = Some(row);
                        }
                    }
                }
            }
            Some(Hit::Legend(Legend::Select)) => {
                if page.tab == PROFILE_TAB {
                    leave(&mut p.clocks, &mut p.video, page.tab);
                    return Leave::Accept;
                }
                if let Some(r) = rows.get(page.row) {
                    let left = act(commands, sfx, p, r, page.tab, fit);
                    if left != Leave::Stay {
                        return left;
                    }
                }
            }
            Some(Hit::Legend(Legend::Back)) => {
                leave(&mut p.clocks, &mut p.video, page.tab);
                return Leave::Back;
            }
            Some(Hit::Legend(Legend::Reset)) => reset(p, page.tab),
            None => {}
        }
    }
    if p.mouse.just_pressed(MouseButton::Right) {
        leave(&mut p.clocks, &mut p.video, page.tab);
        return Leave::Back;
    }
    // the wheel: a tab with more rows than fit scrolls a row a notch (the selection kept in view)
    let turns: f32 = p.wheel.read().map(|w| w.y).sum();
    let n = rows.len();
    if turns != 0.0 && n > SHOWN {
        let page = *page_now;
        let top = if turns > 0.0 { page.top.saturating_sub(1) } else { (page.top + 1).min(n - SHOWN) };
        if top != page.top {
            let row = page.row.clamp(top, top + SHOWN - 1);
            *page_now = Page { top, ..page };
            select(commands, sfx, page_now, &mut p.clocks, row);
        }
    }
    Leave::Stay
}

/// A row text of the screen: the label or the value of row `row` of the open tab, in its style's
/// colours (the selected row's pulse, `pulses`).
#[derive(Component)]
pub(super) struct RowText {
    row: usize,
    normal: [u8; 4],
    selected: [u8; 4],
    pulses: bool,
}
/// A tab's word in the strip: its place in TABS and its style's colours.
#[derive(Component)]
pub(super) struct TabLabel {
    tab: usize,
    normal: [u8; 4],
    selected: [u8; 4],
}
/// The description line: it fades in from when the tab opened (`Clocks::since`).
#[derive(Component)]
pub(super) struct Described;
/// A segment of row `row`'s slider, lit or not.
#[derive(Component)]
pub(super) struct Segment {
    row: usize,
    lit: bool,
    /// the row's place on the screen (0 the first shown): the panel under it (`PANEL`)
    slot: usize,
}
/// One of the selected spinner's arrows.
#[derive(Component)]
pub(super) struct SpinArrow;
/// The open tab's echo (its phase is kept in `Clocks::echo` for the screen made again).
#[derive(Component)]
pub(super) struct TabEcho;

/// A box of the screen as a menu item (for play_endmenu.rs `text_item`).
fn boxed(at: Vec2, size: Vec2) -> MenuItem {
    MenuItem { kind: ItemKind::Text(0), name: 0, style: 0, at, size, anims: vec![], entries: vec![] }
}

/// `word` cut short, with "..." in place of the rest, until it is no wider than `width` in `record`: a
/// monitor's name on a system that makes long ones must stay between the spinner's arrows.
fn fit_word(word: &str, width: f32, record: &Record) -> String {
    if record.measure(word) <= width {
        return word.to_string();
    }
    let mut chars: Vec<char> = word.chars().collect();
    while chars.pop().is_some() {
        let cut: String = chars.iter().collect::<String>() + "...";
        if record.measure(&cut) <= width {
            return cut;
        }
    }
    "...".to_string()
}

/// The word a Video row shows for its value (`row_nodes`): Window Mode's, the staged resolution as "1280 x 720"
/// (the monitor's own in borderless), the staged monitor by number and name or AUTO, Frame Cap's "60 FPS" or OFF.
/// Kept between the spinner's arrows (`fit_word`).
fn video_word(field: Field, video: &Video, settings: &Settings, record: &Record) -> String {
    let word = match field {
        Field::Mode => MODES.iter().find(|m| m.0 == video.staged.mode).map_or("?", |m| m.1).to_string(),
        Field::Size => {
            let (w, h) = if video.staged.mode == WindowMode::Borderless { video.size_choices().first().copied().unwrap_or(video.staged.resolution) } else { video.staged.resolution };
            format!("{w} x {h}")
        }
        Field::Monitor if video.staged.monitor.is_none() => "AUTO".to_string(),
        Field::Monitor => {
            let at = video.staged_monitor();
            video.monitors().get(at).map_or("-".to_string(), |m| m.label(at))
        }
        Field::Cap => if settings.frame_cap == 0 { "OFF".to_string() } else { format!("{} FPS", settings.frame_cap) },
    };
    fit_word(&word, CONTROL_SIZE.x - 2.0 * ARROW_SIZE, record)
}

/// The description of Window Mode, Resolution and Monitor (the demo's own words): what the choice is, and
/// a second line that says what A does with the three (or that there is a choice to try).
fn video_about(field: Field, video: &Video) -> String {
    let base = match field {
        Field::Mode => match video.staged.mode {
            WindowMode::Windowed => "Play in a window of the size set below.".to_string(),
            WindowMode::Borderless => "Play in a window the size of the monitor, without its frame.".to_string(),
            WindowMode::Fullscreen => "Take the whole monitor at the resolution set below.".to_string(),
        },
        Field::Size => match video.staged.mode {
            WindowMode::Windowed => "The size of the window.".to_string(),
            WindowMode::Borderless => "A borderless window is as big as its monitor.".to_string(),
            WindowMode::Fullscreen => "One of the video modes the monitor has.".to_string(),
        },
        Field::Monitor => match (video.monitors().get(video.staged_monitor()), video.staged.monitor) {
            (Some(m), None) => format!("AUTO: the monitor the window is on ({}, {} x {}).", m.name.trim_start_matches(r"\\.\"), m.size.x, m.size.y),
            (Some(m), Some(_)) => format!("The monitor the game is shown on: {}, {} x {}.", m.name.trim_start_matches(r"\\.\"), m.size.x, m.size.y),
            (None, None) => "AUTO: the monitor the window is on.".to_string(),
            (None, Some(_)) => "The monitor the game is shown on.".to_string(),
        },
        Field::Cap => String::new(),
    };
    let then = if video.moves() {
        "Press A to try the choices made on Window Mode, Resolution and Monitor."
    } else if video.differs() {
        "Press A to keep the choice made here: the window stays as it is."
    } else {
        "A tries the choices made on these three rows, then asks whether to keep them."
    };
    format!("{base}\n{then}")
}

/// `word` with its start cut off, "..." in its place, until it is no wider than `width` in `record`: a folder's
/// path keeps its end, the folder's own name (Game Folder's value, `folder_word`).
fn fit_tail(word: &str, width: f32, record: &Record) -> String {
    if record.measure(word) <= width {
        return word.to_string();
    }
    let chars: Vec<char> = word.chars().collect();
    (1..chars.len()).map(|cut| format!("...{}", chars[cut..].iter().collect::<String>())).find(|w| record.measure(w) <= width)
        .unwrap_or_else(|| "...".to_string())
}

/// Game Folder's value (#801): the folder the game's files are read from (play_setup.rs `current_copy`), its
/// start cut off to fit the control's box (`fit_tail`); "-" for files the setup can't change.
fn folder_word(record: &Record) -> String {
    match super::super::setup::current_copy() {
        Ok(folder) => fit_tail(&bf_viewer::game_dir::shown(&folder), CONTROL_SIZE.x, record),
        Err(_) => "-".to_string(),
    }
}

/// Game Folder's description (#801, Reloaded's own words), three lines, as many as the description's box
/// holds above the legends: that the game's files are in the folder they are read from, that folder on a line
/// of its own (its start cut off to the box's `width` in `record`, `fit_tail`), and what A does: on the front
/// end's OPTIONS, copy them from the disc into another folder (the first-run setup's pages); over the paused
/// game, that the folder is changed from the main menu's OPTIONS. For files the setup can't change, why
/// (play_setup.rs `current_copy`).
fn folder_about(fit: Fit, width: f32, record: &Record) -> String {
    match super::super::setup::current_copy() {
        Ok(folder) => {
            let what = if fit == Fit::Menu { "A copies them from your disc into another folder." } else { "Change the folder from the main menu's OPTIONS." };
            format!("The game's files are in:\n{}\n{what}", fit_tail(&bf_viewer::game_dir::shown(&folder), width, record))
        }
        Err(why) => why,
    }
}

/// The seconds the "Keep these settings?" box shows are `video.seconds_left()`: its message (the demo's own).
fn keep_message(seconds: u32) -> String {
    format!("Keep these settings?\n\nThe old ones come back in {seconds} s.")
}

/// The "Keep these settings?" box (#509): the message box h_0ec41ef2 as play_endmenu.rs `confirm_box` draws it (its frame, the
/// title "Attention", the legends A "Accept" and B "Back") with the demo's own message and its countdown, in the front
/// end's screen. The title keeps the item constructor's colours, as `confirm_box` has it, and the message the style's
/// normal colour.
fn keep_box(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, strings: &HashMap<u32, String>, seconds: u32) {
    let Some(menu) = cm.menus.menus.get(&M_MESSAGE_BOX) else {
        eprintln!("menu: game-options has no message box (h_{M_MESSAGE_BOX:08x}) for the Video tab's question");
        return;
    };
    // (`BF_VIDEO_LOG`: where the clickable legends are, once as the box opens)
    if seconds == video::KEEP_SECONDS.ceil() as u32 && video::log_on() {
        println!("video: the box's legends (screen units, corner and size): {:?}", box_legends(&cm.menus));
    }
    let none = |_: u32| None;
    campaign::pictures(commands, screen, cm, menu, endmenu::BOX_AT, &none, None);
    for item in &menu.items {
        let style = cm.menus.styles.get(&item.style).cloned().unwrap_or_default();
        match &item.kind {
            ItemKind::Text(_) => {
                let (text, style, colours) = if item.name == h("Title") {
                    (campaign::string(strings, S_ATTENTION), MenuStyle { font: Some((0, 16.0)), color: Some([180, 180, 230, 255]), edge: None, ..default() }, None)
                } else {
                    let normal = style.color.map(|c| vec![rgba(c)]);
                    (keep_message(seconds), style, normal)
                };
                endmenu::text_item(commands, screen, endmenu::BOX_AT, item, &style, &text, colours, 0.0);
            }
            ItemKind::Legend { button, label } => campaign::legend(commands, screen, cm, strings, endmenu::BOX_AT, item, *button, *label, true),
            _ => {}
        }
    }
}

/// A segment's colour now: lit or unlit's first colour, or (its row selected) the bar's blocks'
/// colour (FUN_000b2110, both colours and alpha), over the panel as the Xbox blends it (see PANEL).
fn segment_colour(lit: bool, on: bool, bar: &Pulse, slot: usize) -> Color {
    let [r, g, b] = over_panel(if lit { LIT } else { UNLIT }, on, bar, slot);
    Color::srgb_u8(r, g, b)
}

/// A segment's colour over the panel in the stored (sRGB) values (see PANEL), in the row's slot: the
/// block's colour at its alpha, the panel's at the rest; a block at its first colour (alpha 255) is
/// that colour.
fn over_panel([a, b]: [[u8; 4]; 2], on: bool, bar: &Pulse, slot: usize) -> [u8; 3] {
    let c = if on { bar.mix(a, b) } else { a };
    let k = c[3] as f32 / 255.0;
    let panel = PANEL[slot.min(SHOWN - 1)];
    let mix = |i: usize| (c[i] as f32 * k + panel[i] as f32 * (1.0 - k)).round() as u8;
    [mix(0), mix(1), mix(2)]
}

/// The spinner's arrows' tint now: white at the block's start, half of it at the far end (the pause
/// menu's fit, play_pause_menu.rs `animate`: take03 32.57, the arrows at their peak with the label).
fn arrow_tint(arrows: &Pulse) -> Color {
    let [r, g, b, _] = arrows.colour([255; 4]);
    Color::srgb_u8(r, g, b)
}

/// Lay the screen out (play_menu.rs `build`, when the menu or the settings change): OPTIONS' panel
/// and typed title, the tab strip, the open tab's rows shown with their controls, the marks of more
/// rows, the selected row's description, the legends. The colours are the clocks' now (`animate`
/// keeps them so). `fit` is the host's (Game Folder's description says what A does there: `folder_about`).
#[allow(clippy::too_many_arguments)]
pub(super) fn build(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, strings: &HashMap<u32, String>, page: &Page, settings: &Settings,
                    video: &Video, clocks: &Clocks, fit: Fit) {
    // (the "Keep these settings?" box takes the whole screen, as the pause menu's boxes do: the page is
    // not drawn behind it, #509)
    if video.asking() {
        keep_box(commands, screen, cm, strings, video.seconds_left());
        return;
    }
    let (Some(options), Some(profile)) = (cm.menus.menus.get(&M_OPTIONS), cm.menus.menus.get(&M_PROFILE_OPTIONS)) else {
        eprintln!("menu: game-options has no OPTIONS (h_{M_OPTIONS:08x}) or PROFILE OPTIONS (h_{M_PROFILE_OPTIONS:08x}) menu");
        return;
    };
    let style = |id: u32| cm.menus.styles.get(&id).cloned().unwrap_or_default();
    let none = |_: u32| None;
    let sheet = page.tab == PROFILE_TAB;
    if sheet {
        // PROFILE OPTIONS (#744): its own panel and its title alone of its texts (the descriptions are the
        // rows'), typing out as the game's does (take01 18.1 s), and no tab strip
        campaign::pictures(commands, screen, cm, profile, profile.at, &none, None);
        campaign::texts(commands, screen, cm, strings, profile, profile.at, &[], &|name| if name == I_PROFILE_TITLE { None } else { Some(None) });
    } else {
        campaign::pictures(commands, screen, cm, options, options.at, &none, None);
        // the title alone of OPTIONS' texts (its buttons' descriptions are the game's page's)
        campaign::texts(commands, screen, cm, strings, options, options.at, &[], &|name| if name == I_TITLE { None } else { Some(None) });
        tab_strip(commands, screen, &style(STYLE_TAB), page, clocks);
    }
    row_nodes(commands, screen, cm, strings, page, settings, video, clocks, &style(STYLE_LABEL), &style(STYLE_CONTROL));
    // the description of the selected row (and value): it fades in from when the tab opened
    let rows = rows_of(page.tab);
    if let (Some(row), Some(item)) = (rows.get(page.row), profile.items.iter().find(|i| i.name == I_ABOUT)) {
        let about = match row.control {
            Control::Spinner { get, .. } => row.about.get(get(settings)).or(row.about.first()),
            Control::Slider { .. } | Control::Video(_) | Control::Folder | Control::Profiles => row.about.first(),
        };
        let st = style(item.style);
        let text = match row.control {
            Control::Video(field) if field.is_tried() => video_about(field, video),
            Control::Folder => folder_about(fit, item.size.x, fonts::record_of(&st)),
            // (over the paused game: its pause menu has no profile screens, as the game's; Reloaded's own words)
            Control::Profiles if fit != Fit::Menu => "Profiles are edited from the main menu's OPTIONS.".into(),
            _ => about.map(|s| s.text(strings)).unwrap_or_default(),
        };
        let nodes = endmenu::text_item(commands, screen, profile.at, item, &st, &text, None, 0.0);
        for (k, &e) in nodes.iter().enumerate() {
            if !(k == 0 && st.fill.is_some()) {
                commands.entity(e).insert(Described);
            }
        }
    }
    // (PROFILE OPTIONS' own A "Accept" and B; OPTIONS' A "Select" and B; the X of PROFILE OPTIONS on both, grey
    // on a tab it resets nothing on)
    let own = if sheet { M_PROFILE_OPTIONS } else { M_OPTIONS };
    for (menu, name) in [(own, I_LEGEND_A), (own, I_LEGEND_B), (M_PROFILE_OPTIONS, I_LEGEND_X)] {
        if let Some((m, item)) = item_of(&cm.menus, menu, name) {
            if let ItemKind::Legend { button, label } = item.kind {
                campaign::legend(commands, screen, cm, strings, m.at, item, button, label, name != I_LEGEND_X || resets(page.tab));
            }
        }
    }
}

/// The tab strip (D2, D8): each shown tab's word in OPTIONS' button style, the open one in its
/// selected colour with the select-anim's echo (from when the tab opened, or carried on from where
/// it was: `Clocks::echo`), fading in with the screen (no slide: a slide from y 240 would cross the
/// rows).
fn tab_strip(commands: &mut Commands, screen: Entity, style: &MenuStyle, page: &Page, clocks: &Clocks) {
    let record = tab_record();
    let (normal, selected) = (style.color.unwrap_or([255; 4]), style.selected.or(style.color).unwrap_or([255; 4]));
    for (t, x, w) in tab_boxes() {
        let open = t == page.tab;
        let colour = rgba(if open { selected } else { normal });
        let (e, centre) = campaign::line_in(commands, screen, TABS[t].name, Vec2::new(x, TAB_AT.y), Vec2::new(w, TAB_HEIGHT), record, colour,
                                            style.edge.map(rgba), (0, 2));
        commands.entity(e).insert((FadeIn, TabLabel { tab: t, normal, selected }));
        if open {
            let echo = campaign::echo_at(commands, screen, TABS[t].name, record, centre, clocks.echo.unwrap_or((clocks.since, false)));
            commands.entity(echo).insert(TabEcho);
        }
    }
}

/// The open tab's rows shown (SHOWN from the page's top): each label, right-aligned in its box; its
/// control (a slider's segments and value, a spinner's value and, selected, its arrows); the marks
/// of rows above and below.
#[allow(clippy::too_many_arguments)]
fn row_nodes(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, strings: &HashMap<u32, String>, page: &Page, settings: &Settings, video: &Video,
             clocks: &Clocks, label_style: &MenuStyle, control_style: &MenuStyle) {
    let rows = rows_of(page.tab);
    let colours = |s: &MenuStyle| (s.color.unwrap_or([255; 4]), s.selected.or(s.color).unwrap_or([255; 4]), !s.no_pulse);
    // (the value's style: the control's, centred, without its fill, with the label's black shadow,
    // as the pause menu's AIMING drew its value until its row went, #760: FUN_0010c660, take01 4.5 s
    // zoomed, "STANDARD" has the dark offset "AIMING:" has)
    let value_style = MenuStyle { fill: None, align: (2, 2), edge: Some([0, 0, 0, 255]), ..control_style.clone() };
    let value_record = fonts::record_of(control_style);
    for (k, row) in rows.iter().enumerate().skip(page.top).take(SHOWN) {
        let y = LABEL_AT.y + (k - page.top) as f32 * PITCH;
        let on = k == page.row;
        let pulse = clocks.pulses.get(k).copied().unwrap_or(Pulse::START);
        let (normal, selected, pulses) = colours(label_style);
        let colour = rgba(row_colour(on, pulses, &pulse, normal, selected));
        let label = row.label.text(strings);
        if let Some(&e) = endmenu::text_item(commands, screen, Vec2::ZERO, &boxed(Vec2::new(LABEL_AT.x, y), LABEL_SIZE), label_style, &label,
                                             Some(vec![colour]), 0.0).last() {
            commands.entity(e).insert(RowText { row: k, normal, selected, pulses });
        }
        let (normal, selected, pulses) = colours(control_style);
        let colour = rgba(row_colour(on, pulses, &pulse, normal, selected));
        let text = RowText { row: k, normal, selected, pulses };
        let corner = Vec2::new(CONTROL_X, y);
        match row.control {
            Control::Slider { get, show, .. } => {
                let value = get(settings);
                let n = lit(value);
                let w = segment_width(CONTROL_SIZE.x);
                for i in 0..SEGMENTS {
                    let x = CONTROL_X + i as f32 * (w + SEGMENT_GAP);
                    let lit = i < n;
                    commands.spawn((super::super::hud::at(x, y, w, CONTROL_SIZE.y), BackgroundColor(segment_colour(lit, on, &clocks.bar, k - page.top)),
                                    Segment { row: k, lit, slot: k - page.top }, ChildOf(screen)));
                }
                // (the value beside the bar is the OPTIONS sheet's own, D3: PROFILE OPTIONS' slider has none, take01
                // 18.6 to 23.5 s)
                if page.tab != PROFILE_TAB {
                    let (e, _) = campaign::line_in(commands, screen, &show(value), Vec2::new(VALUE_AT.x, y), Vec2::new(VALUE_WIDTH, CONTROL_SIZE.y),
                                                   value_record, colour, Some(Color::BLACK), (0, 2));
                    commands.entity(e).insert(text);
                }
            }
            Control::Folder => {
                // (the value without arrows: A, not Left and Right, changes it)
                if let Some(&e) = endmenu::text_item(commands, screen, Vec2::ZERO, &boxed(corner, CONTROL_SIZE), &value_style, &folder_word(value_record),
                                                     Some(vec![colour]), 0.0).last() {
                    commands.entity(e).insert(text);
                }
            }
            Control::Profiles => {
                // (the game's button's words, as a value without arrows: A opens SELECT PROFILE)
                let word = Say::Game(0xF9D3_643F).text(strings);
                if let Some(&e) = endmenu::text_item(commands, screen, Vec2::ZERO, &boxed(corner, CONTROL_SIZE), &value_style, &word,
                                                     Some(vec![colour]), 0.0).last() {
                    commands.entity(e).insert(text);
                }
            }
            Control::Spinner { .. } | Control::Video(_) => {
                let word = match row.control {
                    Control::Spinner { choices, get, .. } => choices.get(get(settings)).map(|s| s.text(strings)).unwrap_or_default(),
                    Control::Video(field) => video_word(field, video, settings, value_record),
                    Control::Slider { .. } | Control::Folder | Control::Profiles => String::new(),
                };
                if let Some(&e) = endmenu::text_item(commands, screen, Vec2::ZERO, &boxed(corner, CONTROL_SIZE), &value_style, &word,
                                                     Some(vec![colour]), 0.0).last() {
                    commands.entity(e).insert(text);
                }
                if on {
                    // the arrows: texture-1 at its own size at the box's left edge and (mirrored) its
                    // right, centred down (0x10c490); game pictures are stored bottom row first
                    if let Some((image, _)) = cm.images.get(&control_style.textures[0]) {
                        let top = y + (CONTROL_SIZE.y - ARROW_SIZE) * 0.5;
                        for (x, flip_x) in [(CONTROL_X, false), (CONTROL_X + CONTROL_SIZE.x - ARROW_SIZE, true)] {
                            commands.spawn((super::super::hud::at(x, top, ARROW_SIZE, ARROW_SIZE),
                                            ImageNode { flip_x, flip_y: true, color: arrow_tint(&clocks.arrows), ..ImageNode::new(image.clone()) },
                                            SpinArrow, ChildOf(screen)));
                        }
                    }
                }
            }
        }
    }
    // more rows above or below the ones shown (see LIST_ARROW): as the listbox draws it, the
    // texture as stored points down
    if let Some((image, _)) = cm.images.get(&LIST_ARROW) {
        let last = (page.top + SHOWN).min(rows.len());
        let centre = |k: usize| LABEL_AT.y + (k - page.top) as f32 * PITCH + (LABEL_SIZE.y - MARK_SIZE.y) * 0.5;
        if page.top > 0 {
            commands.spawn((super::super::hud::at(LABEL_AT.x, centre(page.top), MARK_SIZE.x, MARK_SIZE.y), ImageNode::new(image.clone()), ChildOf(screen)));
        }
        if last < rows.len() {
            commands.spawn((super::super::hud::at(LABEL_AT.x, centre(last - 1), MARK_SIZE.x, MARK_SIZE.y),
                            ImageNode { flip_y: true, ..ImageNode::new(image.clone()) }, ChildOf(screen)));
        }
    }
}

/// What the screen's frame (`Frame::run`) colours and steps: its clocks, its row and tab texts and
/// its description, the slider's segments, the spinner's arrows, the open tab's echo.
#[derive(SystemParam)]
pub(super) struct Frame<'w, 's> {
    clocks: ResMut<'w, Clocks>,
    texts: Query<'w, 's, (&'static mut RecordText, Option<&'static RowText>, Option<&'static TabLabel>, Option<&'static Described>)>,
    segments: Query<'w, 's, (&'static Segment, &'static mut BackgroundColor)>,
    arrows: Query<'w, 's, &'static mut ImageNode, With<SpinArrow>>,
    echo: Query<'w, 's, &'static campaign::Echo, With<TabEcho>>,
}

impl Frame<'_, '_> {
    /// The screen's frame, after its input and its making (see the module notes), `page` its host's
    /// page, `now` its host's clock and `dt` the frame's time: every row text in its colour
    /// (FUN_000ef3a0: the selected row's pulse, the others' color-normal), the slider's segments in
    /// their blocks' colours, the arrows in theirs, the tabs (the open one and the one under the mouse
    /// in the selected colour), the description fading in from when the tab opened (`fade_level`);
    /// then the clocks step by the frame's time: the selected row's pulse, and its arrows' or its
    /// bar's blocks (the other at its start); and the tab's echo, as play_campaign_menus.rs
    /// `Animations::run` (before this) left it, is kept for the screen made again (`Clocks::echo`).
    pub(super) fn run(&mut self, page: &Page, now: f32, dt: f32) {
        let Frame { clocks, texts, segments, arrows, echo } = self;
        let fade = campaign::fade_level(now - clocks.since);
        let set = |r: &mut RecordText, c: [u8; 4]| {
            let want = rgba(c);
            if r.colours.first() != Some(&want) {
                r.colours = vec![want];
                r.redraw();
            }
        };
        for (mut r, row, tab, described) in texts.iter_mut() {
            if let Some(t) = row {
                let pulse = clocks.pulses.get(t.row).copied().unwrap_or(Pulse::START);
                set(&mut r, row_colour(t.row == page.row, t.pulses, &pulse, t.normal, t.selected));
            }
            if let Some(t) = tab {
                set(&mut r, if t.tab == page.tab || clocks.hover == Some(t.tab) { t.selected } else { t.normal });
            }
            if described.is_some() && (r.alpha != fade || r.bright != fade) {
                r.alpha = fade;
                r.bright = fade;
            }
        }
        for (s, mut c) in segments.iter_mut() {
            let want = segment_colour(s.lit, s.row == page.row, &clocks.bar, s.slot);
            if c.0 != want {
                c.0 = want;
            }
        }
        let tint = arrow_tint(&clocks.arrows);
        for mut a in arrows.iter_mut() {
            if a.color != tint {
                a.color = tint;
            }
        }
        // the clocks: the selected row's pulse (0x10071e), and the selected control's blocks (0x10c600,
        // 0x109ec0: the other kind's at its start)
        let clocks = &mut **clocks;
        if let Some(p) = clocks.pulses.get_mut(page.row) {
            p.step(dt);
        }
        match rows_of(page.tab).get(page.row).map(|r| r.control) {
            Some(Control::Spinner { .. } | Control::Video(_) | Control::Folder | Control::Profiles) => {
                clocks.arrows.step(dt);
                clocks.bar = Pulse::START;
            }
            Some(Control::Slider { .. }) => {
                clocks.bar.step(dt);
                clocks.arrows = Pulse::START;
            }
            None => {}
        }
        clocks.echo = echo.iter().next().map(campaign::Echo::phase);
    }
}

/// The front end's OPTIONS frame (`Frame::run`), while it is up: on the menu's clock and the app's
/// frame time.
pub(super) fn animate(time: Res<Time>, menu: Option<Res<Menu>>, mut frame: Frame) {
    let Some(menu) = menu else { return };
    // (and PROFILE OPTIONS, the campaign path's page of the screen: #744)
    let page = match menu.screen {
        Screen::Options => menu.options,
        Screen::Campaign(campaign::Step::ProfileOptions) => menu.path.sheet(),
        _ => return,
    };
    frame.run(&page, menu_clock(&time), time.delta_secs());
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::super::saves::ProfileOptions;

    /// A tab of nine sliders (no tab has more than six rows yet: Gameplay's six, #510, fill the screen
    /// without scrolling): the row window's test model.
    static NINE: [Row; 9] = [MUSIC, MUSIC, MUSIC, MUSIC, MUSIC, MUSIC, MUSIC, MUSIC, MUSIC];

    /// Six rows fit between the first row (y 130) and the description line (y 308): the sixth's
    /// box ends at 300, a seventh's would at 330.
    #[test]
    fn six_rows_fit_above_the_description() {
        let bottom = |k: usize| LABEL_AT.y + k as f32 * PITCH + LABEL_SIZE.y;
        assert!(bottom(SHOWN - 1) <= ABOUT_TOP && bottom(SHOWN) > ABOUT_TOP);
    }

    /// The repeat of a held direction (the menu's timer, 507-code-answers.md answer 1): at the
    /// console's 30 frames a second, a step at the press, then 8, 7, 6, 6, 5, 4, 3, 3 frames and 2
    /// for good, so a 0-to-1 slider sweep (20 steps) takes the press and 64 frames, 2.135 s.
    #[test]
    fn a_held_direction_repeats_on_the_menus_timer() {
        let waits: Vec<f32> = (0..10).map(repeat_wait).collect();
        assert_eq!(waits, [0.25, 0.225, 0.2, 0.175, 0.15, 0.125, 0.1, 0.075, 0.05, 0.05]);
        let dt = 1001.0 / 30000.0;
        let (mut timer, mut steps) = (StepTimer::default(), vec![]);
        for f in 0..80 {
            if step_timer(&mut timer, 1, 0, dt) == Some(Dir::Right) {
                steps.push(f);
            }
        }
        let gaps: Vec<i32> = steps.windows(2).map(|w| w[1] - w[0]).collect();
        assert_eq!(gaps[..11], [8, 7, 6, 6, 5, 4, 3, 3, 2, 2, 2], "{steps:?}");
        assert_eq!(steps[19] - steps[0], 64);
        // a tap is one step, and letting go sets the timer back: the next press steps at once
        let mut timer = StepTimer::default();
        assert_eq!(step_timer(&mut timer, 0, -1, dt), Some(Dir::Up));
        assert_eq!(step_timer(&mut timer, 0, 0, dt), None);
        assert_eq!(timer, StepTimer::default());
        assert_eq!(step_timer(&mut timer, 0, 1, dt), Some(Dir::Down));
        // a direction changed with nothing let go between keeps the pace; both at once give none
        assert_eq!(step_timer(&mut timer, 1, 0, dt), None);
        assert_eq!(step_timer(&mut timer, 1, 1, 1.0), None);
        assert_eq!(timer.steps, 2);
    }

    /// Up and Down go round the rows (take01's wraps), and a tab with more rows than fit shows the
    /// selected one, a row at a time past an edge, the other end after a wrap.
    #[test]
    fn the_selection_wraps_and_the_rows_scroll() {
        assert_eq!((wrap(0, 2, false), wrap(1, 2, true), wrap(0, 1, true)), (1, 0, 0));
        let n = NINE.len();
        let (mut row, mut top) = (0, 0);
        let mut tops = vec![];
        for _ in 0..n {
            row = wrap(row, n, true);
            top = scrolled(top, row, n);
            assert!(row >= top && row < top + SHOWN, "{row} {top}");
            tops.push(top);
        }
        assert_eq!(tops, [0, 0, 0, 0, 0, 1, 2, 3, 0]);
        // up from the first: the last, and the last window
        row = wrap(0, n, false);
        assert_eq!((row, scrolled(0, row, n)), (8, 3));
        // a tab that fits never scrolls
        assert_eq!(scrolled(0, 1, 2), 0);
    }

    /// The slider's steps (0x109e20): 0.05 within 0-1, nothing at the ends, and on the twentieths
    /// exactly (what the settings file writes), also from a value that is between two of them (a
    /// hand-edited file's 0.33 steps to 0.35 or 0.30, not to 0.38000003: #510's tester).
    #[test]
    fn the_slider_steps_by_twentieths_and_stops_at_its_ends() {
        assert_eq!(slider_step(1.0, 1), None);
        assert_eq!(slider_step(0.0, -1), None);
        assert_eq!(slider_step(1.0, -1), Some(0.95));
        assert_eq!(slider_step(0.6, 1), Some(13.0 / 20.0));
        assert_eq!(format!("{}", slider_step(0.6, 1).unwrap_or(0.0)), "0.65");
        let mut v = 0.0;
        for _ in 0..20 {
            v = slider_step(v, 1).unwrap_or(v);
        }
        assert_eq!(v, 1.0);
        // between two twentieths it goes to the next one that way, onto the grid exactly
        assert_eq!((slider_step(0.33, 1), slider_step(0.33, -1)), (Some(0.35), Some(0.3)));
        assert_eq!(format!("{} {}", slider_step(0.33, 1).unwrap_or(0.0), slider_step(0.33, -1).unwrap_or(0.0)), "0.35 0.3");
        assert_eq!((slider_step(0.0004, 1), slider_step(0.0004, -1), slider_step(0.9996, 1), slider_step(0.9996, -1)),
                   (Some(0.05), Some(0.0), Some(1.0), Some(0.95)));
        // a value a hair off a twentieth (a sum of 0.05s, a file's 0.6500001) is on it
        assert_eq!((slider_step(0.650_000_1, 1), slider_step(0.650_000_1, -1)), (Some(0.7), Some(0.6)));
        // every step lands on a twentieth, whatever it starts from
        for k in 0..=100 {
            let v = k as f32 / 100.0;
            for dir in [-1, 1] {
                if let Some(to) = slider_step(v, dir) {
                    assert_eq!(to, (to * 20.0).round() / 20.0, "{v} {dir}");
                    assert!(if dir > 0 { to > v } else { to < v }, "{v} {dir} -> {to}");
                }
            }
        }
    }

    /// The lit segments (0x109ce0, take02's counts): none at 0, one at 0.05, ten at 0.5 (a sum of
    /// ten steps too), twenty at 1.
    #[test]
    fn segments_light_as_take02_counts() {
        assert_eq!((lit(0.0), lit(0.05), lit(0.5), lit(1.0)), (0, 1, 10, 20));
        assert_eq!(lit((0..10).map(|_| STEP).sum()), 10);
        assert_eq!(lit(0.31), 7);
        // the game's 180-unit box: 5.2-unit segments 9.2 apart, the last ending at 480
        assert!((segment_width(180.0) - 5.2).abs() < 1e-5);
        let last = CONTROL_X + (SEGMENTS - 1) as f32 * (segment_width(180.0) + SEGMENT_GAP) + segment_width(180.0);
        assert!((last - 480.0).abs() < 1e-3, "{last}");
    }

    /// The slider's blocks over the panel as the Xbox blends them (PANEL): the peak is the first
    /// colours, the troughs (half a second on) come to take02's within a few levels (the lit at
    /// 16.53 s: 95 119 153; the unlit near its trough at 17.6: 64 81 111), and a row not selected
    /// stands in the first colours whatever the bar's clock.
    #[test]
    fn the_slider_dims_at_its_trough_as_take02() {
        let mut trough = Pulse::START;
        trough.step(0.5);
        let near = |a: [u8; 3], b: [u8; 3]| a.iter().zip(b).all(|(&x, y)| (x as i32 - y as i32).abs() <= 4);
        assert_eq!(over_panel(LIT, true, &Pulse::START, 0), [140, 140, 180]);
        assert_eq!(over_panel(UNLIT, true, &Pulse::START, 0), [60, 60, 80]);
        assert_eq!(over_panel(LIT, true, &trough, 0), [91, 120, 156]);
        assert!(near(over_panel(LIT, true, &trough, 0), [95, 119, 153]));
        assert_eq!(over_panel(UNLIT, true, &trough, 0), [64, 82, 111]);
        assert!(near(over_panel(UNLIT, true, &trough, 0), [64, 81, 111]));
        assert_eq!(over_panel(LIT, false, &trough, 0), [140, 140, 180]);
    }

    /// The panel under a slider is by its place on the screen (`PANEL`, #508): the first two slots are
    /// take02's two rows (21 68 114 and 15 57 107), the panel is darker in green with each slot down
    /// the page, so a lit segment at its trough comes out darker down the page too (the same blend
    /// over each slot's panel: 91 120 156 on the first, 88 113 151 on the second, 86 101 145 on the
    /// fourth, where one colour would have given the fourth the first's 120), and a slot past the
    /// last shown takes the last.
    #[test]
    fn the_panel_under_a_slider_is_by_its_slot() {
        assert_eq!((PANEL[0], PANEL[1]), ([21, 68, 114], [15, 57, 107]));
        assert!(PANEL.windows(2).all(|w| w[1][1] < w[0][1]), "{PANEL:?}");
        let mut trough = Pulse::START;
        trough.step(0.5);
        assert_eq!(over_panel(LIT, true, &trough, 0), [91, 120, 156]);
        assert_eq!(over_panel(LIT, true, &trough, 1), [88, 113, 151]);
        assert_eq!(over_panel(LIT, true, &trough, 3), [86, 101, 145]);
        assert_eq!(over_panel(LIT, true, &trough, SHOWN + 3), over_panel(LIT, true, &trough, SHOWN - 1));
        // the first colours are opaque: the panel doesn't show in a row that isn't selected
        assert_eq!(over_panel(LIT, false, &trough, 3), [140, 140, 180]);
    }

    /// The mouse on a slider (the spec's rule): the segment under the cursor and the ones before it.
    #[test]
    fn a_click_lights_the_segment_under_the_cursor() {
        assert_eq!(slider_at(299.0), 0.0);
        assert_eq!(slider_at(300.0), 0.05);
        assert_eq!(slider_at(307.0), 0.05);
        assert_eq!(slider_at(309.5), 0.1);
        assert_eq!(slider_at(479.9), 1.0);
        assert_eq!(slider_at(600.0), 1.0);
    }

    /// A spinner goes round its choices both ways (take03: four RIGHTs from DEFAULT come back to
    /// it; LEFT from the first is the last).
    #[test]
    fn spinners_wrap_both_ways() {
        assert_eq!((spin(0, 2, -1), spin(1, 2, 1), spin(3, 4, 1), spin(0, 4, -1), spin(0, 0, 1)), (1, 0, 0, 3, 0));
    }

    /// What the mouse is on: the rows' parts at the data's boxes, the tabs, the legends.
    #[test]
    fn the_mouse_hits_the_data_boxes() {
        static TAB: [Row; 2] = [AIMING, MUSIC];
        let l = Layout { tabs: vec![(0, 80.0, 50.0), (2, 150.0, 80.0)], top: 0, rows: &TAB,
                         legends: vec![(Legend::Select, Vec2::new(86.0, 410.0), Vec2::new(140.0, 20.0)), (Legend::Reset, Vec2::new(400.0, 410.0), Vec2::new(160.0, 20.0))] };
        let at = |x: f32, y: f32| hit(Vec2::new(x, y), &l);
        assert_eq!(at(100.0, 110.0), Some(Hit::Tab(0)));
        assert_eq!(at(160.0, 101.0), Some(Hit::Tab(2)));
        assert_eq!(at(140.0, 110.0), None);
        assert_eq!(at(200.0, 140.0), Some(Hit::Row(0, Part::Label)));
        assert_eq!(at(310.0, 140.0), Some(Hit::Row(0, Part::Back)));
        assert_eq!(at(390.0, 140.0), Some(Hit::Row(0, Part::Value)));
        assert_eq!(at(470.0, 149.0), Some(Hit::Row(0, Part::On)));
        assert_eq!(at(350.0, 170.0), Some(Hit::Row(1, Part::Bar(350.0))));
        assert_eq!(at(350.0, 155.0), None);
        assert_eq!(at(350.0, 200.0), None);
        assert_eq!(at(100.0, 415.0), Some(Hit::Legend(Legend::Select)));
        assert_eq!(at(500.0, 429.0), Some(Hit::Legend(Legend::Reset)));
    }

    /// The rows read and write their settings; X puts the open tab's back to their defaults and
    /// leaves the others.
    #[test]
    fn rows_read_and_write_their_settings() {
        let mut s = Settings::default();
        let (Control::Slider { get, set, show }, Control::Spinner { get: aim, set: set_aim, choices }) = (MUSIC.control, AIMING.control) else {
            panic!("Music Volume is a slider and AIMING a spinner");
        };
        set(&mut s, 0.55);
        set_aim(&mut s, 1);
        assert_eq!((s.music, s.profile.aim_invert, get(&s), aim(&s), show(get(&s)), choices.len()), (0.55, true, 0.55, 1, "55%".to_string(), 2));
        let defaults = Settings::default();
        let mut next = s.clone();
        for row in TABS[0].rows {
            if let Control::Slider { get, set, .. } = row.control {
                set(&mut next, get(&defaults));
            }
        }
        assert_eq!((next.music, next.profile.aim_invert), (1.0, true));
    }

    /// The Audio tab's four rows are Master, Sound FX, Music and Speech Volume, each a slider on its
    /// own setting and no other (#508): moving one leaves the other three where they were, and each
    /// shows as a percentage.
    #[test]
    fn the_audio_tab_has_a_slider_for_each_volume() {
        let rows = TABS[0].rows;
        assert_eq!(rows.len(), 4);
        for (i, row) in rows.iter().enumerate() {
            let Control::Slider { get, set, show } = row.control else { panic!("row {i} of Audio isn't a slider") };
            let mut s = Settings::default();
            set(&mut s, 0.35);
            let mut moved = [s.master, s.sound_effects, s.music, s.speech].map(|v| v == 0.35);
            assert_eq!(moved.iter().filter(|m| **m).count(), 1, "row {i} moves one setting");
            assert_eq!((get(&s), show(get(&s))), (0.35, "35%".to_string()));
            moved.rotate_left(i);
            assert!(moved[0], "row {i} is the {i}th of master, sound_effects, music, speech");
        }
    }

    /// The Gameplay tab's six rows (#510): the game's AIMING and Look Sensitivity, the demo's Mouse
    /// Sensitivity, First-Person View, HUD and Help Line, in that order and each on its own setting
    /// and no other; six fill the screen without scrolling, and Subtitles has no row yet.
    #[test]
    fn the_gameplay_tab_has_six_rows_each_on_its_setting() {
        let rows = TABS[2].rows;
        assert_eq!((TABS[2].name, rows.len()), ("GAMEPLAY", SHOWN));
        assert_eq!((AIMING.label, LOOK_SENSITIVITY.label), (Say::Game(0x046F_C94B), Say::Game(0xF4CA_164E)));
        let base = Settings::default();
        let changed = |s: &Settings| {
            [s.profile.aim_invert != base.profile.aim_invert, s.profile.look_sensitivity != base.profile.look_sensitivity, s.mouse_sensitivity != base.mouse_sensitivity,
             s.first_person != base.first_person, s.hud != base.hud, s.help_line != base.help_line, s.subtitles != base.subtitles]
        };
        for (i, row) in rows.iter().enumerate() {
            let mut s = base.clone();
            match row.control {
                Control::Slider { set, .. } => set(&mut s, 0.25),
                Control::Spinner { get, set, choices } => set(&mut s, spin(get(&base), choices.len(), 1)),
                Control::Video(_) => panic!("the Gameplay tab has no Video row"),
                Control::Folder => panic!("the Gameplay tab has no Game Folder row"),
                Control::Profiles => panic!("the Gameplay tab has no PROFILE OPTIONS row"),
            }
            let mut want = [false; 7];
            want[i] = true;
            assert_eq!(changed(&s), want, "row {i} moves its own setting and the other six stay");
        }
    }

    /// Mouse Sensitivity's slider goes through `MOUSE_STEPS`: x0.1 at its left end, x1 (today's feel,
    /// the setting's default) in the middle with ten segments lit, x10 at its right; every step a fifth
    /// to a third more than the one before; a value from a settings file that is no step stands
    /// between its neighbours by ratio, shows as itself, is kept until the slider moves and steps to
    /// the step next that way (x1.05 to x1.2 or to x1, x0.05 up to x0.1); a step either way goes to
    /// the neighbour and the ends hold.
    #[test]
    fn the_mouse_slider_goes_through_the_steps_by_ratio() {
        assert_eq!((mouse_factor(0.0), mouse_factor(0.5), mouse_factor(1.0)), (0.1, 1.0, 10.0));
        assert_eq!(MOUSE_STEPS.len(), SEGMENTS + 1);
        assert_eq!(lit(mouse_position(Settings::default().mouse_sensitivity)), 10);
        for (i, &f) in MOUSE_STEPS.iter().enumerate() {
            assert_eq!((mouse_position(f), mouse_factor(i as f32 / 20.0)), (i as f32 / 20.0, f), "step {i}");
            if i > 0 {
                let ratio = f / MOUSE_STEPS[i - 1];
                assert!((1.19..1.34).contains(&ratio), "step {i}: {ratio}");
            }
        }
        // the file's range (0.05 to 10): a factor that is a step has its place, one between two steps
        // a place between theirs (a fifth of the way from x1 to x1.2 for x1.05, three quarters for
        // x1.15), x0.05 a little off the left end
        let places = [0.05, 0.1, 1.05, 1.15, 10.0].map(mouse_position);
        assert_eq!((places[1], places[4]), (0.0, 1.0));
        assert!(places[0] < 0.0 && (places[0] + 0.19).abs() < 0.005, "{}", places[0]);
        assert!((places[2] - (10.0 + 0.2676) / 20.0).abs() < 1e-3 && (places[3] - (10.0 + 0.7666) / 20.0).abs() < 1e-3, "{places:?}");
        // and the factor comes back from the place (the number beside the slider)
        for f in [0.05, 0.07, 0.11, 0.9, 1.05, 1.15, 3.3, 9.9] {
            assert!((mouse_factor(mouse_position(f)) / f - 1.0).abs() < 1e-4, "x{f}");
        }
        // a place a hair off a step is the step (a click's, a step's)
        assert_eq!((mouse_factor(0.550_000_1), mouse_factor(0.499_999_9), mouse_factor(1.0), mouse_factor(0.0)), (1.2, 1.0, 10.0, 0.1));
        let Control::Slider { get, set, show } = MOUSE_SENSITIVITY.control else { panic!("Mouse Sensitivity is a slider") };
        let mut s = Settings::default();
        assert_eq!(show(get(&s)), "x1");
        let mut seen = vec![];
        while let Some(v) = slider_step(get(&s), 1) {
            set(&mut s, v);
            seen.push(s.mouse_sensitivity);
        }
        assert_eq!((&seen[..2], seen.len(), s.mouse_sensitivity, show(get(&s))), (&[1.2, 1.5][..], 10, 10.0, "x10".to_string()));
        while let Some(v) = slider_step(get(&s), -1) {
            set(&mut s, v);
        }
        assert_eq!((s.mouse_sensitivity, show(get(&s))), (0.1, "x0.1".to_string()));
        // a file's x1.05 shows as x1.05 and steps to the table's step next that way, x1.2 or x1; x1.15 to
        // x1.2 or x1; x0.05 (under the table) up to x0.1 and not down; each lands on the table exactly
        let from = |factor: f32, dir: i32| {
            let mut s = Settings { mouse_sensitivity: factor, ..Settings::default() };
            let shown = show(get(&s));
            let to = slider_step(get(&s), dir).map(|v| { set(&mut s, v); s.mouse_sensitivity });
            (shown, to)
        };
        assert_eq!((from(1.05, 1), from(1.05, -1)), (("x1.05".to_string(), Some(1.2)), ("x1.05".to_string(), Some(1.0))));
        assert_eq!((from(1.15, 1).1, from(1.15, -1).1), (Some(1.2), Some(1.0)));
        assert_eq!((from(0.05, 1), from(0.05, -1)), (("x0.05".to_string(), Some(0.1)), ("x0.05".to_string(), None)));
        assert_eq!((from(10.0, 1).1, from(10.0, -1).1, from(1.2, 1).1, from(1.2, -1).1), (None, Some(8.0), Some(1.5), Some(1.0)));
        // the bar for a factor between two steps lights up to the one above it, as any value between two twentieths does
        assert_eq!((lit(get(&Settings { mouse_sensitivity: 1.05, ..Settings::default() })), lit(mouse_position(1.0)), lit(mouse_position(1.2))), (11, 10, 11));
    }

    /// Look Sensitivity's number is the pad's look factor (value + 0.5, FUN_001e7a40): x0.5 at the left
    /// end, x1 at the game's default of 0.5, x1.5 at the right; the mouse's is a row of its own.
    #[test]
    fn look_sensitivity_shows_the_pads_factor() {
        let Control::Slider { get, set, show } = LOOK_SENSITIVITY.control else { panic!("Look Sensitivity is a slider") };
        let mut s = Settings::default();
        assert_eq!((get(&s), show(get(&s))), (0.5, "x1".to_string()));
        let shown: Vec<String> = [0.0, 0.25, 0.55, 1.0].into_iter().map(|v| { set(&mut s, v); show(get(&s)) }).collect();
        assert_eq!(shown, ["x0.5", "x0.75", "x1.05", "x1.5"]);
        assert_eq!((s.profile.look_sensitivity, s.mouse_sensitivity), (1.0, 1.0));
    }

    /// A factor shows to two decimals at most, the zeros at the end dropped ("x1", not "x1.00"), and
    /// every word either sensitivity slider can show (the mouse's twenty-one steps, the pad's, and a
    /// value of a settings file between its steps) ends inside the panel: its dark inside ends at
    /// about 537 (measured on a capture: "x0.125", 54 wide, ran over it onto the frame).
    #[test]
    fn a_factor_shows_without_its_trailing_zeros() {
        assert_eq!([0.1, 0.12, 0.5, 1.0, 1.2, 1.05, 10.0, 0.833].map(factor_text), ["x0.1", "x0.12", "x0.5", "x1", "x1.2", "x1.05", "x10", "x0.83"]);
        let inside = 537.0 - VALUE_AT.x;
        let words = (0..=SEGMENTS).flat_map(|i| {
            let v = i as f32 / SEGMENTS as f32;
            [factor_text(mouse_factor(v)), factor_text(pad_look_factor(v))]
        }).chain([factor_text(pad_look_factor(0.333))]);
        for word in words {
            assert!(fonts::BODY14.measure(&word) <= inside, "{word}: {}", fonts::BODY14.measure(&word));
        }
    }

    /// The toggles' spinners list ON then OFF, as the game's Controller Vibration spinner does, so a
    /// switch that is on is the first word; each defaults as its setting does (First-Person View and
    /// Help Line off, HUD on), a step flips it and the second step flips it back, and each has a
    /// description for each word.
    #[test]
    fn the_toggles_are_on_off_spinners() {
        assert_eq!((ON_OFF[0], ON_OFF[1], on_off(true), on_off(false)), (Say::Game(0xFD00_984F), Say::Game(0xE064_FD71), 0, 1));
        let defaults = Settings::default();
        let toggles: [(Row, bool, fn(&Settings) -> bool); 3] = [(FIRST_PERSON, defaults.first_person, |s| s.first_person), (HUD, defaults.hud, |s| s.hud),
                                                                (HELP_LINE, defaults.help_line, |s| s.help_line)];
        for (row, was, flipped) in toggles {
            let Control::Spinner { choices, get, set } = row.control else { panic!("a toggle is a spinner") };
            assert_eq!((choices, get(&defaults) == 0, row.about.len()), (ON_OFF, was, 2));
            let mut s = defaults.clone();
            let next = spin(get(&s), choices.len(), 1);
            set(&mut s, next);
            assert_eq!(flipped(&s), !was);
            let back = spin(get(&s), choices.len(), -1);
            set(&mut s, back);
            assert_eq!(s, defaults);
        }
    }

    /// GAME FILES (#801, #770): Game Folder, then Check for Updates, an ON / OFF spinner on its own setting
    /// alone (ON by default, a description for each word), which the tab's X puts back ON.
    #[test]
    fn game_files_has_check_for_updates() {
        let rows = TABS[5].rows;
        assert_eq!((TABS[5].name, rows.len()), ("GAME FILES", 2));
        assert!(matches!(rows[0].control, Control::Folder));
        let Control::Spinner { choices, get, set } = rows[1].control else { panic!("Check for Updates is a spinner") };
        let defaults = Settings::default();
        assert_eq!((choices, get(&defaults), rows[1].about.len()), (ON_OFF, 0, 2));
        let mut off = defaults.clone();
        let next = spin(get(&off), choices.len(), 1);
        set(&mut off, next);
        assert_eq!(off, Settings { check_updates: false, ..defaults.clone() });
        assert_eq!(reset_tab(&off, 5), defaults);
    }

    /// PROFILE OPTIONS' page (#744): its five rows in the game's order, each on its own option of the profile
    /// and no other (and nothing of the settings' keys), its descriptions by the value (FUN_00104fd0: two
    /// for AIMING, Trigger Setup and Vibration, four for Thumbstick Setup), its X putting the five at DEFAULT's
    /// and nothing else; its page is past `TABS`' and opens on its first row.
    #[test]
    fn profile_options_has_the_games_five_rows() {
        assert_eq!(PROFILE_TAB, TABS.len());
        let rows = rows_of(PROFILE_TAB);
        let labels: Vec<Say> = rows.iter().map(|r| r.label).collect();
        assert_eq!(labels, [Say::Game(0x046F_C94B), Say::Game(0xE760_C6E6), Say::Game(0xE8E3_2532), Say::Game(0xF4CA_164E), Say::Game(0x17CB_3B5A)]);
        assert_eq!(rows.iter().map(|r| r.about.len()).collect::<Vec<_>>(), [2, 2, 4, 1, 2]);
        let base = Settings::default();
        for (i, row) in rows.iter().enumerate() {
            let mut s = base.clone();
            match row.control {
                Control::Slider { set, .. } => set(&mut s, 0.25),
                Control::Spinner { get, set, choices } => set(&mut s, spin(get(&base), choices.len(), 1)),
                Control::Video(_) => panic!("PROFILE OPTIONS has no Video row"),
                Control::Folder => panic!("PROFILE OPTIONS has no Game Folder row"),
                Control::Profiles => panic!("PROFILE OPTIONS has no PROFILE OPTIONS row"),
            }
            assert_eq!(Settings { profile: base.profile, ..s.clone() }, base, "row {i} moves the profile's options alone");
            let p = s.profile;
            let moved = [p.aim_invert, p.trigger_setup != TriggerSetup::Default, p.thumbstick_setup != ThumbstickSetup::Default, p.look_sensitivity != 0.5, !p.vibration];
            let mut want = [false; 5];
            want[i] = true;
            assert_eq!(moved, want, "row {i} moves its own option");
        }
        // Thumbstick Setup goes round its four words
        let Control::Spinner { get, set, .. } = THUMBSTICK_SETUP.control else { panic!("a spinner") };
        let mut s = base.clone();
        let seen: Vec<ThumbstickSetup> = (0..5).map(|_| { let at = spin(get(&s), 4, 1); set(&mut s, at); s.profile.thumbstick_setup }).collect();
        assert_eq!(seen, [ThumbstickSetup::Lefty, ThumbstickSetup::Legacy, ThumbstickSetup::LegacyLeft, ThumbstickSetup::Default, ThumbstickSetup::Lefty]);
        // X: the five at DEFAULT's, the rest as it was
        let changed = Settings { music: 0.3, profile: ProfileOptions { aim_invert: true, look_sensitivity: 1.0, trigger_setup: TriggerSetup::Lefty,
                                                                      thumbstick_setup: ThumbstickSetup::Legacy, vibration: false }, ..base.clone() };
        assert_eq!(reset_tab(&changed, PROFILE_TAB), Settings { music: 0.3, ..base.clone() });
        let mut clocks = Clocks::default();
        let page = open_profile(&mut clocks, 3.0);
        assert_eq!((page, clocks.pulses.len(), clocks.since), (Page { tab: PROFILE_TAB, row: 0, top: 0 }, 5, 3.0));
        assert_eq!(page.describe(), "PROFILE OPTIONS row 0");
    }

    /// X on the Gameplay tab puts its six rows at their defaults, the mouse's step included (x1 is
    /// `MOUSE_STEPS`' middle), and leaves the other tabs' where they were.
    #[test]
    fn reset_puts_the_gameplay_tab_back_and_no_other() {
        let profile = ProfileOptions { aim_invert: true, look_sensitivity: 0.8, ..ProfileOptions::default() };
        let moved = Settings { profile, mouse_sensitivity: 4.0, first_person: true, hud: false, help_line: true, music: 0.3, subtitles: true, ..Settings::default() };
        let next = reset_tab(&moved, 2);
        // the six rows are back; the other tab's Music and the hidden Subtitles stay as they were
        assert_eq!(next, Settings { music: 0.3, subtitles: true, ..Settings::default() });
        assert_eq!(next.mouse_sensitivity.to_bits(), 1.0f32.to_bits());
        // the Audio tab's reset leaves the Gameplay ones
        assert_eq!(reset_tab(&moved, 0), Settings { music: 1.0, ..moved.clone() });
    }

    /// The Video tab's six rows (#509), in the ticket's order: Window Mode, Resolution and Monitor stage the
    /// window's choices (A tries them), VSync is an ON / OFF spinner with a description for each word, Frame Cap
    /// steps its own list at once and Brightness is a slider; six fill the screen as Gameplay's do. The three
    /// that are settings each move their own and no other.
    #[test]
    fn the_video_tab_has_its_six_rows_each_on_its_setting() {
        let rows = TABS[1].rows;
        assert_eq!((TABS[1].name, rows.len()), ("VIDEO", SHOWN));
        let fields = rows.iter().map(|r| if let Control::Video(f) = r.control { Some(f) } else { None }).collect::<Vec<_>>();
        assert_eq!(fields, [Some(Field::Mode), Some(Field::Size), Some(Field::Monitor), None, Some(Field::Cap), None]);
        assert_eq!(rows.iter().map(|r| r.label).collect::<Vec<_>>(), ["Window Mode:", "Resolution:", "Monitor:", "VSync:", "Frame Cap:", "Brightness:"].map(Say::Demo));
        let base = Settings::default();
        let changed = |s: &Settings| [s.vsync != base.vsync, s.frame_cap != base.frame_cap, s.brightness != base.brightness];
        // VSync: ON first as the game's toggles list it, a step turns it off
        let Control::Spinner { choices, get, set } = VSYNC.control else { panic!("VSync is a spinner") };
        assert_eq!((choices, get(&base), VSYNC.about.len()), (ON_OFF, 0, 2));
        let mut s = base.clone();
        let next = spin(get(&s), choices.len(), 1);
        set(&mut s, next);
        assert_eq!((changed(&s), s.vsync), ([true, false, false], false));
        // Frame Cap steps by `cap_step` (a change of the setting, at once), not a spinner's list
        assert!(matches!(FRAME_CAP.control, Control::Video(Field::Cap)));
        assert!(!Field::Cap.is_tried() && Field::Mode.is_tried() && Field::Size.is_tried() && Field::Monitor.is_tried());
        let mut s = base.clone();
        s.frame_cap = video::cap_step(s.frame_cap, 1);
        assert_eq!((changed(&s), s.frame_cap), ([false, true, false], 30));
        // Brightness: a slider on its own setting
        let Control::Slider { set, .. } = BRIGHTNESS.control else { panic!("Brightness is a slider") };
        let mut s = base.clone();
        set(&mut s, 0.25);
        assert_eq!((changed(&s), s.brightness), ([false, false, true], 0.5));
    }

    /// Brightness is a slider of twenty steps from 0% to 200%, with the picture as drawn, 100%, in the middle,
    /// ten segments lit as Mouse Sensitivity's x1 is; a step is ten points; the ends hold.
    #[test]
    fn brightness_has_its_default_in_the_middle_of_a_bar_of_twenty_steps() {
        let Control::Slider { get, set, show } = BRIGHTNESS.control else { panic!("Brightness is a slider") };
        let base = Settings::default();
        assert_eq!((base.brightness, get(&base), lit(get(&base)), show(get(&base))), (1.0, 0.5, 10, "100%".to_string()));
        let mut s = base.clone();
        let mut shown = vec![];
        for _ in 0..3 {
            let v = slider_step(get(&s), 1).expect("room to the right");
            set(&mut s, v);
            shown.push(show(get(&s)));
        }
        assert_eq!(shown, ["110%", "120%", "130%"]);
        for (v, word, setting) in [(0.0, "0%", 0.0), (1.0, "200%", 2.0)] {
            set(&mut s, v);
            assert_eq!((show(get(&s)), s.brightness), (word.to_string(), setting));
        }
        assert_eq!((slider_step(0.0, -1), slider_step(1.0, 1)), (None, None), "the ends hold");
        // every step of the bar is a multiple of ten percent
        for k in 0..=20 {
            set(&mut s, k as f32 / 20.0);
            assert_eq!(show(get(&s)), format!("{}%", k * 10), "step {k}");
        }
    }

    /// X on the Video tab puts the three settings that change at once back (VSync on, Frame Cap OFF, Brightness
    /// 100%) and leaves every other, the window's three included: those are staged rows, which `reset` puts
    /// back and asks about as any change of the window.
    #[test]
    fn reset_puts_the_video_tabs_settings_back_and_no_other() {
        let moved = Settings { vsync: false, frame_cap: 90, brightness: 1.4, window_mode: WindowMode::Fullscreen, resolution: (1920, 1080), monitor: Some(1),
                               music: 0.3, hud: false, ..Settings::default() };
        let next = reset_tab(&moved, 1);
        assert_eq!(next, Settings { vsync: true, frame_cap: 0, brightness: 1.0, ..moved.clone() });
        assert_eq!(next.brightness.to_bits(), 1.0f32.to_bits());
        // the other tabs' resets leave the Video ones
        assert_eq!(reset_tab(&moved, 0), Settings { music: 1.0, ..moved.clone() });
        assert_eq!(reset_tab(&moved, 2), Settings { hud: true, ..moved.clone() });
    }

    /// A on the window rows: a choice that moves the window asks (the box) and leaves the settings, one the window shows already (AUTO for
    /// the monitor it is on, or that monitor by number) is kept at once and written into the settings with no box, nothing staged does
    /// nothing; and AUTO is a choice that can be made again after a monitor (the product owner's decision of 2026-12-07).
    #[test]
    fn a_on_a_choice_the_window_shows_already_saves_it_without_a_box() {
        let mut video = Video::new(&Settings::default(), None, false);
        video.set_monitors(vec![screen(r"\\.\DISPLAY1", (1920, 1080), 0), screen(r"\\.\DISPLAY2", (2560, 1440), 1920)]);
        let mut settings = Settings::default();
        assert_eq!(confirm(&mut video, &mut settings), Requested::Nothing, "nothing staged");
        // the Monitor row: AUTO, then the first monitor, which the window is on
        let next = video.staged_after(Field::Monitor, 1).expect("a step");
        video.stage(next);
        assert_eq!((next.monitor, video.moves(), video.differs()), (Some(0), false, true));
        assert_eq!(confirm(&mut video, &mut settings), Requested::Saved);
        assert_eq!((settings.monitor, video.asking(), video.differs()), (Some(0), false, false));
        assert_eq!(confirm(&mut video, &mut settings), Requested::Nothing, "a second A");
        // AUTO again (a step back from the first monitor): kept the same way
        let back = video.staged_after(Field::Monitor, -1).expect("a step back");
        video.stage(back);
        assert_eq!((back.monitor, video.moves(), video.differs()), (None, false, true));
        assert_eq!(confirm(&mut video, &mut settings), Requested::Saved);
        assert_eq!(settings.monitor, None);
        // the second monitor, two steps on: the window moves, the box asks, the settings wait for the answer
        for _ in 0..2 {
            let next = video.staged_after(Field::Monitor, 1).expect("a step on");
            video.stage(next);
        }
        assert_eq!((video.staged.monitor, video.moves()), (Some(1), true));
        assert_eq!(confirm(&mut video, &mut settings), Requested::Asking);
        assert_eq!((settings.monitor, video.asking()), (None, true));
        video.keep(&mut settings);
        assert_eq!(settings.monitor, Some(1));
    }

    /// A monitor for the rows' words: `name`, `w` x `h`, at 100%, two video modes.
    fn screen(name: &str, (w, h): (u32, u32), x: i32) -> video::MonitorInfo {
        let mode = |s: (u32, u32)| bevy::window::VideoMode { physical_size: UVec2::new(s.0, s.1), bit_depth: 32, refresh_rate_millihertz: 60_000 };
        video::MonitorInfo { entity: Entity::from_raw(x as u32 + 1), name: name.into(), position: IVec2::new(x, 0), size: UVec2::new(w, h), refresh: Some(60_000),
                             scale: 1.0, modes: vec![mode((1280, 720)), mode((w, h))], primary: x == 0 }
    }

    /// The words of the Video rows (`video_word`): the mode's, the size as "1280 x 720" (a borderless window's is
    /// its monitor's), the monitor by number and name without Windows' prefix, a name too long for the
    /// spinner cut with "..." so it stays between the arrows, Frame Cap's "OFF" or "60 FPS".
    #[test]
    fn the_video_rows_show_their_words_between_the_arrows() {
        let record = tab_record();
        let mut video = Video::new(&Settings::default(), None, false);
        let mut settings = Settings::default();
        video.set_monitors(vec![screen(r"\\.\DISPLAY1", (1920, 1080), 0), screen("An Unreasonably Long Monitor Name From Some Vendor", (2560, 1440), 1920)]);
        let word = |f: Field, v: &Video, s: &Settings| video_word(f, v, s, record);
        assert_eq!((word(Field::Mode, &video, &settings), word(Field::Size, &video, &settings)), ("WINDOWED".to_string(), "1280 x 720".to_string()));
        assert_eq!(word(Field::Monitor, &video, &settings), "AUTO", "the default: the monitor the window is on, not a monitor's name");
        video.staged.monitor = Some(0);
        assert_eq!(word(Field::Monitor, &video, &settings), "1: DISPLAY1");
        video.staged.monitor = None;
        assert_eq!(word(Field::Cap, &video, &settings), "OFF");
        settings.frame_cap = 144;
        assert_eq!(word(Field::Cap, &video, &settings), "144 FPS");
        video.staged = Shown { mode: WindowMode::Borderless, resolution: (1280, 720), monitor: Some(1) };
        assert_eq!((word(Field::Mode, &video, &settings), word(Field::Size, &video, &settings)), ("BORDERLESS".to_string(), "2560 x 1440".to_string()));
        let long = word(Field::Monitor, &video, &settings);
        assert!(long.ends_with("...") && long.starts_with("2: An Unre"), "{long}");
        assert!(record.measure(&long) <= CONTROL_SIZE.x - 2.0 * ARROW_SIZE, "{long} is {}", record.measure(&long));
        // a monitor the system no longer has (a file's 5): the window's own is shown, never a blank
        video.staged.monitor = Some(5);
        assert_eq!(word(Field::Monitor, &video, &settings), "1: DISPLAY1");
        assert_eq!(fit_word("short", 100.0, record), "short");
        assert_eq!(fit_word("anything at all", 0.0, record), "...");
    }

    /// The descriptions of the three window rows say what the staged choice is and, in a second line, what A
    /// does; the second line changes once the rows hold something the window doesn't show.
    #[test]
    fn the_window_rows_describe_their_choice_and_what_a_does() {
        let mut video = Video::new(&Settings::default(), None, false);
        video.set_monitors(vec![screen(r"\\.\DISPLAY2", (1920, 1080), 0)]);
        assert_eq!(video_about(Field::Mode, &video), "Play in a window of the size set below.\nA tries the choices made on these three rows, then asks whether to keep them.");
        assert!(video_about(Field::Monitor, &video).starts_with("AUTO: the monitor the window is on (DISPLAY2, 1920 x 1080)."));
        // a monitor picked, the window on it already: a choice to keep, not one to try
        video.staged.monitor = Some(0);
        assert!(video_about(Field::Monitor, &video).starts_with("The monitor the game is shown on: DISPLAY2, 1920 x 1080."));
        assert_eq!(video_about(Field::Monitor, &video).lines().nth(1), Some("Press A to keep the choice made here: the window stays as it is."));
        video.staged.monitor = None;
        video.staged.mode = WindowMode::Fullscreen;
        assert_eq!(video_about(Field::Size, &video).lines().next(), Some("One of the video modes the monitor has."));
        assert_eq!(video_about(Field::Size, &video).lines().nth(1), Some("Press A to try the choices made on Window Mode, Resolution and Monitor."));
        video.staged.mode = WindowMode::Borderless;
        assert_eq!(video_about(Field::Size, &video).lines().next(), Some("A borderless window is as big as its monitor."));
        assert_eq!(keep_message(15), "Keep these settings?\n\nThe old ones come back in 15 s.");
    }

    /// The "Keep these settings?" box's legends are clickable (#509): they are found among the message box's items
    /// by the button the OPTIONS screen's own A and B legends carry (the order of the items doesn't matter), at
    /// the box's place on the screen; a click inside one is that button's, a click beside them is nothing, and
    /// with no data there are none.
    #[test]
    fn the_keep_boxs_legends_are_found_by_their_buttons_and_clicked() {
        let item = |name: u32, kind: ItemKind, (x, y): (f32, f32)| MenuItem { kind, name, style: 0, at: Vec2::new(x, y), size: Vec2::new(60.0, 14.0), anims: vec![], entries: vec![] };
        let legend = |name: u32, button: u32, at: (f32, f32)| item(name, ItemKind::Legend { button, label: 7 }, at);
        let (a, b) = (0xAAAA_0001, 0xBBBB_0002);
        let mut menus = GameMenus::default();
        menus.menus.insert(M_OPTIONS, GameMenu { name: M_OPTIONS, at: Vec2::ZERO, size: Vec2::ZERO,
                                                items: vec![legend(I_LEGEND_A, a, (10.0, 10.0)), legend(I_LEGEND_B, b, (80.0, 10.0))] });
        // (the box lists B before A, with a text between: the buttons say which is which)
        menus.menus.insert(M_MESSAGE_BOX, GameMenu { name: M_MESSAGE_BOX, at: Vec2::new(184.0, 138.0), size: Vec2::ZERO,
                                                    items: vec![legend(1, b, (70.0, 100.0)), item(2, ItemKind::Text(3), (0.0, 0.0)), legend(3, a, (10.0, 100.0))] });
        let legends = box_legends(&menus);
        assert_eq!(legends.len(), 2);
        let at = |x: f32, y: f32| box_legend_at(&legends, endmenu::BOX_AT + Vec2::new(x, y));
        assert_eq!((at(20.0, 105.0), at(75.0, 105.0)), (Some(Legend::Select), Some(Legend::Back)));
        assert_eq!((at(70.0, 105.0), at(69.9, 105.0)), (Some(Legend::Back), Some(Legend::Select)), "A's box ends where B's begins");
        assert_eq!((at(20.0, 90.0), at(9.9, 105.0), at(130.0, 105.0), at(20.0, 114.0)), (None, None, None, None), "beside them and past their far edges");
        assert!(box_legends(&GameMenus::default()).is_empty());
    }

    /// The flight spinner resets independently of gameplay settings.
    #[test]
    fn reset_flight_layout() {
        let Control::Spinner { get, set, .. } = FLIGHT.control else { panic!() };
        let mut settings = Settings::default();
        assert_eq!(get(&settings), 0);
        set(&mut settings, 1);
        assert!(reset_tab(&settings, 2).classic_flight);
        assert!(!reset_tab(&settings, 3).classic_flight);
        let Control::Spinner { get, set, .. } = HOVER_ASSIST.control else { panic!() };
        assert_eq!(get(&settings), 0);
        set(&mut settings, 1);
        assert!(!settings.hover_assist && settings.classic_flight);
        assert!(reset_tab(&settings, 3).hover_assist);
    }

    /// All visible tabs and gaps fit within the panel's right edge.
    #[test]
    fn the_tab_strip_fits() {
        assert_eq!(shown_tabs(), [0, 1, 2, 3, 5, 6]);
        let (_, x, w) = *tab_boxes().last().unwrap();
        assert!(x + w <= 530.0, "{}", x + w);
    }

    /// The PROFILE tab (#771): the game's PROFILE OPTIONS button, its words and description from the string
    /// table, which A opens on the front end alone, Left and Right leaving it and X too.
    #[test]
    fn the_profile_tab_holds_profile_options() {
        let rows = TABS[PROFILE_LIST_TAB].rows;
        assert_eq!((TABS[PROFILE_LIST_TAB].name, rows.len()), ("PROFILE", 1));
        assert!(matches!(rows[0].control, Control::Profiles));
        assert_eq!(rows[0].about, &[Say::Game(0xFAF7_819E)]);
        let changed = Settings { music: 0.3, ..Settings::default() };
        assert_eq!(reset_tab(&changed, PROFILE_LIST_TAB), changed);
        // X is grey on that tab alone, of the tabs with rows and PROFILE OPTIONS' page
        let grey: Vec<usize> = (0..=PROFILE_TAB).filter(|&t| !rows_of(t).is_empty() && !resets(t)).collect();
        assert_eq!(grey, [PROFILE_LIST_TAB]);
    }

    /// A world the screen's input runs in (`OptionsParams`): the default settings, one made profile, no saves
    /// folder, no menu data, no window.
    fn screen_world() -> World {
        use super::super::super::mission::Console;
        use super::super::super::profiles::Profiles;
        use super::super::super::saves::{GlobalData, Saves};
        use super::super::super::settings::Env;
        let mut world = World::new();
        world.init_resource::<Settings>();
        world.insert_resource(Video::new(&Settings::default(), None, false));
        world.init_resource::<Clocks>();
        world.init_resource::<ButtonInput<MouseButton>>();
        world.init_resource::<UiScale>();
        world.init_resource::<Events<MouseWheel>>();
        world.init_resource::<Sfx>();
        world.insert_resource(Profiles::for_test(&["AAA"], Some("AAA")));
        world.insert_resource(Saves::new(&Env::of(&[("BF_CAPTURE", "c:/caps")], None)));
        world.init_resource::<GlobalData>();
        world.init_resource::<Console>();
        world.init_resource::<super::super::super::unlocks::CharacterCheat>();
        world
    }

    /// The screen's input once on page `tab`, as its hosts call it: what it did, and what the Video tab then has
    /// staged.
    fn input_once(world: &mut World, tab: usize, asked: Asked) -> (Leave, Shown) {
        use bevy::ecs::system::RunSystemOnce;
        world.run_system_once(move |mut commands: Commands, sfx: Res<Sfx>, mut p: OptionsParams| {
            let mut page = Page { tab, row: 0, top: 0 };
            let left = input(&mut commands, &mut page, &asked, &Held::default(), &sfx, &mut p, Fit::Menu, false, 0.0, 0.0);
            (left, p.video.staged)
        }).expect("input")
    }

    /// PROFILE OPTIONS' A and B (and the right mouse button on it) go back to SELECT PROFILE's list, inside
    /// OPTIONS, so what the Video tab's rows staged stays; leaving OPTIONS itself drops it (#771: the tester found
    /// the profile's page dropping it).
    #[test]
    fn the_profile_page_keeps_the_video_tabs_staged_choice() {
        let mut world = screen_world();
        let start = world.resource::<Video>().staged;
        let borderless = Shown { mode: WindowMode::Borderless, ..start };
        world.resource_mut::<Video>().stage(borderless);
        assert_eq!(input_once(&mut world, PROFILE_TAB, Asked { select: true, ..default() }), (Leave::Accept, borderless));
        assert_eq!(input_once(&mut world, PROFILE_TAB, Asked { back: true, ..default() }), (Leave::Back, borderless));
        // (the mouse isn't read under BF_BACKGROUND)
        if !super::super::super::background::on() {
            world.resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Right);
            assert_eq!(input_once(&mut world, PROFILE_TAB, Asked::default()), (Leave::Back, borderless));
            world.resource_mut::<ButtonInput<MouseButton>>().reset_all();
        }
        let video = TABS.iter().position(|t| t.name == "VIDEO").expect("a Video tab");
        assert_eq!(input_once(&mut world, video, Asked { back: true, ..default() }), (Leave::Back, start));
    }

    /// The screen opens on the first tab with rows, its first row, every clock at its start; a tab
    /// asked for by its place opens if it has rows.
    #[test]
    fn it_opens_on_the_first_tab_with_rows() {
        let mut clocks = Clocks::default();
        assert_eq!(open(&mut clocks, 2.0, None), Page { tab: 0, row: 0, top: 0 });
        assert_eq!((clocks.pulses.len(), clocks.since, clocks.arrows), (TABS[0].rows.len(), 2.0, Pulse::START));
        assert_eq!(open(&mut clocks, 3.0, Some(2)).tab, 2);
        assert_eq!(open(&mut clocks, 3.0, Some(1)).tab, 1, "VIDEO has its six rows");
        assert_eq!(open(&mut clocks, 3.0, Some(3)).tab, 3, "CONTROLS has flight");
        assert_eq!(open(&mut clocks, 3.0, Some(2)).describe(), "GAMEPLAY row 0");
    }

    /// The mouse on each host's screen (#514): the front end's 640 x 480 is centred and scaled by the UI scale
    /// (a 1280 x 960 window at 2: its middle is the screen's), the paused game's is 4:3 at the window's height,
    /// centred across (a 1920 x 1080 window: 1440 x 1080 from x 240, so k is 2.25), whatever the UI scale.
    #[test]
    fn the_cursor_is_on_the_screen_where_its_host_lays_it_out() {
        let near = |a: Vec2, b: Vec2| (a - b).length() < 1e-3;
        assert!(near(on_screen(Vec2::new(640.0, 480.0), Vec2::new(1280.0, 960.0), Fit::Menu, 2.0), Vec2::new(320.0, 240.0)));
        assert!(near(on_screen(Vec2::new(0.0, 0.0), Vec2::new(1920.0, 1080.0), Fit::Menu, 2.25), Vec2::new(-106.6667, 0.0)));
        // over the game: the screen's corner at (240, 0), 2.25 window pixels a unit
        let wide = Vec2::new(1920.0, 1080.0);
        assert!(near(on_screen(Vec2::new(240.0, 0.0), wide, Fit::Game, 1.0), Vec2::ZERO));
        assert!(near(on_screen(Vec2::new(960.0, 540.0), wide, Fit::Game, 1.0), Vec2::new(320.0, 240.0)));
        assert!(near(on_screen(Vec2::new(240.0 + 300.0 * 2.25, 130.0 * 2.25), wide, Fit::Game, 3.0), Vec2::new(300.0, 130.0)), "the UI scale isn't the game's");
        // a 4:3 window is the screen itself, scaled
        assert!(near(on_screen(Vec2::new(400.0, 300.0), Vec2::new(800.0, 600.0), Fit::Game, 1.0), Vec2::new(320.0, 240.0)));
    }

    /// A tab opens as a page of its own (FUN_000ff7b0): its repeat timer set back, so a direction
    /// held through the change steps at once on the new tab, and its echo anew.
    #[test]
    fn a_tab_opens_with_its_timer_and_echo_anew() {
        let mut clocks = Clocks { timer: StepTimer { left: 0.2, steps: 3 }, echo: Some((1.0, true)), ..Clocks::default() };
        clocks.restart(2, 4.0);
        assert_eq!((clocks.timer, clocks.echo, clocks.since, clocks.pulses.len()), (StepTimer::default(), None, 4.0, TABS[2].rows.len()));
        assert_eq!(step_timer(&mut clocks.timer, -1, 0, 1.0 / 15.0), Some(Dir::Left));
    }
}
