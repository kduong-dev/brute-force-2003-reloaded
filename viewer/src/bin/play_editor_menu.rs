//! The front end's map editor menu (#309; viewer/docs/menu.md § EDITOR, viewer/docs/editor.md "From
//! the front end"): what the main menu's EDITOR opens. The demo's own (the game has no editor), drawn
//! from game-options' menus and styles as the other front-end screens are, in the game's fonts,
//! colours, animations and sounds. A child of play_menu.rs.
//!
//!  - **The menu** (`Page::Menu`): CAMPAIGN TYPE's screen (game-options h_f9728897, as the MULTIPLAYER
//!    submenu is: play_multiplayer_menu.rs) with four buttons, CREATE LEVEL, LOAD LEVEL, IMPORT LEVEL and
//!    TEST LEVEL, each with its description beside it, under the typed title EDITOR; its first three
//!    buttons where CAMPAIGN TYPE's are (80, 152), (80, 180), (80, 208), the fourth (80, 280 there, under
//!    the SYSTEM LINK heading) moved up to (80, 236), the same 28 under the third (`derive`); no
//!    headings. It opens on CREATE LEVEL; B goes back to the main menu on EDITOR. Each entry goes through
//!    the LOADING screen into the map editor's edit mode (play_menu.rs `start_loading`, play_editor.rs
//!    `open_from_menu`); leaving the editor (Backspace twice) comes back here, on the entry it was opened
//!    from (`back_to`).
//!  - **CREATE LEVEL** (`Page::Create`): a new, empty map, its ground's size and the texture it's laid
//!    with chosen first: SELECT CAMPAIGN's panel (h_e61ae053) with three rows drawn as PROFILE OPTIONS'
//!    (labels right-aligned, values between the spinner's arrows on the selected row:
//!    play_settings_menu.rs), MAP SIZE (the ground tool's sizes, play_editor_ground.rs SIZES, 64 m first),
//!    GROUND (the test floor's checker, then every level's ground textures as the ground tool lists
//!    them, read in the front end: `Grounds`) and NAME (#690, optional: none at first; A on it opens the
//!    rename's keyboard, `Page::Name`), the texture's picture and words under them. A on another row builds it:
//!    the test floor bare (play.rs `bare_floor`, the product owner's call: no weapon rack, pickups,
//!    pillars or music), with a flat ground of that size laid whole with that texture in its middle
//!    (`Start::Create`, put in as a map file's ground is: `Ground::load`). The map ends at the ground's
//!    edge, a drop with nothing round it (#674, play_editor_edge.rs); the squad starts where the test
//!    map's does, at the map's middle, on the ground. A save of it keeps the floor bare (play_editor_maps.rs, the file's `bare`). A name
//!    given is the map's own from its first frame (`MapFiles::name_new_map`): Ctrl+S saves under it.
//!  - **Name** (`Page::Name`, #690): the rename's screen and keys for the new map's name (empty: none, and
//!    the first save names it `<level> <n>` as before). DONE takes it back to CREATE LEVEL; a name a saved
//!    map has, or whose file holds another map or another file, is refused there as the rename refuses
//!    one (`clash`), and checked again as A builds the map (`name_free`: a taken one opens the keyboard
//!    on it, refused), so the first Ctrl+S asks nothing.
//!  - **LOAD LEVEL** (`Page::Load`): the saved maps of the maps folder (#188, play_editor_maps.rs `folder`,
//!    `list`), by name, in SELECT CAMPAIGN's listbox (six rows, scrolling, its arrows dim with nothing
//!    more that way); the map picked's level and file under it. A loads it (its level behind LOADING, then
//!    the file on it, as BF_TEST_MAP_FILE loads one: `Start::Load`); X (the Delete key; not R, the
//!    product owner's call) deletes it after asking ("Delete the saved map "<name>"? Y/N" in the game's
//!    message box, alone on the screen as the Video tab's question is; A or Y yes, B or N no); Y renames
//!    it (`Page::Rename`).
//!  - **Rename** (`Page::Rename`): ENTER NAME's keyboard (h_e37b5c35) with the map's name to edit (the
//!    d-pad and A on its keys, or typed on the keyboard; Enter or DONE takes it). A name another saved
//!    map has, or whose file holds another map or another file (#188's Save as rule, `target`), is
//!    refused, saying why in red; else the file is written again with its `name` member's value alone
//!    changed, every other byte as it was (`with_name`), under the new name's file name (`file_name`),
//!    the old file then removed (`rename_map`). A file with no name of its own is named by its file, so
//!    it's moved to the new name's file as it is, and a name that file wouldn't say (`Fort #2`'s file is
//!    `Fort _2.json`) is refused. Both act only on a file in the maps folder (`in_folder`).
//!  - **IMPORT LEVEL** (`Page::Import`): the game's levels (play_testworld.rs `level_list` but the test
//!    map: the squad deathmatch maps, the deathmatch arenas, the missions' zones) in the same listbox; A
//!    opens the editor on that level with everything of it (its ground, buildings, enemies, triggers and
//!    scripts), as the level tool's switch opens one: built on, it saves as a map on that level (#188).
//!  - **TEST LEVEL**: the test map, as #193's EDITOR opened it.
//!
//! Keys: as the other front-end screens (arrows / WASD / d-pad, Enter / Space / A, Esc / Backspace / B),
//! and X (Delete) and Y (Y) on LOAD LEVEL, LB / RB (Q / E) a level of ground textures at a time on
//! CREATE LEVEL; on the rename and name screens the letter keys type (a key held types once; the characters
//! the field's font can draw, #794, any other refused with the error sound; none with Ctrl held), Backspace
//! takes a letter off, Enter takes the name, Esc goes back. The mouse points at and clicks the entries, IMPORT
//! LEVEL's rows, the list's arrows, the spinner's arrows, the keyboard's keys and the legends; LOAD
//! LEVEL's rows are picked by a click, not by pointing (its Delete and Rename act on the row picked, and
//! the pointer crosses the rows on its way to their legends: #309's review), a click on the row picked
//! loading it (`row_point`); the wheel scrolls the lists.
//!
//! Test hooks (play_menu.rs): BF_MENU_SCREEN=editor_menu | editor_create | editor_name | editor_load |
//! editor_import | editor_rename | editor_delete with BF_MENU_PICK=<n> (the entry; the ground; the saved
//! map; the level); BF_MENU_PRESS's keys `y`, `n`, `delete`, `erase`, `done` and `type=<text>` (the rename's
//! and the new map's name's); BF_MAPS_DIR names
//! the maps folder (a test run has none without it, so it never touches the player's maps).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;
use std::sync::Mutex;

use bevy::asset::RenderAssetUsages;
use bevy::ecs::system::SystemParam;
use bevy::input::keyboard::KeyboardInput;
use bevy::input::mouse::MouseWheel;
use bevy::input::ButtonState;
use bevy::prelude::*;
use bf_viewer::bf::character::Game;
use bf_viewer::bf::grounds::{GroundTexture, PICTURE_PX};
use bf_viewer::bf::hash::h;
use bf_viewer::bf::menus::{GameMenu, ItemKind, Keyboard, MenuItem, MenuStyle};
use bf_viewer::json::{self, Value};

use super::super::editor_ground::{Ground, Layer, PaintKey, Shape, MAX_CELLS, SIZES, SPACINGS, START_SIZE, START_SPACING};
use super::super::editor_maps::{self, MapFile, MapFiles, Saved, There};
use super::super::fonts::{self, Record};
use super::super::mission::endmenu;
use super::super::thumbs::picture_image;
use super::campaign::{self, CampaignMenus, FadeIn};
use super::text_entry;
use super::{play, Asked, Assets2, Item, Menu, Screen, Sfx, EDITOR, MAIN, SND_CHANGE, SND_ERROR, SND_MOVE, SND_SELECT, SND_SLIDE};

/// An entry of the editor's menu: its button's words and its description, the demo's own (the game has
/// no editor, so its string table has neither), drawn in CAMPAIGN TYPE's button and description styles.
struct Entry {
    word: &'static str,
    about: &'static str,
}

/// The menu's entries, in #309's order (`State::entry`): CREATE LEVEL, LOAD LEVEL, IMPORT LEVEL, TEST
/// LEVEL.
const ENTRIES: [Entry; 4] = [
    Entry { word: "CREATE LEVEL", about: "Start an empty map: choose the size of its ground and the texture it's laid with, then build on it." },
    Entry { word: "LOAD LEVEL", about: "Open a map you saved in the editor, to build on or to play. Saved maps can be renamed and deleted here too." },
    Entry { word: "IMPORT LEVEL", about: "Start from one of the game's levels, with its buildings, enemies, triggers and scripts, and build on top of it." },
    Entry { word: "TEST LEVEL", about: "The flat test floor with every weapon and pickup, to try things out and build on." },
];
/// CREATE LEVEL, LOAD LEVEL, IMPORT LEVEL and TEST LEVEL's places in `ENTRIES`.
const CREATE: usize = 0;
const LOAD: usize = 1;
const IMPORT: usize = 2;
const TEST: usize = 3;
/// The style of CAMPAIGN TYPE's two group headings (h_e8b4c2d6, SINGLE XBOX CONSOLE and SYSTEM LINK):
/// dropped here, as the MULTIPLAYER submenu drops them (play_multiplayer_menu.rs STYLE_HEADING).
const STYLE_HEADING: u32 = 0xE8B4_C2D6;
/// The descriptions' style (h_15405823: body 12, 153 209 251, a black shadow): CAMPAIGN TYPE's
/// descriptions and ENTER NAME's line; the lines this menu writes itself are drawn in it too (`about`).
const STYLE_ABOUT: u32 = 0x1540_5823;
/// PROFILE OPTIONS' rows' styles, which CREATE LEVEL's rows are drawn in (play_settings_menu.rs
/// STYLE_LABEL, STYLE_CONTROL): a label's h_f0430e46 (body 14, right-aligned, centred down; 30 110 150,
/// selected 167 217 255, disabled 100 100 100 200) and a value's h_f6c52bd1 (the same, its texture-1
/// h_158f87c1 the spinner's arrow).
const STYLE_LABEL: u32 = 0xF043_0E46;
const STYLE_CONTROL: u32 = 0xF6C5_2BD1;
/// The red a refusal is said in: style h_f5821895's color-normal (game-options' error text).
const REFUSED: Color = Color::srgb(232.0 / 255.0, 47.0 / 255.0, 47.0 / 255.0);
/// SELECT CAMPAIGN's legends (h_e61ae053, style h_e35bb628): A Select (h_0499ce0b, at (86, 410)), B Back
/// (h_0e8204a4, (210, 410)) and X Delete Campaign (h_1b0d073a, (312, 410) 164 x 20: button "C", the pad's
/// X in the icon font), which LOAD LEVEL's X Delete is drawn as; ENTER NAME's A and B have the same
/// names.
const I_LEGEND_A: u32 = 0x0499_CE0B;
const I_LEGEND_B: u32 = 0x0E82_04A4;
const I_DELETE: u32 = 0x1B0D_073A;
/// LOAD LEVEL's Y Rename legend, the demo's: the Delete legend's style and size, at (480, 410) (Delete's
/// ends at 476, the panel at 584); its button the string table's "D" (h_1e53a4e5), the pad's Y in the
/// icon font.
const Y_LEGEND_AT: Vec2 = Vec2::new(480.0, 410.0);
const Y_LEGEND_SIZE: Vec2 = Vec2::new(100.0, 20.0);
const S_Y_BUTTON: u32 = 0x1E53_A4E5;
/// The delete question's answers: the string table's "Yes" (h_eea3719b) and "No" (h_09629998), on the
/// message box's A and B legends (its A the one whose button is the string table's "A", h_1d3f3cb3).
const S_YES: u32 = 0xEEA3_719B;
const S_NO: u32 = 0x0962_9998;
const S_A_BUTTON: u32 = 0x1D3F_3CB3;
/// The screens' description line: ENTER NAME's (h_e26302bd at (74, 98) 444 x 24, style h_15405823); on
/// LOAD LEVEL, IMPORT LEVEL and CREATE LEVEL, which have none of their own (SELECT CAMPAIGN's panel), it
/// goes in the same place.
const ABOUT_AT: Vec2 = Vec2::new(74.0, 98.0);
const ABOUT_SIZE: Vec2 = Vec2::new(444.0, 24.0);
/// The line under a list saying what the row picked is (its level, its file), the demo's: between the
/// listbox's down arrow (346-378: SELECT CAMPAIGN's list ends at 346, its arrow texture 32 high) and the
/// legends (410); CREATE LEVEL's keys line goes there too.
const DETAIL_AT: Vec2 = Vec2::new(74.0, 381.0);
const DETAIL_SIZE: Vec2 = Vec2::new(456.0, 20.0);
/// CREATE LEVEL's rows: PROFILE OPTIONS' grid (play_settings_menu.rs LABEL_AT ..): a label's box at (80,
/// y) 200 x 20, its value's at (300, y) 180 x 20, y = 130 + 30 k; the spinner's arrows 32 x 32 at the
/// value box's ends.
const LABEL_AT: Vec2 = Vec2::new(80.0, 130.0);
const LABEL_SIZE: Vec2 = Vec2::new(200.0, 20.0);
const CONTROL_X: f32 = 300.0;
const CONTROL_SIZE: Vec2 = Vec2::new(180.0, 20.0);
const PITCH: f32 = 30.0;
const ARROW_SIZE: f32 = 32.0;
/// CREATE LEVEL's rows' labels, the demo's (the name's since #690).
const CREATE_ROWS: [&str; 3] = ["Map size", "Ground", "Name"];
/// CREATE LEVEL's rows' places in CREATE_ROWS: the size, the ground and the name (#690).
const SIZE_ROW: usize = 0;
const GROUND_ROW: usize = 1;
const NAME_ROW: usize = 2;
/// The ground texture's picture on CREATE LEVEL (bf/grounds.rs PICTURE_PX, 128, at its own size), under
/// the value column, and the lines about the choice to its left (from x 80, 230 wide, 20 apart): the
/// demo's. A PITCH lower since #690 than #309's 196 and 200, under the Name row at 190; the picture ends
/// at 354, over the keys line (DETAIL_AT, 381).
const PICTURE_AT: Vec2 = Vec2::new(326.0, 226.0);
const INFO_AT: Vec2 = Vec2::new(80.0, 230.0);
const INFO_SIZE: Vec2 = Vec2::new(236.0, 20.0);
/// The ground row's first value: no texture, the test floor's checker as the ground tool's New ground
/// makes it.
const CHECKER: &str = "Checker";
/// The longest name the rename takes (characters), the demo's: the status bar's line holds a question
/// with about this much of a name (play_editor_maps.rs MAX_ASKED); the keyboard's field draws a longer
/// one smaller to fit (play_campaign_menus.rs `keyboard`).
const RENAME_MOST: usize = 40;
/// How much of a map's name the delete question and the notes show (characters, then `...`): the
/// message box's 236-unit line holds the question and about this much (play_editor_maps.rs MAX_ASKED).
const ASK_MOST: usize = 40;
/// How many rows a listbox shows when the data doesn't say: SELECT CAMPAIGN's display-count.
const SHOWN: usize = 6;
/// The screens' own lines, the demo's (each one line in its box in the descriptions' record, body 12:
/// `the_lines_fit_their_boxes`): CREATE LEVEL's and IMPORT LEVEL's description (ABOUT_AT), CREATE LEVEL's
/// keys (DETAIL_AT), LOAD LEVEL's line for a run with no maps folder (ABOUT_AT) and its line under an empty
/// list (DETAIL_AT).
const CREATE_ABOUT: &str = "An empty map, with a ground of this size and texture in its middle.";
const IMPORT_ABOUT: &str = "One of the game's levels to build on, with all its things and scripts.";
const CREATE_KEYS: &str = "LB / RB: a level's ground textures at a time";
/// CREATE LEVEL's Name row (#690), the demo's: its value with no name given (the row is optional), the
/// keys line while it's selected (DETAIL_AT, in place of CREATE_KEYS), and the name screen's line
/// (ABOUT_AT) over the keyboard.
const NO_NAME: &str = "(optional)";
const NAME_KEYS: &str = "Optional. A: type the map's name; with none, Ctrl+S names it";
const NAME_ABOUT: &str = "A name for the new map, or none: its first save names it then.";
const NO_FOLDER: &str = "No maps folder in this run: BF_MAPS_DIR names one.";
const SAVE_FIRST: &str = "Save a map in the editor (Ctrl+S, or the level tool's Save as) first.";

