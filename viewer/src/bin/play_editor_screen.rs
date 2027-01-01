//! The map editor's screen (#520, part 1 of the editor UX epic #519): edit mode's tools as a
//! mouse-first screen. Demo tooling, not the game, which has no editor: the layout and the controls
//! are the demo's. The look borrows the game's front end, as the product owner asked ("panels with a
//! touch of the original game's style"): the pause menu's and message box's frame (the picture set
//! h_e78d23b5: its title bar, body and footer, game-options 767-783), the body font's small records
//! (play_fonts.rs BODY12 and BODY10), the menu styles' colours and the menu sounds at their entries'
//! volumes. Laid out in screen pixels (the product owner's choice: one unit of a font record is one
//! pixel, so the small fonts draw texel for texel), not in the game's 640 x 480 units.
//!
//!  - **The toolbar** across the top: the tool registry's tools (play_editor.rs `TOOLS`: Scenery,
//!    Objects, NPCs, Squad, Sky, Music, Level, Gallery, Select, Ground), then Invincible (F6, #618), Freeze
//!    (F7, #192), Play (F5) and Help at the right. A click opens a tool as its key does (the open one again
//!    closes it), the open one is marked; Invincible is the squad's invincibility switch
//!    (play_invincible.rs), lit while it's on, and Freeze the world's freeze (play_editor_freeze.rs), lit
//!    while the world is frozen. The two are left off the bar when the window is too narrow to keep the
//!    summary's room, Freeze first (`layout`: F6, F7 and the help's lines still work). Between the tools
//!    and the switches: what's placed on the map (play_editor.rs `Placements::summary`), or, while the
//!    pointer is over an entry, its key and what it's for.
//!  - **The browser** on the left, for the open tool: its name, a search box, how many rows match, the
//!    list and the tool's options. The rows are grouped under their categories' headings (scenery by
//!    our groups and then by level, #1024; objects by group; NPCs and the squad's types by where the
//!    type is defined; the levels, skies and banks by the level list's group; the gallery's pages by
//!    group); a click on a heading folds or opens it (a list of more than OPEN_UP_TO rows starts
//!    folded but for the pick's category). Typing in the search box keeps the rows every word typed is
//!    in (the name, a hash, the category, the detail). Each list has its own search, folds and scroll
//!    (`View`, by the tool and the list: the music menu's banks and a bank's tracks are two). The
//!    wheel over the list scrolls it, WHEEL_ROWS lines a notch; so does the scroll bar beside it (a
//!    click or a drag). Hovering a row only marks it (the product owner's choice); a click picks it:
//!    the object and scenery copies follow the pointer in the world, where a click places, and an NPC
//!    is spawned by a click in the world. For the squad, sky and music a click on a row takes it (the
//!    type into the slot, the sky shown, the music played), and with those menus or the level's open a
//!    click in the world does nothing (the product owner's choice); the level menu's row is picked,
//!    and its button loads it. The tools' options are buttons: the NPC's team, fight and follow, the
//!    copy's turn and distance, the squad's slot and emptying it, the music's banks and a bank's
//!    tracks, the level's load. With no tool open the panel shows the editor's help (play_editor.rs
//!    `help_text`); H or Help folds it away.
//!  - **Thumbnails** (#521, play_thumbs.rs): a row has a small picture at its left, the piece, object
//!    or character rendered as the tool spawns it, or an icon (an effect, a sky, music, a level, a
//!    gallery page, a predefined squad, off); a picture still being made shows its place-holder. The
//!    count line's List and Grid switch the tool's browser to a grid of bigger pictures (COLUMNS to a
//!    line, each with its name under it on up to two lines, #1024, the headings as in the list), each
//!    tool its own (kept from map to map). The grid scrolls by its lines (a notch a line), a page of
//!    it (Page Up / Down) is the tiles in view, and the pick, the clicks, the folds and the keys work
//!    as in the list. The pictures of the lines shown are asked for each frame, then those of the
//!    lines just past them; nothing else is made.
//!  - **The status bar** along the bottom: the open tool and its pick, where the pointer's ray meets
//!    the ground, and the tool's mouse and keys, or a tool's message while it shows. While the pointer
//!    is on a grid's tile, the first two give way to that row's whole name (the tile may cut it), its
//!    category and its detail (#521).
//!  - **The seam** (`ToolLists`): each tool publishes its rows, its pick, its buttons and a note while
//!    it's open in edit mode, and takes the screen's requests (a row asked for, `Ask`; a button pressed)
//!    at the top of its system, so the screen drives the tools themselves, not copies of them; what no
//!    tool took is dropped at the end of the screen's frame, but the selection's and the ground's, which
//!    take their own after `Update` (`ToolLists::drop_untaken`, #187, #194). Every
//!    key stays a shortcut: the tools read theirs as before, but for the list's Up / Down and Page Up /
//!    Down, which in edit mode move the pick in the browser's order (folded categories open as the
//!    pick comes into them) and are taken from the tools.
//!  - **The mouse**: a click, the right button and the wheel over a panel are the screen's, taken off
//!    the input before the editor and the tools read it (`ButtonInput::clear_just_pressed`, the wheel's
//!    `AccumulatedMouseScroll` zeroed), so a click on a panel never places in the world, the look
//!    starts only over the world, and the wheel over the world still turns the copy or sets the
//!    camera's speed. The gallery's picture panel (play_testgallery.rs) is a panel for the buttons
//!    too; the wheel over it is the gallery's, which turns its pages. The world's pointer holds where
//!    it last was while the cursor is over a panel (play_editor.rs `edit_input`), so the copy stays
//!    there and F5 plays from there. Under BF_BACKGROUND the screen reads no cursor at all (the
//!    window's cursor position isn't cleared there, play_background.rs), so nothing hovered leaks into
//!    a capture; the hooks below drive it.
//!  - **Typing**: a click on the search box, or `/`, gives it the keyboard: its text comes from the
//!    keyboard's events (`KeyboardInput::text`), Backspace takes a character off (the list goes back
//!    to its top as the text changes), Enter picks the first row that matches (with nothing typed it
//!    only leaves the box) and Esc leaves the box (the text stays; its x cell clears it). Meanwhile
//!    every other reader of the keys is kept from them (`hide_keys`: the frame's keys are held aside
//!    after bevy_input has read them and given back at the frame's end, so WASD, the tools' letters,
//!    Backspace twice and the rest see nothing and a held key is still held after). A click anywhere
//!    else leaves the box. Silent (the product owner's choice).
//!  - **Sounds** (sounds-common.xml, at their entries' volumes, 2D, as the game's event player plays a
//!    menu's), one an action: a click's own (the select sound h_e6b8bf54 (0.65) for a row, or an entry
//!    that opens a tool, plays or shows the help; the change sound h_1dffc5a1 (0.85) for an option and the
//!    Invincible and Freeze buttons;
//!    the error sound h_e47668bc (1.0) for a click that can't act), else the move sound h_ed2b5e99
//!    (0.75) when the pick moves (the keys) or a tool opens by its key. Closing is silent (a click on
//!    the open tool's entry, Help folding the help: a game menu's Back has none, 0x100250). Each is a
//!    voice of the menus' class (play_sound_classes.rs `SoundClass::Menu`): the Master slider alone
//!    reaches it. BF_MUTE plays none; BF_SOUND_LOG prints them, with how each one's gain was made.
//!
//! Test hooks (play_testtools.rs `read_hooks`, timed as the tools' are; edit mode only), each as the
//! click it stands for, sounds and all: BF_EDITOR_TOOL=<s>,<tool> (a click on that tool's entry if it
//! isn't open: `scenery`, `objects`, `npcs`, `squad`, `sky`, `music`, `level`, `gallery`, `select`; `none`: on
//! the open one's, which closes it; `ground` too, #194), BF_EDITOR_SEARCH=<s>,<text> (the search box's text, no keys
//! needed), BF_EDITOR_ROW=<s>,<n> (a click on the n-th row of the filtered list from 0, once the list
//! is in: a list still coming in, `ToolList::partial`, is waited for), BF_EDITOR_OPTION=<s>,<n> (the
//! n-th button), BF_EDITOR_SCROLL=<s>,<rows>, BF_EDITOR_HOVER=<s>,<x>,<y> (the screen's pointer at
//! that place of the window, in pixels from its top left; `off`: none) and BF_EDITOR_CLICK=<s>,<x>,<y>
//! (a left click there, on whatever of the screen is there), BF_EDITOR_GRID=<s>[,on|off] (a click on
//! the count line's Grid (`on`) or List (`off`), or on the other of the two; #521) and
//! BF_EDITOR_THUMBS=<s>,<folder>[,<category>] (the open tool's rows, as the search leaves them, only a
//! category's whose name has the text if one is given, rendered into the folder once the list is in:
//! `<n>_<label>.png` each and an index, play_thumbs.rs `Thumbs::dump`). BF_TOOLS_LOG prints what each
//! does.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering};

use bevy::input::keyboard::{keyboard_input_system, Key, KeyboardInput};
use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::input::{ButtonState, InputSystem};
use bevy::math::Rect;

use super::*;
use super::fonts::{Across, Record, RecordText};
use super::testmap::TestMap;
use super::testtools::{Hook, Panel, Script, Tools};
use super::thumbs::Thumb;

// ---------------------------------------------------------------------------------------------
// The seam: what the tools publish and what they're asked

/// What the screen asks of a tool's pick (`ToolList::want`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Ask {
    /// the pick moved to this row, as Up / Down move it: nothing placed or taken
    Move(usize),
    /// a click on this row: the pick there, and the tools that take a pick (the squad, the sky, the
    /// music) take it
    Click(usize),
}

impl Ask {
    /// The row asked for.
    pub(super) fn row(self) -> usize {
        match self {
            Ask::Move(i) | Ask::Click(i) => i,
        }
    }
}

/// A row of a tool's list as the browser shows it.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct ListRow {
    /// its name: an object's label, an NPC type's name, a scenery piece's (#1024: our table's, its
    /// type's hash for one without)
    pub(super) label: String,
    /// its category: a piece's group or level, an object's group, where a type is defined ("" for
    /// none: such rows come first, under no heading)
    pub(super) category: String,
    /// a short detail at the row's right (a piece's size, a type's HP)
    pub(super) detail: String,
    /// more words the search finds it by (a hash, a level's title)
    pub(super) keys: String,
    /// its picture (play_thumbs.rs, #521): the piece, object or character type rendered, an icon, or
    /// none
    pub(super) thumb: Thumb,
}

/// One of a tool's options as a button (its text names the key that does the same).
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct ToolButton {
    pub(super) text: String,
    /// lit: a toggle that's on, the slot picked
    pub(super) on: bool,
}

/// One tool's list as it publishes it, and the screen's requests to it (see the module notes).
#[derive(Default)]
pub(super) struct ToolList {
    /// which list the rows are (the music menu has two: its banks and a bank's tracks)
    source: String,
    rows: Vec<ListRow>,
    /// a number new with each publication of the rows (`STAMPS`)
    stamp: u64,
    /// the tool's pick (an index into `rows`), as of this frame
    pub(super) pick: Option<usize>,
    pub(super) buttons: Vec<ToolButton>,
    /// a line or two about the tool's state ("now: sdm_e10", "loading e34...")
    pub(super) note: String,
    /// the rows are still coming in (the sky's and the music's lists grow as the levels' skies and
    /// banks are listed): a row a hook asks for waits for the rest (BF_EDITOR_ROW)
    pub(super) partial: bool,
    /// the tool reads the list's keys itself (Up / Down, Page Up / Down): the screen leaves them to
    /// it (the selection's, #187, whose arrows move the thing selected)
    pub(super) own_keys: bool,
    /// the status bar's name for the list and its hints, where they aren't the tool's own (the Sky
    /// tool's fog view, #699: "Fog" and its keys); dropped when another list is published in its place
    /// (`rows_of`, `rows_anew`)
    pub(super) status: Option<(String, String)>,
    /// the row asked for, and the button pressed: the tool takes them (`take`)
    want: Option<Ask>,
    press: Option<usize>,
}

/// The rows' publication numbers: one counter for every list, so a list made anew (a new map's)
/// never reads as one already seen.
static STAMPS: AtomicU64 = AtomicU64::new(1);

impl ToolList {
    /// Publishes the rows `make` makes if they're another list than the last (`source`) or another
    /// count (`n`): a list is made once and only grows (a scan coming in).
    pub(super) fn rows_of(&mut self, source: &str, n: usize, make: impl FnOnce() -> Vec<ListRow>) {
        if self.source != source || self.rows.len() != n || self.stamp == 0 {
            if self.source != source {
                self.status = None;
            }
            self.rows = make();
            self.source = source.to_string();
            self.stamp = STAMPS.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Publishes `rows` as list `source` whatever it was: a list whose rows change in place (the map
    /// editor's selection's, #187: a thing moved, deleted or put back). The view keeps its search,
    /// folds and scroll (`View::refresh`).
    pub(super) fn rows_anew(&mut self, source: &str, rows: Vec<ListRow>) {
        if self.source != source {
            self.status = None;
        }
        self.rows = rows;
        self.source = source.to_string();
        self.stamp = STAMPS.fetch_add(1, Ordering::Relaxed);
    }

    /// The screen's requests, taken: the row asked for and the button pressed.
    pub(super) fn take(&mut self) -> (Option<Ask>, Option<usize>) {
        (self.want.take(), self.press.take())
    }

    /// The screen's requests set as a click on row `want` or a press of button `press` sets them, for
    /// the tests (play_editor_select.rs `a_press_reaches_the_selection`).
    #[cfg(test)]
    pub(super) fn ask(&mut self, want: Option<Ask>, press: Option<usize>) {
        (self.want, self.press) = (want, press);
    }

    /// The tool's options and note this frame.
    pub(super) fn show(&mut self, buttons: Vec<ToolButton>, note: String) {
        if self.buttons != buttons {
            self.buttons = buttons;
        }
        if self.note != note {
            self.note = note;
        }
    }
}

/// Every tool's list (`ToolList`), by its panel. A map's: `start_map` empties it.
#[derive(Resource, Default)]
pub(super) struct ToolLists(HashMap<Panel, ToolList>);

impl ToolLists {
    /// A tool's list.
    pub(super) fn of(&mut self, panel: Panel) -> &mut ToolList {
        self.0.entry(panel).or_default()
    }

    /// The requests no tool took this frame dropped, at the end of the screen's frame (`screen_view`; a
    /// tool that couldn't take them): all but the selection's (#187), the ground's (#194), the
    /// lights' (#189) and the map lighting's (#704), which take their own later in the frame, after
    /// `Update` (play_editor_select.rs `SelectUpdate`, `panel_ops`; play_editor_ground.rs `GroundUpdate`;
    /// play_editor_lights.rs `LightsUpdate`; play_editor_lighting.rs `LightingUpdate`). Dropped here too,
    /// the selection's row clicks and button presses never reached it (#187's tester).
    pub(super) fn drop_untaken(&mut self) {
        for (panel, list) in self.0.iter_mut() {
            if !matches!(panel, Panel::Select | Panel::Ground | Panel::Lights | Panel::Lighting) {
                (list.want, list.press) = (None, None);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Constants: the layout, the look, the sounds

/// The screen's stacking order: over the gallery's picture panel (30) and the game's menus (20-25),
/// under the mission's console (200) and the loading cover (1000). The demo's.
pub(super) const SCREEN_Z: i32 = 32;
/// The room between the window's edges and the panels, and inside a panel round what it holds (px;
/// the demo's).
const MARGIN: f32 = 8.0;
const PAD: f32 = 8.0;
/// The toolbar's height (px): a BODY12 row (20) with 5 above and below; the room each side of an
/// entry's word (the demo's).
pub(super) const TOOLBAR_H: f32 = 30.0;
/// The room each side of an entry's word (px) where the window has it (the demo's): 8 since #189, 10
/// before. #189's lights, the eleventh tool, took 59 px of the bar, which at 1280 x 720 left the
/// middle 236 px with both switches on it, so Freeze (#192) gave way there; 2 px less a side on the
/// 15 entries and the middle's two gaps gives back 64, so the middle has 300 px at 1280 with every entry
/// on the bar (295 before #189), the right group's tips fit it, and the switches show from about the
/// widths they did (Invincible from 1,150 px, Freeze from 1,240).
const ENTRY_PAD: f32 = 8.0;
/// The least room each side of an entry's word (px), where the window is too narrow for ENTRY_PAD
/// (the 640 px minimum with the registry's eleven tools, #189's lights the eleventh: 3 px; with ten, 5;
/// with nine, 7; the demo's: 4 until #189, whose entry made the bar at 640 px 16 px too wide at 4).
const MIN_ENTRY_PAD: f32 = 3.0;
/// The room the toolbar's middle keeps (px) before the switches are left off the bar (#618, #192):
/// the placed-things summary "0 placed: 0 scenery, 0 objects, 0 NPCs" was 250 px in BODY12 (it leaves
/// the kinds with none out since #189, `placed_words`), and the tip of an entry wants about as much
/// (the demo's).
const MIDDLE_MIN: f32 = 260.0;
/// The bright line under the toolbar (px): the frame's footer bar h_f6eb1bbb drawn thin (the demo's).
pub(super) const LINE_H: f32 = 4.0;
/// The footer bar's texels the line is drawn from, stretched across the window: its columns 0-448
/// and rows 4-12, every one of them inked (its rows 0-1 are the footer's tab, whose ink ends at
/// texel 268, and its right end slants from texel 458 to 469: decompiled/textures/common's
/// h_f6eb1bbb read row by row), so the line's ink reaches the window's right edge.
const LINE_TEXELS: Rect = Rect { min: Vec2::new(0.0, 4.0), max: Vec2::new(448.0, 12.0) };
/// The status bar's height (px): a BODY12 row and 4 (the demo's).
const STATUS_H: f32 = 24.0;
/// The browser's body width (px): 300, so the BODY12 rows of about 280 units the analyst measured (a
/// scenery row's) fit whole. Also where the gallery's picture panel starts in edit mode
/// (play_testgallery.rs, `BROWSER_RIGHT`).
const BROWSER_W: f32 = 300.0;
/// Right of the browser, and of the room after it (px): the gallery's picture panel starts there in
/// edit mode, clear of the browser.
pub(super) const BROWSER_RIGHT: f32 = MARGIN + BROWSER_W + 2.0 * MARGIN;
/// Under the toolbar (px): the gallery's picture panel starts there in edit mode.
pub(super) const UNDER_TOOLBAR: f32 = TOOLBAR_H + LINE_H + MARGIN;
/// h_e78d23b5's bars are 512 texels wide with their ink ending at 470 (the rest clear): stretched
/// so the ink ends at the body's right edge, as the set's 280-wide bars over its 256-wide body do
/// (game-options 767-783; the texture's columns read from decompiled/textures/common).
const BAR_INK: f32 = 470.0 / 512.0;
/// The frame's title bar's height (px): the set's 32. The footer's: its 16 texels as drawn at
/// their own size (the set stretches it to 32; at the browser's height that's the demo's choice).
const TITLE_H: f32 = 32.0;
const FOOTER_H: f32 = 16.0;
/// A row's pitch (px): BODY12's line height and one (`Record::height`, 20), as the game's static
/// texts step their lines.
const ROW_H: f32 = 20.0;
/// A BODY10 line's pitch (px): its line height and one (17).
const SMALL_H: f32 = 17.0;
/// How many note lines the browser keeps room for, a tool's note wrapped at its words to them
/// (`wrap`; the demo's).
const NOTE_LINES: usize = 3;
/// The option buttons: two to a row (a button whose words don't fit half a row takes a whole one:
/// `button_cell`), this tall, this far apart (px; the demo's).
const BUTTONS_A_ROW: usize = 2;
const BUTTON_H: f32 = 20.0;
const GAP: f32 = 4.0;
/// The most option buttons a tool has (the selection's fifteen: its twelve, #187, the gun list's
/// "Give a weapon...", #629, the piece's light, #705, and a door's open or shut, #1001).
const MAX_BUTTONS: usize = 15;
/// The scroll bar's width (px; the demo's: the game's listboxes have only arrows).
const BAR_W: f32 = 6.0;
/// The shortest the scroll bar's thumb gets (px; the demo's).
const THUMB_MIN: f32 = 12.0;
/// How many lines a notch of the wheel scrolls the list (a touchpad's pixels: a line a ROW_H; see
/// `wheel_lines`). The demo's, for lists of thousands.
const WHEEL_ROWS: usize = 3;
/// A list of at most this many rows starts with every category open; a longer one (the scenery's
/// thousands of rows) with only the pick's (Reloaded's own).
const OPEN_UP_TO: usize = 300;
/// How fast the search box's caret blinks (s on, s off; the demo's).
const CARET_BLINK: f32 = 0.5;
/// The grid (#521): COLUMNS tiles to a line, each the list's width over them (92 px), its picture
/// TILE_PIC px square TILE_TOP under its top (play_thumbs.rs THUMB_PX's 128 drawn smaller) and its
/// name in BODY10 under that, on up to two lines (#1024, the product owner's request: `TileName`),
/// SMALL_H a line, TILE_H in all. Where a heading and such a tile don't fit the list (a 640 x 480
/// window with four rows of buttons) a name is one line, cut, in TILE_H_ONE (`tile_height`). A notch
/// of the wheel scrolls GRID_WHEEL lines (a touchpad's pixels a line a tile's height). Reloaded's own.
const COLUMNS: usize = 3;
const TILE_PIC: f32 = 84.0;
const TILE_TOP: f32 = 3.0;
const TILE_H_ONE: f32 = 108.0;
const TILE_H: f32 = TILE_H_ONE + SMALL_H;
const GRID_WHEEL: usize = 1;
/// The room each side of a tile's name (px, #1024): 2, where its one line had 3, so that 40 of the
/// scenery table's 736 names are still cut on two lines, against 61.
const TILE_NAME_PAD: f32 = 2.0;
/// A list row's picture (px): play_thumbs.rs SMALL_PX, at the row's left (after a category's indent),
/// its name ROW_PIC_GAP right of it.
const ROW_PIC: f32 = super::thumbs::SMALL_PX as f32;
const ROW_PIC_GAP: f32 = 4.0;
/// The count line's List and Grid (#521): each its word in BODY10 and MODE_PAD a side, against the
/// body's right (the demo's).
const MODE_PAD: f32 = 6.0;

/// The menu styles' colours (game-options' `<menu-style>`s, sRGB):
/// h_f57d9843 (the game's status line) and h_e294606c (body 12): normal 153 209 251, selected 167 217 255.
const TEXT: [u8; 4] = [153, 209, 251, 255];
const TEXT_ON: [u8; 4] = [167, 217, 255, 255];
/// h_ea5acf71's selected colour (the front end's buttons, #507's tabs): 215 236 251.
pub(super) const BRIGHT: [u8; 4] = [215, 236, 251, 255];
/// h_ffd71dbe's and h_e2f74de0's normal grey (secondary text, the tutorial tips): 155 155 155.
const GREY: [u8; 4] = [155, 155, 155, 255];
/// h_ffd71dbe's disabled colour: 100 100 100 200.
const DIM: [u8; 4] = [100, 100, 100, 200];
/// h_1a2ccbdc's fill (a highlight band): 153 209 251 at 100: the picked row's band and the open
/// tool's entry. Steady, as the game's listboxes keep their selection (their styles turn the
/// selection pulse off, h_ee827cd8 "false"; the pause menu's pulse dims a band to the hover's).
pub(super) const BAND: [u8; 4] = [153, 209, 251, 100];
/// The hovered row's band: h_1a2ccbdc's colour at two fifths of its alpha, so a hovered row never
/// reads as the picked one (the demo's own: the game has no hover).
const HOVER: [u8; 4] = [153, 209, 251, 40];
/// h_e8b4c2d6's fill (the CAMPAIGN screen's group headings' box): 100 100 160 at 160, the
/// categories' headings and the option buttons.
const HEADING: [u8; 4] = [100, 100, 160, 160];
/// A heading's and an option button's fill under the pointer: HEADING's 100 100 160 lightened to
/// 130 130 200 and made more opaque (the demo's: the game's menus have no hover).
const HEADING_HOVER: [u8; 4] = [130, 130, 200, 200];
const BUTTON_HOVER: [u8; 4] = [130, 130, 200, 220];
/// The search box's fill: play_campaign_menus.rs FIELD_BOX (the ENTER NAME field's box, 199 199 254
/// at 118) darkened for black-on-blue text to read white (the demo's: 0 0 0 at 150).
const FIELD: [u8; 4] = [0, 0, 0, 150];
/// The scroll bar's track and thumb (the demo's, in the styles' colours).
const TRACK: [u8; 4] = [100, 100, 160, 100];
const THUMB: [u8; 4] = [153, 209, 251, 180];
/// The shadow the styles draw text over (h_ed70ff4f: black, one unit down and right).
const SHADOW: Color = Color::BLACK;
/// The frame's pieces (common's textures, h_e78d23b5): the title bar, the body, the footer bar; the
/// bars' colour alpha 180 in the set, the body's 255 (drawn as the game blends them: `over`).
const BAR_TEXTURE: u32 = 0xF539_2B60;
const BODY_TEXTURE: u32 = 0xEE1E_FD50;
const FOOTER_TEXTURE: u32 = 0xF6EB_1BBB;
const BAR_ALPHA: u8 = 180;
/// The toolbar's and the status bar's strip: the frame's body texture, at this alpha as Bevy blends
/// it, in linear light (the demo's: the words read over the world, which shows through a little;
/// not made over by `over`, which would make it near opaque).
const STRIP_ALPHA: u8 = 220;

/// The menu sounds (sounds-common.xml; the entries' volumes are read from the data): the move,
/// select, change and error sounds (`menu_selection_change`, `menu_selection_made`,
/// `menu_spinner_change`, `menu_error`).
const SND_MOVE: u32 = 0xED2B_5E99;
const SND_SELECT: u32 = 0xE6B8_BF54;
const SND_CHANGE: u32 = 0x1DFF_C5A1;
const SND_ERROR: u32 = 0xE476_68BC;

/// A colour as the styles give it.
pub(super) fn rgba(c: [u8; 4]) -> Color {
    Color::srgba_u8(c[0], c[1], c[2], c[3])
}

/// The tint that draws a picture's opaque texels at colour alpha `alpha` as the game's blend draws
/// them (it blends the stored sRGB values, Bevy's UI blends in linear light): such a texel made over
/// as play_panels.rs `gamma_blend` makes a texel of that alpha over, its alpha to
/// a' = 1 - (1 - a)^2.2 (what the game's blend lets through of what's under it; play_panels.rs
/// `dark_alpha`) and its colour scaled by a / a'^(1 / 2.2) (what it adds over black). The frame's
/// bars are opaque but for their edges (h_f5392b60: 9,516 of its inked texels at 255), whose own
/// alpha `load_picture` has made over already.
fn over(alpha: u8) -> Color {
    let a = alpha as f32 / 255.0;
    if a >= 1.0 {
        return Color::WHITE;
    }
    if a <= 0.0 {
        return Color::NONE;
    }
    let a2 = 1.0 - (1.0 - a).powf(2.2);
    let k = a / a2.powf(1.0 / 2.2);
    Color::srgba(k, k, k, a2)
}

// ---------------------------------------------------------------------------------------------
// The toolbar's entries

/// A toolbar entry: a tool of the registry (by its place in `TOOLS`), Invincible, Freeze, Play or Help.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Entry {
    Tool(usize),
    /// the squad's invincibility switch (play_invincible.rs, #618), lit while it's on
    Invincible,
    /// the world's freeze (play_editor_freeze.rs, #192), lit while the world is frozen
    Freeze,
    Play,
    Help,
}

/// The toolbar's entries in order: the tools, then Invincible, Freeze, Play and Help (at the right).
fn entries() -> Vec<Entry> {
    (0..super::editor::TOOLS.len()).map(Entry::Tool).chain([Entry::Invincible, Entry::Freeze, Entry::Play, Entry::Help]).collect()
}

/// The entries the bar leaves off when it has no room for them (`layout`): the two switches, which have
/// their keys (F6, F7) and the help's lines, the freeze's first.
fn optional(e: Entry) -> bool {
    matches!(e, Entry::Invincible | Entry::Freeze)
}

/// An entry's word on the toolbar.
fn entry_word(e: Entry) -> String {
    match e {
        Entry::Tool(i) => super::testtools::title(super::editor::TOOLS[i].name),
        Entry::Invincible => "Invincible (F6)".into(),
        Entry::Freeze => "Freeze (F7)".into(),
        Entry::Play => "Play (F5)".into(),
        Entry::Help => "Help".into(),
    }
}

/// The toolbar entry (`entries()`'s order) of the tool that has menu `panel`.
fn entry_of(panel: Panel) -> Option<usize> {
    super::editor::TOOLS.iter().position(|t| t.panel == panel)
}

/// How the screen shows a panel: its name and its key's words (the browser's title, the status bar),
/// and the tool whose toolbar entry is lit for it. A registry tool's menu is that tool's; the map
/// lighting (#704, play_editor_lighting.rs) is a page of the sky tool's, opened by its button, with no
/// entry of its own (the bar has no room for a twelfth tool at 640 px, `MIN_ENTRY_PAD`): its own name,
/// with the sky tool's entry lit.
fn shown_as(panel: Panel) -> Option<(&'static str, &'static str, Panel)> {
    match panel {
        Panel::Lighting => Some((super::editor_lighting::NAME, super::editor_lighting::KEY_WORDS, super::editor_lighting::HOST)),
        p => super::editor::TOOLS.iter().find(|t| t.panel == p).map(|t| (t.name, t.key_name, t.panel)),
    }
}

/// An entry's key and what it's for: the hover's tip. The right group's (Invincible, Freeze, Play,
/// Help) fit the toolbar's middle at the 1280 px window (300 px with every entry on the bar since #189's
/// lights and `ENTRY_PAD` 8; 295 when Freeze came), so they were cut short when Freeze came (#192):
/// Invincible's "; effects still play" and Play's "from the map's start" (386 and 379 px) went for
/// shorter words.
fn entry_tip(e: Entry) -> String {
    match e {
        Entry::Tool(i) => format!("{}   {}", super::editor::TOOLS[i].key_name, super::editor::TOOLS[i].about),
        Entry::Invincible => format!("F6   the squad takes no damage (now {})", if super::invincible::on() { "on" } else { "off" }),
        Entry::Freeze => format!("F7   the world stands still (now {})", if super::editor_freeze::on() { "frozen" } else { "running" }),
        Entry::Play => "F5   play at the pointer (Shift+F5: map start)".into(),
        Entry::Help => "H   the editor's keys".into(),
    }
}

// ---------------------------------------------------------------------------------------------
// The layout and the hit test

/// A box `w` x `h` px at (x, y).
fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::new(x, y, x + w.max(0.0), y + h.max(0.0))
}

/// Whether `at` is in `r` (its right and bottom edges out, so boxes side by side don't share a line).
fn inside(r: Rect, at: Vec2) -> bool {
    at.x >= r.min.x && at.x < r.max.x && at.y >= r.min.y && at.y < r.max.y
}

/// What the browser shows: nothing, the editor's help, or a tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shown {
    Nothing,
    Help,
    Tool,
}

/// The browser's boxes (window px).
#[derive(Clone, Debug, Default, PartialEq)]
struct Browser {
    /// the title bar, the body and the footer (the frame), and all of it that shows (the bars' ink
    /// ends at the body's right edge: what's right of it is the world)
    title: Rect,
    body: Rect,
    footer: Rect,
    frame: Rect,
    /// the search box and its clear cell (a tool's only)
    search: Option<Rect>,
    clear: Option<Rect>,
    /// the count line's top
    count_y: f32,
    /// the list, how many rows it shows, and the scroll bar's track beside it
    list: Rect,
    slots: usize,
    bar: Rect,
    /// the notes' first line's top
    notes_y: f32,
    /// the option buttons
    buttons: Vec<Rect>,
    /// the count line's List and Grid (a tool's only, #521)
    mode: Option<[Rect; 2]>,
    /// the list is a grid (#521), and the boxes of its cells shown (each a heading or a tile, in
    /// `EditorScreen::shown`'s order): set by `screen_view` once it has laid the grid out
    grid: bool,
    cells: Vec<Rect>,
}

/// The screen's boxes for a window `window` px (see the constants): the toolbar and its entries, the
/// room on it between the tools and the switches (or Play, where they're left off: `middle`: what's placed, or the hovered entry's tip), the
/// status bar, and the browser when it shows (with its option buttons: see `layout`); and the
/// gallery's picture panel while it's up (its node's box as Bevy laid it out, set by `screen_view`).
#[derive(Clone, Debug, Default, PartialEq)]
struct Layout {
    window: Vec2,
    toolbar: Rect,
    entries: Vec<Rect>,
    middle: Rect,
    status: Rect,
    browser: Option<Browser>,
    pictures: Option<Rect>,
}

/// An option button's width (px) when it shares a row: the browser's inner width in BUTTONS_A_ROW,
/// less the gaps between them.
fn button_cell() -> f32 {
    (BROWSER_W - 2.0 * PAD - GAP * (BUTTONS_A_ROW - 1) as f32) / BUTTONS_A_ROW as f32
}

/// Whether a button's words need a whole row (they don't fit `button_cell` with 4 px a side).
fn wide(text: &str) -> bool {
    fonts::BODY12.measure(text) + 8.0 > button_cell()
}

/// The option buttons' places: (row, column, columns taken) in order, a `wide` one alone on its row,
/// and how many rows they take.
fn button_cells(wide: &[bool]) -> (Vec<(usize, usize, usize)>, usize) {
    let (mut cells, mut r, mut c) = (vec![], 0, 0);
    for &w in wide.iter().take(MAX_BUTTONS) {
        if w && c > 0 {
            (r, c) = (r + 1, 0);
        }
        let span = if w { BUTTONS_A_ROW } else { 1 };
        cells.push((r, c, span));
        c += span;
        if c >= BUTTONS_A_ROW {
            (r, c) = (r + 1, 0);
        }
    }
    (cells, if c > 0 { r + 1 } else { r })
}

/// The screen's layout (see Layout). The tools' entries go left to right from the margin, each its
/// word in BODY12 and `pad` a side (ENTRY_PAD, less where the bar without the two switches wouldn't fit
/// the window: down to MIN_ENTRY_PAD, so the 640 px minimum shows every tool with the registry's eleven,
/// #189's lights included); Invincible, Freeze, Play and Help end at the right margin. The switches
/// (`optional`) give way when the middle would be under `MIDDLE_MIN` with them: Freeze first (#192),
/// then Invincible, each left off as a zero-width box at the next entry's left edge, which nothing hits
/// or draws. So Invincible shows where it did before Freeze came: with the three at the right the
/// tools' bar needs over 740 px at 10 px of padding (#618's review: at the 640 px minimum its box
/// covered Level and Gallery), and the summary wants room too. `wide`: the open tool's option buttons,
/// whether each takes a whole row (`wide`).
fn layout(window: Vec2, shown: Shown, wide: &[bool]) -> Layout {
    let font = &fonts::BODY12;
    let all = entries();
    let others: Vec<f32> = all.iter().filter(|e| !optional(**e)).map(|e| font.measure(&entry_word(*e))).collect();
    let pad = ((window.x - 2.0 * MARGIN - others.iter().sum::<f32>()) / (2.0 * others.len() as f32)).clamp(MIN_ENTRY_PAD, ENTRY_PAD).floor();
    let width = |e: Entry| font.measure(&entry_word(e)) + 2.0 * pad;
    let mut boxes = vec![];
    let mut x = MARGIN;
    for e in all.iter().filter(|e| matches!(e, Entry::Tool(_))) {
        boxes.push(rect(x, 0.0, width(*e), TOOLBAR_H));
        x += width(*e);
    }
    let tools_end = x;
    let right: Vec<Entry> = all.iter().copied().filter(|e| !matches!(e, Entry::Tool(_))).collect();
    // (the room left for the middle with the entries at the right that are on the bar)
    let room = |off: &[Entry]| window.x - MARGIN - right.iter().filter(|e| !off.contains(e)).map(|e| width(*e)).sum::<f32>() - pad - (tools_end + pad);
    let off: &[Entry] = match () {
        _ if room(&[]) >= MIDDLE_MIN => &[],
        _ if room(&[Entry::Freeze]) >= MIDDLE_MIN => &[Entry::Freeze],
        _ => &[Entry::Freeze, Entry::Invincible],
    };
    let width = |e: Entry| if off.contains(&e) { 0.0 } else { width(e) };
    let mut x = window.x - MARGIN - right.iter().map(|e| width(*e)).sum::<f32>();
    let play_at = x;
    for e in right {
        boxes.push(rect(x, 0.0, width(e), TOOLBAR_H));
        x += width(e);
    }
    let middle = Rect::new(tools_end + pad, 0.0, (play_at - pad).max(tools_end + pad), TOOLBAR_H);
    let status = rect(0.0, window.y - STATUS_H, window.x, STATUS_H);
    let browser = (shown != Shown::Nothing).then(|| {
        let (x, top, bottom) = (MARGIN, UNDER_TOOLBAR, status.min.y - MARGIN);
        let bar_w = BROWSER_W / BAR_INK;
        let title = rect(x, top, bar_w, TITLE_H);
        let footer = rect(x, bottom - FOOTER_H, bar_w, FOOTER_H);
        let body = Rect::new(x, title.max.y, x + BROWSER_W, footer.min.y);
        let inner = (body.min.x + PAD, body.max.x - PAD);
        let tool = shown == Shown::Tool;
        let search = tool.then(|| rect(inner.0, body.min.y + PAD, inner.1 - inner.0, ROW_H));
        let clear = search.map(|s| rect(s.max.x - ROW_H, s.min.y, ROW_H, ROW_H));
        let count_y = search.map_or(body.min.y, |s| s.max.y + 2.0);
        let list_top = if tool { count_y + SMALL_H + 2.0 } else { body.min.y + PAD };
        // the buttons from the body's foot up, then the notes above them, then the list
        let (cells, rows) = if tool { button_cells(wide) } else { (vec![], 0) };
        let buttons_top = body.max.y - PAD - rows as f32 * (BUTTON_H + GAP) + if rows > 0 { GAP } else { 0.0 };
        let cell = button_cell();
        let boxes = cells.iter().map(|&(r, c, span)| {
            rect(inner.0 + c as f32 * (cell + GAP), buttons_top + r as f32 * (BUTTON_H + GAP), span as f32 * cell + (span - 1) as f32 * GAP, BUTTON_H)
        }).collect();
        let notes_y = buttons_top - GAP - if tool { NOTE_LINES as f32 * SMALL_H } else { 0.0 };
        let list_h = (notes_y - GAP - list_top).max(0.0);
        let slots = (list_h / ROW_H).floor() as usize;
        let list = rect(inner.0, list_top, inner.1 - inner.0 - BAR_W - 2.0, slots as f32 * ROW_H);
        let bar = rect(list.max.x + 2.0, list.min.y, BAR_W, list.height());
        let mode = tool.then(|| {
            let w = |s: &str| fonts::BODY10.measure(s) + 2.0 * MODE_PAD;
            let grid = rect(inner.1 - w("Grid"), count_y, w("Grid"), SMALL_H);
            [rect(grid.min.x - w("List"), count_y, w("List"), SMALL_H), grid]
        });
        Browser { title, body, footer, frame: Rect::new(x, title.min.y, body.max.x, footer.max.y), search, clear, count_y, list, slots, bar, notes_y,
                  buttons: boxes, mode, grid: false, cells: vec![] }
    });
    Layout { window, toolbar: rect(0.0, 0.0, window.x, TOOLBAR_H + LINE_H), entries: boxes, middle, status, browser, pictures: None }
}

/// What a point of the window is on.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Hit {
    /// a toolbar entry (`entries()`'s order)
    Entry(usize),
    /// the search box, and its clear cell
    Search,
    Clear,
    /// a slot of the list (0 the top one shown), or a cell of the grid (`Browser::cells`)
    Slot(usize),
    /// the grid's room between its cells: the wheel scrolls the list there, a click does nothing
    List,
    /// the count line's List (false) or Grid (true)
    Mode(bool),
    /// the scroll bar's track, at this height (px)
    Bar(f32),
    /// an option button
    Button(usize),
    /// elsewhere on a panel: nothing to do there, but not the world
    Panel,
    /// the gallery's picture panel: nothing to click there and not the world, but its wheel is the
    /// gallery's (its pages)
    Pictures,
}

/// What `at` (window px) is on: an entry, a part of the browser, else a panel, else the gallery's
/// picture panel, else nothing (the world).
fn hit(at: Vec2, l: &Layout) -> Option<Hit> {
    if inside(l.toolbar, at) {
        return Some(l.entries.iter().position(|r| inside(*r, at)).map_or(Hit::Panel, Hit::Entry));
    }
    if inside(l.status, at) {
        return Some(Hit::Panel);
    }
    if let Some(b) = l.browser.as_ref().filter(|b| inside(b.frame, at)) {
        return Some(hit_browser(at, b));
    }
    l.pictures.filter(|r| inside(*r, at)).map(|_| Hit::Pictures)
}

/// What `at`, in the browser's frame, is on.
fn hit_browser(at: Vec2, b: &Browser) -> Hit {
    if b.clear.is_some_and(|r| inside(r, at)) {
        return Hit::Clear;
    }
    if b.search.is_some_and(|r| inside(r, at)) {
        return Hit::Search;
    }
    if let Some(k) = b.buttons.iter().position(|r| inside(*r, at)) {
        return Hit::Button(k);
    }
    if let Some(k) = b.mode.and_then(|m| m.iter().position(|r| inside(*r, at))) {
        return Hit::Mode(k == 1);
    }
    if inside(b.bar, at) {
        return Hit::Bar(at.y);
    }
    if inside(b.list, at) {
        if b.grid {
            return b.cells.iter().position(|r| inside(*r, at)).map_or(Hit::List, Hit::Slot);
        }
        return Hit::Slot(((at.y - b.list.min.y) / ROW_H) as usize);
    }
    Hit::Panel
}

/// The list's lines the wheel scrolls this frame (`AccumulatedMouseScroll`'s `dy`, up more than 0):
/// WHEEL_ROWS a notch (a mouse wheel's line units), a line a ROW_H of a touchpad's pixels; what's
/// left of a line is kept in `rest` for the next frame. Down the list for more than 0.
fn wheel_lines(unit: MouseScrollUnit, dy: f32, rest: &mut f32) -> i32 {
    wheel_steps(unit, dy, rest, WHEEL_ROWS, ROW_H)
}

/// The lines the wheel scrolls this frame, `per_notch` a notch and a line a `pitch` of a touchpad's
/// pixels (`wheel_lines`; the grid's: GRID_WHEEL, a tile's height).
fn wheel_steps(unit: MouseScrollUnit, dy: f32, rest: &mut f32, per_notch: usize, pitch: f32) -> i32 {
    let lines = *rest - match unit {
        MouseScrollUnit::Line => dy * per_notch as f32,
        MouseScrollUnit::Pixel => dy / pitch,
    };
    let whole = lines.trunc();
    *rest = lines - whole;
    whole as i32
}

/// The count line: how many rows the list has, or, with a search under way, how many of them it
/// keeps.
fn count_line(found: usize, all: usize, searching: bool) -> String {
    let rows = if all == 1 { "row" } else { "rows" };
    if searching {
        format!("{found} of {all} {rows} {}", if found == 1 { "matches" } else { "match" })
    } else {
        format!("{all} {rows}")
    }
}

// ---------------------------------------------------------------------------------------------
// The list's order, the search and the folds

/// A line of the browser's list: a category's heading, or a tool's row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Line {
    Heading(usize),
    Row(usize),
}

/// A list's categories: their names ("" first if there is one, then the scenery's doors and gates,
/// #1001, then the others in the order their first rows come: the scenery's other groups, #1024, then
/// its levels) and each row's category (an index into them).
fn categories(rows: &[ListRow]) -> (Vec<String>, Vec<usize>) {
    let mut names: Vec<String> = vec![];
    // (by the rows' own names, so `names` can grow meanwhile)
    let mut index: HashMap<&str, usize> = HashMap::new();
    // (those listed first, whichever rows come first)
    for first in ["", super::testscenery::DOORS_CATEGORY] {
        if rows.iter().any(|r| r.category == first) {
            index.insert(first, names.len());
            names.push(first.to_string());
        }
    }
    let mut of = Vec::with_capacity(rows.len());
    for r in rows {
        let c = match index.get(r.category.as_str()) {
            Some(&c) => c,
            None => {
                names.push(r.category.clone());
                index.insert(r.category.as_str(), names.len() - 1);
                names.len() - 1
            }
        };
        of.push(c);
    }
    (names, of)
}

/// What the search finds a row by, in lower case: its name, its category, its detail and its keys.
pub(super) fn haystack(r: &ListRow) -> String {
    format!("{} {} {} {}", r.label, r.category, r.detail, r.keys).to_lowercase()
}

/// The search's words, in lower case (none: everything matches).
pub(super) fn words(search: &str) -> Vec<String> {
    search.split_whitespace().map(str::to_lowercase).collect()
}

/// Whether a row (its `haystack`) has every word.
pub(super) fn matches(hay: &str, words: &[String]) -> bool {
    words.iter().all(|w| hay.contains(w.as_str()))
}

/// The rows in the browser's order: by category (in `categories`' order), each category's rows in the
/// tool's order, only those the search's words are all in.
fn order(of: &[usize], ncats: usize, keep: impl Fn(usize) -> bool) -> Vec<usize> {
    let mut by: Vec<Vec<usize>> = vec![vec![]; ncats];
    for (i, &c) in of.iter().enumerate() {
        if keep(i) {
            by[c].push(i);
        }
    }
    by.concat()
}

/// The list's lines: each category's heading ("" has none) and, if it's open (or a search is under
/// way, which opens every category it finds rows in), its rows.
fn lines(order: &[usize], of: &[usize], names: &[String], open: impl Fn(usize) -> bool, searching: bool) -> Vec<Line> {
    let mut out = vec![];
    let mut last = None;
    for &i in order {
        let c = of[i];
        if last != Some(c) {
            last = Some(c);
            if !names[c].is_empty() {
                out.push(Line::Heading(c));
            }
        }
        if names[c].is_empty() || searching || open(c) {
            out.push(Line::Row(i));
        }
    }
    out
}

/// The row `d` rows on from `pick` in `order` (round at the ends, as the tools' keys go), or the first
/// (last, going back) if the pick isn't in it.
fn step(order: &[usize], pick: Option<usize>, d: i32) -> Option<usize> {
    let n = order.len() as i32;
    if n == 0 {
        return None;
    }
    Some(match pick.and_then(|p| order.iter().position(|&i| i == p)) {
        Some(k) => order[(k as i32 + d).rem_euclid(n) as usize],
        None if d >= 0 => order[0],
        None => order[(n - 1) as usize],
    })
}

/// Page Up / Down: the first row of the category before or after the pick's (round), or, with one
/// category, `page` rows on.
fn step_category(order: &[usize], of: &[usize], pick: Option<usize>, forward: bool, page: usize) -> Option<usize> {
    let first = *order.first()?;
    let cats: Vec<usize> = order.iter().map(|&i| of[i]).fold(vec![], |mut v, c| {
        if v.last() != Some(&c) {
            v.push(c);
        }
        v
    });
    if cats.len() < 2 {
        return step(order, pick, if forward { page.max(1) as i32 } else { -(page.max(1) as i32) });
    }
    let Some(now) = pick.filter(|p| order.contains(p)).map(|p| of[p]) else { return Some(first) };
    let k = cats.iter().position(|&c| c == now).unwrap_or(0) as i32;
    let to = cats[(k + if forward { 1 } else { -1 }).rem_euclid(cats.len() as i32) as usize];
    order.iter().copied().find(|&i| of[i] == to)
}

/// The rows Page Up / Down move the pick by in a list of one category (`step_category`): the list's
/// lines, and in a grid the tiles that fit its box, whole lines of COLUMNS (#1024: by the tiles'
/// height).
fn page_rows(b: &Browser, grid: bool) -> usize {
    match grid {
        true => ((b.list.height() / tile_height(b.list.height())) as usize).max(1) * COLUMNS,
        false => b.slots,
    }
}

/// The first line to show so line `at` is in a window of `slots` lines of `n`, moved as little as it
/// takes from `top` (the game's listbox: its window scrolls only when the cursor is pushed past its
/// edge, 0x102e60).
fn keep_in_view(top: usize, at: usize, slots: usize, n: usize) -> usize {
    top.max((at + 1).saturating_sub(slots)).min(at).min(n.saturating_sub(slots))
}

/// A line of the grid (#521): a category's heading (one of the list's lines, ROW_H tall), or a line
/// of up to COLUMNS tiles (a tile tall, `tile_height`): the list's lines from `first`, `n` of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct GridLine {
    first: usize,
    n: usize,
    heading: bool,
}

impl GridLine {
    /// Its height (px), with tiles `tile` px tall.
    fn height(&self, tile: f32) -> f32 {
        if self.heading { ROW_H } else { tile }
    }
}

/// A tile's height in a list box `height` px tall (#1024): TILE_H, its name on two lines, where a
/// heading and such a tile fit it; else TILE_H_ONE, its name cut to one line, so a short window's grid
/// still shows a tile under its heading.
fn tile_height(height: f32) -> f32 {
    if ROW_H + TILE_H <= height + 0.01 { TILE_H } else { TILE_H_ONE }
}

/// The list's lines as the grid's: a heading a line of its own, a category's rows COLUMNS to a line
/// (a heading always comes between two categories' rows: `lines`).
fn grid_lines(lines: &[Line]) -> Vec<GridLine> {
    let mut out: Vec<GridLine> = vec![];
    for (k, l) in lines.iter().enumerate() {
        match l {
            Line::Heading(_) => out.push(GridLine { first: k, n: 1, heading: true }),
            Line::Row(_) => match out.last_mut() {
                Some(g) if !g.heading && g.n < COLUMNS => g.n += 1,
                _ => out.push(GridLine { first: k, n: 1, heading: false }),
            },
        }
    }
    out
}

/// How many of the grid's lines from `top` fit whole in `height` px.
fn grid_fit(grid: &[GridLine], top: usize, height: f32) -> usize {
    let tile = tile_height(height);
    let mut y = 0.0;
    let mut n = 0;
    for g in grid.iter().skip(top) {
        y += g.height(tile);
        if y > height + 0.01 {
            break;
        }
        n += 1;
    }
    n
}

/// The last the grid's first line shown can be: the first from which every line to the end fits in
/// `height` px (0 for an empty grid).
fn grid_last_top(grid: &[GridLine], height: f32) -> usize {
    let tile = tile_height(height);
    let mut y = 0.0;
    let mut top = grid.len();
    for (k, g) in grid.iter().enumerate().rev() {
        y += g.height(tile);
        if y > height + 0.01 {
            break;
        }
        top = k;
    }
    top.min(grid.len().saturating_sub(1))
}

/// The grid's line that holds the list's line `at`.
fn grid_line_of(grid: &[GridLine], at: usize) -> usize {
    grid.partition_point(|g| g.first + g.n <= at).min(grid.len().saturating_sub(1))
}

/// The grid's first line shown (as the list's line it starts with) that keeps the list's line `at` in
/// view, moved as little as it takes from `top` (a list's line), in `height` px: `keep_in_view` for
/// the grid's lines of two heights.
fn grid_keep(grid: &[GridLine], top: usize, at: usize, height: f32) -> usize {
    if grid.is_empty() {
        return 0;
    }
    let target = grid_line_of(grid, at);
    let mut g = grid_line_of(grid, top).min(target);
    while g < target && target >= g + grid_fit(grid, g, height) {
        g += 1;
    }
    grid[g.min(grid_last_top(grid, height))].first
}

/// The grid's cells from its line `top` down the list's box `list`, as many lines as fit whole: each
/// heading's box across the list and each tile's (COLUMNS to the list's width), with the list's line
/// each shows; and the list's line after the last shown.
fn grid_cells(grid: &[GridLine], lines: &[Line], top: usize, list: Rect) -> (Vec<Option<Line>>, Vec<Rect>, usize) {
    let (mut shown, mut cells) = (vec![], vec![]);
    let w = list.width() / COLUMNS as f32;
    let tile = tile_height(list.height());
    let mut y = list.min.y;
    let mut end = grid.get(top).map_or(0, |g| g.first);
    for g in grid.iter().skip(top) {
        if y + g.height(tile) > list.max.y + 0.01 {
            break;
        }
        if g.heading {
            cells.push(rect(list.min.x, y, list.width(), ROW_H));
            shown.push(lines.get(g.first).copied());
        } else {
            for j in 0..g.n {
                cells.push(rect(list.min.x + j as f32 * w, y, w, tile));
                shown.push(lines.get(g.first + j).copied());
            }
        }
        y += g.height(tile);
        end = g.first + g.n;
    }
    (shown, cells, end)
}

/// `text` cut to `width` px in `record`, with "..." where it's cut.
pub(super) fn fit(text: &str, record: &Record, width: f32) -> String {
    if record.measure(text) <= width {
        return text.to_string();
    }
    cut(text, record, width)
}

/// What's placed on the map, for the toolbar's middle `width` px wide: the summary (play_editor.rs
/// `Placements::summary`), or where it doesn't fit, its counts alone (#189's review: "12 placed: 4
/// scenery, 3 objects, 2 NPCs, 3 lights" is 314 px, and the middle 300 at 1280 x 720 with every entry on
/// the bar); `fit` cuts what still doesn't short.
fn placed_words(placements: &super::editor::Placements, width: f32) -> String {
    let all = placements.summary();
    if fonts::BODY12.measure(&all) <= width {
        return all;
    }
    placements.counts()
}

/// `text` and "..." in `width` px: as much of it as fits before them.
fn cut(text: &str, record: &Record, width: f32) -> String {
    let room = width - record.measure("...");
    let (mut x, mut out) = (0.0, String::new());
    for c in text.chars() {
        x += record.advance(c);
        if x > room {
            break;
        }
        out.push(c);
    }
    format!("{}...", out.trim_end())
}

/// A grid tile's name in BODY10 (#1024), on one line, cut with "..." where it doesn't fit, and on two
/// (`two_lines`): worked out once a name and kept (`EditorScreen::tile_names`), as the grid draws its
/// tiles every frame.
struct TileName {
    one: String,
    two: [String; 2],
}

impl TileName {
    /// `label`'s, on lines `width` px wide.
    fn new(label: &str, width: f32) -> TileName {
        TileName { one: fit(label, &fonts::BODY10, width), two: two_lines(label, &fonts::BODY10, width) }
    }
}

/// `text` on two lines of `width` px in `record` (#1024): one that fits a line stays on one (the second
/// ""); else the words that fit are the first line and the rest the second, broken at a space, the rest
/// cut with "..." where it still doesn't fit. A first word wider than a line is broken within it
/// (`word_break`).
fn two_lines(text: &str, record: &Record, width: f32) -> [String; 2] {
    if record.measure(text) <= width {
        return [text.to_string(), String::new()];
    }
    // (the last space the words before which fit a line, not the one between a number and its "m")
    let space = text.match_indices(' ').map(|(i, _)| i).take_while(|&i| record.measure(text[..i].trim_end()) <= width)
        .filter(|&i| !text[..i].trim().is_empty() && !before_unit(text, i)).last();
    let (first, rest) = match space {
        Some(i) => (&text[..i], &text[i..]),
        None => text.split_at(word_break(text, record, width)),
    };
    [first.trim_end().to_string(), fit(rest.trim_start(), record, width)]
}

/// Whether the space at byte `i` of `text` is between a number and its unit "m", as in the sizes of
/// the scenery's names ("6.4 m"), where a tile's name isn't broken (#1024).
fn before_unit(text: &str, i: usize) -> bool {
    let rest = &text[i + 1..];
    text[..i].ends_with(|c: char| c.is_ascii_digit()) && rest.starts_with('m') && !rest[1..].starts_with(char::is_alphanumeric)
}

/// Where to break a first word of `text` too wide for a line of `width` px (#1024): after the last `_`
/// or `-` that fits, where the rest then fits a line, else before the first character that doesn't fit
/// (the first line has one at least).
fn word_break(text: &str, record: &Record, width: f32) -> usize {
    let (mut full, mut mark) = (0, None);
    for (i, c) in text.char_indices() {
        let end = i + c.len_utf8();
        if full > 0 && record.measure(&text[..end]) > width {
            break;
        }
        full = end;
        if c == '_' || c == '-' {
            mark = Some(end);
        }
    }
    mark.filter(|&m| record.measure(&text[m..]) <= width).unwrap_or(full)
}

/// A line of a tool panel's notes cut to the panel's width (BODY10 in the browser's body, as
/// `wrap` lays the notes out) with "..." where it's cut: a tool whose notes are one line each (the
/// selection's, play_editor_select.rs) keeps each to its line, so a long name doesn't push the
/// last of the NOTE_LINES out.
pub(super) fn note_line(text: &str) -> String {
    fit(text, &fonts::BODY10, BROWSER_W - 2.0 * PAD)
}

/// `text`'s lines wrapped at their spaces to `width` px in `record`, at most `most` of them: a word
/// wider than the width is cut (`fit`), and a last line with more after it ends in "..." (`cut`).
fn wrap(text: &str, record: &Record, width: f32, most: usize) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for line in text.lines() {
        // (word by word: a run of spaces, or an indent, stays as it is while it's inside a line)
        let mut now: Option<String> = None;
        for word in line.split(' ') {
            now = Some(match now {
                None => word.to_string(),
                Some(n) => {
                    let with = format!("{n} {word}");
                    if n.trim().is_empty() || record.measure(with.trim_end()) <= width {
                        with
                    } else {
                        out.push(n.trim_end().to_string());
                        word.to_string()
                    }
                }
            });
        }
        out.push(now.unwrap_or_default().trim_end().to_string());
    }
    if out.len() > most {
        out.truncate(most);
        if let Some(last) = out.last_mut() {
            *last = cut(last, record, width);
        }
    }
    out.iter().map(|l| fit(l, record, width)).collect()
}