/// The editor menu's screens (play_menu.rs `Screen::Editor`): the menu itself, CREATE LEVEL's choices,
/// LOAD LEVEL's saved maps, IMPORT LEVEL's levels, a saved map's new name, and the new map's name
/// (CREATE LEVEL's Name row, #690).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(super) enum Page {
    #[default]
    Menu,
    Create,
    Load,
    Import,
    Rename,
    Name,
}

/// Where the player is in the editor's menu (play_menu.rs `Menu::editor`): the entry, each screen's
/// choices. Kept while a session opened from it runs, so leaving the editor comes back to it (`back_to`).
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct State {
    entry: usize,
    create: Create,
    load: Load,
    import: List,
    rename: Rename,
}

/// CREATE LEVEL's choices: the row selected (SIZE_ROW, GROUND_ROW, NAME_ROW), the size (a place in
/// SIZES), the ground (0 the checker, n the ground textures' n-th: `Grounds::rows`) and the map's name
/// (#690: `clean_name`'s, none where a save would have asked, `clash`; empty: none).
#[derive(Clone, Debug, PartialEq, Eq)]
struct Create {
    row: usize,
    size: usize,
    ground: usize,
    name: String,
}

impl Default for Create {
    /// The ground tool's first size (64 m), the first texture of the list, no name.
    fn default() -> Self {
        Create { row: SIZE_ROW, size: START_SIZE, ground: 1, name: String::new() }
    }
}

/// A list's place: the row picked and the first row shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct List {
    pick: usize,
    first: usize,
}

impl List {
    /// The pick held within `n` rows, and the rows shown (`shown` from `first`) moved as little as keeps
    /// it in view.
    fn keep(&mut self, n: usize, shown: usize) {
        let shown = shown.max(1);
        self.pick = self.pick.min(n.saturating_sub(1));
        if self.pick < self.first {
            self.first = self.pick;
        }
        if self.pick >= self.first + shown {
            self.first = self.pick + 1 - shown;
        }
        self.first = self.first.min(n.saturating_sub(shown));
    }
}

/// LOAD LEVEL's state: the maps folder (None: this run has none), its maps, the list's place, whether
/// the delete question is up, and the line about what was just done.
#[derive(Clone, Debug, Default, PartialEq)]
struct Load {
    dir: Option<PathBuf>,
    maps: Vec<Saved>,
    list: List,
    asking: bool,
    note: Option<Note>,
}

impl Load {
    /// The folder listed again (`editor_maps::list`), the pick on the map named `on` if it's there.
    fn relist(&mut self, on: Option<&str>) {
        self.maps = editor_maps::list(self.dir.as_deref());
        if let Some(n) = on.and_then(|n| self.maps.iter().position(|m| m.name == n)) {
            self.list.pick = n;
        }
        self.list.keep(self.maps.len(), SHOWN);
    }

    /// The map picked, if there's one.
    fn picked(&self) -> Option<&Saved> {
        self.maps.get(self.list.pick)
    }
}

/// A line about what was just done (`refused`: in red, it wasn't).
#[derive(Clone, Debug, PartialEq)]
struct Note {
    text: String,
    refused: bool,
}

/// The rename's state, and the new map's name's (`Page::Name`, #690: no map being renamed): the map being
/// renamed, the name as edited, the keyboard's key selected (its index in the data) and its EXTRA set, and
/// why the last name was refused.
#[derive(Clone, Debug, Default, PartialEq)]
struct Rename {
    old: Option<Saved>,
    name: String,
    key: usize,
    extra: bool,
    refusal: Option<String>,
}

/// A level of the game's list as IMPORT LEVEL offers it: its archive, the game's name for it, its group
/// (play_testworld.rs `Entry::group`) and its row's words (the name, with the archive where two share it:
/// a mission's zones).
#[derive(Clone, Debug)]
struct Level {
    zone: String,
    title: String,
    group: &'static str,
    row: String,
}

/// The menu's data, gathered with the front end's (play_menu.rs `gather`): the game's levels and a Game
/// the ground textures are read from (`Game::scenery_base`: the schemas and the textures common has,
/// shared, as the ground tool reads them: play_editor_paint.rs `textures`).
pub(super) struct EditorData {
    levels: Vec<Level>,
    base: Game,
}

/// The menu's data in the world (see EditorData).
#[derive(Resource)]
pub(super) struct EditorMenus {
    levels: Vec<Level>,
    base: Game,
}

impl EditorMenus {
    /// IMPORT LEVEL's levels: the list's but the test map.
    fn imports(&self) -> Vec<&Level> {
        self.levels.iter().filter(|l| l.zone != super::super::editor::TEST_LEVEL).collect()
    }

    /// A level of the list by its archive.
    fn level(&self, zone: &str) -> Option<&Level> {
        self.levels.iter().find(|l| l.zone == zone)
    }
}

/// Gather the menu's data (see EditorData).
pub(super) fn gather(game: &Game) -> EditorData {
    let list = super::super::testworld::level_list(game);
    let levels = list.iter().map(|e| {
        let twin = list.iter().filter(|o| o.title == e.title).count() > 1;
        let row = if twin { format!("{} ({})", e.title, e.zone) } else { e.title.clone() };
        Level { zone: e.zone.clone(), title: e.title.clone(), group: e.group, row }
    }).collect();
    EditorData { levels, base: game.scenery_base() }
}

/// Put the menu's data in the world.
pub(super) fn install(world: &mut World, data: EditorData) {
    world.insert_resource(EditorMenus { levels: data.levels, base: data.base });
}

/// What a scan of the ground textures gives: per level of the list (its archive and name) its textures
/// or why not (bf/grounds.rs `scan_all`), and how long it took (s).
type Scan = (Vec<(String, String, Result<Vec<GroundTexture>, String>)>, f32);

/// CREATE LEVEL's ground textures: every level's, as the ground tool lists them (play_editor_paint.rs
/// `textures`: the same scan, in the same order), read once a run the first time CREATE LEVEL opens
/// (`EditorParams::scan`: on a thread; in a repeating run, BF_CAPTURE, in that frame:
/// play_determinism.rs). The scan in progress, the textures, and whether it's done.
#[derive(Resource, Default)]
pub(super) struct Grounds {
    scan: Option<Mutex<Receiver<Scan>>>,
    rows: Vec<GroundRow>,
    scanned: bool,
}

/// A ground texture CREATE LEVEL offers: its key (what a painted layer names), its level's name, its place
/// in its level's list (what BF_EDITOR_GROUND's `paint,<zone>:<n>` and the ground tool's log name it by:
/// play_editor_paint.rs), the layer it is there, how far a repeat of it reaches (m), its colour texture, and
/// its picture (bf/grounds.rs `GroundTexture::picture`, 128 texels, the top row first).
struct GroundRow {
    key: PaintKey,
    title: String,
    index: usize,
    layer: usize,
    repeat: f32,
    texture: u32,
    picture: Option<Handle<Image>>,
}

impl Grounds {
    /// The ground row's choices: the checker and the textures (the checker alone before the list is in).
    fn count(&self) -> usize {
        1 + self.rows.len()
    }

    /// Ground choice `k`'s texture (None: the checker).
    fn row(&self, k: usize) -> Option<&GroundRow> {
        k.checked_sub(1).and_then(|i| self.rows.get(i))
    }

    /// The choice a level away from `k` (`d` -1 back, 1 on): the first texture of the level before or
    /// after the one `k` is of, round the list (the checker counting as a level of its own).
    fn level_step(&self, k: usize, d: isize) -> usize {
        let zone = |k: usize| self.row(k).map(|r| r.key.zone.clone());
        let n = self.count();
        // (the first choice of each level, in order)
        let starts: Vec<usize> = (0..n).filter(|&i| i == 0 || zone(i) != zone(i - 1)).collect();
        let at = starts.iter().rposition(|&s| s <= k).unwrap_or(0) as isize;
        starts[(at + d).rem_euclid(starts.len() as isize) as usize]
    }
}

/// What a choice of the menu has the session do once its map is up (`apply`): a created map's ground,
/// or a saved map to load on it.
#[derive(Resource)]
pub(super) struct Then(Start);

/// See `Then`.
pub(super) enum Start {
    /// CREATE LEVEL: a flat ground `size` m a side at `spacing`, laid whole with `paint` (None: the
    /// checker), on the bare test floor (play.rs `bare_floor`), how the choice is said, and the map's
    /// name (#690; None: nameless until its first save)
    Create { size: f32, spacing: f32, paint: Option<PaintKey>, words: String, name: Option<String> },
    /// LOAD LEVEL: the map file read from `path`, with what was passed over in it
    Load { file: MapFile, path: PathBuf, problems: Vec<String> },
}

/// Something of the menu to point at with the mouse (play_menu.rs `Item::Editor`): an entry of the menu,
/// a list's row (its index), a list's arrow (up), a legend, a key of the rename's keyboard (its index), a
/// CREATE LEVEL row, or one of its spinner's arrows (the row, right).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Target {
    Entry(usize),
    Row(usize),
    Arrow(bool),
    Legend(Ask),
    Key(usize),
    Field(usize),
    Value(usize, bool),
}

/// What a legend asks for when it's clicked.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Ask {
    Select,
    Back,
    Delete,
    Rename,
    Yes,
    No,
}

/// The text the keys' events typed: each press's, not a release's or a repeat's (a key held types once,
/// as Backspace and the keyboard's keys aren't repeated: #309's review, the Y held that opened the rename
/// typed a "y"), without control characters (Backspace, Enter, Esc and Tab have keys of their own), and
/// nothing while a Ctrl shortcut is held: winit gives Ctrl+V's text as "v" (it reads the layout without
/// Ctrl), which is no paste. AltGr, which Windows reports as Ctrl and Alt held, types its characters.
fn typed_text<'a>(events: impl Iterator<Item = &'a KeyboardInput>, keys: &ButtonInput<KeyCode>) -> String {
    let text: String = events.filter(|e| e.state == ButtonState::Pressed && !e.repeat).filter_map(|e| e.text.as_ref())
        .flat_map(|t| t.chars().filter(|c| !c.is_control()).collect::<Vec<char>>()).collect();
    let shortcut = keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]) && !keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]);
    if shortcut { String::new() } else { text }
}

/// What the menu's input needs besides the front end's own: its data, the ground textures (and the
/// images their pictures go into), the menus' data (the rename's keyboard), the keys typed (the rename)
/// and the wheel (the lists).
#[derive(SystemParam)]
pub(super) struct EditorParams<'w, 's> {
    data: Option<Res<'w, EditorMenus>>,
    grounds: ResMut<'w, Grounds>,
    images: ResMut<'w, Assets<Image>>,
    cm: Option<Res<'w, CampaignMenus>>,
    keyboard: EventReader<'w, 's, KeyboardInput>,
    wheel: EventReader<'w, 's, MouseWheel>,
}

impl EditorParams<'_, '_> {
    /// The characters typed this frame (`typed_text`), with the keys held now (`keys`): the pages that
    /// type (the rename and the new map's name, SESSION NAME, ENTER CODE and ENTER NAME) read them.
    pub(super) fn typed(&mut self, keys: &ButtonInput<KeyCode>) -> String {
        typed_text(self.keyboard.read(), keys)
    }

    /// Forget the keys typed (a screen that doesn't type), so the rename doesn't take a letter typed
    /// before it opened (the Y that opened it).
    pub(super) fn skip_typing(&mut self) {
        self.keyboard.clear();
    }

    /// The wheel's notches this frame (up positive) on a screen that scrolls (LOAD LEVEL's and IMPORT
    /// LEVEL's lists), none on another (the turns forgotten either way).
    pub(super) fn wheel(&mut self, page: Option<Page>) -> i32 {
        let n: i32 = self.wheel.read().map(|e| e.y.signum() as i32).sum();
        if matches!(page, Some(Page::Load | Page::Import)) { n } else { 0 }
    }

    /// CREATE LEVEL's ground textures (`Grounds`): the scan started the first time it's `wanted` (that
    /// screen shown), as the ground tool starts its own (play_editor_paint.rs `textures`: the levels of
    /// the list but the test map, `scan_all` on a Game of the menu's textures, on a thread or, in a
    /// repeating run, at once), and its rows made once it's in, each texture's picture an image.
    /// Whether they came this frame.
    pub(super) fn scan(&mut self, wanted: bool) -> bool {
        let g = &mut *self.grounds;
        if wanted && !g.scanned && g.scan.is_none() {
            let Some(data) = self.data.as_deref() else { return false };
            let base = data.base.scenery_base();
            let zones: Vec<(String, String)> = data.imports().into_iter().map(|l| (l.zone.clone(), l.title.clone())).collect();
            let (tx, rx) = std::sync::mpsc::channel();
            let run = move || {
                let t = std::time::Instant::now();
                let names: Vec<String> = zones.iter().map(|z| z.0.clone()).collect();
                let found = bf_viewer::bf::grounds::scan_all(&base, &super::super::data_dir(), &names);
                let out = zones.into_iter().zip(found).map(|((zone, title), (_, r))| (zone, title, r)).collect();
                let _ = tx.send((out, t.elapsed().as_secs_f32()));
            };
            if super::super::determinism::on() {
                run();
            } else {
                std::thread::spawn(run);
            }
            g.scan = Some(Mutex::new(rx));
        }
        let Some((found, secs)) = g.scan.as_ref().and_then(|r| super::super::editor_paint::poll(r, || (vec![], 0.0))) else { return false };
        g.scan = None;
        g.scanned = true;
        let mut levels = 0;
        for (zone, title, r) in found {
            match r {
                Ok(list) => {
                    levels += usize::from(!list.is_empty());
                    for (index, mut t) in list.into_iter().enumerate() {
                        let picture = t.picture.take().map(|p| self.images.add(picture_image(p, PICTURE_PX, RenderAssetUsages::RENDER_WORLD)));
                        g.rows.push(GroundRow { key: PaintKey { zone: zone.clone(), material: t.material }, title: title.clone(), index, layer: t.layer,
                                                repeat: t.repeat(), texture: t.texture, picture });
                    }
                }
                Err(e) => eprintln!("editor menu: ground textures: none from {zone}: {e}"),
            }
        }
        println!("editor menu: ground textures of {levels} levels, {} textures, listed in {secs:.1} s", g.rows.len());
        true
    }
}