// ---------------------------------------------------------------------------------------------
// The screen's state

/// The browser's state for one of a tool's lists: its search, the categories folded against the
/// default, the first line shown, and what it worked out from the tool's last rows (refreshed when
/// they, the search or a fold change).
#[derive(Default)]
struct View {
    search: String,
    /// categories whose fold differs from the list's default (`OPEN_UP_TO`), by name
    flipped: HashSet<String>,
    top: usize,
    /// the pick last seen (a change moves the view to it)
    seen_pick: Option<usize>,
    /// what `lines` were made from: the rows' stamp, the search, the folds
    made: Option<(u64, String, usize)>,
    folds: usize,
    names: Vec<String>,
    of: Vec<usize>,
    hay: Vec<String>,
    order: Vec<usize>,
    lines: Vec<Line>,
    /// the lines as the grid's (#521)
    grid: Vec<GridLine>,
}

impl View {
    /// Whether category `c` is open (the default for a list of its size, unless flipped).
    fn open(&self, c: usize, rows: usize) -> bool {
        let default = rows <= OPEN_UP_TO;
        default != self.names.get(c).is_some_and(|n| self.flipped.contains(n))
    }

    /// Opens or folds category `c`.
    fn set_open(&mut self, c: usize, open: bool, rows: usize) {
        if self.open(c, rows) == open {
            return;
        }
        let Some(name) = self.names.get(c).cloned() else { return };
        if !self.flipped.remove(&name) {
            self.flipped.insert(name);
        }
        self.folds += 1;
    }

    /// The lines again, if the rows, the search or a fold changed.
    fn refresh(&mut self, list: &ToolList) {
        let want = (list.stamp, self.search.clone(), self.folds);
        if self.made.as_ref() == Some(&want) {
            return;
        }
        if self.made.as_ref().is_none_or(|m| m.0 != list.stamp) {
            (self.names, self.of) = categories(&list.rows);
            self.hay = list.rows.iter().map(haystack).collect();
        }
        let w = words(&self.search);
        self.order = order(&self.of, self.names.len(), |i| matches(&self.hay[i], &w));
        let n = list.rows.len();
        self.lines = lines(&self.order, &self.of, &self.names, |c| self.open(c, n), !w.is_empty());
        self.grid = grid_lines(&self.lines);
        self.made = Some(want);
    }
}

/// The views, by the tool and the list (`ToolList::source`): each list its own search, folds and
/// scroll, so the music menu's banks and a bank's tracks don't share a search (`e13` typed over the
/// banks would find none of sdm_e13's tracks).
type Views = HashMap<(Panel, String), View>;

/// The view of `panel`'s list `source`, made if it's new. A view made before the tool's list was in
/// (its source "": a search a hook typed first) is that list's.
fn view_of<'a>(views: &'a mut Views, panel: Panel, source: &str) -> &'a mut View {
    let key = (panel, source.to_string());
    if !source.is_empty() && !views.contains_key(&key) {
        if let Some(early) = views.remove(&(panel, String::new())) {
            views.insert(key.clone(), early);
        }
    }
    views.entry(key).or_default()
}

/// The list `panel` shows now (`ToolList::source`; "" before its tool has published).
fn source_of(lists: &ToolLists, panel: Panel) -> String {
    lists.0.get(&panel).map_or(String::new(), |l| l.source.clone())
}

/// The search box has the keyboard (`hide_keys`): set by the screen, read by the key gate.
#[derive(Resource, Default)]
pub(super) struct Typing(pub(super) bool);

/// The frame's keys, held aside while the search box has the keyboard (`hide_keys`, `give_back_keys`).
#[derive(Resource, Default)]
struct HeldKeys(Option<ButtonInput<KeyCode>>);

/// The screen's state (a map's: `start_map`).
#[derive(Resource, Default)]
pub(super) struct EditorScreen {
    /// each list's browser (`Views`)
    views: Views,
    /// the layout as last drawn, and the lines it showed from the top (what a click finds)
    layout: Layout,
    shown: Vec<Option<Line>>,
    /// where the screen's pointer is (window px; none: no cursor, or BF_BACKGROUND), and what's there
    pointer: Option<Vec2>,
    hover: Option<Hit>,
    /// the pointer is over a panel: the world's pointer holds where it was (play_editor.rs `edit_input`)
    pub(super) over: bool,
    /// the hooks' pointer (BF_EDITOR_HOVER), and a click there this frame (BF_EDITOR_CLICK)
    hook_pointer: Option<Vec2>,
    /// the scroll bar is being dragged (the left button held since a press on it)
    dragging: bool,
    /// what's left of a line of the wheel's scrolling (`wheel_lines`)
    wheel_rest: f32,
    /// a row the hooks asked for, waiting for the open tool's list (BF_EDITOR_ROW)
    row_wanted: Option<usize>,
    /// the panel open last frame (a tool opening by its key plays the move sound)
    last_panel: Panel,
    /// the screen acted on a click (or a hook standing for one) this frame: that action's sound is
    /// its own, so the view adds no move sound for the tool it opened or the pick it moved
    acted: bool,
    /// the sounds to play this frame
    sounds: Vec<u32>,
    /// the clock the search box's caret blinks by
    clock: f32,
    /// the frame's pictures (h_e78d23b5's three textures), loaded once
    pictures: Option<[Option<Handle<Image>>; 3]>,
    /// the screen's nodes, for the window size they were made for
    nodes: Option<Nodes>,
    /// the tools whose browser is a grid (#521; kept from map to map)
    grid: HashSet<Panel>,
    /// the grid tiles' names measured and broken, by the name (`TileName`, #1024)
    tile_names: HashMap<String, TileName>,
    /// the thumbnails a hook asked for, waiting for the open tool's list: the folder, and the text a
    /// category's name must have (BF_EDITOR_THUMBS)
    thumbs_wanted: Option<(String, Option<String>)>,
}

// ---------------------------------------------------------------------------------------------
// The plugin

impl EditorScreen {
    /// The text in the search box of `panel`'s list `source` ("" if none has been typed; one typed
    /// before the list was in is its own, as `view_of` has it): the level tool's is the name a map is
    /// saved under (#188, play_editor_maps.rs `save_name`).
    pub(super) fn search(&self, panel: Panel, source: &str) -> &str {
        self.views.get(&(panel, source.to_string())).or_else(|| self.views.get(&(panel, String::new()))).map_or("", |v| v.search.as_str())
    }
}

/// The screen's view system (`screen_view`), for what runs after it: the thumbnails it asked for are
/// made after it (play_thumbs.rs, #521).
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub(super) struct ScreenView;

/// The screen's systems: its state anew with each map; the key gate round the frame (in PreUpdate
/// once bevy_input has read the keys, while a test session plays; back in Last, always); the input
/// after the hooks and before the editor reads its own (`edit_input`, and so `before_input`, which
/// tells the tools of a click in the world, and the tools); the view once every tool has taken its
/// requests and published (the tools run before `squad_control`, the world menus and the gallery
/// before `show_panel`).
pub fn plugin(app: &mut App) {
    app.init_resource::<ToolLists>().init_resource::<EditorScreen>().init_resource::<Typing>().init_resource::<HeldKeys>()
        .add_systems(OnEnter(AppState::Playing), start_map.after(setup).run_if(resource_exists::<TestMap>))
        .add_systems(PreUpdate, hide_keys.in_set(InputSystem).after(keyboard_input_system).run_if(super::testtools::active))
        .add_systems(Last, give_back_keys)
        .add_systems(Update, screen_input.after(super::testtools::press_keys).before(super::editor::edit_input).before(super::testtools::before_input)
            .run_if(super::testtools::active))
        .add_systems(Update, screen_view.in_set(ScreenView).after(squad_control).after(super::testtools::show_panel).after(super::editor::edit_view)
            .before(update_hud).run_if(super::testtools::active));
}

/// A map starts: the lists, the views and the nodes anew (the map before took its nodes with it); the
/// pictures and the tools' grids stay; nobody types.
fn start_map(mut lists: ResMut<ToolLists>, mut screen: ResMut<EditorScreen>, mut typing: ResMut<Typing>) {
    lists.0.clear();
    let pictures = screen.pictures.take();
    let grid = std::mem::take(&mut screen.grid);
    *screen = EditorScreen { pictures, grid, ..default() };
    typing.0 = false;
}

/// While the search box has the keyboard, the frame's keys are held aside as soon as bevy_input has
/// read them (`keyboard_input_system`), so no other reader sees them: WASD, the tools' letters,
/// Backspace twice, F5. They're given back at the frame's end (`give_back_keys`) for the next frame's
/// reading to go on from, so a key held while typing is still held after, and pressed once.
fn hide_keys(typing: Res<Typing>, mut keys: ResMut<ButtonInput<KeyCode>>, mut held: ResMut<HeldKeys>) {
    if typing.0 && held.0.is_none() {
        held.0 = Some(std::mem::take(&mut *keys));
    }
}

/// The keys held aside this frame (`hide_keys`), given back.
fn give_back_keys(mut keys: ResMut<ButtonInput<KeyCode>>, mut held: ResMut<HeldKeys>) {
    if let Some(k) = held.0.take() {
        *keys = k;
    }
}

// ---------------------------------------------------------------------------------------------
// The input

/// What the input system reads and writes besides the screen's state.
#[derive(bevy::ecs::system::SystemParam)]
struct Input<'w, 's> {
    mouse: ResMut<'w, ButtonInput<MouseButton>>,
    keys: ResMut<'w, ButtonInput<KeyCode>>,
    scroll: ResMut<'w, AccumulatedMouseScroll>,
    typed: EventReader<'w, 's, KeyboardInput>,
    windows: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    /// the editor's mode as of this frame (`Tools::edit` follows it later in the frame, set by
    /// play_editor.rs `edit_input`, which runs after this)
    mode: Res<'w, State<super::editor::EditorMode>>,
}

/// The screen's input, each frame in edit mode (see the module notes): the hooks, the pointer and what
/// it's on, the clicks, the wheel and the right button over the panels (taken off the input), the
/// search box's typing, and the list's keys (taken from the tools: the pick moves in the browser's
/// order). Out of edit mode it drops what was typed and does nothing else. The mode is the state's
/// (`EditorMode`), so the hooks of a map's first frame in edit mode are taken on it.
#[allow(clippy::too_many_arguments)]
fn screen_input(mut screen: ResMut<EditorScreen>, mut lists: ResMut<ToolLists>, mut tools: ResMut<Tools>, mut script: ResMut<Script>,
                mut typing: ResMut<Typing>, editor: Res<super::editor::Editor>, player: Res<Player>, mut input: Input) {
    let log = std::env::var("BF_TOOLS_LOG").is_ok();
    let edit = *input.mode.get() == super::editor::EditorMode::Edit;
    let screen = &mut *screen;
    screen.acted = false;
    if !edit {
        input.typed.clear();
        typing.0 = false;
        screen.over = false;
        screen.hover = None;
        for hook in &script.now {
            if is_screen_hook(hook) {
                println!("test tools: {hook:?} ignored: the editor's screen is edit mode's");
            }
        }
        return;
    }
    // the hooks: the pointer's now, the others after the clicks
    let mut hook_click = None;
    let mut hooks: Vec<Hook> = vec![];
    for hook in &script.now {
        match hook {
            Hook::EditorHover(at) => screen.hook_pointer = *at,
            Hook::EditorClick(at) => {
                screen.hook_pointer = Some(*at);
                hook_click = Some(*at);
            }
            h if is_screen_hook(h) => hooks.push(h.clone()),
            _ => {}
        }
    }
    // the pointer: the hooks', else the cursor (none under BF_BACKGROUND, nor while looking)
    let window = input.windows.single().ok();
    let looking = window.is_some_and(|w| w.cursor_options.grab_mode != CursorGrabMode::None);
    let cursor = window.filter(|_| !super::background::on() && !looking).and_then(|w| w.cursor_position());
    screen.pointer = screen.hook_pointer.or(cursor);
    screen.hover = screen.pointer.and_then(|p| hit(p, &screen.layout));
    screen.over = screen.hover.is_some();
    let mut acts: Vec<Hit> = vec![];
    // a left press: on the screen, it's the screen's (taken off the input); anywhere else it leaves the
    // search box. A press on the scroll bar drags it while the button is held.
    let real_press = !super::background::on() && input.mouse.just_pressed(MouseButton::Left);
    if real_press || hook_click.is_some() {
        match screen.hover {
            Some(h) => {
                if real_press {
                    input.mouse.clear_just_pressed(MouseButton::Left);
                }
                acts.push(h);
                screen.dragging = real_press && matches!(h, Hit::Bar(_));
            }
            None => {
                if let Some(at) = hook_click {
                    println!("test tools: BF_EDITOR_CLICK at {at}: not on the screen (a click in the world is BF_TEST_PLACE's, or BF_EDITOR_EDIT's select,pointer)");
                }
            }
        }
        if !matches!(screen.hover, Some(Hit::Search | Hit::Clear)) {
            typing.0 = false;
        }
    }
    if screen.dragging {
        match (input.mouse.pressed(MouseButton::Left), screen.pointer) {
            (true, Some(p)) => acts.push(Hit::Bar(p.y)),
            _ => screen.dragging = false,
        }
    }
    // the right button over a panel does nothing (the look starts only over the world); a press leaves
    // the search box
    if !super::background::on() && input.mouse.just_pressed(MouseButton::Right) {
        if screen.over {
            input.mouse.clear_just_pressed(MouseButton::Right);
        }
        typing.0 = false;
    }
    // the wheel: over the list it scrolls it, WHEEL_ROWS lines a notch; over a panel nothing else sees
    // it, but over the gallery's picture panel, whose wheel turns its pages
    let wheel = input.scroll.delta;
    if matches!(screen.hover, Some(Hit::Slot(_) | Hit::Bar(_) | Hit::List)) {
        if wheel.y != 0.0 {
            // (the grid a line a notch, #521)
            let tile = tile_height(screen.layout.browser.as_ref().map_or(0.0, |b| b.list.height()));
            let lines = match screen.grid.contains(&tools.panel) {
                true => wheel_steps(input.scroll.unit, wheel.y, &mut screen.wheel_rest, GRID_WHEEL, tile),
                false => wheel_lines(input.scroll.unit, wheel.y, &mut screen.wheel_rest),
            };
            let source = source_of(&lists, tools.panel);
            scroll(screen, tools.panel, &source, lines);
        }
    } else {
        screen.wheel_rest = 0.0;
    }
    if screen.over && screen.hover != Some(Hit::Pictures) && wheel != Vec2::ZERO {
        input.scroll.delta = Vec2::ZERO;
    }
    // the clicks
    for h in acts {
        act(screen, &mut lists, &mut tools, &mut script, &mut typing, &editor, &input.keys, h, log, player.sim_time);
    }
    // the other hooks, in their order, each as the click it stands for
    for hook in hooks {
        if log {
            println!("t {:.2}: editor screen: {hook:?}", player.sim_time);
        }
        match hook {
            Hook::EditorTool(name) => match tool_named(&name) {
                // (a click on the tool's entry if it isn't open; `none`: on the open one's, closing it)
                Some(p) => {
                    let entry = match p {
                        Panel::None => entry_of(tools.panel),
                        p if p != tools.panel => entry_of(p),
                        _ => None,
                    };
                    match entry {
                        Some(k) => act(screen, &mut lists, &mut tools, &mut script, &mut typing, &editor, &input.keys, Hit::Entry(k), log, player.sim_time),
                        None if p == Panel::None => println!("test tools: BF_EDITOR_TOOL={name}: no tool open"),
                        None => println!("test tools: BF_EDITOR_TOOL={name}: open already"),
                    }
                }
                None => println!("test tools: BF_EDITOR_TOOL: no tool {name} (scenery, objects, npcs, squad, sky, music, level, gallery, select, ground, lights, none)"),
            },
            Hook::EditorSearch(text) => match tools.panel {
                Panel::None => println!("test tools: BF_EDITOR_SEARCH: no tool open"),
                p => {
                    let source = source_of(&lists, p);
                    set_search(screen, p, &source, text);
                }
            },
            Hook::EditorRow(n) => screen.row_wanted = Some(n),
            Hook::EditorOption(k) => act(screen, &mut lists, &mut tools, &mut script, &mut typing, &editor, &input.keys, Hit::Button(k), log, player.sim_time),
            Hook::EditorScroll(rows) => {
                let source = source_of(&lists, tools.panel);
                scroll(screen, tools.panel, &source, rows);
            }
            // (#521: as a click on Grid or List; nothing for the other: the one not shown)
            Hook::EditorGrid(set) => match tools.panel {
                Panel::None => println!("test tools: BF_EDITOR_GRID: no tool open"),
                p => {
                    let on = set.unwrap_or(!screen.grid.contains(&p));
                    act(screen, &mut lists, &mut tools, &mut script, &mut typing, &editor, &input.keys, Hit::Mode(on), log, player.sim_time);
                }
            },
            Hook::EditorThumbs { dir, category } => screen.thumbs_wanted = Some((dir, category)),
            _ => {}
        }
    }
    // a row the hooks asked for, once the open tool's list is in (all of it: `ToolList::partial`)
    if let Some(n) = screen.row_wanted {
        let p = tools.panel;
        let ready = lists.0.get(&p).is_some_and(|l| !l.rows.is_empty() && !l.partial);
        if p == Panel::None {
            screen.row_wanted = None;
            println!("test tools: BF_EDITOR_ROW: no tool open");
        } else if ready {
            screen.row_wanted = None;
            let list = lists.of(p);
            let view = view_of(&mut screen.views, p, &list.source);
            view.refresh(list);
            match view.order.get(n).copied() {
                Some(i) => {
                    list.want = Some(Ask::Click(i));
                    screen.acted = true;
                    screen.sounds.push(SND_SELECT);
                    if log {
                        println!("t {:.2}: editor screen: row {n} of {} shown: {} ({})", player.sim_time, view.order.len(), list.rows[i].label, list.rows[i].category);
                    }
                }
                None => println!("test tools: BF_EDITOR_ROW: no row {n} ({} shown)", view.order.len()),
            }
        }
    }
    // the search box's typing (its keys are hidden from everything else: `hide_keys`); a change to the
    // text puts the list back at its top
    let mut typed: Vec<KeyboardInput> = input.typed.read().cloned().collect();
    if typing.0 && tools.panel != Panel::None {
        let p = tools.panel;
        let source = source_of(&lists, p);
        for k in typed.drain(..).filter(|k| k.state == ButtonState::Pressed) {
            let view = view_of(&mut screen.views, p, &source);
            match type_key(view, &k) {
                // (the first row that matches, as a click on it; with nothing typed, only out of the box)
                Typed::Enter => {
                    typing.0 = false;
                    if searching(view) {
                        let list = lists.of(p);
                        view.refresh(list);
                        screen.acted = true;
                        match view.order.first().copied() {
                            Some(i) => {
                                list.want = Some(Ask::Click(i));
                                screen.sounds.push(SND_SELECT);
                            }
                            None => screen.sounds.push(SND_ERROR),
                        }
                    }
                    break;
                }
                Typed::Escape => {
                    typing.0 = false;
                    break;
                }
                Typed::Text | Typed::Nothing => {}
            }
        }
    } else if typing.0 {
        typing.0 = false;
    }
    // the list's keys, in the browser's order (not while typing: the gate hides them then)
    if tools.panel != Panel::None && !typing.0 {
        let p = tools.panel;
        let page = screen.layout.browser.as_ref().map_or(1, |b| page_rows(b, screen.grid.contains(&p)));
        let has = lists.0.get(&p).is_some_and(|l| !l.rows.is_empty() && !l.own_keys);
        if input.keys.clear_just_pressed(KeyCode::Slash) {
            typing.0 = true;
        }
        if has {
            let taken: Vec<KeyCode> = [KeyCode::ArrowDown, KeyCode::ArrowUp, KeyCode::PageDown, KeyCode::PageUp].into_iter()
                .filter(|&k| input.keys.clear_just_pressed(k)).collect();
            if !taken.is_empty() {
                let list = lists.of(p);
                let view = view_of(&mut screen.views, p, &list.source);
                view.refresh(list);
                let mut pick = list.pick;
                for k in taken {
                    pick = match k {
                        KeyCode::ArrowDown => step(&view.order, pick, 1),
                        KeyCode::ArrowUp => step(&view.order, pick, -1),
                        KeyCode::PageDown => step_category(&view.order, &view.of, pick, true, page),
                        _ => step_category(&view.order, &view.of, pick, false, page),
                    };
                }
                if let Some(i) = pick.filter(|&i| Some(i) != list.pick) {
                    list.want = Some(Ask::Move(i));
                }
            }
        }
    }
}

/// What a key pressed in the search box did (`type_key`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Typed {
    /// the text changed
    Text,
    Enter,
    Escape,
    /// nothing (Backspace in an empty box, a key with no text)
    Nothing,
}

/// A key pressed in a list's search box: Backspace takes a character off, a key's text goes on (but
/// control characters), and a change to the text puts the list back at its top, as `set_search`
/// does; Enter and Esc are the caller's.
fn type_key(view: &mut View, k: &KeyboardInput) -> Typed {
    let before = view.search.clone();
    match &k.logical_key {
        Key::Enter => return Typed::Enter,
        Key::Escape => return Typed::Escape,
        Key::Backspace => {
            view.search.pop();
        }
        _ => {
            if let Some(t) = &k.text {
                view.search.extend(t.chars().filter(|c| !c.is_control()));
            }
        }
    }
    if view.search == before {
        return Typed::Nothing;
    }
    view.top = 0;
    Typed::Text
}

/// Whether a hook is the screen's (BF_EDITOR_*).
fn is_screen_hook(h: &Hook) -> bool {
    matches!(h, Hook::EditorTool(_) | Hook::EditorSearch(_) | Hook::EditorRow(_) | Hook::EditorOption(_) | Hook::EditorScroll(_)
             | Hook::EditorHover(_) | Hook::EditorClick(_) | Hook::EditorGrid(_) | Hook::EditorThumbs { .. })
}

/// The tool a hook names: a registry tool's name (any case, a plural's `s` optional: `npc`,
/// `object`, `levels`), or `none` (closed).
fn tool_named(name: &str) -> Option<Panel> {
    let n = name.trim().to_ascii_lowercase();
    if matches!(n.as_str(), "none" | "close" | "off") {
        return Some(Panel::None);
    }
    let bare = |s: &str| s.trim_end_matches('s').to_ascii_lowercase();
    super::editor::TOOLS.iter().find(|t| bare(t.name) == bare(&n)).map(|t| t.panel)
}

/// Puts `text` in the search box of `panel`'s list `source`; the list goes back to its top.
fn set_search(screen: &mut EditorScreen, panel: Panel, source: &str, text: String) {
    let view = view_of(&mut screen.views, panel, source);
    if view.search != text {
        view.search = text;
        view.top = 0;
    }
}

/// Scrolls `panel`'s list `source` by `rows` lines (down for more than 0), within its lines; a grid
/// by its own lines (#521).
fn scroll(screen: &mut EditorScreen, panel: Panel, source: &str, rows: i32) {
    let (slots, height) = screen.layout.browser.as_ref().map_or((0, 0.0), |b| (b.slots, b.list.height()));
    let grid = screen.grid.contains(&panel);
    let Some(view) = screen.views.get_mut(&(panel, source.to_string())) else { return };
    if grid {
        if !view.grid.is_empty() {
            let last = grid_last_top(&view.grid, height) as i32;
            let g = (grid_line_of(&view.grid, view.top) as i32 + rows).clamp(0, last.max(0)) as usize;
            view.top = view.grid[g].first;
        }
        return;
    }
    let max = view.lines.len().saturating_sub(slots) as i32;
    view.top = (view.top as i32 + rows).clamp(0, max.max(0)) as usize;
}