/// Whether `page` types (the rename, the new map's name): its letter keys are its own, not the menu's
/// moves and choices.
pub(super) fn typing(page: Page) -> bool {
    matches!(page, Page::Rename | Page::Name)
}

/// EDITOR's place on the main menu (every lookup of it goes through here, so they agree).
pub(super) fn main_entry() -> usize {
    MAIN.iter().position(|m| m.0 == EDITOR).unwrap_or(0)
}

/// The main menu's EDITOR chosen: the menu, on its first entry (as CAMPAIGN TYPE and the MULTIPLAYER
/// submenu open on theirs).
pub(super) fn open(menu: &mut Menu) {
    menu.screen = Screen::Editor(Page::Menu);
    menu.editor.entry = 0;
}

/// Back from the map editor (play_menu.rs `open_menu`, a `Return` from a session opened here): the menu
/// on the entry it was opened from, the main menu's selection on EDITOR for its Back, the screens'
/// choices as they were (`old`: the menu before the session; none, the first entry), but CREATE LEVEL's
/// name (#690: the map it named was made, and may be saved under it now; the next starts nameless).
pub(super) fn back_to(menu: &mut Menu, old: Option<&State>) {
    let mut state = old.cloned().unwrap_or_default();
    state.load.asking = false;
    state.load.note = None;
    state.rename = Rename::default();
    state.create.name.clear();
    menu.editor = state;
    menu.screen = Screen::Editor(Page::Menu);
    menu.main = main_entry();
}

/// The screen B goes back to from `page` (play_menu.rs `b_target`): the main menu from the menu, the menu
/// from its screens, LOAD LEVEL from the rename, CREATE LEVEL from the new map's name.
pub(super) fn b_target(page: Page) -> Screen {
    match page {
        Page::Menu => Screen::Main,
        Page::Create | Page::Load | Page::Import => Screen::Editor(Page::Menu),
        Page::Rename => Screen::Editor(Page::Load),
        Page::Name => Screen::Editor(Page::Create),
    }
}

/// The spacing of a created ground `size` m a side: the ground tool's first (play_editor_ground.rs
/// START_SPACING, 0.5 m) or, where that would pass MAX_CELLS cells a side, the next of its SPACINGS that
/// doesn't: 1 m at 192 and 256 m, 2 m at 384 and 512 m, 4 m at 768 and 1024 m (#693).
pub(super) fn spacing_for(size: f32) -> f32 {
    SPACINGS[START_SPACING..].iter().copied().find(|&s| (size / s).round() as u32 <= MAX_CELLS).unwrap_or(SPACINGS[SPACINGS.len() - 1])
}

/// A created map's ground (`Start::Create`): flat, `size` m a side at `spacing`, centred on the map's
/// middle (`Shape::flat`), with `paint` (if any) a layer of it at every vertex in full.
pub(super) fn created_ground(size: f32, spacing: f32, paint: Option<PaintKey>) -> Shape {
    let mut shape = Shape::flat(size, spacing);
    if let Some(key) = paint {
        let n = shape.heights.len();
        shape.paint.push(Layer { key, weights: vec![1.0; n] });
    }
    shape
}

// ---------------------------------------------------------------------------------------------
// Drawing