/// What a click on `h` does (see the module notes), and its one sound: the select sound for an entry
/// that opens a tool, plays or shows the help, and for a row; none for one that closes (the open
/// tool's entry, Help folding the help); the move sound for a heading; the change or error sound for
/// a button, and the change sound for the Invincible (#618) and Freeze (#192) entries. Anything but a click on a panel's
/// bare part marks the frame `acted`.
#[allow(clippy::too_many_arguments)]
fn act(screen: &mut EditorScreen, lists: &mut ToolLists, tools: &mut Tools, script: &mut Script, typing: &mut Typing,
       editor: &super::editor::Editor, keys: &ButtonInput<KeyCode>, h: Hit, log: bool, t: f32) {
    let panel = tools.panel;
    let source = source_of(lists, panel);
    if !matches!(h, Hit::Panel | Hit::Pictures | Hit::List) {
        screen.acted = true;
    }
    match h {
        Hit::Entry(k) => {
            let Some(e) = entries().get(k).copied() else { return };
            match e {
                // (the open tool's entry closes it, silently; another's opens that tool)
                Entry::Tool(i) => {
                    let p = super::editor::TOOLS[i].panel;
                    if panel == p {
                        tools.panel = Panel::None;
                    } else {
                        tools.panel = p;
                        screen.sounds.push(SND_SELECT);
                    }
                    typing.0 = false;
                }
                // (as F6 does: the switch, through its hook; its own message says which way it went)
                Entry::Invincible => {
                    script.now.push(Hook::Invincible(None));
                    screen.sounds.push(SND_CHANGE);
                }
                // (as F7 does: the freeze, through its hook, #192)
                Entry::Freeze => {
                    script.now.push(Hook::Freeze(None));
                    screen.sounds.push(SND_CHANGE);
                }
                // (as F5 does: the editor's switch, through its hook; Shift: from the map's start)
                Entry::Play => {
                    script.now.push(Hook::Play { start: keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]) });
                    screen.sounds.push(SND_SELECT);
                }
                // (the help shows with no tool open: a tool closes for it, else it opens, or folds
                // away silently)
                Entry::Help => {
                    if panel != Panel::None {
                        tools.panel = Panel::None;
                        if !editor.help_on() {
                            script.now.push(Hook::Help);
                        }
                        screen.sounds.push(SND_SELECT);
                    } else {
                        if !editor.help_on() {
                            screen.sounds.push(SND_SELECT);
                        }
                        script.now.push(Hook::Help);
                    }
                }
            }
            if log {
                println!("t {t:.2}: editor screen: {} clicked", entry_word(e));
            }
        }
        Hit::Search => typing.0 = true,
        Hit::Clear => {
            set_search(screen, panel, &source, String::new());
            typing.0 = false;
        }
        Hit::Slot(k) => {
            let Some(line) = screen.shown.get(k).copied().flatten() else { return };
            let list = lists.of(panel);
            let view = view_of(&mut screen.views, panel, &source);
            match line {
                Line::Heading(c) => {
                    let n = list.rows.len();
                    let open = view.open(c, n);
                    view.set_open(c, !open, n);
                    screen.sounds.push(SND_MOVE);
                    if log {
                        println!("t {t:.2}: editor screen: {} {}", view.names.get(c).map_or("", |s| s.as_str()), if open { "folded" } else { "opened" });
                    }
                }
                Line::Row(i) => {
                    list.want = Some(Ask::Click(i));
                    screen.sounds.push(SND_SELECT);
                    if log {
                        println!("t {t:.2}: editor screen: row {} clicked ({})", list.rows.get(i).map_or("", |r| r.label.as_str()), i);
                    }
                }
            }
        }
        Hit::Bar(y) => {
            let Some(b) = screen.layout.browser.clone() else { return };
            let grid = screen.grid.contains(&panel);
            let Some(view) = screen.views.get_mut(&(panel, source)) else { return };
            let k = ((y - b.bar.min.y) / b.bar.height().max(1.0)).clamp(0.0, 1.0);
            if grid {
                // (the grid's lines: the one at that share of them in the middle, #521)
                let n = view.grid.len();
                let fits = grid_fit(&view.grid, grid_line_of(&view.grid, view.top), b.list.height());
                if n > fits {
                    let g = ((k * n as f32) as usize).saturating_sub(fits / 2).min(grid_last_top(&view.grid, b.list.height()));
                    view.top = view.grid[g].first;
                }
                return;
            }
            let n = view.lines.len();
            if n > b.slots && b.bar.height() > 0.0 {
                view.top = ((k * n as f32) as usize).saturating_sub(b.slots / 2).min(n - b.slots);
            }
        }
        Hit::Mode(on) => {
            // (the change sound when it changes; on the one shown, nothing)
            if panel == Panel::None || screen.grid.contains(&panel) == on {
                return;
            }
            if on {
                screen.grid.insert(panel);
            } else {
                screen.grid.remove(&panel);
            }
            screen.sounds.push(SND_CHANGE);
            if log {
                println!("t {t:.2}: editor screen: the {panel:?} browser as a {}", if on { "grid" } else { "list" });
            }
        }
        Hit::Button(k) => {
            let list = lists.of(panel);
            if k < list.buttons.len() {
                list.press = Some(k);
                screen.sounds.push(SND_CHANGE);
                if log {
                    println!("t {t:.2}: editor screen: button {k} ({}) pressed", list.buttons[k].text);
                }
            } else {
                screen.sounds.push(SND_ERROR);
                println!("test tools: no button {k} on the {panel:?} panel");
            }
        }
        Hit::Panel | Hit::Pictures | Hit::List => {
            if log {
                let on = match h {
                    Hit::Pictures => "the gallery's pictures",
                    Hit::List => "the grid between its tiles",
                    _ => "a panel",
                };
                println!("t {t:.2}: editor screen: a click on {on}: nothing there");
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The view

/// The screen's nodes (see `build`).
struct Nodes {
    size: Vec2,
    root: Entity,
    strip: Entity,
    line: Entity,
    entry_bands: Vec<Entity>,
    entry_words: Vec<Entity>,
    /// the toolbar's middle: what's placed, or the hovered entry's tip
    middle: Entity,
    title_bar: Entity,
    body: Entity,
    footer: Entity,
    title: Entity,
    field: Entity,
    search: Entity,
    clear: Entity,
    count: Entity,
    bands: Vec<Entity>,
    /// each slot's picture (#521: a list row's small one, a tile's big one)
    pics: Vec<Entity>,
    labels: Vec<Entity>,
    details: Vec<Entity>,
    /// each slot's second line of a grid tile's name (#1024; `details` has the first)
    seconds: Vec<Entity>,
    /// the count line's List and Grid: their boxes and words (#521)
    mode_boxes: [Entity; 2],
    mode_words: [Entity; 2],
    track: Entity,
    thumb: Entity,
    notes: Vec<Entity>,
    button_boxes: Vec<Entity>,
    button_words: Vec<Entity>,
    status_strip: Entity,
    status: [Entity; 3],
}

/// The screen's root node.
#[derive(Component)]
struct ScreenRoot;

/// Marks a slot's picture node (`Nodes::pics`).
#[derive(Component)]
struct SlotPicture;

/// What the view system draws with.
#[derive(bevy::ecs::system::SystemParam)]
struct Ui<'w, 's> {
    nodes: Query<'w, 's, &'static mut Node, Without<RecordText>>,
    fills: Query<'w, 's, &'static mut BackgroundColor>,
    texts: Query<'w, 's, &'static mut RecordText>,
    roots: Query<'w, 's, &'static mut Visibility, With<ScreenRoot>>,
    windows: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    images: ResMut<'w, Assets<Image>>,
    /// the gallery's picture panel as Bevy laid it out (its box is the screen's for the clicks)
    gallery: Query<'w, 's, (&'static ComputedNode, &'static GlobalTransform), With<super::testgallery::GalleryRoot>>,
    /// the slots' pictures, and the thumbnails they show (#521)
    pics: Query<'w, 's, &'static mut ImageNode, With<SlotPicture>>,
    thumbs: ResMut<'w, super::thumbs::Thumbs>,
}

/// What the view system plays the sounds with.
#[derive(bevy::ecs::system::SystemParam)]
struct Sounds<'w> {
    game: ResMut<'w, GameData>,
    cache: ResMut<'w, SoundCache>,
    sources: ResMut<'w, Assets<AudioSource>>,
}

/// A box node (a fill), absolute, hidden until placed.
fn boxed(commands: &mut Commands, parent: Entity) -> Entity {
    commands.spawn((Node { position_type: PositionType::Absolute, display: Display::None, ..default() }, BackgroundColor(Color::NONE), ChildOf(parent))).id()
}

/// A picture node: `image` (its `texels`, else all of it) stretched to its box, flipped (the game's
/// textures are stored bottom row first), in `tint`.
fn picture_node(commands: &mut Commands, parent: Entity, image: Option<Handle<Image>>, texels: Option<Rect>, tint: Color) -> Entity {
    let node = Node { position_type: PositionType::Absolute, display: Display::None, ..default() };
    match image {
        Some(i) => commands.spawn((node, ImageNode { flip_y: true, image_mode: NodeImageMode::Stretch, rect: texels, ..ImageNode::new(i) }.with_color(tint),
                                   ChildOf(parent))).id(),
        // (no texture: a fill in its colour)
        None => commands.spawn((node, BackgroundColor(tint), ChildOf(parent))).id(),
    }
}

/// A slot's picture node (#521): a thumbnail drawn as it is (not flipped: a render target's and an icon's
/// top row is first), over the thumbnails' background (play_thumbs.rs BACKGROUND), which is all it
/// shows while its picture is made.
fn slot_picture(commands: &mut Commands, parent: Entity) -> Entity {
    let [r, g, b] = super::thumbs::BACKGROUND;
    commands.spawn((SlotPicture, Node { position_type: PositionType::Absolute, display: Display::None, ..default() }, BackgroundColor(Color::srgb_u8(r, g, b)),
                    ImageNode { color: Color::NONE, image_mode: NodeImageMode::Stretch, ..default() }, ChildOf(parent))).id()
}

/// A text in a font record, on the canvas (window px).
fn text_node(commands: &mut Commands, canvas: Entity, record: &'static Record) -> Entity {
    commands.spawn((fonts::record_text("", 0.0, 0.0, record, vec![rgba(TEXT)], Some(SHADOW), Across::Left), ChildOf(canvas))).id()
}

/// A frame texture as a UI image, its texels made over for Bevy's blending as the tutorial panels'
/// are (play_panels.rs `gamma_blend`, #241).
fn load_picture(game: &mut Game, images: &mut Assets<Image>, name: u32) -> Option<Handle<Image>> {
    let (w, h, mut px) = game.texture_rgba(name)?;
    super::triggers::panels::gamma_blend(&mut px);
    Some(images.add(Image::new(bevy::render::render_resource::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
                               bevy::render::render_resource::TextureDimension::D2, px,
                               bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb, bevy::asset::RenderAssetUsages::default())))
}

/// Makes the screen's nodes for a window `size` px: the most row slots it can show, the most
/// buttons, the toolbar's entries; all hidden until `screen_view` places them. The texts go on a
/// canvas 640 x 480 px at the window's corner, so the font records' units are pixels.
fn build(commands: &mut Commands, size: Vec2, pictures: &[Option<Handle<Image>>; 3]) -> Nodes {
    let root = commands.spawn((ScreenRoot, Name::new("editor screen"), GlobalZIndex(SCREEN_Z), Visibility::Hidden,
                               Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() })).id();
    // (the strips at the demo's alpha as Bevy blends it; the frame's pieces as the game blends theirs)
    let strip_tint = Color::srgba_u8(255, 255, 255, STRIP_ALPHA);
    let strip = picture_node(commands, root, pictures[1].clone(), None, strip_tint);
    let line = picture_node(commands, root, pictures[2].clone(), Some(LINE_TEXELS), over(BAR_ALPHA));
    let status_strip = picture_node(commands, root, pictures[1].clone(), None, strip_tint);
    let body = picture_node(commands, root, pictures[1].clone(), None, over(255));
    let title_bar = picture_node(commands, root, pictures[0].clone(), None, over(BAR_ALPHA));
    let footer = picture_node(commands, root, pictures[2].clone(), None, over(BAR_ALPHA));
    let n = entries().len();
    let entry_bands = (0..n).map(|_| boxed(commands, root)).collect();
    let field = boxed(commands, root);
    let most = (layout(size, Shown::Help, &[]).browser.map_or(0, |b| b.slots) + 1).max(1);
    let bands = (0..most).map(|_| boxed(commands, root)).collect();
    let pics = (0..most).map(|_| slot_picture(commands, root)).collect();
    let track = boxed(commands, root);
    let thumb = boxed(commands, root);
    let button_boxes = (0..MAX_BUTTONS).map(|_| boxed(commands, root)).collect();
    let mode_boxes = [boxed(commands, root), boxed(commands, root)];
    // the texts, over the boxes
    let canvas = commands.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), width: Val::Px(640.0),
                                        height: Val::Px(480.0), ..default() }, ChildOf(root))).id();
    let small = &fonts::BODY10;
    let body12 = &fonts::BODY12;
    let entry_words = (0..n).map(|_| text_node(commands, canvas, body12)).collect();
    let title = text_node(commands, canvas, body12);
    let search = text_node(commands, canvas, body12);
    let clear = text_node(commands, canvas, body12);
    let count = text_node(commands, canvas, small);
    let labels = (0..most).map(|_| text_node(commands, canvas, body12)).collect();
    let details = (0..most).map(|_| text_node(commands, canvas, small)).collect();
    let seconds = (0..most).map(|_| text_node(commands, canvas, small)).collect();
    let notes = (0..NOTE_LINES).map(|_| text_node(commands, canvas, small)).collect();
    let mode_words = [text_node(commands, canvas, small), text_node(commands, canvas, small)];
    let button_words = (0..MAX_BUTTONS).map(|_| text_node(commands, canvas, body12)).collect();
    let status = [text_node(commands, canvas, body12), text_node(commands, canvas, body12), text_node(commands, canvas, body12)];
    let middle = text_node(commands, canvas, body12);
    Nodes { size, root, strip, line, entry_bands, entry_words, middle, title_bar, body, footer, title, field, search, clear, count, bands, pics,
            labels, details, seconds, mode_boxes, mode_words, track, thumb, notes, button_boxes, button_words, status_strip, status }
}

/// Puts a box node at `r` (shown), or hides it (None); only what changed is written.
fn place(nodes: &mut Query<&mut Node, Without<RecordText>>, e: Entity, r: Option<Rect>) {
    let Ok(mut n) = nodes.get_mut(e) else { return };
    let display = if r.is_some() { Display::Flex } else { Display::None };
    if n.display != display {
        n.display = display;
    }
    let Some(r) = r else { return };
    let (l, t, w, h) = (Val::Px(r.min.x), Val::Px(r.min.y), Val::Px(r.width()), Val::Px(r.height()));
    if n.left != l || n.top != t || n.width != w || n.height != h {
        (n.left, n.top, n.width, n.height) = (l, t, w, h);
    }
}

/// A slot's picture node at `r` (hidden for None), showing `image`, or only its place-holder while the
/// picture is made (None).
fn show_picture(nodes: &mut Query<&mut Node, Without<RecordText>>, pics: &mut Query<&mut ImageNode, With<SlotPicture>>, e: Entity, r: Option<Rect>,
                image: Option<Handle<Image>>) {
    place(nodes, e, r);
    let Ok(mut node) = pics.get_mut(e) else { return };
    let (handle, colour) = match image {
        Some(h) => (h, Color::WHITE),
        None => (Handle::default(), Color::NONE),
    };
    if node.image != handle {
        node.image = handle;
    }
    if node.color != colour {
        node.color = colour;
    }
}

/// A box node's fill.
fn fill(fills: &mut Query<&mut BackgroundColor>, e: Entity, c: Color) {
    if let Ok(mut f) = fills.get_mut(e) {
        if f.0 != c {
            f.0 = c;
        }
    }
}

/// A text's words, place and colour (its glyphs are made again only when one of them changed).
fn write(texts: &mut Query<&mut RecordText>, e: Entity, s: &str, x: f32, y: f32, colour: Color, across: Across) {
    let Ok(mut t) = texts.get_mut(e) else { return };
    if t.text != s {
        t.text = s.to_string();
    }
    if t.x != x || t.y != y || t.across != across {
        (t.x, t.y, t.across) = (x, y, across);
        t.redraw();
    }
    if t.colours.first() != Some(&colour) {
        t.colours = vec![colour];
        t.redraw();
    }
}

/// A menu sound at its entry's volume (see the module notes), as the pause menu plays its own
/// (play_pause_menu.rs `play`): a voice of the menus' class (play_sound_classes.rs
/// `SoundClass::Menu`, #508), which the Master slider alone reaches, as no class volume reaches the
/// game's menu sounds (0x81200's play block 0x46d170). BF_SOUND_LOG says how its gain was made.
fn play(commands: &mut Commands, s: &mut Sounds, id: u32, t: f32) {
    use super::sound_classes::{describe_now, SoundClass, Voice};
    let volume = s.game.0.sounds.params(id).map_or(1.0, |p| p.volume);
    if std::env::var("BF_SOUND_LOG").is_ok() {
        println!("t={t:6.2} sound {id:08x} vol {volume:.2} (the editor screen's) [{}]", describe_now(SoundClass::Menu, volume));
    }
    if std::env::var("BF_MUTE").is_ok() {
        return;
    }
    let Sounds { game, cache, sources } = s;
    let handle = cache.0.entry(id).or_insert_with(|| game.0.sounds.wav(id).map(|w| sources.add(AudioSource { bytes: std::sync::Arc::from(w.into_boxed_slice()) }))).clone();
    if let Some(h) = handle {
        commands.spawn((AudioPlayer::new(h), PlaybackSettings::DESPAWN, Voice::new(SoundClass::Menu, volume)));
    }
}

/// The room the status bar's right part has (a message, else the open tool's `hints`) in a window
/// `width` px wide (px): from past the pointer's place to the right margin. Longer is cut (`fit`).
pub(super) fn status_room(width: f32) -> f32 {
    width - (width / 3.0 * 2.0 - 80.0) - MARGIN
}

/// The status bar's hints for the open tool: its mouse and keys (the demo's words; as many as fit,
/// `status_room`: with none open the wheel's speed is the help's to say, with the selection's the
/// click and the undo, which its panel's notes and buttons show).
fn hints(panel: Panel) -> &'static str {
    match panel {
        Panel::Scenery | Panel::Objects => "click: place   wheel: turn   Shift+wheel: distance   Esc: close",
        Panel::Npcs => "click: spawn   wheel: turn   J ; ' Delete: the NPC pointed at   Esc: close",
        Panel::Squad => "a row: into the slot   Delete: empty it   Esc: close",
        Panel::Sky => "a row: show that sky   Esc: close",
        Panel::Music => "a row: play it   Left / Right: banks   Esc: close",
        Panel::Levels => "a row, then its button: load it   Esc: close",
        Panel::Gallery => "a row: that page   Esc: close",
        Panel::Select => "drag: move (Shift: up / down)   R: turn   Del: delete   Esc: close",
        Panel::Ground => "hold: sculpt   drag: pour   wheel: radius   Shift+wheel: strength   Esc: close",
        Panel::Lights => "click: place   wheel: range   Shift+wheel: height   Esc: close",
        Panel::Lighting => "a row: that lighting   buttons: sun, fill, ambient   Esc: close",
        Panel::None => "click: select   right button: look   WASD: fly   F5: play   H: help",
    }
}

/// The screen each frame in edit mode (hidden otherwise): the browser's view of the open tool's list
/// (its lines refreshed, the pick kept in view and its category opened when it moves, the sounds),
/// then every node placed and written, the pictures of the lines shown asked for (and those of the
/// lines past them; #521); and the layout and lines kept for the next frame's clicks.
#[allow(clippy::too_many_arguments)]
fn screen_view(mut commands: Commands, time: Res<Time>, tools: Res<Tools>, editor: Res<super::editor::Editor>, help: Res<super::editor::EditText>,
               placements: Res<super::editor::Placements>, mut lists: ResMut<ToolLists>, mut screen: ResMut<EditorScreen>, status: Res<UsePanel>,
               player: Res<Player>, typing: Res<Typing>, mut ui: Ui, mut sounds: Sounds) {
    let screen = &mut *screen;
    if !tools.edit {
        for mut v in &mut ui.roots {
            if *v != Visibility::Hidden {
                *v = Visibility::Hidden;
            }
        }
        screen.last_panel = tools.panel;
        screen.sounds.clear();
        for l in lists.0.values_mut() {
            (l.want, l.press) = (None, None);
        }
        return;
    }
    // (the caret's blink: on the editor's clock, which the world's freeze doesn't stop, #192)
    screen.clock += editor_dt(&time);
    let Some(size) = ui.windows.single().ok().map(|w| Vec2::new(w.width(), w.height())).filter(|s| s.x > 0.0 && s.y > 0.0) else { return };
    // the pictures once; the nodes for this window's size
    if screen.pictures.is_none() {
        screen.pictures = Some([BAR_TEXTURE, BODY_TEXTURE, FOOTER_TEXTURE].map(|t| load_picture(&mut sounds.game.0, &mut ui.images, t)));
    }
    if screen.nodes.as_ref().is_some_and(|n| n.size != size) {
        if let Some(n) = screen.nodes.take() {
            commands.entity(n.root).try_despawn();
        }
    }
    if screen.nodes.is_none() {
        let pictures = screen.pictures.clone().unwrap_or_default();
        screen.nodes = Some(build(&mut commands, size, &pictures));
        return;
    }
    let panel = tools.panel;
    // the sounds: a tool opened by its key moves (closing is silent; a click's sound is its own,
    // `act`), and so does a pick the keys moved
    if panel != screen.last_panel && panel != Panel::None && !screen.acted {
        screen.sounds.push(SND_MOVE);
    }
    screen.last_panel = panel;
    let shown = if panel != Panel::None { Shown::Tool } else if editor.help_on() { Shown::Help } else { Shown::Nothing };
    let empty = ToolList::default();
    let list = if panel != Panel::None { lists.of(panel) } else { &empty };
    let source = list.source.clone();
    let mut l = layout(size, shown, &list.buttons.iter().map(|b| wide(&b.text)).collect::<Vec<_>>());
    let slots = l.browser.as_ref().map_or(0, |b| b.slots);
    let grid_on = shown == Shown::Tool && screen.grid.contains(&panel);
    let list_box = l.browser.as_ref().map_or(Rect::default(), |b| b.list);
    // the open tool's lines, the pick kept in view; in a grid, its cells (#521); and the list's line
    // after the last shown (the pictures from it are asked for next)
    let mut lines_shown: Vec<Option<Line>> = vec![None; slots];
    let mut cells: Vec<Rect> = vec![];
    let mut end = 0;
    if panel != Panel::None {
        let view = view_of(&mut screen.views, panel, &source);
        view.refresh(list);
        if list.pick != view.seen_pick {
            if view.seen_pick.is_some() && list.pick.is_some() && !screen.acted {
                screen.sounds.push(SND_MOVE);
            }
            view.seen_pick = list.pick;
            if let Some(p) = list.pick {
                // (its category opens, the rows stay where they are)
                if let Some(&c) = view.of.get(p) {
                    view.set_open(c, true, list.rows.len());
                    view.refresh(list);
                }
                if let Some(at) = view.lines.iter().position(|l| *l == Line::Row(p)) {
                    view.top = match grid_on {
                        true => grid_keep(&view.grid, view.top, at, list_box.height()),
                        false => keep_in_view(view.top, at, slots, view.lines.len()),
                    };
                }
            }
        }
        if grid_on {
            let top = grid_line_of(&view.grid, view.top).min(grid_last_top(&view.grid, list_box.height()));
            view.top = view.grid.get(top).map_or(0, |g| g.first);
            (lines_shown, cells, end) = grid_cells(&view.grid, &view.lines, top, list_box);
            // (no more cells than slots: every cell is a ROW_H tall at least)
            let most = screen.nodes.as_ref().map_or(0, |n| n.bands.len());
            lines_shown.truncate(most);
            cells.truncate(most);
        } else {
            view.top = view.top.min(view.lines.len().saturating_sub(slots));
            for (k, s) in lines_shown.iter_mut().enumerate() {
                *s = view.lines.get(view.top + k).copied();
            }
            end = view.top + slots;
        }
    }
    if let Some(b) = l.browser.as_mut() {
        b.grid = grid_on;
        b.cells = cells;
    }
    let n = screen.nodes.as_ref().expect("nodes");
    for mut v in &mut ui.roots {
        if *v != Visibility::Inherited {
            *v = Visibility::Inherited;
        }
    }
    // the toolbar: its strip and line (the footer bar's inked texels across the window: LINE_TEXELS),
    // each entry's word, the open one's band, the hovered one's tip
    place(&mut ui.nodes, n.strip, Some(rect(0.0, 0.0, size.x, TOOLBAR_H)));
    place(&mut ui.nodes, n.line, Some(rect(0.0, TOOLBAR_H, size.x, LINE_H)));
    let all = entries();
    let mut tip = None;
    for (k, e) in all.iter().enumerate() {
        let r = l.entries[k];
        // (an entry the bar has no room for: nothing drawn)
        if r.width() <= 0.0 {
            place(&mut ui.nodes, n.entry_bands[k], None);
            write(&mut ui.texts, n.entry_words[k], "", 0.0, 0.0, rgba(TEXT), Across::Left);
            continue;
        }
        let open = match e {
            Entry::Tool(i) => shown_as(panel).is_some_and(|s| s.2 == super::editor::TOOLS[*i].panel) && panel != Panel::None,
            Entry::Help => shown == Shown::Help,
            Entry::Invincible => super::invincible::on(),
            Entry::Freeze => super::editor_freeze::on(),
            Entry::Play => false,
        };
        let hovered = screen.hover == Some(Hit::Entry(k));
        let band = if open { Some(rgba(BAND)) } else if hovered { Some(rgba(HOVER)) } else { None };
        place(&mut ui.nodes, n.entry_bands[k], band.map(|_| r));
        fill(&mut ui.fills, n.entry_bands[k], band.unwrap_or(Color::NONE));
        let colour = if open || hovered { rgba(BRIGHT) } else { rgba(TEXT) };
        write(&mut ui.texts, n.entry_words[k], &entry_word(*e), r.min.x + (r.width() - fonts::BODY12.measure(&entry_word(*e))) * 0.5, (TOOLBAR_H - ROW_H) * 0.5, colour, Across::Left);
        if hovered {
            tip = Some((*e, entry_tip(*e)));
        }
    }
    // the toolbar's middle: the hovered entry's tip beside its own (a tool's after the tools, the
    // right group's (Invincible, Freeze, Play, Help) before them), else what's placed on the map, against
    // the right group
    let m = l.middle;
    let (s, x, across, colour) = match tip {
        Some((Entry::Tool(_), s)) => (s, m.min.x, Across::Left, rgba(BRIGHT)),
        Some((_, s)) => (s, m.max.x, Across::Right, rgba(BRIGHT)),
        None => (placed_words(&placements, m.width()), m.max.x, Across::Right, rgba(GREY)),
    };
    write(&mut ui.texts, n.middle, &fit(&s, &fonts::BODY12, m.width()), x, (TOOLBAR_H - ROW_H) * 0.5, colour, across);
    // the browser
    let b = l.browser.clone();
    place(&mut ui.nodes, n.title_bar, b.as_ref().map(|b| b.title));
    place(&mut ui.nodes, n.body, b.as_ref().map(|b| b.body));
    place(&mut ui.nodes, n.footer, b.as_ref().map(|b| b.footer));
    let title = match (shown, panel) {
        (Shown::Tool, p) => shown_as(p).map_or(String::new(), |(name, key, _)| format!("{}   ({key} / Esc: close)", name.to_uppercase())),
        (Shown::Help, _) => "EDIT MODE   (F5: play from here)".into(),
        _ => String::new(),
    };
    let (tx, ty) = b.as_ref().map_or((0.0, 0.0), |b| (b.title.min.x + PAD + 2.0, b.title.min.y + (TITLE_H - ROW_H) * 0.5));
    write(&mut ui.texts, n.title, &title, tx, ty, rgba(BRIGHT), Across::Left);
    // the search box
    let view = screen.views.get(&(panel, source.clone()));
    match b.as_ref().and_then(|b| b.search.zip(b.clear)) {
        Some((s, c)) => {
            place(&mut ui.nodes, n.field, Some(s));
            fill(&mut ui.fills, n.field, rgba(FIELD));
            let text = view.map_or("", |v| v.search.as_str());
            let caret = typing.0 && (screen.clock / CARET_BLINK) as u32 % 2 == 0;
            let (shown_text, colour) = match (text.is_empty(), typing.0) {
                (true, false) => ("search (/): name, hash, level".to_string(), rgba(DIM)),
                _ => (format!("{}{}", fit(text, &fonts::BODY12, s.width() - ROW_H - 2.0 * PAD - 8.0), if caret { "_" } else { "" }), rgba(BRIGHT)),
            };
            write(&mut ui.texts, n.search, &shown_text, s.min.x + PAD, s.min.y, colour, Across::Left);
            let x_colour = if screen.hover == Some(Hit::Clear) { rgba(BRIGHT) } else { rgba(GREY) };
            write(&mut ui.texts, n.clear, if text.is_empty() { "" } else { "x" }, c.min.x + ROW_H * 0.5, c.min.y, x_colour, Across::Centre);
        }
        None => {
            place(&mut ui.nodes, n.field, None);
            write(&mut ui.texts, n.search, "", 0.0, 0.0, rgba(TEXT), Across::Left);
            write(&mut ui.texts, n.clear, "", 0.0, 0.0, rgba(TEXT), Across::Left);
        }
    }
    // the count line
    let count = match (shown, view) {
        (Shown::Tool, Some(v)) if !list.rows.is_empty() => count_line(v.order.len(), list.rows.len(), searching(v)),
        (Shown::Tool, _) => "(the list isn't in yet)".into(),
        _ => String::new(),
    };
    let (cx, cy) = b.as_ref().map_or((0.0, 0.0), |b| (b.body.min.x + PAD, b.count_y));
    write(&mut ui.texts, n.count, &count, cx, cy, rgba(GREY), Across::Left);
    // the count line's List and Grid: the one shown lit, the other lighter under the pointer (#521)
    for (k, word) in ["List", "Grid"].into_iter().enumerate() {
        match b.as_ref().and_then(|b| b.mode).map(|m| m[k]) {
            Some(r) => {
                let on = grid_on == (k == 1);
                let hovered = screen.hover == Some(Hit::Mode(k == 1));
                let c = if on { rgba(BAND) } else if hovered { rgba(BUTTON_HOVER) } else { rgba(HEADING) };
                place(&mut ui.nodes, n.mode_boxes[k], Some(r));
                fill(&mut ui.fills, n.mode_boxes[k], c);
                write(&mut ui.texts, n.mode_words[k], word, r.min.x + r.width() * 0.5, r.min.y, if on || hovered { rgba(BRIGHT) } else { rgba(TEXT) }, Across::Centre);
            }
            None => {
                place(&mut ui.nodes, n.mode_boxes[k], None);
                write(&mut ui.texts, n.mode_words[k], "", 0.0, 0.0, rgba(TEXT), Across::Left);
            }
        }
    }
    // the list's lines: a row's picture at its left (#521); in a grid, each cell a heading or a tile
    let help_lines: Vec<&str> = if shown == Shown::Help { help.0.lines().collect() } else { vec![] };
    let indent_w = fonts::BODY12.measure("  ");
    // (the row of the grid's tile the pointer is on, whose whole name the status bar shows)
    let mut tile_hover: Option<usize> = None;
    for k in 0..n.bands.len() {
        let slot = b.as_ref().and_then(|b| match b.grid {
            true => b.cells.get(k).copied(),
            false => (k < b.slots).then(|| rect(b.list.min.x, b.list.min.y + k as f32 * ROW_H, b.list.width(), ROW_H)),
        });
        let (Some(r), Some(bb)) = (slot, b.as_ref()) else {
            place(&mut ui.nodes, n.bands[k], None);
            place(&mut ui.nodes, n.pics[k], None);
            write(&mut ui.texts, n.labels[k], "", 0.0, 0.0, rgba(TEXT), Across::Left);
            write(&mut ui.texts, n.details[k], "", 0.0, 0.0, rgba(GREY), Across::Left);
            write(&mut ui.texts, n.seconds[k], "", 0.0, 0.0, rgba(TEXT), Across::Left);
            continue;
        };
        let hovered = screen.hover == Some(Hit::Slot(k));
        let line = lines_shown.get(k).copied().flatten();
        // a tile: its band (the pick's, the pointer's), its picture and its name under it, on two lines
        // where the tile is that tall (#1024)
        if let (true, Some(Line::Row(i))) = (bb.grid, line) {
            let row = &list.rows[i];
            let picked = list.pick == Some(i);
            if hovered {
                tile_hover = Some(i);
            }
            let band = if picked { Some(rgba(BAND)) } else if hovered { Some(rgba(HOVER)) } else { None };
            place(&mut ui.nodes, n.bands[k], band.map(|_| r));
            fill(&mut ui.fills, n.bands[k], band.unwrap_or(Color::NONE));
            let pic = rect(r.min.x + (r.width() - TILE_PIC) * 0.5, r.min.y + TILE_TOP, TILE_PIC, TILE_PIC);
            let image = ui.thumbs.picture(&row.thumb, false);
            show_picture(&mut ui.nodes, &mut ui.pics, n.pics[k], (row.thumb != Thumb::None).then_some(pic), image);
            write(&mut ui.texts, n.labels[k], "", 0.0, 0.0, rgba(TEXT), Across::Left);
            let colour = if picked { rgba(BRIGHT) } else { rgba(TEXT) };
            if !screen.tile_names.contains_key(&row.label) {
                screen.tile_names.insert(row.label.clone(), TileName::new(&row.label, r.width() - 2.0 * TILE_NAME_PAD));
            }
            let name = &screen.tile_names[&row.label];
            let (first, second) = if r.height() > TILE_H_ONE { (&name.two[0], name.two[1].as_str()) } else { (&name.one, "") };
            let x = r.min.x + r.width() * 0.5;
            write(&mut ui.texts, n.details[k], first, x, pic.max.y + 1.0, colour, Across::Centre);
            write(&mut ui.texts, n.seconds[k], second, x, pic.max.y + 1.0 + SMALL_H, colour, Across::Centre);
            continue;
        }
        // (the detail grey, but bright on the picked row's band and in the text's blue on a heading's
        // box, where the grey hardly reads)
        let (label, detail, colour, detail_colour, band) = match (shown, line) {
            (Shown::Help, _) => (help_lines.get(k).map_or(String::new(), |s| s.to_string()), String::new(), rgba(TEXT), rgba(GREY), None),
            (_, Some(Line::Heading(c))) => {
                let v = view.expect("view");
                let open = searching(v) || v.open(c, list.rows.len());
                let count = v.order.iter().filter(|&&i| v.of[i] == c).count();
                let name = v.names.get(c).cloned().unwrap_or_default();
                (format!("{} {name}", if open { "-" } else { "+" }), format!("{count}"), rgba(TEXT), rgba(TEXT),
                 Some(if hovered { rgba(HEADING_HOVER) } else { rgba(HEADING) }))
            }
            (_, Some(Line::Row(i))) => {
                let row = &list.rows[i];
                let picked = list.pick == Some(i);
                let band = if picked { Some(rgba(BAND)) } else if hovered { Some(rgba(HOVER)) } else { None };
                let (colour, detail_colour) = if picked { (rgba(BRIGHT), rgba(BRIGHT)) } else { (rgba(TEXT), rgba(GREY)) };
                (row.label.clone(), row.detail.clone(), colour, detail_colour, band)
            }
            _ => (String::new(), String::new(), rgba(TEXT), rgba(GREY), None),
        };
        // (a row under a heading indented two spaces' width; its picture, if it has one, before its
        // name, #521)
        let (indent, thumb) = match (shown, line) {
            (Shown::Tool, Some(Line::Row(i))) => {
                let under = view.is_some_and(|v| v.names.get(v.of[i]).is_some_and(|c| !c.is_empty()));
                (if under { indent_w } else { 0.0 }, &list.rows[i].thumb)
            }
            _ => (0.0, &Thumb::None),
        };
        let pic = (*thumb != Thumb::None).then(|| rect(r.min.x + 2.0 + indent, r.min.y + (ROW_H - ROW_PIC) * 0.5, ROW_PIC, ROW_PIC));
        let image = pic.and_then(|_| ui.thumbs.picture(thumb, true));
        show_picture(&mut ui.nodes, &mut ui.pics, n.pics[k], pic, image);
        let x = pic.map_or(r.min.x + 2.0 + indent, |p| p.max.x + ROW_PIC_GAP);
        place(&mut ui.nodes, n.bands[k], band.map(|_| r));
        fill(&mut ui.fills, n.bands[k], band.unwrap_or(Color::NONE));
        let detail_w = if detail.is_empty() { 0.0 } else { fonts::BODY10.measure(&detail) + PAD };
        let room = if shown == Shown::Help { bb.body.width() - 2.0 * PAD } else { r.max.x - 2.0 - x - detail_w };
        write(&mut ui.texts, n.labels[k], &fit(&label, &fonts::BODY12, room), x, r.min.y, colour, Across::Left);
        write(&mut ui.texts, n.details[k], &detail, r.max.x - 4.0, r.min.y + (ROW_H - SMALL_H) * 0.5, detail_colour, Across::Right);
        write(&mut ui.texts, n.seconds[k], "", 0.0, 0.0, rgba(TEXT), Across::Left);
    }
    // the scroll bar: its thumb's share and place are the window's of the lines (in a grid, of its
    // own lines, #521)
    let (total, window, top_at, last) = match (view, grid_on) {
        (Some(v), true) => {
            let top = grid_line_of(&v.grid, v.top);
            (v.grid.len(), grid_fit(&v.grid, top, list_box.height()), top, grid_last_top(&v.grid, list_box.height()))
        }
        (Some(v), false) => (v.lines.len(), slots, v.top, v.lines.len().saturating_sub(slots)),
        (None, _) => (0, 0, 0, 0),
    };
    match b.as_ref().filter(|b| shown == Shown::Tool && total > window && window > 0 && b.bar.height() > 0.0) {
        Some(b) => {
            let h = (b.bar.height() * window as f32 / total as f32).max(THUMB_MIN).min(b.bar.height());
            let y = b.bar.min.y + (b.bar.height() - h) * top_at.min(last) as f32 / last.max(1) as f32;
            place(&mut ui.nodes, n.track, Some(b.bar));
            fill(&mut ui.fills, n.track, rgba(TRACK));
            place(&mut ui.nodes, n.thumb, Some(rect(b.bar.min.x, y, BAR_W, h)));
            fill(&mut ui.fills, n.thumb, rgba(THUMB));
        }
        None => {
            place(&mut ui.nodes, n.track, None);
            place(&mut ui.nodes, n.thumb, None);
        }
    }
    // the notes (wrapped to the body) and the buttons
    let note_lines = match b.as_ref().filter(|_| shown == Shown::Tool) {
        Some(b) => wrap(&list.note, &fonts::BODY10, b.body.width() - 2.0 * PAD, NOTE_LINES),
        None => vec![],
    };
    for k in 0..NOTE_LINES {
        let (x, y) = b.as_ref().map_or((0.0, 0.0), |b| (b.body.min.x + PAD, b.notes_y + k as f32 * SMALL_H));
        write(&mut ui.texts, n.notes[k], note_lines.get(k).map_or("", |s| s.as_str()), x, y, rgba(GREY), Across::Left);
    }
    for k in 0..MAX_BUTTONS {
        let r = b.as_ref().and_then(|b| b.buttons.get(k).copied()).filter(|_| shown == Shown::Tool);
        let button = list.buttons.get(k);
        let (Some(r), Some(button)) = (r, button) else {
            place(&mut ui.nodes, n.button_boxes[k], None);
            write(&mut ui.texts, n.button_words[k], "", 0.0, 0.0, rgba(TEXT), Across::Left);
            continue;
        };
        let hovered = screen.hover == Some(Hit::Button(k));
        place(&mut ui.nodes, n.button_boxes[k], Some(r));
        let c = match (button.on, hovered) {
            (_, true) => rgba(BUTTON_HOVER),
            (true, false) => rgba(BAND),
            (false, false) => rgba(HEADING),
        };
        fill(&mut ui.fills, n.button_boxes[k], c);
        let s = fit(&button.text, &fonts::BODY12, r.width() - 8.0);
        write(&mut ui.texts, n.button_words[k], &s, r.min.x + r.width() * 0.5, r.min.y, if button.on || hovered { rgba(BRIGHT) } else { rgba(TEXT) }, Across::Centre);
    }
    // the status bar: the tool and its pick, the pointer's ground, the hints or the tools' message;
    // while the pointer is on a grid's tile, that row's whole name (the tile may cut it, and many names
    // look alike: the effects', the levels'), its category and its detail, in the normal blue
    // and with the ground's room too (#521)
    place(&mut ui.nodes, n.status_strip, Some(l.status));
    let tile = tile_hover.and_then(|i| list.rows.get(i));
    let what = match (tile, panel) {
        (Some(r), _) => {
            let category = if r.category.is_empty() { String::new() } else { format!(" ({})", r.category) };
            let detail = if r.detail.is_empty() { String::new() } else { format!(", {}", r.detail) };
            format!("{}{category}{detail}", r.label)
        }
        (None, Panel::None) => "Edit mode".to_string(),
        (None, p) => {
            // (the list's own name where it has one: the Sky tool's fog view's, #699; else the panel's,
            // the map lighting's page's its own, #704: `shown_as`)
            let name = match &list.status {
                Some((name, _)) => name.clone(),
                None => shown_as(p).map_or(String::new(), |s| super::testtools::title(s.0)),
            };
            match list.pick.and_then(|i| list.rows.get(i)) {
                Some(r) if r.category.is_empty() => format!("{name}: {}", r.label),
                Some(r) => format!("{name}: {} ({})", r.label, r.category),
                None => name,
            }
        }
    };
    let ground = match tile {
        Some(_) => String::new(),
        None => {
            let (o, d) = super::testtools::crosshair(&player, &tools);
            match super::testtools::ground_point(o, d) {
                Some(g) => format!("pointer {:.1}, {:.1}, {:.1}", g.x, g.y, g.z),
                None => "pointer: no ground".to_string(),
            }
        }
    };
    let y = l.status.min.y + (STATUS_H - ROW_H) * 0.5;
    let third = size.x / 3.0;
    let (what_w, what_colour) = if tile.is_some() { (third * 2.0 - 100.0, rgba(TEXT)) } else { (third + 40.0, rgba(TEXT_ON)) };
    write(&mut ui.texts, n.status[0], &fit(&what, &fonts::BODY12, what_w), MARGIN, y, what_colour, Across::Left);
    write(&mut ui.texts, n.status[1], &ground, third + 60.0, y, rgba(TEXT), Across::Left);
    let (right, colour) = match (&status.message, &list.status) {
        (Some((m, _)), _) => (m.clone(), rgba(BRIGHT)),
        (None, Some((_, own))) => (own.clone(), rgba(GREY)),
        (None, None) => (hints(panel).to_string(), rgba(GREY)),
    };
    write(&mut ui.texts, n.status[2], &fit(&right, &fonts::BODY12, status_room(size.x)), size.x - MARGIN, y, colour, Across::Right);
    // the pictures of the lines past the window, asked for after the shown ones' (#521): a page more
    if let (Some(v), Shown::Tool) = (view, shown) {
        let ahead = if grid_on { COLUMNS * 4 } else { slots };
        for line in v.lines.iter().skip(end).take(ahead) {
            if let Some(row) = match line { Line::Row(i) => list.rows.get(*i), Line::Heading(_) => None } {
                ui.thumbs.prefetch(&row.thumb);
            }
        }
    }
    // the thumbnails a hook asked for (BF_EDITOR_THUMBS), once the open tool's list is in (all of it):
    // its rows in the browser's order as the search leaves them, a category's only if one is named
    if let Some((dir, category)) = screen.thumbs_wanted.clone() {
        match (panel, view) {
            (Panel::None, _) => {
                screen.thumbs_wanted = None;
                println!("test tools: BF_EDITOR_THUMBS: no tool open");
            }
            (p, Some(v)) if !list.rows.is_empty() && !list.partial => {
                screen.thumbs_wanted = None;
                let want = category.as_ref().map(|c| c.to_lowercase());
                let items: Vec<(String, Thumb)> = v.order.iter().map(|&i| &list.rows[i])
                    .filter(|r| want.as_ref().is_none_or(|c| r.category.to_lowercase().contains(c.as_str())))
                    .enumerate().map(|(k, r)| (format!("{k:04}_{}", super::thumbs::slug(&r.label)), r.thumb.clone())).collect();
                let tool = shown_as(p).map_or("?", |s| s.0);
                let what = format!("the {tool} tool's rows{}", category.map_or(String::new(), |c| format!(" in {c}")));
                ui.thumbs.dump(items, std::path::PathBuf::from(dir), what);
            }
            _ => {}
        }
    }
    // kept for the next frame's clicks, with the gallery's picture panel where Bevy laid it out (its
    // node's centre and size are in physical pixels: bevy_ui's focus system tests a cursor so)
    l.pictures = ui.gallery.iter().next().map(|(node, at)| {
        let k = node.inverse_scale_factor();
        Rect::from_center_size(at.translation().truncate() * k, node.size() * k)
    }).filter(|r| r.width() > 0.0 && r.height() > 0.0);
    screen.layout = l;
    screen.shown = lines_shown;
    // the requests not taken this frame are dropped (a tool that couldn't take them), but the selection's
    lists.drop_untaken();
    // each sound once a frame
    let t = player.sim_time;
    let mut played: Vec<u32> = vec![];
    for id in std::mem::take(&mut screen.sounds) {
        if !played.contains(&id) {
            played.push(id);
            play(&mut commands, &mut sounds, id, t);
        }
    }
}