/// The menu made of CAMPAIGN TYPE's (`base`): its items but for the buttons past the first four and their
/// descriptions, and the group headings (STYLE_HEADING); the kept buttons say the entries' words (their
/// text the words' hash, `h`), the fourth moved up to the same step under the third as the first three
/// are apart (CAMPAIGN TYPE's (80, 280) to (80, 236)), and their descriptions the entries'. Everything else
/// of an item (place, size, style, animations, buddies) is CAMPAIGN TYPE's.
fn derive(base: &GameMenu) -> GameMenu {
    let buttons: Vec<&MenuItem> = base.items.iter().filter(|i| matches!(i.kind, ItemKind::Button { .. })).collect();
    let top = buttons.first().map_or(0.0, |b| b.at.y);
    let step = buttons.get(1).map_or(28.0, |b| b.at.y - top);
    let buddies: Vec<&Vec<u32>> = buttons.iter().filter_map(|b| match &b.kind {
        ItemKind::Button { buddies, .. } => Some(buddies),
        _ => None,
    }).collect();
    // (a button's description is its first buddy)
    let kept: Vec<u32> = buddies.iter().take(ENTRIES.len()).filter_map(|b| b.first().copied()).collect();
    let dropped: Vec<u32> = buddies.iter().skip(ENTRIES.len()).flat_map(|b| b.iter().copied()).collect();
    let mut button = 0;
    let mut items = vec![];
    for item in &base.items {
        let mut item = item.clone();
        match &mut item.kind {
            ItemKind::Button { text, .. } => {
                let Some(entry) = ENTRIES.get(button) else { continue };
                *text = h(entry.word);
                item.at.y = top + button as f32 * step;
                button += 1;
            }
            ItemKind::Text(id) => {
                if let Some(k) = kept.iter().position(|&n| n == item.name) {
                    *id = h(ENTRIES[k].about);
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

/// The words an entry's text hash stands for (`derive`): its button's or its description's.
fn entry_words(id: u32) -> Option<&'static str> {
    ENTRIES.iter().find_map(|e| if h(e.word) == id { Some(e.word) } else if h(e.about) == id { Some(e.about) } else { None })
}

/// A style of game-options' (the default where the data hasn't it).
fn style(cm: &CampaignMenus, id: u32) -> MenuStyle {
    cm.menus.styles.get(&id).cloned().unwrap_or_default()
}

/// A colour of a style's (RGBA), white where it isn't given.
fn colour(c: Option<[u8; 4]>) -> Color {
    c.map_or(Color::WHITE, campaign::rgba)
}

/// An invisible mouse target over a box of the screen (as the main menu's and the MULTIPLAYER submenu's).
fn target(commands: &mut Commands, screen: Entity, at: Vec2, size: Vec2, t: Target) {
    commands.spawn((Button, Item::Editor(t), super::super::hud::at(at.x, at.y, size.x, size.y), ChildOf(screen)));
}

/// `text` cut to fit `width` in `record`, with `...` where it was cut.
fn fit(record: &Record, text: &str, width: f32) -> String {
    if record.measure(text) <= width {
        return text.to_string();
    }
    let room = width - record.measure("...");
    let mut out = String::new();
    for c in text.chars() {
        out.push(c);
        if record.measure(&out) > room {
            out.pop();
            break;
        }
    }
    format!("{}...", out.trim_end())
}

/// `text` cut from its start to fit `width` in `record` (a folder's path: its end says the most), `...`
/// where it was cut.
fn fit_left(record: &Record, text: &str, width: f32) -> String {
    if record.measure(text) <= width {
        return text.to_string();
    }
    let room = width - record.measure("...");
    let chars: Vec<char> = text.chars().collect();
    let mut from = chars.len();
    while from > 0 && record.measure(&chars[from - 1..].iter().collect::<String>()) <= room {
        from -= 1;
    }
    format!("...{}", chars[from..].iter().collect::<String>())
}

/// `text` cut to `n` characters, with `...` if it was longer.
fn cut(text: &str, n: usize) -> String {
    let c: String = text.chars().take(n).collect();
    if c.chars().count() < text.chars().count() { format!("{c}...") } else { c }
}

/// A line of the screen's own (a description, a detail, a note): `text` in the descriptions' style
/// (STYLE_ABOUT), or in `tint`, in a box at `at` of `size` (wrapped to its width, as a static text is:
/// play_endmenu.rs `text_item`), fading in with the screen.
fn about(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, text: &str, at: Vec2, size: Vec2, tint: Option<Color>) {
    let style = style(cm, STYLE_ABOUT);
    let item = MenuItem { kind: ItemKind::Text(0), name: 0, style: STYLE_ABOUT, at, size, anims: vec![campaign::ANIM_FADE], entries: vec![] };
    for e in endmenu::text_item(commands, screen, Vec2::ZERO, &item, &style, text, tint.map(|c| vec![c]), 0.0) {
        commands.entity(e).insert(FadeIn);
    }
}

/// A screen's panel and texts (`campaign::pictures`, `campaign::texts`): its typed title saying `title`
/// (None: the data's), its static texts of the descriptions' style left out (the screen writes its own
/// line there: `about`).
fn frame(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, assets: &Assets2, menu: &GameMenu, title: Option<&str>) {
    let none = |_: u32| None;
    campaign::pictures(commands, screen, cm, menu, menu.at, &none, None);
    let filled = |name: u32| -> Option<Option<String>> {
        let item = menu.items.iter().find(|i| i.name == name)?;
        match item.kind {
            ItemKind::Text(_) if item.style == campaign::STYLE_TYPED => title.map(|t| Some(t.to_string())),
            ItemKind::Text(_) if item.style == STYLE_ABOUT => Some(None),
            _ => None,
        }
    };
    campaign::texts(commands, screen, cm, &assets.strings, menu, menu.at, &[], &filled);
}

/// A menu's legend item by name (its A, B or Delete), if it has it.
fn legend_item(menu: &GameMenu, name: u32) -> Option<&MenuItem> {
    menu.items.iter().find(|i| i.name == name && matches!(i.kind, ItemKind::Legend { .. }))
}

/// A legend of the data's (its own button and word) with its mouse target asking `ask`; not `enabled`,
/// in its style's disabled grey and no target (as a delete with nothing to delete: `campaign::legend`).
#[allow(clippy::too_many_arguments)]
fn data_legend(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, assets: &Assets2, menu: &GameMenu, name: u32, ask: Ask, enabled: bool) {
    let Some(item) = legend_item(menu, name) else { return };
    let ItemKind::Legend { button, label } = item.kind else { return };
    campaign::legend(commands, screen, cm, &assets.strings, menu.at, item, button, label, enabled);
    if enabled {
        target(commands, screen, menu.at + item.at, item.size, Target::Legend(ask));
    }
}

/// A legend in `item`'s style and place with the icon `letter` and the demo's `word`, and (enabled) its
/// mouse target asking `ask`.
#[allow(clippy::too_many_arguments)]
fn own_legend(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, origin: Vec2, item: &MenuItem, letter: char, word: &str, enabled: bool,
              ask: Ask) {
    campaign::legend_word(commands, screen, cm, origin, item, letter, word, enabled);
    if enabled {
        target(commands, screen, origin + item.at, item.size, Target::Legend(ask));
    }
}

/// A listbox's rows (SELECT CAMPAIGN's, `item`): `shown` of `rows` from the list's first, each centred in
/// its place (its height over the display-count), the picked one in `color-selected` with its echo, the
/// others in `color-normal`, all with a black shadow (as the campaign's lists, play_campaign_menus.rs
/// `list`) and fading in; a row too wide cut with `...`. Its arrows (the style's texture-1) above and
/// below, each in the style's disabled colour when there's nothing more that way. Each row and arrow is a
/// mouse target.
#[allow(clippy::too_many_arguments)]
fn list_rows(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, origin: Vec2, item: &MenuItem, rows: &[String], at: List, now: f32) {
    let ItemKind::List { rows: shown, .. } = item.kind else { return };
    let shown = (shown as usize).max(1);
    let st = style(cm, item.style);
    let record = fonts::record_of(&st);
    let corner = origin + item.at;
    let pitch = item.size.y / shown as f32;
    for (k, row) in rows.iter().enumerate().skip(at.first).take(shown) {
        let place = Vec2::new(corner.x, corner.y + (k - at.first) as f32 * pitch);
        let size = Vec2::new(item.size.x, pitch);
        let on = k == at.pick;
        let tint = colour(if on { st.selected.or(st.color) } else { st.color });
        let words = fit(record, row, item.size.x);
        let (e, centre) = campaign::line_in(commands, screen, &words, place, size, record, tint, Some(Color::BLACK), (2, 2));
        if item.anims.contains(&campaign::ANIM_FADE) {
            commands.entity(e).insert(FadeIn);
        }
        if on && item.anims.contains(&campaign::ANIM_ECHO) {
            campaign::echo_at(commands, screen, &words, record, centre, (now, false));
        }
        target(commands, screen, place, size, Target::Row(k));
    }
    // the arrows: the texture as the game draws it points down (below the list); mirrored, up (above it)
    if let Some((image, own)) = cm.images.get(&st.textures[0]) {
        let x = corner.x + (item.size.x - own.x) * 0.5;
        let dim = colour(st.disabled);
        let (more_up, more_down) = (at.first > 0, at.first + shown < rows.len());
        let up = Vec2::new(x, corner.y - own.y);
        let down = Vec2::new(x, corner.y + item.size.y);
        campaign::picture(commands, screen, image, up, *own, if more_up { Color::WHITE } else { dim }, false, false);
        campaign::picture(commands, screen, image, down, *own, if more_down { Color::WHITE } else { dim }, false, true);
        target(commands, screen, up, *own, Target::Arrow(true));
        target(commands, screen, down, *own, Target::Arrow(false));
    }
}

/// A message in the middle of an empty list's box (no maps, no folder), in the list's normal colour.
fn empty_list(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, origin: Vec2, item: &MenuItem, text: &str) {
    let st = style(cm, item.style);
    let record = fonts::record_of(&st);
    let (e, _) = campaign::line_in(commands, screen, &fit(record, text, item.size.x), origin + item.at, item.size, record, colour(st.color),
                                   Some(Color::BLACK), (2, 2));
    commands.entity(e).insert(FadeIn);
}

/// A menu's listbox item (SELECT CAMPAIGN's), if it has one.
fn listbox(menu: &GameMenu) -> Option<&MenuItem> {
    menu.items.iter().find(|i| matches!(i.kind, ItemKind::List { .. }))
}

/// How many rows a menu's listbox shows (SHOWN without one).
fn shown_rows(cm: Option<&CampaignMenus>) -> usize {
    cm.and_then(|cm| cm.menus.menus.get(&campaign::M_SLOT)).and_then(listbox).map_or(SHOWN, |i| match i.kind {
        ItemKind::List { rows, .. } => (rows as usize).max(1),
        _ => SHOWN,
    })
}

/// Build the editor menu's screen `page` (play_menu.rs `build` calls it when the menu changes), its
/// animations running from when it opened (the menu's Clock); the first button's slide sound as the menu
/// itself has just `opened`.
#[allow(clippy::too_many_arguments)]
pub(super) fn build(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, assets: &Assets2, sfx: &Sfx, state: &State, page: Page,
                    data: Option<&EditorMenus>, grounds: Option<&Grounds>, now: f32, opened: bool) {
    let menu_of = |m: u32| {
        let found = cm.menus.menus.get(&m);
        if found.is_none() {
            eprintln!("menu: game-options has no menu h_{m:08x}");
        }
        found
    };
    match page {
        Page::Menu => {
            let Some(base) = menu_of(campaign::M_TYPE) else { return };
            build_menu(commands, screen, cm, assets, sfx, &derive(base), state.entry, now, opened);
        }
        Page::Create => {
            let Some(menu) = menu_of(campaign::M_SLOT) else { return };
            build_create(commands, screen, cm, assets, menu, &state.create, data, grounds);
        }
        Page::Load => {
            let Some(menu) = menu_of(campaign::M_SLOT) else { return };
            build_load(commands, screen, cm, assets, menu, &state.load, data, now);
        }
        Page::Import => {
            let Some(menu) = menu_of(campaign::M_SLOT) else { return };
            build_import(commands, screen, cm, assets, menu, state.import, data, now);
        }
        Page::Rename => {
            let Some(menu) = menu_of(campaign::M_NAME) else { return };
            let old = state.rename.old.as_ref().map_or(String::new(), |m| cut(&m.name, ASK_MOST));
            build_rename(commands, screen, cm, assets, menu, &state.rename, &format!("A new name for the saved map \"{old}\""));
        }
        Page::Name => {
            let Some(menu) = menu_of(campaign::M_NAME) else { return };
            build_rename(commands, screen, cm, assets, menu, &state.rename, NAME_ABOUT);
        }
    }
}

/// The menu (`Page::Menu`): CAMPAIGN TYPE's drawing of the derived menu (`derive`), as the MULTIPLAYER
/// submenu's (the panel, the buttons, the texts, the legends), with `pick` selected; each button and
/// legend a mouse target.
#[allow(clippy::too_many_arguments)]
fn build_menu(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, assets: &Assets2, sfx: &Sfx, menu: &GameMenu, pick: usize, now: f32,
              opened: bool) {
    let none = |_: u32| None;
    campaign::pictures(commands, screen, cm, menu, menu.at, &none, None);
    let word = |id: u32| entry_words(id).map_or_else(|| campaign::string(&assets.strings, id), str::to_string);
    let hidden = campaign::buttons_worded(commands, screen, cm, menu, pick, now, &word);
    let filled = |name: u32| -> Option<Option<String>> {
        let item = menu.items.iter().find(|i| i.name == name)?;
        match item.kind {
            ItemKind::Text(_) if item.style == campaign::STYLE_TYPED => Some(Some(EDITOR.text(&assets.strings))),
            ItemKind::Text(id) => entry_words(id).map(|w| Some(w.to_string())),
            _ => None,
        }
    };
    campaign::texts(commands, screen, cm, &assets.strings, menu, menu.at, &hidden, &filled);
    for (k, item) in menu.items.iter().filter(|i| matches!(i.kind, ItemKind::Button { .. })).enumerate() {
        target(commands, screen, menu.at + item.at, item.size, Target::Entry(k));
    }
    data_legend(commands, screen, cm, assets, menu, I_LEGEND_A, Ask::Select, true);
    data_legend(commands, screen, cm, assets, menu, I_LEGEND_B, Ask::Back, true);
    if opened && menu.items.iter().any(|i| i.anims.first() == Some(&campaign::ANIM_SLIDE[0])) {
        // the first button's translation-anim sound (h_e2027fa6's h_e8ace091)
        play(commands, sfx, SND_SLIDE);
    }
}

/// The words of CREATE LEVEL's rows' values: the size, the ground (the checker, a texture by its level's
/// archive and its place there, `zone:n` as BF_EDITOR_GROUND's `paint` names it, or the list still
/// coming), and the name (NO_NAME with none: #690).
fn create_values(c: &Create, grounds: Option<&Grounds>) -> [String; 3] {
    let size = SIZES[c.size.min(SIZES.len() - 1)];
    let ground = match grounds {
        Some(g) if g.scanned => match g.row(c.ground.min(g.count() - 1)) {
            Some(r) => format!("{}:{}", r.key.zone, r.index),
            None => CHECKER.to_string(),
        },
        _ => "Listing...".to_string(),
    };
    let name = if c.name.is_empty() { NO_NAME.to_string() } else { c.name.clone() };
    [format!("{size:.0} x {size:.0} m"), ground, name]
}

/// A layer of a level's terrain in words (play_editor_paint.rs `layer_word`): its ground, or its place over it.
fn layer_word(layer: usize) -> String {
    if layer == 0 { "ground".into() } else { format!("layer {layer}") }
}

/// CREATE LEVEL (`Page::Create`, see the module notes): SELECT CAMPAIGN's panel and legends A (grey while
/// the textures are listing: A can't build yet) and B, the typed title, the description, the three rows
/// (each a mouse target, the selected spinner's arrows too: the Name row has none, its value the name
/// typed, as wide as the value box), the texture's picture and the lines about the choice, and the keys
/// line (the Name row's own while it's selected, #690).
#[allow(clippy::too_many_arguments)]
fn build_create(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, assets: &Assets2, menu: &GameMenu, c: &Create, data: Option<&EditorMenus>,
                grounds: Option<&Grounds>) {
    frame(commands, screen, cm, assets, menu, Some(ENTRIES[CREATE].word));
    about(commands, screen, cm, CREATE_ABOUT, ABOUT_AT, ABOUT_SIZE, None);
    let (label, value) = (style(cm, STYLE_LABEL), style(cm, STYLE_CONTROL));
    let listing = !grounds.is_some_and(|g| g.scanned);
    for (k, (name, words)) in CREATE_ROWS.iter().zip(create_values(c, grounds)).enumerate() {
        let y = LABEL_AT.y + k as f32 * PITCH;
        let on = k == c.row;
        let enabled = !(k == GROUND_ROW && listing);
        let spinner = k != NAME_ROW;
        let tint = |s: &MenuStyle| colour(if !enabled { s.disabled } else if on { s.selected.or(s.color) } else { s.color });
        let (l, _) = campaign::line_in(commands, screen, name, Vec2::new(LABEL_AT.x, y), LABEL_SIZE, fonts::record_of(&label), tint(&label),
                                       Some(Color::BLACK), label.align);
        let record = fonts::record_of(&value);
        let shown = fit(record, &words, if spinner { CONTROL_SIZE.x - 2.0 * ARROW_SIZE } else { CONTROL_SIZE.x });
        let (v, _) = campaign::line_in(commands, screen, &shown, Vec2::new(CONTROL_X, y), CONTROL_SIZE, record, tint(&value), Some(Color::BLACK), (2, 2));
        commands.entity(l).insert(FadeIn);
        commands.entity(v).insert(FadeIn);
        target(commands, screen, Vec2::new(LABEL_AT.x, y), Vec2::new(CONTROL_X + CONTROL_SIZE.x - LABEL_AT.x, LABEL_SIZE.y), Target::Field(k));
        if on && enabled && spinner {
            // the spinner's arrows at the value box's ends (texture-1 at its own 32 x 32, the right one
            // mirrored), as the OPTIONS screen draws its selected spinner's
            if let Some((image, _)) = cm.images.get(&value.textures[0]) {
                let top = y + (CONTROL_SIZE.y - ARROW_SIZE) * 0.5;
                for (x, right) in [(CONTROL_X, false), (CONTROL_X + CONTROL_SIZE.x - ARROW_SIZE, true)] {
                    campaign::picture(commands, screen, image, Vec2::new(x, top), Vec2::splat(ARROW_SIZE), Color::WHITE, right, true);
                    target(commands, screen, Vec2::new(x, top), Vec2::splat(ARROW_SIZE), Target::Value(k, right));
                }
            }
        }
    }
    // the choice in words, and the texture's picture
    let size = SIZES[c.size.min(SIZES.len() - 1)];
    let mut info = vec![format!("{size:.0} m a side, its points {} m apart", spacing_for(size))];
    match grounds.filter(|g| g.scanned).and_then(|g| g.row(c.ground.min(g.count() - 1))) {
        Some(r) => {
            let title = data.and_then(|d| d.level(&r.key.zone)).map_or(r.title.clone(), |l| l.title.clone());
            info.push(title);
            info.push(format!("its {}, a repeat every {:.1} m", layer_word(r.layer), r.repeat));
            info.push(format!("texture h_{:08x}", r.texture));
            if let Some(p) = &r.picture {
                let edge = Vec2::splat(PICTURE_PX as f32);
                campaign::picture(commands, screen, p, PICTURE_AT, edge, Color::WHITE, false, false);
            }
        }
        None if listing => info.push("Listing every level's ground textures...".into()),
        None => info.push("The test floor's own checker".into()),
    }
    let record = fonts::record_of(&style(cm, STYLE_ABOUT));
    for (k, line) in info.iter().enumerate() {
        let at = INFO_AT + Vec2::new(0.0, k as f32 * INFO_SIZE.y);
        about(commands, screen, cm, &fit(record, line, INFO_SIZE.x), at, INFO_SIZE, None);
    }
    about(commands, screen, cm, if c.row == NAME_ROW { NAME_KEYS } else { CREATE_KEYS }, DETAIL_AT, DETAIL_SIZE, None);
    // (A on the Name row opens its keyboard, the list in or not)
    data_legend(commands, screen, cm, assets, menu, I_LEGEND_A, Ask::Select, !listing || c.row == NAME_ROW);
    data_legend(commands, screen, cm, assets, menu, I_LEGEND_B, Ask::Back, true);
}

/// LOAD LEVEL (`Page::Load`, see the module notes): SELECT CAMPAIGN's panel, list and legends (its Delete
/// for X, and a Y Rename; with no map, A, X and Y grey), the typed title, the line over the list (the
/// folder, or what was just done: one line, cut with `...` where it's longer, so it stays off the list's
/// arrow), the map picked's level and file under it. While the delete question is up it takes the whole screen,
/// as the Video tab's "Keep these settings?" and the pause menu's boxes do (play_settings_menu.rs
/// `build`): the page isn't drawn behind it, where the list's rows would show through the box's title.
#[allow(clippy::too_many_arguments)]
fn build_load(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, assets: &Assets2, menu: &GameMenu, load: &Load, data: Option<&EditorMenus>,
              now: f32) {
    if let Some(m) = load.picked().filter(|_| load.asking) {
        question(commands, screen, cm, assets, &format!("Delete the saved map \"{}\"? Y/N", cut(&m.name, ASK_MOST)));
        return;
    }
    frame(commands, screen, cm, assets, menu, Some(ENTRIES[LOAD].word));
    let record = fonts::record_of(&style(cm, STYLE_ABOUT));
    let top = match (&load.note, &load.dir) {
        (Some(n), _) => (fit(record, &n.text, ABOUT_SIZE.x), n.refused.then_some(REFUSED)),
        (None, Some(d)) => (fit_left(record, &format!("Saved maps in {}", d.display()), ABOUT_SIZE.x), None),
        (None, None) => (NO_FOLDER.into(), None),
    };
    about(commands, screen, cm, &top.0, ABOUT_AT, ABOUT_SIZE, top.1);
    let some = !load.maps.is_empty();
    if let Some(item) = listbox(menu) {
        if some {
            let rows: Vec<String> = load.maps.iter().map(|m| m.name.clone()).collect();
            list_rows(commands, screen, cm, menu.at, item, &rows, load.list, now);
        } else {
            empty_list(commands, screen, cm, menu.at, item, if load.dir.is_some() { "No saved maps yet" } else { "No maps folder" });
        }
    }
    let detail = match load.picked() {
        Some(m) => {
            let level = data.and_then(|d| d.level(&m.level)).map_or(m.level.clone(), |l| format!("{} ({})", l.title, l.zone));
            let file = m.path.file_name().map_or(String::new(), |f| f.to_string_lossy().into_owned());
            format!("On {level}; file {file}")
        }
        None => SAVE_FIRST.into(),
    };
    about(commands, screen, cm, &fit(record, &detail, DETAIL_SIZE.x), DETAIL_AT, DETAIL_SIZE, None);
    data_legend(commands, screen, cm, assets, menu, I_LEGEND_A, Ask::Select, some);
    data_legend(commands, screen, cm, assets, menu, I_LEGEND_B, Ask::Back, true);
    // (the legends show the pad's buttons, as all the front end's do: X's key is Delete, whose prompt
    // says DEL once the legends follow the device in use, #461)
    if let Some(item) = legend_item(menu, I_DELETE) {
        let x = match item.kind {
            ItemKind::Legend { button, .. } => campaign::string(&assets.strings, button).chars().next().unwrap_or('C'),
            _ => 'C',
        };
        own_legend(commands, screen, cm, menu.at, item, x, "Delete", some, Ask::Delete);
        let y = campaign::string(&assets.strings, S_Y_BUTTON).chars().next().unwrap_or('D');
        let rename = MenuItem { at: Y_LEGEND_AT - menu.at, size: Y_LEGEND_SIZE, ..item.clone() };
        own_legend(commands, screen, cm, menu.at, &rename, y, "Rename", some, Ask::Rename);
    }
}

/// The delete question (see the module notes): game-options' message box (h_0ec41ef2) where the menu
/// system puts it (play_endmenu.rs BOX_AT), drawn as the Video tab's "Keep these settings?" is
/// (play_settings_menu.rs `keep_box`): its frame, the title "Attention", `message`, and its A and B
/// legends saying the string table's Yes and No, each a mouse target.
fn question(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, assets: &Assets2, message: &str) {
    let Some(menu) = cm.menus.menus.get(&super::options::M_MESSAGE_BOX) else {
        eprintln!("menu: game-options has no message box (h_{:08x}) for the delete question", super::options::M_MESSAGE_BOX);
        return;
    };
    let none = |_: u32| None;
    campaign::pictures(commands, screen, cm, menu, endmenu::BOX_AT, &none, None);
    for item in &menu.items {
        let st = style(cm, item.style);
        match &item.kind {
            ItemKind::Text(_) => {
                let (text, st, tint) = if item.name == h("Title") {
                    (campaign::string(&assets.strings, super::options::S_ATTENTION),
                     MenuStyle { font: Some((0, 16.0)), color: Some([180, 180, 230, 255]), edge: None, ..default() }, None)
                } else {
                    let normal = st.color.map(|c| vec![campaign::rgba(c)]);
                    (message.to_string(), st, normal)
                };
                endmenu::text_item(commands, screen, endmenu::BOX_AT, item, &st, &text, tint, 0.0);
            }
            ItemKind::Legend { button, .. } => {
                // (the box's A legend says yes, its B no: by their buttons, the string table's "A" and "B")
                let yes = *button == S_A_BUTTON;
                let letter = campaign::string(&assets.strings, *button).chars().next().unwrap_or(if yes { 'A' } else { 'B' });
                let word = campaign::string(&assets.strings, if yes { S_YES } else { S_NO });
                own_legend(commands, screen, cm, endmenu::BOX_AT, item, letter, &word, true, if yes { Ask::Yes } else { Ask::No });
            }
            _ => {}
        }
    }
}

/// IMPORT LEVEL (`Page::Import`, see the module notes): SELECT CAMPAIGN's panel, list and A and B
/// legends, the typed title, the line over the list, and the level picked's kind and archive under it.
#[allow(clippy::too_many_arguments)]
fn build_import(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, assets: &Assets2, menu: &GameMenu, at: List, data: Option<&EditorMenus>,
                now: f32) {
    frame(commands, screen, cm, assets, menu, Some(ENTRIES[IMPORT].word));
    about(commands, screen, cm, IMPORT_ABOUT, ABOUT_AT, ABOUT_SIZE, None);
    let levels = data.map(|d| d.imports()).unwrap_or_default();
    if let Some(item) = listbox(menu) {
        if levels.is_empty() {
            empty_list(commands, screen, cm, menu.at, item, "No levels in the game's list");
        } else {
            let rows: Vec<String> = levels.iter().map(|l| l.row.clone()).collect();
            list_rows(commands, screen, cm, menu.at, item, &rows, at, now);
        }
    }
    if let Some(l) = levels.get(at.pick) {
        let kind = match l.group {
            "squad deathmatch" => "A squad deathmatch map",
            "deathmatch" => "A deathmatch arena",
            "missions" => "A mission's zone",
            other => other,
        };
        let record = fonts::record_of(&style(cm, STYLE_ABOUT));
        about(commands, screen, cm, &fit(record, &format!("{kind}: {}", l.zone), DETAIL_SIZE.x), DETAIL_AT, DETAIL_SIZE, None);
    }
    data_legend(commands, screen, cm, assets, menu, I_LEGEND_A, Ask::Select, !levels.is_empty());
    data_legend(commands, screen, cm, assets, menu, I_LEGEND_B, Ask::Back, true);
}

/// The rename (`Page::Rename`, see the module notes) and the new map's name (`Page::Name`, #690): ENTER
/// NAME's panel, typed title, keyboard (the name as edited, not standing selected: a key adds to it) and
/// legends, the line `line` saying whose name it is, or (in red) why the last one was refused (one line,
/// cut with `...` where it's longer); each key a mouse target.
fn build_rename(commands: &mut Commands, screen: Entity, cm: &CampaignMenus, assets: &Assets2, menu: &GameMenu, r: &Rename, line: &str) {
    frame(commands, screen, cm, assets, menu, None);
    match &r.refusal {
        Some(why) => about(commands, screen, cm, &fit(fonts::record_of(&style(cm, STYLE_ABOUT)), why, ABOUT_SIZE.x), ABOUT_AT, ABOUT_SIZE, Some(REFUSED)),
        None => about(commands, screen, cm, line, ABOUT_AT, ABOUT_SIZE, None),
    }
    // (an apostrophe drawn as ´, which the field's font has: #794)
    campaign::keyboard(commands, screen, cm, &assets.strings, menu, &text_entry::shown(&r.name), false, r.key, r.extra, &[]);
    if let Some((item, kb)) = keyboard_of(menu) {
        for (k, (at, size)) in campaign::key_boxes(kb, menu.at + item.at, item.size).into_iter().enumerate() {
            target(commands, screen, at, size, Target::Key(k));
        }
    }
    data_legend(commands, screen, cm, assets, menu, I_LEGEND_A, Ask::Select, true);
    data_legend(commands, screen, cm, assets, menu, I_LEGEND_B, Ask::Back, true);
}

/// A menu's keyboard item and its data (ENTER NAME's), if it has one.
fn keyboard_of(menu: &GameMenu) -> Option<(&MenuItem, &Keyboard)> {
    menu.items.iter().find_map(|i| match &i.kind {
        ItemKind::Keyboard(kb) => Some((i, kb)),
        _ => None,
    })
}

// ---------------------------------------------------------------------------------------------
// Input

/// The mouse on one of the menu's targets (play_menu.rs `input`, for a press or, the cursor moved, a
/// hover): pointing picks an entry, an IMPORT LEVEL row, a key or a CREATE LEVEL row; clicking does that
/// and selects it (a click on the Name row opens its keyboard), or steps a list or a spinner by its
/// arrow, or asks what a legend says; LOAD LEVEL's
/// rows go by clicks alone (`row_point`). Made into the frame's asks (`asked`) where a key would do the
/// same. The menu is changed only when something is (it's built again when it is); a pick moved on LOAD
/// LEVEL takes the note about the last one away.
pub(super) fn point(commands: &mut Commands, menu: &mut ResMut<Menu>, sfx: &Sfx, t: Target, click: bool, asked: &mut Asked) {
    let Screen::Editor(page) = menu.screen else { return };
    let asking = page == Page::Load && menu.editor.load.asking;
    let mut moved = false;
    match t {
        Target::Entry(k) if page == Page::Menu => {
            if k != menu.editor.entry {
                menu.editor.entry = k;
                moved = true;
            }
            asked.select |= click;
        }
        Target::Row(k) if (page == Page::Load && !asking) || page == Page::Import => {
            let pick = if page == Page::Load { menu.editor.load.list.pick } else { menu.editor.import.pick };
            let (to, select) = row_point(page, pick, k, click);
            if to {
                if page == Page::Load {
                    menu.editor.load.list.pick = k;
                    menu.editor.load.note = None;
                } else {
                    menu.editor.import.pick = k;
                }
                moved = true;
            }
            asked.select |= select;
        }
        Target::Arrow(up) if click && !asking => {
            asked.up |= up;
            asked.down |= !up;
        }
        Target::Legend(a) if click => match a {
            Ask::Select | Ask::Yes => asked.select = true,
            Ask::Back | Ask::No => asked.back = true,
            Ask::Delete => asked.delete = true,
            Ask::Rename => asked.y = true,
        },
        Target::Key(k) if typing(page) => {
            if k != menu.editor.rename.key {
                menu.editor.rename.key = k;
                moved = true;
            }
            asked.select |= click;
        }
        // (a click on the Name row opens its keyboard, as A there does: #690)
        Target::Field(NAME_ROW) if click && page == Page::Create => {
            if menu.editor.create.row != NAME_ROW {
                menu.editor.create.row = NAME_ROW;
            }
            asked.select = true;
        }
        Target::Field(row) if page == Page::Create && row != menu.editor.create.row => {
            menu.editor.create.row = row;
            moved = true;
        }
        Target::Value(row, right) if click && page == Page::Create => {
            if row != menu.editor.create.row {
                menu.editor.create.row = row;
            }
            asked.left |= !right;
            asked.right |= right;
        }
        _ => {}
    }
    if moved {
        play(commands, sfx, SND_MOVE);
    }
}

/// What the mouse on list row `k` does (`point`), `pick` being the row picked now: whether it moves the
/// pick there, and whether it chooses the row (as A). On LOAD LEVEL a click picks a row and a click on
/// the row picked chooses it, pointing does nothing (#309's review: its Delete and Rename act on the row
/// picked, which pointing had moved to the last row the pointer crossed on its way to their legends,
/// under the list); on IMPORT LEVEL, as on the main menu, pointing picks and a click chooses.
fn row_point(page: Page, pick: usize, k: usize, click: bool) -> (bool, bool) {
    match page {
        Page::Load => (click && k != pick, click && k == pick),
        _ => (k != pick, click),
    }
}

/// The editor menu's screens take the frame's presses (see the module notes); `strings` the string
/// table (the rename's keys' words).
pub(super) fn input(commands: &mut Commands, menu: &mut Menu, asked: &Asked, sfx: &Sfx, next: &mut NextState<super::super::AppState>, p: &EditorParams,
                    strings: &HashMap<u32, String>) {
    let Screen::Editor(page) = menu.screen else { return };
    match page {
        Page::Menu => menu_input(commands, menu, asked, sfx, next, p),
        Page::Create => create_input(commands, menu, asked, sfx, next, p),
        Page::Load => load_input(commands, menu, asked, sfx, next, p),
        Page::Import => import_input(commands, menu, asked, sfx, next, p),
        Page::Rename | Page::Name => rename_input(commands, menu, asked, sfx, p, strings),
    }
}

/// TEST LEVEL: the test map in the map editor (behind LOADING, as #193's EDITOR opened it, its floor not
/// bare: play.rs `bare_floor`), the menu on that entry for the way back; BF_MENU_GO's on the main menu's
/// EDITOR too (play_menu.rs `shot`).
pub(super) fn test_level(commands: &mut Commands, menu: &mut Menu, next: &mut NextState<super::super::AppState>) {
    menu.editor.entry = TEST;
    super::super::set_bare_floor(false);
    super::start_loading(commands, menu, next, super::super::editor::TEST_LEVEL, false, super::For::Editor, None);
}

/// The menu: up and down move the selection (round at the ends, `campaign::step_pick`), A opens the entry's screen or
/// (TEST LEVEL) loads the test map into the editor, B goes back to the main menu on EDITOR (no sound: the
/// main menu plays its opening ones).
fn menu_input(commands: &mut Commands, menu: &mut Menu, asked: &Asked, sfx: &Sfx, next: &mut NextState<super::super::AppState>, p: &EditorParams) {
    let mut pick = menu.editor.entry.min(ENTRIES.len() - 1);
    if campaign::step_pick(commands, sfx, &mut pick, ENTRIES.len(), asked) {
        menu.editor.entry = pick;
    } else if asked.select {
        play(commands, sfx, SND_SELECT);
        match pick {
            CREATE => {
                menu.editor.create.row = 0;
                menu.screen = Screen::Editor(Page::Create);
            }
            LOAD => open_load(menu, p.cm.as_deref()),
            IMPORT => {
                let n = p.data.as_deref().map_or(0, |d| d.imports().len());
                menu.editor.import.keep(n, shown_rows(p.cm.as_deref()));
                menu.screen = Screen::Editor(Page::Import);
            }
            _ => test_level(commands, menu, next),
        }
    } else if asked.back {
        menu.screen = Screen::Main;
        menu.main = main_entry();
    }
}

/// LOAD LEVEL opens: the maps folder (`editor_maps::folder`: BF_MAPS_DIR's in a test run, none without
/// it) listed anew, the pick held to it, no question up and no note.
fn open_load(menu: &mut Menu, cm: Option<&CampaignMenus>) {
    let load = &mut menu.editor.load;
    load.dir = editor_maps::folder();
    load.asking = false;
    load.note = None;
    load.relist(None);
    load.list.keep(load.maps.len(), shown_rows(cm));
    menu.screen = Screen::Editor(Page::Load);
}

/// A list's step (up or down, as the game's listbox it is drawn as takes it: silent at the ends and
/// with nothing in it, `campaign::step_listbox`; #797): whether one was asked.
fn step_list(commands: &mut Commands, sfx: &Sfx, list: &mut List, n: usize, shown: usize, asked: &Asked) -> bool {
    let mut pick = list.pick;
    if !campaign::step_listbox(commands, sfx, &mut pick, n, asked) {
        return false;
    }
    list.pick = pick;
    list.keep(n, shown);
    true
}

/// CREATE LEVEL: up and down the rows (round at the ends), left and right the row's value (round its choices, the change
/// sound; the Name row has none to step, the error sound), LB and RB the ground a level's textures at a
/// time, A on the Name row opens its keyboard (`start_name`, #690), A on another builds the map on the
/// bare test floor (play.rs `bare_floor`; the error sound while the list of textures is still coming),
/// named if a name was given (checked again, `name_free`: one taken since opens its keyboard, refused),
/// B back to the menu. The ground chosen is held within the list once it's
/// in, not before (#309's review: a key pressed while it was listing had put it back on the checker).
fn create_input(commands: &mut Commands, menu: &mut Menu, asked: &Asked, sfx: &Sfx, next: &mut NextState<super::super::AppState>, p: &EditorParams) {
    let grounds: &Grounds = &p.grounds;
    let listed = grounds.scanned;
    let choices = if listed { grounds.count() } else { 1 };
    let c = &mut menu.editor.create;
    if listed {
        c.ground = c.ground.min(choices - 1);
    }
    let mut row = c.row;
    if campaign::step_pick(commands, sfx, &mut row, CREATE_ROWS.len(), asked) {
        c.row = row;
    } else if asked.left || asked.right {
        let d: isize = if asked.left { -1 } else { 1 };
        let step = |v: usize, n: usize| (v as isize + d).rem_euclid(n.max(1) as isize) as usize;
        if c.row == SIZE_ROW {
            c.size = step(c.size, SIZES.len());
            play(commands, sfx, SND_CHANGE);
        } else if c.row == GROUND_ROW && listed {
            c.ground = step(c.ground, choices);
            play(commands, sfx, SND_CHANGE);
        } else if !asked.repeat {
            // (no value to step: a held direction's repeat stays silent, #882)
            play(commands, sfx, SND_ERROR);
        }
    } else if asked.tab_prev || asked.tab_next {
        if listed {
            c.row = GROUND_ROW;
            c.ground = grounds.level_step(c.ground, if asked.tab_prev { -1 } else { 1 });
            play(commands, sfx, SND_CHANGE);
        } else {
            play(commands, sfx, SND_ERROR);
        }
    } else if asked.select && c.row == NAME_ROW {
        start_name(menu, p.cm.as_deref());
        play(commands, sfx, SND_SELECT);
    } else if asked.select {
        if !listed {
            play(commands, sfx, SND_ERROR);
            return;
        }
        let size = SIZES[c.size.min(SIZES.len() - 1)];
        let spacing = spacing_for(size);
        let row = grounds.row(c.ground);
        let paint = row.map(|r| r.key.clone());
        let words = match row {
            Some(r) => format!("a {size:.0} m ground of {} {}", r.key.zone, layer_word(r.layer)),
            None => format!("a {size:.0} m ground"),
        };
        let name = Some(c.name.clone()).filter(|n| !n.is_empty());
        // (the name checked again: the maps folder may have changed since DONE took it, a saved map
        // renamed to it on LOAD LEVEL say; refused, its keyboard opens on it, saying why in red)
        if let Some(Err(why)) = name.as_deref().map(name_free) {
            println!("editor menu: CREATE LEVEL: the name \"{}\" refused: {why}", c.name);
            start_name(menu, p.cm.as_deref());
            menu.editor.rename.refusal = Some(why);
            play(commands, sfx, SND_ERROR);
            return;
        }
        let named = name.as_ref().map_or(String::new(), |n| format!(", named \"{n}\""));
        println!("editor menu: CREATE LEVEL: the test map with {words} ({spacing} m apart){named}");
        play(commands, sfx, SND_SELECT);
        commands.insert_resource(Then(Start::Create { size, spacing, paint, words, name }));
        super::super::set_bare_floor(true);
        super::start_loading(commands, menu, next, super::super::editor::TEST_LEVEL, false, super::For::Editor, None);
    } else if asked.back {
        menu.screen = Screen::Editor(Page::Menu);
    }
}

/// LOAD LEVEL: with the delete question up, A or Y deletes the map and B or N doesn't; else up and down
/// the list (a pick moved takes the note about the last one away), A loads the map picked (its file
/// read and checked first: one that can't be is refused on the line over the list; its floor bare if
/// it says so, play.rs `bare_floor`), X (the pad's, the Delete key) asks to delete it, Y renames it, B
/// back to the menu. With no map, A, X and Y give the error sound (Up and Down nothing, as a listbox: #797).
fn load_input(commands: &mut Commands, menu: &mut Menu, asked: &Asked, sfx: &Sfx, next: &mut NextState<super::super::AppState>, p: &EditorParams) {
    let shown = shown_rows(p.cm.as_deref());
    let load = &mut menu.editor.load;
    let n = load.maps.len();
    if load.asking {
        if asked.select || asked.y {
            load.asking = false;
            let Some(m) = load.picked().cloned() else { return };
            match load.dir.as_deref().ok_or_else(|| "this run has no maps folder".to_string()).and_then(|d| delete_map(d, &m)) {
                Ok(()) => {
                    println!("editor menu: deleted the saved map \"{}\" ({})", m.name, m.path.display());
                    load.relist(None);
                    load.note = Some(Note { text: format!("Deleted the saved map \"{}\"", cut(&m.name, ASK_MOST)), refused: false });
                    play(commands, sfx, SND_SELECT);
                }
                Err(why) => {
                    println!("editor menu: the saved map \"{}\" not deleted: {why}", m.name);
                    load.note = Some(Note { text: format!("\"{}\" not deleted: {why}", cut(&m.name, ASK_MOST)), refused: true });
                    play(commands, sfx, SND_ERROR);
                }
            }
        } else if asked.back || asked.n {
            load.asking = false;
        }
        return;
    }
    let was = load.list.pick;
    if step_list(commands, sfx, &mut load.list, n, shown, asked) {
        if load.list.pick != was {
            load.note = None;
        }
        return;
    }
    let picked = load.picked().cloned();
    if asked.select {
        let Some(m) = picked else {
            play(commands, sfx, SND_ERROR);
            return;
        };
        let known = |level: &str| p.data.as_deref().is_none_or(|d| d.level(level).is_some());
        match editor_maps::read_file(&m.path) {
            Ok((file, problems)) if known(&file.level) => {
                println!("editor menu: LOAD LEVEL: {} (\"{}\") to be loaded on {}", m.path.display(), file.name, file.level);
                play(commands, sfx, SND_SELECT);
                let level = file.level.clone();
                super::super::set_bare_floor(file.bare);
                commands.insert_resource(Then(Start::Load { file, path: m.path.clone(), problems }));
                super::start_loading(commands, menu, next, &level, false, super::For::Editor, None);
            }
            Ok((file, _)) => {
                let level = editor_maps::clean_name(&file.level);
                println!("editor menu: {} not loaded: its level {level} isn't one the level list has", m.path.display());
                load.note = Some(Note { text: format!("\"{}\" not loaded: no level {level}", cut(&m.name, ASK_MOST)), refused: true });
                play(commands, sfx, SND_ERROR);
            }
            Err(why) => {
                println!("editor menu: {} not loaded: {why}", m.path.display());
                load.note = Some(Note { text: format!("\"{}\" not loaded: {why}", cut(&m.name, ASK_MOST)), refused: true });
                play(commands, sfx, SND_ERROR);
            }
        }
    } else if asked.x || asked.delete {
        if picked.is_some() {
            load.asking = true;
            play(commands, sfx, SND_SELECT);
        } else {
            play(commands, sfx, SND_ERROR);
        }
    } else if asked.y {
        match picked {
            Some(m) => {
                start_rename(menu, m, p.cm.as_deref());
                play(commands, sfx, SND_SELECT);
            }
            None => play(commands, sfx, SND_ERROR),
        }
    } else if asked.back {
        menu.screen = Screen::Editor(Page::Menu);
    }
}

/// The rename of saved map `m` opens: its name to edit, the keyboard's DONE selected (as ENTER NAME
/// opens on it), no refusal.
fn start_rename(menu: &mut Menu, m: Saved, cm: Option<&CampaignMenus>) {
    menu.editor.rename = Rename { name: m.name.clone(), old: Some(m), key: done_key(cm), extra: false, refusal: None };
    menu.screen = Screen::Editor(Page::Rename);
}

/// ENTER NAME's DONE key (its index in the keyboard's data; 0 without one), which its keyboard opens on.
fn done_key(cm: Option<&CampaignMenus>) -> usize {
    cm.and_then(|cm| cm.menus.menus.get(&campaign::M_NAME)).and_then(keyboard_of)
        .and_then(|(_, kb)| kb.keys.iter().position(|k| k.label == campaign::KEY_DONE)).unwrap_or(0)
}

/// The new map's name opens (CREATE LEVEL's Name row, #690): the rename's keyboard on the name given so
/// far (none at first), DONE selected, no refusal.
fn start_name(menu: &mut Menu, cm: Option<&CampaignMenus>) {
    menu.editor.rename = Rename { name: menu.editor.create.name.clone(), old: None, key: done_key(cm), extra: false, refusal: None };
    menu.screen = Screen::Editor(Page::Name);
}

/// IMPORT LEVEL: up and down the list, A opens the editor on the level picked (through LOADING), B back
/// to the menu.
fn import_input(commands: &mut Commands, menu: &mut Menu, asked: &Asked, sfx: &Sfx, next: &mut NextState<super::super::AppState>, p: &EditorParams) {
    let levels = p.data.as_deref().map(|d| d.imports()).unwrap_or_default();
    let mut list = menu.editor.import;
    if step_list(commands, sfx, &mut list, levels.len(), shown_rows(p.cm.as_deref()), asked) {
        menu.editor.import = list;
    } else if asked.select {
        match levels.get(list.pick) {
            Some(l) => {
                println!("editor menu: IMPORT LEVEL: {} ({})", l.zone, l.title);
                play(commands, sfx, SND_SELECT);
                let zone = l.zone.clone();
                super::super::set_bare_floor(false);
                super::start_loading(commands, menu, next, &zone, false, super::For::Editor, None);
            }
            None => play(commands, sfx, SND_ERROR),
        }
    } else if asked.back {
        menu.screen = Screen::Editor(Page::Menu);
    }
}

/// The rename: the d-pad over the keys (round at the edges, as ENTER NAME's), A types the key selected
/// (BACK takes a letter off, EXTRA ALPHA switches the set, SPACE adds a space, DONE takes the name), the
/// keyboard's letters type (those the field can draw, text_entry's `field_char`, #794: another is refused
/// with the error sound), Backspace takes one off, Enter takes the name, B (Esc) back to the list with the
/// map as it was. A name is RENAME_MOST characters at most (the error sound for more). The new map's name
/// (`Page::Name`, #690) is typed the same way: B goes back to CREATE LEVEL with the name as it was, DONE
/// takes it there (`finish_name`).
fn rename_input(commands: &mut Commands, menu: &mut Menu, asked: &Asked, sfx: &Sfx, p: &EditorParams, strings: &HashMap<u32, String>) {
    let Some((_, kb)) = p.cm.as_deref().and_then(|cm| cm.menus.menus.get(&campaign::M_NAME)).and_then(keyboard_of) else { return };
    let Screen::Editor(page) = menu.screen else { return };
    let r = &mut menu.editor.rename;
    if let Some(k) = campaign::key_step(kb, r.key, asked) {
        r.key = k;
        play(commands, sfx, SND_MOVE);
        return;
    }
    if asked.back {
        menu.screen = b_target(page);
        return;
    }
    let mut add = String::new();
    let mut done = asked.done;
    let mut erase = asked.erase;
    if asked.select {
        match kb.keys.get(r.key).map(|k| k.label) {
            Some(campaign::KEY_DONE) => done = true,
            Some(campaign::KEY_BACK) => erase = true,
            Some(campaign::KEY_EXTRA) => {
                r.extra = !r.extra;
                play(commands, sfx, SND_SELECT);
                return;
            }
            Some(campaign::KEY_SPACE) => add.push(' '),
            Some(label) => add.push_str(&campaign::key_word(strings, label, r.extra)),
            None => {}
        }
    }
    // (the PC's characters the field can draw, as every name field takes them, #794; the others refused)
    let typed: String = asked.typed.chars().filter_map(text_entry::field_char).collect();
    let refused = typed.chars().count() < asked.typed.chars().count();
    add.push_str(&typed);
    if erase {
        r.refusal = None;
        let sound = if r.name.pop().is_some() { SND_SELECT } else { SND_ERROR };
        play(commands, sfx, sound);
    } else if !add.is_empty() || refused {
        // (a red refusal goes once the name changes)
        if !add.is_empty() {
            r.refusal = None;
        }
        let room = RENAME_MOST.saturating_sub(r.name.chars().count());
        let n = add.chars().count();
        r.name.extend(add.chars().take(room));
        play(commands, sfx, if room >= n && !refused { SND_SELECT } else { SND_ERROR });
    } else if done && page == Page::Name {
        finish_name(commands, menu, sfx);
    } else if done {
        finish_rename(commands, menu, sfx);
    }
}

/// DONE on the new map's name (#690): the name (`clean_name`'s) taken back to CREATE LEVEL, on its Name
/// row; none if it's empty. A name a save of the new map would ask about (`clash`: another saved map's,
/// in any case, or one whose file holds another map or another file) is refused in red with the name
/// left to edit, as the rename refuses one, so the map's first Ctrl+S writes without a question. With no
/// maps folder (a test run without BF_MAPS_DIR) there's nothing to meet: taken, as the save will say.
fn finish_name(commands: &mut Commands, menu: &mut Menu, sfx: &Sfx) {
    let r = &mut menu.editor.rename;
    let name = editor_maps::clean_name(&r.name);
    let free = if name.is_empty() { Ok(()) } else { name_free(&name) };
    match free {
        Ok(()) => {
            match name.as_str() {
                "" => println!("editor menu: CREATE LEVEL: no name for the new map"),
                n => println!("editor menu: CREATE LEVEL: the new map's name \"{n}\""),
            }
            menu.editor.create.name = name;
            menu.editor.create.row = NAME_ROW;
            menu.screen = Screen::Editor(Page::Create);
            play(commands, sfx, SND_SELECT);
        }
        Err(why) => {
            println!("editor menu: CREATE LEVEL: the name \"{name}\" refused: {why}");
            r.refusal = Some(why);
            play(commands, sfx, SND_ERROR);
        }
    }
}

/// Whether the new map can take `name` (#690, not empty) without its first save asking: `clash` on the
/// maps folder as it is now (`editor_maps::folder`, listed anew). With no maps folder, nothing to meet.
/// Asked at DONE (`finish_name`) and again as A builds the map (`create_input`).
fn name_free(name: &str) -> Result<(), String> {
    match editor_maps::folder() {
        Some(dir) => clash(&dir, &editor_maps::list(Some(&dir)), name, None).map(|_| ()),
        None => Ok(()),
    }
}

/// DONE on the rename: the map renamed (`rename_map`), back to the list on it with a note saying so; or
/// the refusal said in red and the name left to edit. A name as it was goes back to the list as it was.
fn finish_rename(commands: &mut Commands, menu: &mut Menu, sfx: &Sfx) {
    let load = &mut menu.editor.load;
    let r = &mut menu.editor.rename;
    let Some(old) = r.old.clone() else { return };
    let result = match load.dir.as_deref() {
        Some(dir) => rename_map(dir, &load.maps, &old, &r.name),
        None => Err("this run has no maps folder".into()),
    };
    match result {
        Ok(Renamed::Same) => {
            play(commands, sfx, SND_SELECT);
            menu.screen = Screen::Editor(Page::Load);
        }
        Ok(Renamed::Done { name, path, left }) => {
            println!("editor menu: renamed the saved map \"{}\" ({}) to \"{name}\" ({})", old.name, old.path.display(), path.display());
            let mut text = format!("Renamed \"{}\" to \"{}\"", cut(&old.name, 30), cut(&name, 30));
            if let Some(why) = &left {
                println!("editor menu: its old file {} is still there: {why}", old.path.display());
                text = format!("Renamed to \"{}\", but its old file is still there: {why}", cut(&name, 30));
            }
            load.relist(Some(&name));
            load.note = Some(Note { text, refused: left.is_some() });
            play(commands, sfx, SND_SELECT);
            menu.screen = Screen::Editor(Page::Load);
        }
        Err(why) => {
            println!("editor menu: \"{}\" not renamed to \"{}\": {why}", old.name, r.name);
            r.refusal = Some(why);
            play(commands, sfx, SND_ERROR);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The maps folder: rename and delete

/// What a rename did: nothing (the name as it was, `clean_name`'s), or the map's new name and its file,
/// and, if the old file couldn't be taken away after the new one was written, why.
#[derive(Debug, PartialEq)]
enum Renamed {
    Same,
    Done { name: String, path: PathBuf, left: Option<String> },
}

/// A file's name, for a message.
fn file_word(path: &Path) -> String {
    path.file_name().map_or_else(|| path.display().to_string(), |n| n.to_string_lossy().into_owned())
}

/// Whether `path` is a file of the folder `dir` (both as the system has them, `canonicalize`: no `..`
/// or link takes it out): the only files a rename or a delete touches.
fn in_folder(dir: &Path, path: &Path) -> bool {
    match (std::fs::canonicalize(dir), path.parent().map(std::fs::canonicalize)) {
        (Ok(d), Some(Ok(p))) => d == p && path.is_file(),
        _ => false,
    }
}

/// Saved map `old` of the maps folder `dir` (its listing `maps`) renamed `typed` (`clean_name`'s): refused
/// for no name, for a name another saved map of the folder has (any case), where the new name's file
/// (`editor_maps::target`, #188's Save as rule) holds another map or a file that isn't a map file, and for
/// a file that isn't a map file (saying which). Else its file is written again with its `name` member's
/// value alone changed (`with_name`: every other byte as it was) under the new name's file name, then the
/// old file taken away; a new name whose file is its own (a change of case on Windows) is written in
/// place. A file with no name of its own is named by its file (the listing's `stem_of`), so it's moved
/// to the new name's file as it is (`fs::rename`: a change of case too), and a name its file name
/// wouldn't say is refused (#309's review: `Fort #2` makes `Fort _2.json`, which lists as `Fort _2`).
fn rename_map(dir: &Path, maps: &[Saved], old: &Saved, typed: &str) -> Result<Renamed, String> {
    let name = editor_maps::clean_name(typed);
    if name.is_empty() {
        return Err("A saved map needs a name".into());
    }
    if name == old.name {
        return Ok(Renamed::Same);
    }
    if !in_folder(dir, &old.path) {
        return Err(format!("{} isn't a file of the maps folder", file_word(&old.path)));
    }
    let own = std::fs::canonicalize(&old.path).map_err(|e| format!("{} can't be found: {e}", file_word(&old.path)))?;
    let path = clash(dir, maps, &name, Some((&old.path, &own)))?;
    let named = with_name(&read_text(&old.path)?, &name).map_err(|why| format!("{} {why}", file_word(&old.path)))?;
    let Some(text) = named else {
        let listed = editor_maps::stem_of(&path);
        if listed != name {
            return Err(format!("Its file has no name in it: \"{}\" would be listed as \"{}\"", cut(&name, 24), cut(&listed, 24)));
        }
        std::fs::rename(&old.path, &path).map_err(|e| format!("{} can't be renamed: {e}", file_word(&old.path)))?;
        return Ok(Renamed::Done { name, path, left: None });
    };
    let in_place = std::fs::canonicalize(&path).is_ok_and(|p| p == own);
    let to = if in_place { old.path.clone() } else { path };
    super::super::settings::write_atomically(&to, &text).map_err(|e| format!("{} can't be written: {e}", file_word(&to)))?;
    let left = if in_place { None } else { std::fs::remove_file(&old.path).err().map(|e| e.to_string()) };
    Ok(Renamed::Done { name, path: to, left })
}

/// Whether a map of the maps folder `dir` (its listing `maps`) can take the name `name` (`clean_name`'s,
/// not empty) without a save's question (#188's Save as rule): refused, saying why, where another saved
/// map has it (any case, whatever its file) or where its file (`editor_maps::target`) holds another map
/// or a file that isn't a map file; else the file it would be saved to. `own` is the map's own file as
/// listed and as the system has it (`canonicalize`), which it may keep: the rename's (`rename_map`); None
/// for the new map (#690, `finish_name`), which has none.
fn clash(dir: &Path, maps: &[Saved], name: &str, own: Option<(&Path, &Path)>) -> Result<PathBuf, String> {
    if let Some(other) = maps.iter().find(|m| own.is_none_or(|o| m.path != o.0) && m.name.to_lowercase() == name.to_lowercase()) {
        return Err(format!("Another saved map is called \"{}\"", cut(&other.name, ASK_MOST)));
    }
    let (path, there) = editor_maps::target(dir, name, own.map(|o| o.1));
    match there {
        There::Free => Ok(path),
        There::Map(n) => Err(format!("{} holds the saved map \"{}\"", file_word(&path), cut(&n, ASK_MOST))),
        There::Other => Err(format!("{} is there, and isn't a map file", file_word(&path))),
    }
}

/// A map file's text, as it is (editor_maps::MAX_FILE_BYTES at most, UTF-8), or why it can't be read.
fn read_text(path: &Path) -> Result<String, String> {
    let size = std::fs::metadata(path).map_err(|e| format!("{} can't be read: {e}", file_word(path)))?.len();
    if size > editor_maps::MAX_FILE_BYTES {
        return Err(format!("{} is {} MB: a map file is {} MB at most", file_word(path), size >> 20, editor_maps::MAX_FILE_BYTES >> 20));
    }
    let bytes = std::fs::read(path).map_err(|e| format!("{} can't be read: {e}", file_word(path)))?;
    String::from_utf8(bytes).map_err(|_| format!("{} isn't text (UTF-8)", file_word(path)))
}

/// A map file's text with its top-level `name` member's value made `name` and nothing else changed (the
/// rename's: the file's own layout, its members' order and what this demo doesn't read all kept, byte
/// for byte; the member found as the listing finds it, play_editor_maps.rs `top_string_span`); None for
/// a file with no name of its own (named by its file, as the listing names it). Err, in words that
/// follow the file's name, for a text that isn't a map file (JSON, an object, `format` "bf_play map":
/// play_editor_maps.rs FORMAT).
fn with_name(text: &str, name: &str) -> Result<Option<String>, String> {
    let top = json::parse(text).map_err(|e| format!("isn't JSON at line {}, column {}: {}", e.line, e.column, e.what))?;
    if top.members().is_none() || top.get("format").and_then(Value::as_str) != Some(editor_maps::FORMAT) {
        return Err("isn't a map file".into());
    }
    let Some(span) = editor_maps::top_string_span(text, "name") else { return Ok(None) };
    let quoted = json::write(&Value::text(name));
    Ok(Some(format!("{}{}{}", &text[..span.start], quoted.trim_end(), &text[span.end..])))
}

/// Saved map `map` taken out of the maps folder `dir`: only a file of the folder (`in_folder`) that is
/// still one of its saved maps (`editor_maps::list`); why not, if it isn't or can't be.
fn delete_map(dir: &Path, map: &Saved) -> Result<(), String> {
    if !in_folder(dir, &map.path) {
        return Err(format!("{} isn't a file of the maps folder", file_word(&map.path)));
    }
    if !editor_maps::list(Some(dir)).iter().any(|m| m.path == map.path) {
        return Err(format!("{} isn't a saved map now", file_word(&map.path)));
    }
    std::fs::remove_file(&map.path).map_err(|e| format!("{} can't be removed: {e}", file_word(&map.path)))
}

// ---------------------------------------------------------------------------------------------
// The session, the hooks

/// A choice of the menu made in the session it opened (`Then`), on its first frame: CREATE LEVEL's ground
/// put in as a map file's is (`Ground::load`: drawn and in the arena the frame after; not an undo step)
/// on the bare floor (set before the map started: `create_input`), its name (#690) the map's own
/// (`MapFiles::name_new_map`: Ctrl+S saves under it), with a line on the status bar naming it; LOAD
/// LEVEL's file to be loaded on the map (`MapFiles::load_on_first_map`, as BF_TEST_MAP_FILE's is). In
/// play_editor_maps.rs's MapsUpdate, after the map's start has made its state anew (play_editor.rs
/// `start_map`) and after `maps`, whose new map leaves the maps' state nameless (`plugin`).
fn apply(world: &mut World) {
    let Some(Then(start)) = world.remove_resource::<Then>() else { return };
    match start {
        Start::Create { size, spacing, paint, words, name } => {
            let shape = created_ground(size, spacing, paint);
            if let Err(why) = super::super::editor_ground::check(&shape) {
                eprintln!("editor menu: CREATE LEVEL's ground isn't one the editor could make: {why}");
                return;
            }
            world.resource_mut::<Ground>().load(Some(shape), vec![]);
            println!("editor menu: the new map's ground: {words}");
            let line = match name {
                Some(n) => {
                    println!("editor menu: the new map's name: \"{n}\"");
                    let line = format!("A new map, \"{}\": {words}", cut(&n, ASK_MOST));
                    world.resource_mut::<MapFiles>().name_new_map(n);
                    line
                }
                None => format!("A new map: {words}"),
            };
            world.resource_mut::<super::super::UsePanel>().message = Some((line, super::super::testtools::MESSAGE_TIME * 2.0));
        }
        Start::Load { file, path, problems } => world.resource_mut::<MapFiles>().load_on_first_map(file, path, problems),
    }
}

/// The menu's state and systems besides the front end's (play_menu.rs `plugin`): the ground textures'
/// list, and a choice's making in the session it opens (`apply`: after play_editor_maps.rs `maps`, MapsSet, which
/// on the new map's first frame makes the map nameless, so a created map's name, #690, stays).
pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Grounds>()
        .add_systems(super::super::editor_maps::MapsUpdate,
                     apply.after(super::super::editor_maps::MapsSet).run_if(resource_exists::<Then>).run_if(super::super::testtools::active));
}

/// BF_MENU_SCREEN's editor screens (play_menu.rs `shot`): `editor_menu` (the menu on entry `pick`),
/// `editor_create` (on ground choice `pick`: 0 the checker), `editor_name` (the same, its Name row's
/// keyboard open: #690), `editor_load` (the maps folder's map `pick`), `editor_delete` (its delete
/// question), `editor_rename` (its rename), `editor_import` (level `pick`); the main menu's selection on
/// EDITOR for the way back.
pub(super) fn for_shot(menu: &mut Menu, which: &str, pick: Option<usize>, cm: Option<&CampaignMenus>, data: Option<&EditorMenus>) {
    menu.main = main_entry();
    match which {
        "editor_menu" => {
            menu.editor.entry = pick.unwrap_or(0).min(ENTRIES.len() - 1);
            menu.screen = Screen::Editor(Page::Menu);
        }
        "editor_create" | "editor_name" => {
            menu.editor.entry = CREATE;
            menu.editor.create.ground = pick.unwrap_or(1);
            menu.screen = Screen::Editor(Page::Create);
            if which == "editor_name" {
                menu.editor.create.row = NAME_ROW;
                start_name(menu, cm);
            }
        }
        "editor_load" | "editor_delete" | "editor_rename" => {
            menu.editor.entry = LOAD;
            open_load(menu, cm);
            let load = &mut menu.editor.load;
            load.list.pick = pick.unwrap_or(0);
            load.list.keep(load.maps.len(), shown_rows(cm));
            let picked = load.picked().cloned();
            match (which, picked) {
                ("editor_delete", Some(_)) => load.asking = true,
                ("editor_rename", Some(m)) => start_rename(menu, m, cm),
                _ => {}
            }
        }
        "editor_import" => {
            menu.editor.entry = IMPORT;
            menu.editor.import.pick = pick.unwrap_or(0);
            menu.editor.import.keep(data.map_or(0, |d| d.imports().len()), shown_rows(cm));
            menu.screen = Screen::Editor(Page::Import);
        }
        other => eprintln!("menu: BF_MENU_SCREEN: no screen \"{other}\""),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An item of a test menu.
    fn item(kind: ItemKind, name: u32, style: u32, at: (f32, f32)) -> MenuItem {
        MenuItem { kind, name, style, at: Vec2::new(at.0, at.1), size: Vec2::new(200.0, 20.0), anims: vec![], entries: vec![] }
    }

    /// CAMPAIGN TYPE as the data has it (h_f9728897): five buttons at 80 x 152, 180, 208, 280, 308, each
    /// with its description, two headings, the panel and a legend.
    fn campaign_type() -> GameMenu {
        let mut items = vec![item(ItemKind::Picture { set: 0xE462_C760, piece: None }, 1, 0, (66.0, 50.0))];
        for (k, y) in [152.0, 180.0, 208.0, 280.0, 308.0].into_iter().enumerate() {
            let k = k as u32;
            items.push(item(ItemKind::Button { text: 0x100 + k, buddies: vec![0x200 + k] }, 0x300 + k, 0xEA5A_CF71, (80.0, y)));
            items.push(item(ItemKind::Text(0x400 + k), 0x200 + k, STYLE_ABOUT, (314.0, 118.0)));
        }
        items.push(item(ItemKind::Text(0x500), 0x600, STYLE_HEADING, (70.0, 118.0)));
        items.push(item(ItemKind::Text(0x501), 0x601, STYLE_HEADING, (70.0, 246.0)));
        items.push(item(ItemKind::Legend { button: S_A_BUTTON, label: 0x15A0_733A }, I_LEGEND_A, 0xE35B_B628, (86.0, 410.0)));
        GameMenu { name: campaign::M_TYPE, items, ..default() }
    }

    /// The menu is CAMPAIGN TYPE's with four buttons (the entries' words, the fourth moved up to 236, 28
    /// under the third as they're apart), their four descriptions saying the entries', no headings, and
    /// the panel and the legend kept.
    #[test]
    fn the_menu_is_campaign_types_with_four_entries() {
        let menu = derive(&campaign_type());
        let buttons: Vec<&MenuItem> = menu.items.iter().filter(|i| matches!(i.kind, ItemKind::Button { .. })).collect();
        assert_eq!(buttons.len(), 4);
        let ys: Vec<f32> = buttons.iter().map(|b| b.at.y).collect();
        assert_eq!(ys, [152.0, 180.0, 208.0, 236.0]);
        for (b, e) in buttons.iter().zip(&ENTRIES) {
            let ItemKind::Button { text, .. } = b.kind else { unreachable!() };
            assert_eq!(entry_words(text), Some(e.word));
        }
        let texts: Vec<u32> = menu.items.iter().filter_map(|i| match i.kind {
            ItemKind::Text(id) => Some(id),
            _ => None,
        }).collect();
        assert_eq!(texts, ENTRIES.iter().map(|e| h(e.about)).collect::<Vec<_>>(), "the four descriptions, no headings, not the fifth's");
        assert!(menu.items.iter().any(|i| matches!(i.kind, ItemKind::Picture { .. })));
        assert!(legend_item(&menu, I_LEGEND_A).is_some());
    }

    /// The screens' own lines are one line each in their boxes (the descriptions' record, body 12), and
    /// the entries' words in the buttons' (body 14: CAMPAIGN TYPE's buttons, 200 wide).
    #[test]
    fn the_lines_fit_their_boxes() {
        for line in [CREATE_ABOUT, IMPORT_ABOUT, NO_FOLDER, NAME_ABOUT] {
            assert!(fonts::BODY12.measure(line) <= ABOUT_SIZE.x, "{line}: {}", fonts::BODY12.measure(line));
        }
        for line in [CREATE_KEYS, SAVE_FIRST, NAME_KEYS] {
            assert!(fonts::BODY12.measure(line) <= DETAIL_SIZE.x, "{line}: {}", fonts::BODY12.measure(line));
        }
        for e in &ENTRIES {
            assert!(fonts::BODY14.measure(e.word) <= 200.0, "{}", e.word);
        }
        // (a value between the spinner's arrows: the longest size (#693's 1024 m), and a texture's)
        assert!(fonts::BODY14.measure("1024 x 1024 m") <= CONTROL_SIZE.x - 2.0 * ARROW_SIZE, "{}", fonts::BODY14.measure("1024 x 1024 m"));
        assert!(fonts::BODY14.measure("sdm_e10:12") <= CONTROL_SIZE.x - 2.0 * ARROW_SIZE);
        // (the Name row's labels and its empty value, which has no arrows: #690)
        for label in CREATE_ROWS {
            assert!(fonts::BODY14.measure(label) <= LABEL_SIZE.x, "{label}");
        }
        assert!(fonts::BODY14.measure(NO_NAME) <= CONTROL_SIZE.x);
        // (the lines about the choice and the picture under the Name row, the picture over the keys line)
        assert!(INFO_AT.y >= LABEL_AT.y + NAME_ROW as f32 * PITCH + LABEL_SIZE.y);
        assert!(PICTURE_AT.y >= LABEL_AT.y + NAME_ROW as f32 * PITCH + LABEL_SIZE.y);
        assert!(PICTURE_AT.y + PICTURE_PX as f32 <= DETAIL_AT.y);
    }

    /// A created ground's spacing is the ground tool's first (0.5 m) but where that would pass MAX_CELLS
    /// a side (192 and 256 m: 1 m; #693's 384 and 512 m: 2 m, 768 and 1024 m: 4 m), and every size makes a
    /// ground the editor could have made, its paint over all of it.
    #[test]
    fn a_created_ground_is_one_the_editor_could_make() {
        let spacings: Vec<f32> = SIZES.iter().map(|&s| spacing_for(s)).collect();
        assert_eq!(spacings, [0.5, 0.5, 0.5, 0.5, 1.0, 1.0, 2.0, 2.0, 4.0, 4.0]);
        let key = PaintKey { zone: "e34".into(), material: 0x100A_B313 };
        for &size in &SIZES {
            let shape = created_ground(size, spacing_for(size), Some(key.clone()));
            assert_eq!(super::super::super::editor_ground::check(&shape), Ok(()), "{size} m");
            assert_eq!(shape.paint.len(), 1);
            assert_eq!(shape.paint[0].weights.len(), shape.heights.len());
            assert!(shape.paint[0].weights.iter().all(|&w| w == 1.0));
        }
        assert!(created_ground(64.0, 0.5, None).paint.is_empty(), "the checker: no paint");
    }

    /// A list's pick stays in it, and the rows shown follow it a row at a time.
    #[test]
    fn a_list_keeps_its_pick_in_view() {
        let mut l = List { pick: 7, first: 0 };
        l.keep(10, 6);
        assert_eq!((l.pick, l.first), (7, 2));
        l.pick = 1;
        l.keep(10, 6);
        assert_eq!((l.pick, l.first), (1, 1));
        l.pick = 30;
        l.keep(10, 6);
        assert_eq!((l.pick, l.first), (9, 4));
        l.keep(3, 6);
        assert_eq!((l.pick, l.first), (2, 0), "fewer rows than shown: from the first");
        l.keep(0, 6);
        assert_eq!((l.pick, l.first), (0, 0));
    }

    /// B from the editor's screens: the rename to LOAD LEVEL, the new map's name to CREATE LEVEL (#690), its
    /// screens to the menu, the menu to the main menu; the rename and the name type (the menu's letter keys
    /// aren't its moves there), the others don't.
    #[test]
    fn b_goes_up_the_editor_menu() {
        assert_eq!(b_target(Page::Rename), Screen::Editor(Page::Load));
        assert_eq!(b_target(Page::Name), Screen::Editor(Page::Create));
        for p in [Page::Create, Page::Load, Page::Import] {
            assert_eq!(b_target(p), Screen::Editor(Page::Menu));
        }
        assert_eq!(b_target(Page::Menu), Screen::Main);
        assert!(typing(Page::Rename) && typing(Page::Name));
        assert!(!typing(Page::Load) && !typing(Page::Menu) && !typing(Page::Create));
        assert!(MAIN[main_entry()].0 == EDITOR);
    }

    /// A level away on CREATE LEVEL's ground row: the first texture of the next or the last level, round
    /// the list, the checker a level of its own.
    #[test]
    fn lb_and_rb_step_a_levels_textures() {
        let row = |zone: &str| GroundRow { key: PaintKey { zone: zone.into(), material: 0 }, title: String::new(), index: 0, layer: 0, repeat: 1.0, texture: 0,
                                           picture: None };
        let g = Grounds { scan: None, rows: vec![row("a"), row("a"), row("b"), row("c"), row("c")], scanned: true };
        assert_eq!(g.level_step(0, 1), 1);
        assert_eq!(g.level_step(2, 1), 3, "from a's second: b");
        assert_eq!(g.level_step(3, 1), 4);
        assert_eq!(g.level_step(5, 1), 0, "from c's last: round to the checker");
        assert_eq!(g.level_step(0, -1), 4, "back from the checker: c's first");
        assert_eq!(g.level_step(5, -1), 3, "back from c: b");
    }

    /// The rename changes the top-level name alone, past a nested one before it, its escapes kept (#309's
    /// review); a file with no name of its own has none to change (it's named by its file); a text that
    /// isn't a map file is refused in words that follow its file's name.
    #[test]
    fn the_rename_changes_the_top_levels_name() {
        let text = "{ \"format\": \"bf_play map\", \"placed\": [{ \"name\": \"inner\" }],\n  \"name\" : \"Cas\\\"tle\", \"level\": \"flat\" }";
        assert_eq!(with_name(text, "Keep \"it\""), Ok(Some(text.replace("\"Cas\\\"tle\"", "\"Keep \\\"it\\\"\""))));
        let nested = "{ \"format\": \"bf_play map\", \"lights\": [{ \"name\": \"h_128f3de2\" }], \"level\": \"flat\" }";
        assert_eq!(with_name(nested, "x"), Ok(None));
        assert_eq!(with_name("{ \"format\": \"other\", \"name\": \"x\" }", "y"), Err("isn't a map file".into()));
        assert!(with_name("{ \"format\": ", "x").is_err_and(|e| e.starts_with("isn't JSON at line 1")));
    }

    /// Pointing at LOAD LEVEL's rows does nothing, a click picks one and a click on the row picked loads
    /// it (#309's review: Delete and Rename act on the row picked); IMPORT LEVEL's are picked by pointing.
    #[test]
    fn load_levels_rows_go_by_clicks() {
        assert_eq!(row_point(Page::Load, 2, 4, false), (false, false), "pointing: nothing");
        assert_eq!(row_point(Page::Load, 2, 4, true), (true, false), "a click on another row picks it");
        assert_eq!(row_point(Page::Load, 4, 4, true), (false, true), "a click on the row picked loads it");
        assert_eq!(row_point(Page::Load, 4, 4, false), (false, false));
        assert_eq!(row_point(Page::Import, 2, 4, false), (true, false), "IMPORT LEVEL: pointing picks");
        assert_eq!(row_point(Page::Import, 2, 4, true), (true, true));
    }

    /// A folder of the test's own under the system's temporary folder, emptied.
    fn scratch(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("bf_editor_menu_{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("the test's folder");
        dir
    }

    /// A map file's text: written by hand, in a layout of its own, with a member this demo doesn't read.
    fn map_text(name: &str) -> String {
        format!("{{\n\t\"format\":\"bf_play map\",  \"version\": 1,\n\t\"name\": \"{name}\", \"level\": \"flat\",\n\t\"placed\": [ ],\n\t\"later\": {{ \"name\": \"kept\" }}\n}}\n")
    }

    /// A rename writes the file again under its new name's file with only its name's value changed, and
    /// takes the old file away; the folder lists it by its new name.
    #[test]
    fn a_rename_keeps_the_file_but_its_name() {
        let dir = scratch("rename");
        let old_text = map_text("Castle");
        std::fs::write(dir.join("Castle.json"), &old_text).expect("write");
        let maps = editor_maps::list(Some(&dir));
        assert_eq!(maps.len(), 1);
        let Ok(Renamed::Done { name, path, left }) = rename_map(&dir, &maps, &maps[0], "  Keep  ") else { panic!("not renamed") };
        assert_eq!((name.as_str(), left), ("Keep", None));
        assert_eq!(path, dir.join("Keep.json"));
        assert!(!dir.join("Castle.json").exists(), "the old file goes");
        assert_eq!(std::fs::read_to_string(&path).expect("read"), old_text.replace("\"name\": \"Castle\"", "\"name\": \"Keep\""));
        let now = editor_maps::list(Some(&dir));
        assert_eq!(now.iter().map(|m| m.name.as_str()).collect::<Vec<_>>(), ["Keep"]);
        assert_eq!(rename_map(&dir, &now, &now[0], "Keep"), Ok(Renamed::Same), "the same name: nothing done");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A rename is refused with no name, with another saved map's name (any case, whatever its file), and
    /// where the new name's file holds another map or a file that isn't one; the file stays as it was.
    #[test]
    fn a_rename_is_refused_where_save_as_would_ask() {
        let dir = scratch("refuse");
        std::fs::write(dir.join("Castle.json"), map_text("Castle")).expect("write");
        std::fs::write(dir.join("Fort.json"), map_text("Fort")).expect("write");
        // (a map whose file name isn't its name's: "Moat" in moat_old.json)
        std::fs::write(dir.join("moat_old.json"), map_text("Moat")).expect("write");
        std::fs::write(dir.join("notes.json"), "{ \"what\": \"not a map\" }").expect("write");
        // (a map in the file "café" would take, caf_.json, of another name)
        std::fs::write(dir.join("caf_.json"), map_text("caf?")).expect("write");
        let maps = editor_maps::list(Some(&dir));
        let castle = maps.iter().find(|m| m.name == "Castle").expect("castle").clone();
        assert!(rename_map(&dir, &maps, &castle, "   ").is_err(), "no name");
        assert!(rename_map(&dir, &maps, &castle, "fort").unwrap_err().contains("Another saved map"), "another map's name, any case");
        assert!(rename_map(&dir, &maps, &castle, "moat").unwrap_err().contains("Another saved map"), "another map's name in a file of another name");
        assert!(rename_map(&dir, &maps, &castle, "notes").unwrap_err().contains("isn't a map file"), "a file that isn't a map file");
        assert!(rename_map(&dir, &maps, &castle, "café").unwrap_err().contains("holds the saved map"), "another map's file");
        assert_eq!(std::fs::read_to_string(dir.join("Castle.json")).expect("read"), map_text("Castle"), "the file as it was");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The new map's name (#690) is refused where its first save would ask (another saved map's name in
    /// any case, whatever its file; a file that holds another map or isn't a map file), as the rename's is,
    /// and taken otherwise, with the file it saves to; nothing in the folder changes.
    #[test]
    fn a_new_maps_name_is_refused_where_its_save_would_ask() {
        let dir = scratch("newname");
        std::fs::write(dir.join("Fort.json"), map_text("Fort")).expect("write");
        std::fs::write(dir.join("moat_old.json"), map_text("Moat")).expect("write");
        std::fs::write(dir.join("notes.json"), "{ \"what\": \"not a map\" }").expect("write");
        std::fs::write(dir.join("caf_.json"), map_text("caf?")).expect("write");
        let maps = editor_maps::list(Some(&dir));
        assert!(clash(&dir, &maps, "FORT", None).unwrap_err().contains("Another saved map is called \"Fort\""), "any case");
        assert!(clash(&dir, &maps, "Moat", None).unwrap_err().contains("Another saved map"), "in a file of another name");
        assert!(clash(&dir, &maps, "notes", None).unwrap_err().contains("isn't a map file"));
        assert!(clash(&dir, &maps, "café", None).unwrap_err().contains("holds the saved map"));
        assert_eq!(clash(&dir, &maps, "Castle", None), Ok(dir.join("Castle.json")));
        assert_eq!(editor_maps::list(Some(&dir)), maps, "the folder as it was");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A rename to a name of the same file (a change of case on Windows) writes it in place. A file with
    /// no name of its own, one inside a section aside (#309's review), is listed by its file and moved as
    /// it is to the new name's, a change of case too; a name its file wouldn't say is refused. A broken
    /// file's refusal names it.
    #[test]
    fn a_rename_in_place_and_of_a_nameless_file() {
        let dir = scratch("place");
        std::fs::write(dir.join("Castle.json"), map_text("Castle")).expect("write");
        let maps = editor_maps::list(Some(&dir));
        let Ok(Renamed::Done { path, left, .. }) = rename_map(&dir, &maps, &maps[0], "CASTLE") else { panic!("not renamed") };
        assert_eq!(left, None);
        assert!(path.exists(), "the file is there");
        let now = editor_maps::list(Some(&dir));
        assert_eq!(now.len(), 1, "one file still");
        assert_eq!(now[0].name, "CASTLE");
        let nameless = "{ \"format\": \"bf_play map\", \"level\": \"flat\", \"lights\": [{ \"name\": \"h_128f3de2\" }] }\n";
        std::fs::write(dir.join("plain.json"), nameless).expect("write");
        let maps = editor_maps::list(Some(&dir));
        let plain = maps.iter().find(|m| m.name == "plain").expect("listed by its file, not the light's name").clone();
        let refused = rename_map(&dir, &maps, &plain, "Fort #2").expect_err("a name its file wouldn't say");
        assert!(refused.contains("\"Fort _2\""), "{refused}");
        assert_eq!(std::fs::read_to_string(dir.join("plain.json")).expect("read"), nameless, "left as it was");
        let Ok(Renamed::Done { path, name, .. }) = rename_map(&dir, &maps, &plain, "Field") else { panic!("not renamed") };
        assert_eq!((name.as_str(), path.file_name().and_then(|f| f.to_str())), ("Field", Some("Field.json")));
        assert_eq!(std::fs::read_to_string(&path).expect("read"), nameless, "byte for byte");
        assert!(!dir.join("plain.json").exists());
        let maps = editor_maps::list(Some(&dir));
        let field = maps.iter().find(|m| m.name == "Field").expect("listed by its new name").clone();
        assert!(matches!(rename_map(&dir, &maps, &field, "FIELD"), Ok(Renamed::Done { .. })), "a change of case");
        assert!(editor_maps::list(Some(&dir)).iter().any(|m| m.name == "FIELD"), "listed in its new case");
        std::fs::write(dir.join("broken.json"), "{ \"format\": \"bf_play map\", \"name\": \"Broken\", \"level\": \"flat\", }").expect("write");
        let maps = editor_maps::list(Some(&dir));
        let broken = maps.iter().find(|m| m.name == "Broken").expect("listed by its start").clone();
        let refused = rename_map(&dir, &maps, &broken, "Mended").expect_err("not JSON");
        assert!(refused.starts_with("broken.json isn't JSON at line 1"), "{refused}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A delete takes away a saved map of the folder, and nothing outside it.
    #[test]
    fn a_delete_takes_only_the_folders_maps() {
        let dir = scratch("delete");
        let outside = scratch("outside");
        std::fs::write(dir.join("Castle.json"), map_text("Castle")).expect("write");
        std::fs::write(outside.join("Fort.json"), map_text("Fort")).expect("write");
        let maps = editor_maps::list(Some(&dir));
        let fort = Saved { name: "Fort".into(), level: "flat".into(), path: outside.join("Fort.json") };
        assert!(delete_map(&dir, &fort).is_err(), "not the folder's");
        assert!(outside.join("Fort.json").exists());
        let sneaky = Saved { path: dir.join("..").join(outside.file_name().expect("a name")).join("Fort.json"), ..fort };
        assert!(delete_map(&dir, &sneaky).is_err(), "not through ..");
        assert!(outside.join("Fort.json").exists());
        assert_eq!(delete_map(&dir, &maps[0]), Ok(()));
        assert!(editor_maps::list(Some(&dir)).is_empty());
        assert!(delete_map(&dir, &maps[0]).is_err(), "gone already");
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&outside);
    }

    /// The keys' events' text (`typed_text`): a press's alone, not a release's or a repeat's, without control
    /// characters, and none with Ctrl held (winit's Ctrl+V is "v") but AltGr, Ctrl and Alt both.
    #[test]
    fn the_keys_text_is_a_press_and_no_shortcut() {
        use bevy::input::keyboard::Key;
        let event = |text: &str, state, repeat| KeyboardInput { key_code: KeyCode::KeyA, logical_key: Key::Character(text.into()), state,
                                                                  text: Some(text.into()), repeat, window: Entity::PLACEHOLDER };
        let events = [event("a", ButtonState::Pressed, false), event("a", ButtonState::Pressed, true), event("b", ButtonState::Released, false),
                      event("\r", ButtonState::Pressed, false), event("\u{e9}", ButtonState::Pressed, false)];
        let mut keys = ButtonInput::<KeyCode>::default();
        assert_eq!(typed_text(events.iter(), &keys), "a\u{e9}");
        keys.press(KeyCode::ShiftLeft);
        assert_eq!(typed_text(events.iter(), &keys), "a\u{e9}", "Shift types");
        keys.press(KeyCode::ControlRight);
        assert_eq!(typed_text(events.iter(), &keys), "", "a Ctrl shortcut");
        keys.press(KeyCode::AltRight);
        assert_eq!(typed_text(events.iter(), &keys), "a\u{e9}", "AltGr");
    }

    /// The rename and the new map's name take what the field can draw, as every name field (#794): the rest
    /// is refused with the error sound, the name as it was but for what's taken; a red refusal stays until
    /// the name changes.
    #[test]
    fn the_rename_takes_what_the_field_draws() {
        use super::super::asked_sounds;
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.insert_resource(campaign::test_menus());
        world.insert_resource(Sfx::default());
        world.init_resource::<Grounds>();
        world.init_resource::<Assets<Image>>();
        world.init_resource::<Events<KeyboardInput>>();
        world.init_resource::<Events<MouseWheel>>();
        let mut menu = Menu { screen: Screen::Editor(Page::Rename), ..default() };
        menu.editor.rename.name = "Fort".to_string();
        menu.editor.rename.refusal = Some("taken".into());
        world.insert_resource(menu);
        let mut type_in = |typed: &str| {
            let asked = Asked { typed: typed.into(), ..default() };
            asked_sounds();
            world.run_system_once(move |mut commands: Commands, mut menu: ResMut<Menu>, sfx: Res<Sfx>, p: EditorParams| {
                rename_input(&mut commands, &mut menu, &asked, &sfx, &p, &HashMap::new());
            }).expect("rename_input");
            let r = &world.resource::<Menu>().editor.rename;
            (r.name.clone(), r.refusal.is_some(), asked_sounds())
        };
        assert_eq!(type_in("-"), ("Fort".to_string(), true, vec![SND_ERROR]), "nothing taken: the refusal stays");
        assert_eq!(type_in("'s-"), ("Fort's".to_string(), false, vec![SND_ERROR]), "the apostrophe and the s taken, the dash not");
        assert_eq!(type_in(" 2\u{e9}"), ("Fort's 2".to_string(), false, vec![SND_ERROR]), "a lower-case \u{e9} isn't drawn");
        assert_eq!(type_in("ab"), ("Fort's 2ab".to_string(), false, vec![SND_SELECT]), "as typed, not capitals");
    }
}