/// Whether a view's search has words (its categories all open then).
fn searching(v: &View) -> bool {
    !v.search.trim().is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(label: &str, category: &str) -> ListRow {
        ListRow { label: label.into(), category: category.into(), ..default() }
    }

    /// At the 640 px minimum and up to the width where the middle has `MIDDLE_MIN`, the Invincible
    /// button is left off the bar (a zero-width box nothing hits), so no entry overlaps another and
    /// every click goes to the entry drawn there (#618's review: at 640 its box covered Level and
    /// Gallery); wide enough, it's there between the tools and Play.
    #[test]
    fn the_invincible_button_gives_way_on_a_narrow_bar() {
        for w in [640.0, 700.0, 800.0, 1000.0, 1100.0, 1280.0, 1920.0] {
            let l = layout(Vec2::new(w, 480.0), Shown::Nothing, &[]);
            let shown: Vec<Rect> = l.entries.iter().copied().filter(|r| r.width() > 0.0).collect();
            for p in shown.windows(2) {
                assert!(p[0].max.x <= p[1].min.x + 1e-3, "{w}: {:?} overlaps {:?}", p[0], p[1]);
            }
            assert!(shown.last().is_some_and(|r| (r.max.x - (w - MARGIN)).abs() < 1e-3), "{w}: Help ends at the right margin");
            assert!(l.middle.width() >= if l.entries[super::super::editor::TOOLS.len()].width() > 0.0 { MIDDLE_MIN } else { 0.0 }, "{w}: {:?}", l.middle);
            // (every box's middle is hit by its own entry)
            for (k, r) in l.entries.iter().enumerate().filter(|(_, r)| r.width() > 0.0) {
                assert_eq!(hit((r.min + r.max) * 0.5, &l), Some(Hit::Entry(k)), "{w}: entry {k}");
            }
        }
        assert_eq!(layout(Vec2::new(640.0, 480.0), Shown::Nothing, &[]).entries[super::super::editor::TOOLS.len()].width(), 0.0, "off the bar at 640");
        assert!(layout(Vec2::new(1280.0, 720.0), Shown::Nothing, &[]).entries[super::super::editor::TOOLS.len()].width() > 0.0, "on it at 1280");
    }

    /// The Freeze button (#192) gives way before Invincible: off the bar wherever Invincible is, and where
    /// the middle would have less than `MIDDLE_MIN` with both; Invincible stays where it showed before
    /// Freeze came (the middle with Invincible alone keeps `MIDDLE_MIN`). Both are on the bar at 1280 px.
    #[test]
    fn the_freeze_button_gives_way_first() {
        let n = super::super::editor::TOOLS.len();
        let mut both_off_then_one = vec![];
        for w in (640..=1920).step_by(10) {
            let l = layout(Vec2::new(w as f32, 480.0), Shown::Nothing, &[]);
            let (invincible, freeze) = (l.entries[n].width() > 0.0, l.entries[n + 1].width() > 0.0);
            assert!(invincible || !freeze, "{w}: Freeze on the bar without Invincible");
            assert!(l.middle.width() >= if invincible { MIDDLE_MIN } else { 0.0 }, "{w}: {:?}", l.middle);
            // (Freeze's box, on or off, sits between Invincible's and Play's)
            assert!(l.entries[n].max.x <= l.entries[n + 1].min.x + 1e-3 && l.entries[n + 1].max.x <= l.entries[n + 2].min.x + 1e-3, "{w}");
            both_off_then_one.push((invincible, freeze));
        }
        // (as the window widens: neither, then Invincible alone, then both, never back)
        both_off_then_one.dedup();
        assert_eq!(both_off_then_one, [(false, false), (true, false), (true, true)]);
        let l = layout(Vec2::new(1280.0, 720.0), Shown::Nothing, &[]);
        assert!(l.entries[n + 1].width() > 0.0 && l.middle.width() >= MIDDLE_MIN, "both on the bar at 1280: {:?}", l.middle);
    }

    /// The right group's tips (`entry_tip`; the switches off here, their longer words: "off",
    /// "running") fit the toolbar's middle at the 1280 px window, every entry on the bar: none is cut
    /// with "..." (#192 shortened Invincible's and Play's when Freeze took 97 px of it).
    #[test]
    fn the_right_tips_fit_at_1280() {
        let l = layout(Vec2::new(1280.0, 720.0), Shown::Nothing, &[]);
        for e in [Entry::Invincible, Entry::Freeze, Entry::Play, Entry::Help] {
            let tip = entry_tip(e);
            assert!(fonts::BODY12.measure(&tip) <= l.middle.width(), "{tip:?}: {} px in {} px", fonts::BODY12.measure(&tip), l.middle.width());
            assert_eq!(fit(&tip, &fonts::BODY12, l.middle.width()), tip);
        }
    }

    /// What's placed fits the toolbar's middle at 1280 x 720 with every entry on the bar (#189's review:
    /// twelve things, three of them lights, were cut short before the lights' count): the summary where
    /// it fits, else its counts alone.
    #[test]
    fn what_is_placed_fits_at_1280() {
        let width = layout(Vec2::new(1280.0, 720.0), Shown::Nothing, &[]).middle.width();
        let few = super::super::editor::placed_of(0, 2, 1, 2);
        assert_eq!(placed_words(&few, width), "5 placed: 2 objects, 1 NPC, 2 lights");
        let many = super::super::editor::placed_of(4, 3, 2, 3);
        assert!(fonts::BODY12.measure(&many.summary()) > width, "{} px", fonts::BODY12.measure(&many.summary()));
        let words = placed_words(&many, width);
        assert_eq!(words, "4 scenery, 3 objects, 2 NPCs, 3 lights");
        assert_eq!(fit(&words, &fonts::BODY12, width), words);
        // (twelve of each still fits)
        let most = super::super::editor::placed_of(12, 12, 12, 12);
        assert_eq!(fit(&placed_words(&most, width), &fonts::BODY12, width), most.counts());
    }

    /// The toolbar's entries sit side by side from the margin (the tools) and against the right margin
    /// (Invincible, Freeze, Play, Help); a point on one hits it, between the panels hits nothing (the world).
    #[test]
    fn the_hit_boxes() {
        let l = layout(Vec2::new(1280.0, 720.0), Shown::Tool, &[false; 3]);
        let n = super::super::editor::TOOLS.len();
        assert_eq!(l.entries.len(), n + 4);
        // (each tool's box starts where the last ended, at the toolbar's top)
        for w in l.entries[..n].windows(2) {
            assert_eq!(w[0].max.x, w[1].min.x);
        }
        assert_eq!(l.entries[0].min, Vec2::new(MARGIN, 0.0));
        assert!((l.entries[n + 3].max.x - (1280.0 - MARGIN)).abs() < 1e-3, "Help ends at the right margin");
        let mid = |r: Rect| (r.min + r.max) * 0.5;
        for (k, r) in l.entries.iter().enumerate() {
            assert_eq!(hit(mid(*r), &l), Some(Hit::Entry(k)));
        }
        // the toolbar between the entries, and the status bar: a panel, not the world
        assert_eq!(hit(Vec2::new(900.0, 10.0), &l), Some(Hit::Panel));
        assert_eq!(hit(Vec2::new(640.0, 710.0), &l), Some(Hit::Panel));
        // the world: right of the browser, between the bars
        assert_eq!(hit(Vec2::new(640.0, 360.0), &l), None);
        let b = l.browser.as_ref().expect("a tool's browser");
        assert_eq!(hit(mid(b.search.unwrap()) - Vec2::X * 40.0, &l), Some(Hit::Search));
        assert_eq!(hit(mid(b.clear.unwrap()), &l), Some(Hit::Clear));
        assert_eq!(hit(Vec2::new(b.list.min.x + 5.0, b.list.min.y + 1.0), &l), Some(Hit::Slot(0)));
        assert_eq!(hit(Vec2::new(b.list.min.x + 5.0, b.list.min.y + ROW_H * 2.5), &l), Some(Hit::Slot(2)));
        assert_eq!(hit(Vec2::new(b.bar.min.x + 1.0, b.bar.min.y + 30.0), &l), Some(Hit::Bar(b.bar.min.y + 30.0)));
        for k in 0..3 {
            assert_eq!(hit(mid(b.buttons[k]), &l), Some(Hit::Button(k)));
        }
        // three buttons: two rows; the list ends above the notes, which end above them
        assert_eq!(b.buttons[2].min.y, b.buttons[0].max.y + GAP);
        assert!(b.list.max.y <= b.notes_y && b.notes_y + NOTE_LINES as f32 * SMALL_H <= b.buttons[0].min.y);
        // the frame's bars end their ink at the body's right edge
        assert!((b.title.width() * BAR_INK - BROWSER_W).abs() < 1e-3);
        // the title bar is the panel too; right of the body, where the bars' texture is clear, the world
        assert_eq!(hit(Vec2::new(b.title.min.x + 4.0, b.title.min.y + 4.0), &l), Some(Hit::Panel));
        assert_eq!(hit(Vec2::new(b.body.max.x + 2.0, b.title.min.y + 4.0), &l), None);
        assert_eq!(hit(Vec2::new(b.body.max.x + 2.0, b.list.min.y + 4.0), &l), None);
        // with nothing shown, where the browser was is the world
        let none = layout(Vec2::new(1280.0, 720.0), Shown::Nothing, &[]);
        assert_eq!(hit(mid(b.list), &none), None);
        // the gallery's picture panel: the screen's (but the browser over it wins), the world round it
        let mut gallery = l.clone();
        gallery.pictures = Some(Rect::new(BROWSER_RIGHT, UNDER_TOOLBAR, 1272.0, 500.0));
        assert_eq!(hit(Vec2::new(800.0, 300.0), &gallery), Some(Hit::Pictures));
        assert_eq!(hit(Vec2::new(800.0, 600.0), &gallery), None);
        assert_eq!(hit(mid(b.list), &gallery), Some(Hit::Slot(((mid(b.list).y - b.list.min.y) / ROW_H) as usize)));
        // the toolbar's middle: between the tools and Invincible, with the room the layout keeps for the
        // summary (with #189's lights, the eleventh tool, and ENTRY_PAD 8, 300 px at 1280 x 720 with both
        // switches on the bar; 295 before; a longer tip is cut short)
        assert!(l.middle.min.x > l.entries[n - 1].max.x && l.middle.max.x < l.entries[n].min.x && l.middle.width() >= MIDDLE_MIN, "{:?}", l.middle);
        // the help: no search box, no buttons, more rows
        let help = layout(Vec2::new(1280.0, 720.0), Shown::Help, &[]);
        let h = help.browser.as_ref().expect("help");
        assert!(h.search.is_none() && h.buttons.is_empty() && h.slots > b.slots);
        // at 1280 x 720 a tool's list shows a good page of rows
        assert!(b.slots >= 20, "{} slots", b.slots);
    }

    /// A button whose words don't fit half a row takes a whole one, starting a new row if it must; the
    /// others go two to a row. The music menu's long button is wide, the squad's slots aren't.
    #[test]
    fn wide_buttons_take_a_row() {
        assert_eq!(button_cells(&[false, false, false]), (vec![(0, 0, 1), (0, 1, 1), (1, 0, 1)], 2));
        assert_eq!(button_cells(&[true, false, false]), (vec![(0, 0, 2), (1, 0, 1), (1, 1, 1)], 2));
        assert_eq!(button_cells(&[false, true, false]), (vec![(0, 0, 1), (1, 0, 2), (2, 0, 1)], 3));
        assert_eq!(button_cells(&[]), (vec![], 0));
        assert!(wide("Its tracks (Shift+Enter)") && !wide("2 Flint") && !wide("Next (Right)"));
        let l = layout(Vec2::new(1280.0, 720.0), Shown::Tool, &[true, false, false]);
        let b = l.browser.expect("a tool's browser");
        assert!((b.buttons[0].width() - (b.body.width() - 2.0 * PAD)).abs() < 1e-3, "a whole row");
        assert_eq!(b.buttons[1].min.y, b.buttons[0].max.y + GAP);
        assert_eq!(b.buttons[1].min.y, b.buttons[2].min.y);
        assert!((b.buttons[1].width() - button_cell()).abs() < 1e-3);
        assert!(b.buttons[2].max.x <= b.body.max.x - PAD + 1e-3);
    }

    /// A note wraps at its spaces to the width (a run of spaces kept inside a line), keeps at most the
    /// lines it's given room for, the last ending in "..." when there's more, and every line fits.
    #[test]
    fn notes_wrap_at_their_words() {
        let r = &fonts::BODY10;
        assert_eq!(wrap("now: sdm_e34", r, 280.0, 3), ["now: sdm_e34"]);
        assert_eq!(wrap("turned 0 deg   Shift+wheel: distance\nnext", r, 280.0, 3), ["turned 0 deg   Shift+wheel: distance", "next"]);
        let long = "now: track tmp_full-on1a-f (sdm_e13.xwb): music tmp_full-on1a-f x1.00, ambience amb_singe_02 x0.80";
        let lines = wrap(long, r, 200.0, 3);
        assert!(lines.len() > 1 && lines.len() <= 3, "{lines:?}");
        assert!(lines.iter().all(|l| r.measure(l) <= 200.0), "{lines:?}");
        assert_eq!(lines.join(" ").replace("...", ""), long[..lines.join(" ").replace("...", "").len()].to_string());
        let two = wrap(&format!("{long}\n{long}"), r, 200.0, 2);
        assert_eq!(two.len(), 2);
        assert!(two[1].ends_with("..."), "{two:?}");
        assert_eq!(wrap("   indented", r, 280.0, 3), ["   indented"]);
        assert!(wrap("", r, 280.0, 3).is_empty());
    }

    /// The scenery's doors and gates (#1001) come first though their rows are among the levels', after
    /// the rows of no category.
    #[test]
    fn the_doors_and_gates_come_first() {
        let doors = super::super::testscenery::DOORS_CATEGORY;
        let rows = [row("a", "e16"), row("gate", doors), row("b", "e16"), row("off", ""), row("door", doors)];
        let (names, of) = categories(&rows);
        assert_eq!(names, ["", doors, "e16"]);
        assert_eq!(of, [2, 1, 2, 0, 1]);
    }

    /// The search keeps the rows every word typed is in, by name, category, detail or keys, in any case.
    #[test]
    fn the_search_filters_by_every_word() {
        let rows = vec![
            ListRow { label: "Medkit".into(), category: "pickups".into(), keys: "h_e3c9d2a1".into(), ..default() },
            ListRow { label: "h_0baf091a".into(), category: "sdm_e34  The Pit".into(), detail: "12 m".into(), keys: "h_11223344".into(), ..default() },
            ListRow { label: "h_0baf0000".into(), category: "e05  Estuary".into(), detail: "3 m".into(), ..default() },
            ListRow { label: "Shrike Soldier".into(), category: "m09_a".into(), detail: "73 hp".into(), ..default() },
        ];
        let hay: Vec<String> = rows.iter().map(haystack).collect();
        let found = |q: &str| (0..rows.len()).filter(|&i| matches(&hay[i], &words(q))).collect::<Vec<_>>();
        assert_eq!(found(""), [0, 1, 2, 3]);
        assert_eq!(found("MEDKIT"), [0]);
        assert_eq!(found("h_0baf"), [1, 2]);
        assert_eq!(found("e34"), [1]);
        assert_eq!(found("pit 0baf"), [1]);
        assert_eq!(found("11223344"), [1], "by a key");
        assert_eq!(found("73 hp"), [3], "by the detail");
        assert_eq!(found("e34 shrike"), Vec::<usize>::new());
    }

    /// The rows go by category in the order the categories come (no category first, under no heading);
    /// a folded category shows its heading alone; a search opens every category it finds rows in.
    #[test]
    fn the_list_by_category() {
        let rows = vec![row("a1", "A"), row("none", ""), row("b1", "B"), row("a2", "A"), row("b2", "B")];
        let (names, of) = categories(&rows);
        assert_eq!(names, ["", "A", "B"]);
        assert_eq!(of, [1, 0, 2, 1, 2]);
        let all = order(&of, names.len(), |_| true);
        assert_eq!(all, [1, 0, 3, 2, 4]);
        let open = lines(&all, &of, &names, |_| true, false);
        assert_eq!(open, [Line::Row(1), Line::Heading(1), Line::Row(0), Line::Row(3), Line::Heading(2), Line::Row(2), Line::Row(4)]);
        // B folded
        let folded = lines(&all, &of, &names, |c| c != 2, false);
        assert_eq!(folded, [Line::Row(1), Line::Heading(1), Line::Row(0), Line::Row(3), Line::Heading(2)]);
        // a search: what it found, every category it's in open
        let found = order(&of, names.len(), |i| i == 4);
        assert_eq!(lines(&found, &of, &names, |_| false, true), [Line::Heading(2), Line::Row(4)]);
    }

    /// Up / Down go round the browser's order; Page Up / Down go to the next category's first row,
    /// and by a page in a list of one category; the window follows the pick at its edges only.
    #[test]
    fn the_keys_in_the_browsers_order() {
        let rows = vec![row("a1", "A"), row("b1", "B"), row("a2", "A"), row("c1", "C")];
        let (names, of) = categories(&rows);
        let all = order(&of, names.len(), |_| true);
        assert_eq!(all, [0, 2, 1, 3]);
        assert_eq!(step(&all, Some(0), 1), Some(2));
        assert_eq!(step(&all, Some(2), 1), Some(1), "into the next category");
        assert_eq!(step(&all, Some(3), 1), Some(0), "round at the end");
        assert_eq!(step(&all, Some(0), -1), Some(3), "round at the start");
        assert_eq!(step(&all, None, 1), Some(0));
        assert_eq!(step(&all, None, -1), Some(3));
        assert_eq!(step(&[], Some(1), 1), None);
        assert_eq!(step_category(&all, &of, Some(2), true, 5), Some(1));
        assert_eq!(step_category(&all, &of, Some(1), false, 5), Some(0));
        assert_eq!(step_category(&all, &of, Some(3), true, 5), Some(0), "round");
        // one category: a page of rows
        let flat = vec![row("1", ""), row("2", ""), row("3", ""), row("4", "")];
        let (fnames, fof) = categories(&flat);
        let forder = order(&fof, fnames.len(), |_| true);
        assert_eq!(step_category(&forder, &fof, Some(0), true, 2), Some(2));
        // the window: still while the pick is in it, a line at a time past its edges
        assert_eq!(keep_in_view(0, 3, 5, 20), 0);
        assert_eq!(keep_in_view(0, 5, 5, 20), 1);
        assert_eq!(keep_in_view(10, 4, 5, 20), 4);
        assert_eq!(keep_in_view(0, 19, 5, 20), 15);
    }

    /// Typing in the search box: each change to the text (a character on, Backspace) puts the list
    /// back at its top; a key that changes nothing (Backspace in an empty box) leaves the scroll;
    /// Enter and Esc are the caller's, the text as it was.
    #[test]
    fn typing_goes_back_to_the_top() {
        let key = |logical_key: Key, text: Option<&str>| KeyboardInput { key_code: KeyCode::KeyA, logical_key, state: ButtonState::Pressed,
                                                                          text: text.map(Into::into), repeat: false, window: Entity::PLACEHOLDER };
        let mut v = View { top: 7, ..default() };
        assert_eq!(type_key(&mut v, &key(Key::Character("e".into()), Some("e"))), Typed::Text);
        assert_eq!((v.search.as_str(), v.top), ("e", 0));
        v.top = 5;
        assert_eq!(type_key(&mut v, &key(Key::Character("1".into()), Some("1"))), Typed::Text);
        assert_eq!((v.search.as_str(), v.top), ("e1", 0));
        v.top = 5;
        assert_eq!(type_key(&mut v, &key(Key::Backspace, None)), Typed::Text);
        assert_eq!((v.search.as_str(), v.top), ("e", 0));
        assert_eq!(type_key(&mut v, &key(Key::Backspace, None)), Typed::Text);
        v.top = 3;
        assert_eq!(type_key(&mut v, &key(Key::Backspace, None)), Typed::Nothing);
        assert_eq!(v.top, 3, "nothing changed: the scroll stays");
        assert_eq!(type_key(&mut v, &key(Key::Enter, Some("\r"))), Typed::Enter);
        assert_eq!(type_key(&mut v, &key(Key::Escape, None)), Typed::Escape);
        assert_eq!(type_key(&mut v, &key(Key::Tab, Some("\t"))), Typed::Nothing, "control characters stay out");
    }

    /// The count line says "row" for one and "matches" for one found.
    #[test]
    fn the_count_line() {
        assert_eq!(count_line(1, 1, false), "1 row");
        assert_eq!(count_line(54, 54, false), "54 rows");
        assert_eq!(count_line(1, 54, true), "1 of 54 rows matches");
        assert_eq!(count_line(19, 149, true), "19 of 149 rows match");
        assert_eq!(count_line(0, 2412, true), "0 of 2412 rows match");
    }

    /// The wheel: WHEEL_ROWS lines a notch (up scrolls back), a touchpad's pixels a line a ROW_H with
    /// the rest kept for the next frame.
    #[test]
    fn the_wheel_by_the_notch() {
        let mut rest = 0.0;
        assert_eq!(wheel_lines(MouseScrollUnit::Line, -1.0, &mut rest), WHEEL_ROWS as i32);
        assert_eq!(wheel_lines(MouseScrollUnit::Line, 2.0, &mut rest), -2 * WHEEL_ROWS as i32);
        assert_eq!(rest, 0.0);
        assert_eq!(wheel_lines(MouseScrollUnit::Pixel, -30.0, &mut rest), 1);
        assert_eq!(wheel_lines(MouseScrollUnit::Pixel, -10.0, &mut rest), 1, "the half line left and this one");
        assert!(rest.abs() < 1e-5);
    }

    /// The grid's lines (#521): a heading alone, a category's rows COLUMNS to a line (a short last
    /// one), each its height; how many fit from a line, the last first line, the line holding a list
    /// line, and the window kept on the pick as the list's is (moved as little as it takes).
    #[test]
    fn the_grid_lines() {
        let rows = |n: usize| (0..n).map(Line::Row).collect::<Vec<_>>();
        // (four rows of no category, a heading and one row, a folded heading, a heading and seven rows)
        let lines: Vec<Line> = [rows(4), vec![Line::Heading(1), Line::Row(4), Line::Heading(2), Line::Heading(3)], (5..12).map(Line::Row).collect()].concat();
        let grid = grid_lines(&lines);
        let short: Vec<(usize, usize, bool)> = grid.iter().map(|g| (g.first, g.n, g.heading)).collect();
        assert_eq!(short, [(0, 3, false), (3, 1, false), (4, 1, true), (5, 1, false), (6, 1, true), (7, 1, true), (8, 3, false), (11, 3, false),
                           (14, 1, false)]);
        assert_eq!(grid[0].height(TILE_H), TILE_H);
        assert_eq!(grid[2].height(TILE_H), ROW_H);
        // in 3 x 125 + 20 = 395 px: from line 0 three tile lines and a heading; from line 1 two tile
        // lines and three headings (310 px: a third tile line would make 435); from line 4 two headings
        // and two tile lines
        let h = 3.0 * TILE_H + ROW_H;
        assert_eq!(grid_fit(&grid, 0, h), 4);
        assert_eq!(grid_fit(&grid, 1, h), 5);
        assert_eq!(grid_fit(&grid, 4, h), 4);
        assert_eq!(grid_last_top(&grid, h), 5, "from the third heading every line to the end fits (20 + 3 x 125)");
        assert_eq!(grid_last_top(&[], h), 0);
        assert_eq!(grid_line_of(&grid, 0), 0);
        assert_eq!(grid_line_of(&grid, 2), 0);
        assert_eq!(grid_line_of(&grid, 3), 1);
        assert_eq!(grid_line_of(&grid, 12), 7);
        assert_eq!(grid_line_of(&grid, 14), 8);
        // the window on the pick: still while it's in view, a line on past its foot, back to it above
        assert_eq!(grid_keep(&grid, 0, 1, h), 0);
        assert_eq!(grid_keep(&grid, 0, 5, h), 0, "line 3 is in view from line 0");
        assert_eq!(grid_keep(&grid, 0, 8, h), grid[2].first, "line 6 comes in from line 2");
        assert_eq!(grid_keep(&grid, grid[6].first, 3, h), grid[1].first, "back up to line 1");
        assert_eq!(grid_keep(&[], 5, 3, h), 0);
    }

    /// The grid's cells (#521): its lines from a first one down the list's box while they fit whole,
    /// a heading across the list, a tile a third of it; a point on a tile is that cell, the list below
    /// the last whole line is the list's own room (the wheel's, no click), and the count line's List and
    /// Grid are theirs.
    #[test]
    fn the_grid_cells() {
        let mut l = layout(Vec2::new(1280.0, 720.0), Shown::Tool, &[false; 4]);
        let lines: Vec<Line> = [vec![Line::Heading(0)], (0..20).map(Line::Row).collect()].concat();
        let grid = grid_lines(&lines);
        let b = l.browser.as_mut().expect("a tool's browser");
        let (shown, cells, end) = grid_cells(&grid, &lines, 0, b.list);
        let whole = ((b.list.height() - ROW_H) / TILE_H).floor() as usize;
        assert!(whole >= 2, "{} px", b.list.height());
        assert_eq!(cells.len(), 1 + whole * COLUMNS);
        assert_eq!(shown.len(), cells.len());
        assert_eq!(shown[0], Some(Line::Heading(0)));
        assert_eq!(shown[1], Some(Line::Row(0)));
        assert_eq!(end, 1 + whole * COLUMNS);
        assert_eq!(cells[0], rect(b.list.min.x, b.list.min.y, b.list.width(), ROW_H));
        assert!((cells[1].width() - b.list.width() / COLUMNS as f32).abs() < 1e-3 && cells[1].height() == TILE_H);
        assert_eq!(cells[2].min.x, cells[1].max.x);
        assert_eq!(cells[4].min.y, cells[1].max.y, "the next tile line under the first");
        assert!(cells.iter().all(|c| c.max.y <= b.list.max.y + 1e-3), "whole lines only");
        b.grid = true;
        b.cells = cells.clone();
        let mid = |r: Rect| (r.min + r.max) * 0.5;
        for (k, c) in cells.iter().enumerate() {
            assert_eq!(hit(mid(*c), &l), Some(Hit::Slot(k)));
        }
        let b = l.browser.as_ref().expect("a tool's browser");
        let below = Vec2::new(b.list.min.x + 10.0, cells.last().expect("cells").max.y + 2.0);
        if below.y < b.list.max.y {
            assert_eq!(hit(below, &l), Some(Hit::List));
        }
        let [list, grid_box] = b.mode.expect("the count line's List and Grid");
        assert_eq!(hit(mid(list), &l), Some(Hit::Mode(false)));
        assert_eq!(hit(mid(grid_box), &l), Some(Hit::Mode(true)));
        assert!(grid_box.max.x <= b.body.max.x - PAD + 1e-3 && list.max.x <= grid_box.min.x + 1e-3, "against the body's right");
        assert!(list.min.x > b.body.min.x + PAD + fonts::BODY10.measure("19 of 149 rows match"), "clear of the count");
        // the wheel over the grid: a line a notch, a touchpad's TILE_H pixels a line
        let mut rest = 0.0;
        assert_eq!(wheel_steps(MouseScrollUnit::Line, -1.0, &mut rest, GRID_WHEEL, TILE_H), 1);
        assert_eq!(wheel_steps(MouseScrollUnit::Pixel, -TILE_H * 1.5, &mut rest, GRID_WHEEL, TILE_H), 1);
        assert!((rest - 0.5).abs() < 1e-5, "{rest}");
    }

    /// A grid's tiles are two names' lines tall where the list has room for a heading and one, else one,
    /// as in a 640 x 480 window with four rows of buttons (#1024); their cells are that tall, and a page of
    /// the grid is the whole tile lines in view.
    #[test]
    fn a_grid_in_a_short_window() {
        let at = |w: f32, h: f32, buttons: usize| layout(Vec2::new(w, h), Shown::Tool, &vec![false; buttons]).browser.expect("a tool's browser");
        // (at 640 x 480 three rows of buttons, the scenery's with a door's, leave room for two lines;
        // four, as the NPCs' with a long gun's name, don't)
        let (room, short) = (at(640.0, 480.0, 5), at(640.0, 480.0, 8));
        assert_eq!(tile_height(room.list.height()), TILE_H, "{}", room.list.height());
        assert_eq!(tile_height(short.list.height()), TILE_H_ONE, "{}", short.list.height());
        let lines: Vec<Line> = [vec![Line::Heading(0)], (0..20).map(Line::Row).collect()].concat();
        let grid = grid_lines(&lines);
        for b in [&room, &short] {
            let (shown, cells, _) = grid_cells(&grid, &lines, 0, b.list);
            assert_eq!(cells.len(), 1 + COLUMNS, "a heading and a line of tiles");
            assert_eq!(cells[1].height(), tile_height(b.list.height()));
            assert!(cells[3].max.y <= b.list.max.y + 1e-3);
            assert_eq!(shown[1], Some(Line::Row(0)));
            assert_eq!(page_rows(b, true), COLUMNS);
        }
        assert_eq!(page_rows(&room, false), room.slots);
        // at 1280 x 720 three lines of tiles, and at 1920 x 1080 six
        assert_eq!(page_rows(&at(1280.0, 720.0, 4), true), 3 * COLUMNS);
        assert_eq!(page_rows(&at(1920.0, 1080.0, 4), true), 6 * COLUMNS);
    }

    /// A tile's name on two lines (#1024): a short one stays on one; a longer one is broken at a space,
    /// the most words first, and only one longer than two lines ends in "..."; a word wider than a line
    /// is broken within it.
    #[test]
    fn a_tile_s_name_on_two_lines() {
        let r = &fonts::BODY10;
        let list = layout(Vec2::new(1280.0, 720.0), Shown::Tool, &[false; 4]).browser.expect("a tool's browser").list;
        // (a tile's text, as `screen_view` draws it)
        let width = list.width() / COLUMNS as f32 - 2.0 * TILE_NAME_PAD;
        assert_eq!(two_lines("Medkit", r, width), ["Medkit", ""]);
        assert_eq!(two_lines("Brown rock plateau", r, width), ["Brown rock", "plateau"]);
        // (a size keeps its "m": no line of its own)
        assert_eq!(two_lines("Blue crystal, 6.4 m", r, width), ["Blue crystal,", "6.4 m"]);
        for name in ["Brown rock bridge, thick, 55 m", "Golden rock crag, upright, 11 m", "Ice spikes, a group, no collision"] {
            let [a, b] = two_lines(name, r, width);
            assert!(r.measure(&a) <= width && r.measure(&b) <= width, "{a} / {b}");
            // the first line takes all the words that fit: with the next it wouldn't
            let next = name[a.len() + 1..].split(' ').next().unwrap();
            assert!(r.measure(&format!("{a} {next}")) > width, "{a} / {b}");
            assert!(b.ends_with("...") || format!("{a} {b}") == name, "{a} / {b}");
        }
        let [a, b] = two_lines("A name much too long for two lines of a tile to hold it whole", r, width);
        assert!(b.ends_with("...") && r.measure(&b) <= width && !a.ends_with("..."), "{a} / {b}");
        // a word wider than a line: after its last _ that fits where the rest then fits, else where the line is full
        assert_eq!(two_lines("bio_bullet_shrapnel", r, width), ["bio_bullet_", "shrapnel"]);
        let [a, b] = two_lines("Abcdefghijklmnopqrstuvwx", r, width);
        assert!(format!("{a}{b}") == "Abcdefghijklmnopqrstuvwx" && r.measure(&a) <= width, "{a} / {b}");
    }

    /// Each list has its own view: the music menu's banks and a bank's tracks don't share a search
    /// or a scroll; a search typed before a tool's list was in is that list's.
    #[test]
    fn a_view_a_list() {
        let mut views = Views::new();
        view_of(&mut views, Panel::Music, "music").search = "e13".into();
        view_of(&mut views, Panel::Music, "music").top = 4;
        assert_eq!(view_of(&mut views, Panel::Music, "tracks:sdm_e13").search, "");
        assert_eq!(view_of(&mut views, Panel::Music, "tracks:sdm_e13").top, 0);
        let banks = view_of(&mut views, Panel::Music, "music");
        assert_eq!((banks.search.as_str(), banks.top), ("e13", 4));
        view_of(&mut views, Panel::Sky, "").search = "pit".into();
        assert_eq!(view_of(&mut views, Panel::Sky, "sky").search, "pit");
        assert!(!views.contains_key(&(Panel::Sky, String::new())));
    }

    /// A long text is cut to the room it has with "..."; a short one stays whole.
    #[test]
    fn texts_are_cut_to_fit() {
        let r = &fonts::BODY12;
        assert_eq!(fit("Medkit", r, 200.0), "Medkit");
        let long = "Kingman Posse Supermutant (sdm_e34, 900 hp) and more words to cut";
        let cut = fit(long, r, 150.0);
        assert!(cut.ends_with("...") && r.measure(&cut) <= 150.0, "{cut}");
    }

    /// Each tool's hints, the map lighting's (#704) and those with none open, fit the status bar at 1280 x
    /// 720 whole (#187's first ones were cut).
    #[test]
    fn the_hints_fit() {
        let room = status_room(1280.0);
        let long: Vec<(Panel, f32)> = super::super::editor::TOOLS.iter().map(|t| t.panel).chain([Panel::Lighting, Panel::None])
            .map(|p| (p, fonts::BODY12.measure(hints(p)))).filter(|(_, w)| *w > room).collect();
        assert!(long.is_empty(), "{long:?} px, of {room}");
    }

    /// The tools the hook names: a registry tool's name, any case, a plural's s optional; none closes.
    #[test]
    fn tools_by_name() {
        assert_eq!(tool_named("scenery"), Some(Panel::Scenery));
        assert_eq!(tool_named("Objects"), Some(Panel::Objects));
        assert_eq!(tool_named("object"), Some(Panel::Objects));
        assert_eq!(tool_named("npc"), Some(Panel::Npcs));
        assert_eq!(tool_named("NPCs"), Some(Panel::Npcs));
        assert_eq!(tool_named("levels"), Some(Panel::Levels));
        assert_eq!(tool_named("gallery"), Some(Panel::Gallery));
        assert_eq!(tool_named("Select"), Some(Panel::Select));
        assert_eq!(tool_named("none"), Some(Panel::None));
        assert_eq!(tool_named("Light"), Some(Panel::Lights));
        assert_eq!(tool_named("weather"), None);
    }

    /// A list publishes its rows once, and again only for another list or another count.
    #[test]
    fn rows_are_published_when_they_change() {
        let mut list = ToolList::default();
        let mut made = 0;
        list.rows_of("npcs", 2, || {
            made += 1;
            vec![row("a", ""), row("b", "")]
        });
        let first = list.stamp;
        list.rows_of("npcs", 2, || {
            made += 1;
            vec![]
        });
        assert_eq!((made, list.stamp), (1, first));
        list.rows_of("tracks:e05", 2, || {
            made += 1;
            vec![row("c", ""), row("d", "")]
        });
        assert_eq!(made, 2);
        assert!(list.stamp != first);
        // (a list whose rows change in place is published each time it's given: #187's)
        let second = list.stamp;
        list.rows_anew("select", vec![row("e", "")]);
        let third = list.stamp;
        list.rows_anew("select", vec![row("e", "")]);
        assert!(third != second && list.stamp != third && list.rows.len() == 1);
    }

    /// The key gate: while the search box has the keyboard, the frame's readers see no key (WASD, a
    /// tool's letter, Backspace); a key held through the typing is still held after it, and isn't
    /// pressed again; with no typing every key reads as it always did.
    #[test]
    fn the_key_gate_hides_the_keys_while_typing() {
        #[derive(Resource, Default)]
        struct Seen(Vec<(bool, bool, bool)>);
        let mut app = App::new();
        app.init_resource::<ButtonInput<KeyCode>>().init_resource::<Typing>().init_resource::<HeldKeys>().init_resource::<Seen>()
            .add_systems(PreUpdate, hide_keys)
            .add_systems(Update, |keys: Res<ButtonInput<KeyCode>>, mut seen: ResMut<Seen>| {
                seen.0.push((keys.pressed(KeyCode::KeyW), keys.just_pressed(KeyCode::KeyP), keys.just_pressed(KeyCode::Backspace)));
            })
            .add_systems(Last, give_back_keys);
        // (bevy_input's reading of a frame: the last frame's presses cleared, the new ones in)
        let frame = |app: &mut App, press: &[KeyCode], release: &[KeyCode]| {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.clear();
            press.iter().for_each(|&k| keys.press(k));
            release.iter().for_each(|&k| keys.release(k));
            app.update();
        };
        // not typing: W held, P and Backspace pressed are seen
        frame(&mut app, &[KeyCode::KeyW, KeyCode::KeyP, KeyCode::Backspace], &[]);
        // typing: nothing is seen, though W is held and P pressed again
        app.world_mut().resource_mut::<Typing>().0 = true;
        frame(&mut app, &[KeyCode::KeyP], &[KeyCode::KeyP]);
        frame(&mut app, &[KeyCode::KeyP, KeyCode::Backspace], &[]);
        // typing over: W is still held (no fresh press of P or Backspace)
        app.world_mut().resource_mut::<Typing>().0 = false;
        frame(&mut app, &[], &[]);
        let seen = &app.world().resource::<Seen>().0;
        assert_eq!(seen[0], (true, true, true));
        assert_eq!(seen[1], (false, false, false));
        assert_eq!(seen[2], (false, false, false));
        assert_eq!(seen[3], (true, false, false));
        assert!(app.world().resource::<ButtonInput<KeyCode>>().pressed(KeyCode::KeyW), "given back at the frame's end");
    }

    /// The key gate where the plugin puts it, with bevy_input reading real keyboard events: the
    /// readers after the input set in PreUpdate (the menus') and in Update (the editor's, the tools')
    /// see nothing while typing; a key let go while typing is let go after it, and one pressed while
    /// typing isn't a fresh press once the typing's over.
    #[test]
    fn the_key_gate_after_bevy_input() {
        /// what the readers saw each frame: W held in PreUpdate, W held in Update, P pressed this frame
        /// in Update
        #[derive(Resource, Default)]
        struct Seen(Vec<(bool, bool, bool)>);
        let mut app = App::new();
        app.add_plugins(bevy::input::InputPlugin).init_resource::<Typing>().init_resource::<HeldKeys>().init_resource::<Seen>()
            .add_systems(PreUpdate, hide_keys.in_set(InputSystem).after(keyboard_input_system))
            .add_systems(PreUpdate, (|keys: Res<ButtonInput<KeyCode>>, mut seen: ResMut<Seen>| seen.0.push((keys.pressed(KeyCode::KeyW), false, false)))
                .after(InputSystem))
            .add_systems(Update, |keys: Res<ButtonInput<KeyCode>>, mut seen: ResMut<Seen>| {
                if let Some(s) = seen.0.last_mut() {
                    (s.1, s.2) = (keys.pressed(KeyCode::KeyW), keys.just_pressed(KeyCode::KeyP));
                }
            })
            .add_systems(Last, give_back_keys);
        let frame = |app: &mut App, typing: bool, events: &[(KeyCode, &str, ButtonState)]| {
            app.world_mut().resource_mut::<Typing>().0 = typing;
            for &(key_code, c, state) in events {
                app.world_mut().send_event(KeyboardInput { key_code, logical_key: Key::Character(c.into()), state, text: Some(c.into()), repeat: false,
                                                           window: Entity::PLACEHOLDER });
            }
            app.update();
        };
        frame(&mut app, false, &[(KeyCode::KeyW, "w", ButtonState::Pressed)]);
        frame(&mut app, true, &[]);
        frame(&mut app, true, &[(KeyCode::KeyW, "w", ButtonState::Released), (KeyCode::KeyP, "p", ButtonState::Pressed)]);
        frame(&mut app, false, &[]);
        let seen = &app.world().resource::<Seen>().0;
        assert_eq!(seen[0], (true, true, false), "not typing: W seen held");
        assert_eq!(seen[1], (false, false, false), "typing: W hidden");
        assert_eq!(seen[2], (false, false, false), "typing: P hidden");
        assert_eq!(seen[3], (false, false, false), "after: W let go, P no fresh press");
        assert!(app.world().resource::<ButtonInput<KeyCode>>().pressed(KeyCode::KeyP), "P still held");
    }
}
