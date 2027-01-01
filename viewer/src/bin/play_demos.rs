//! The Xbox "Game Demos" launcher (demos.xbe, Microsoft's CDX disc launcher) in the front
//! end: the title's DEMOS opens it, drawn from its own data (the disc's `cdxmedia\cdx.inx`,
//! `cdx.xpr`, `cdx.xwb`, `ArialUni.Ttf`, the ambient bed, the preview pictures and the videos)
//! converted once into a `demos` folder of converted files (game_dir.rs `converted`): the import's
//! `game\converted\demos\` beside the exe (bf_viewer::demos, #790), or a developer's
//! `decompiled\demos\` (`tools/convert_demos.py`, docs/menu.md). Without it (no `cdx.inx`, or no
//! background or font) the launcher isn't `ready` and the title leaves DEMOS out (play_menu.rs, as
//! the game's own title does without demos.xbe: 0xf8a6f).
//!
//! The launcher's screen is CDX's 640 x 480 layout: the background picture, the two menus
//! (`[MainMenu]` `DemosMenu` and `VideosMenu`), each entry's preview (`PreviewX/Y/Width/
//! Height`) and description (`DescriptionX/Y/Width/Height`), the selected item's bar, the
//! scroll arrows, the A / B labels, and the popup colours and font sizes the config sets.
//! A / Enter opens the picked menu or item, B / Esc goes back (from the main list to the
//! title, on DEMOS), Up / Down move (the error sound at the ends), the mouse picks and
//! clicks; a video item plays fullscreen (through the menu's movie player, at its
//! FullScreenVolume), and an interactive demo (Tao Feng, Mech Assault: other XBEs the launcher
//! would launch) says in a CDX-coloured popup that Reloaded can't run it.
//!
//! The config's `[MainMenu]` names its menu sections in order (`DemosMenu`, `VideosMenu`);
//! each menu's section has its `DisplayName`, `Preview` and `Description` and bare item names
//! (`Demo1` ... `Video5`), and each item's section has `DisplayName`, `Description`, `Action`,
//! `Preview`, `FileName` and the volumes. Previews are PNG pictures (`FX/FX.png` ...) or the
//! video itself (played in the preview box, silent); videos convert at 30 fps and preview at
//! 15 fps. The layout has no MenuX/MenuY in `cdx.inx`: `MENU_X` and `MENU_Y` are Reloaded's
//! own, fitted to the background's panel (58, 119: the left edge of `ProgressBarX`, and the
//! top of `UpArrowY` beside the first row).
//!
//! The list moves with CDX's own animations (demos.xbe's list control, `FUN_0001b2c2` /
//! `FUN_0001b056`): the select bar slides from the old row to the new one (160,000,000 rdtsc
//! ticks, 0.218 s at the 733 MHz CPU), the list scrolls one row when the move leaves the
//! window (300,000,000 ticks, 0.409 s; the window keeps two rows below the selection, as
//! `FUN_0002b003` does), and a page opens or closes in two slides of 400,000,000 ticks each
//! (0.546 s: the old list slides up and out, then the new list slides down into place,
//! `FUN_0001a95c` / `FUN_0001af1a`). Rows are clipped to the list box and fade over one row
//! height at its top and bottom edges (`FUN_0001a686`); during a page slide the preview box
//! shows `loading_0.png` / `loading_1.png` in turn every 30,000,000 ticks (`FUN_0001ab05`).
//! The preview and description stay on the old item until the move ends, as CDX's preview
//! switch does (`FUN_0001b2c2` switches only when the animation state is 0), and input is
//! ignored while a move runs.
//!
//! Test hooks (`play_menu.rs`): `BF_MENU_SCREEN=demos` (the main list, `BF_MENU_PICK` 0/1),
//! `demos_menu` (the Demos submenu, `BF_MENU_PICK` the item) and `demos_videos` (the Videos
//! submenu, `BF_MENU_PICK` the item) show the screen; `BF_MENU_PRESS` drives it.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use bevy::{
    asset::RenderAssetUsages,
    audio::{AudioPlayer, AudioSource, PlaybackSettings},
    image::{CompressedImageFormats, ImageSampler, ImageType},
    prelude::*,
    text::{Font, LineBreak},
};
use bf_viewer::bf::cdx;
use bf_viewer::demos as launcher;
use bf_viewer::game_dir::{self, converted};
use bf_viewer::movies;

use super::super::sound_classes::{SoundClass, Voice};
use super::{
    sound_started, Asked, Clip, Frames, FromDemos, Item, Menu, MenuPart, Movie, Opening, Screen, Ui,
};

/// The launcher's screen size (cdx.inx `[Layout]`: the 640 x 480 screen its coordinates are on).
const W: f32 = 640.0;
const H: f32 = 480.0;
/// The rows shown at once: five 52-unit items fit between `UpArrowY` 119 and `DownArrowY` 402
/// (cdx.inx has no `MenuMaxItems`; the items' and arrows' places give five).
const MAX_ROWS: usize = 5;
/// The list's left edge and first row's top: Reloaded's own (cdx.inx has no MenuX/MenuY),
/// fitted to the background panel: the left edge of `ProgressBarX` (58) and the top of
/// `UpArrowY` (119).
const MENU_X: f32 = 58.0;
const MENU_Y: f32 = 119.0;
/// The converted videos' frame rate (`tools/convert_demos.py`, `VIDEO_FPS`) and the preview
/// box's (every second frame: 15 fps, as the menu's own background movie).
const VIDEO_FPS: f32 = 30.0;
const PREVIEW_FPS: f32 = 15.0;
/// The clock demos.xbe's animation timers count with (`rdtsc`): the Xbox's 733 MHz Pentium III.
const CPU_HZ: f32 = 733_000_000.0;
/// The select bar's slide between rows: demos.xbe `FUN_0001b2c2` sets 160,000,000 rdtsc ticks
/// for state 3 / 4, 0.218 s.
const BAR_SLIDE_TIME: f32 = 160_000_000.0 / CPU_HZ;
/// The list's one-row scroll: `FUN_0001b2c2` sets 300,000,000 ticks for state 1 / 2, 0.409 s.
const LIST_SCROLL_TIME: f32 = 300_000_000.0 / CPU_HZ;
/// One part of a page slide: `FUN_0001a95c` and `FUN_0001af1a` set 400,000,000 ticks for
/// states 5 and 6, 0.546 s each.
const PAGE_SLIDE_TIME: f32 = 400_000_000.0 / CPU_HZ;
/// How long each LOADING card shows: `FUN_0001ab05` flips `loading_0.png` / `loading_1.png`
/// every 30,000,000 ticks, 0.041 s.
const LOADING_FRAME_TIME: f32 = 30_000_000.0 / CPU_HZ;
/// The list's clip box around the rows: demos.xbe's scissors rectangle (`FUN_0001b5cc`:
/// MenuX - 2, MenuY - 15, MenuItemWidth + 4 wide, MenuMaxItems rows + 30 tall below that) —
/// 2 px left and right of the rows, 15 px above the first row, 30 px below the last.
const CLIP_SIDE: f32 = 2.0;
const CLIP_TOP: f32 = 15.0;
const CLIP_BOTTOM: f32 = 30.0;

/// cdx.xwb's six decoded waves (`ui/sound_N.wav`) as cdx.xsb's cues reference them: `MenuItemSelect`
/// is wave 1 (0.20 s), `Error` and `NoScroll` wave 2 (0.80 s), `PressA` and `PressB` wave 3
/// (2.07 s), `singleselect` waves 4 and 5 (0.51 / 0.73 s), `DownloadComplete` wave 0 (0.22 s),
/// `WMAPlayback` wave 1 and `WMAAmbient` wave 3. The lists use the move, A/B and error cues.
const SND_MOVE: usize = 1;
const SND_PRESS: usize = 3;
const SND_ERROR: usize = 2;

/// The colour of a cdx.inx `0xAARRGGBB` value, or `default` when it doesn't read.
fn parse_color(text: &str, default: Color) -> Color {
    let hex = text.trim().trim_start_matches("0x").trim_start_matches("0X");
    u32::from_str_radix(hex, 16).ok()
        .map(|v| Color::srgba_u8(((v >> 16) & 0xff) as u8, ((v >> 8) & 0xff) as u8, (v & 0xff) as u8, ((v >> 24) & 0xff) as u8))
        .unwrap_or(default)
}

/// cdx.inx's `[Layout]` (the fields the screen draws with).
#[derive(Clone, Debug)]
pub struct Layout {
    pub main_text: Color,
    pub description_text: Color,
    pub popup_back: Color,
    pub popup_text: Color,
    pub a_text: Color,
    pub b_text: Color,
    pub menu_font: f32,
    pub button_font: f32,
    pub description_font: f32,
    pub popup_font: f32,
    pub up_arrow: Vec2,
    pub down_arrow: Vec2,
    pub item_w: f32,
    pub item_h: f32,
    pub item_vspace: f32,
    pub sel_w: f32,
    pub sel_h: f32,
    pub sel_margin: f32,
    pub text_hmargin: f32,
    pub text_vmargin: f32,
    pub preview: (f32, f32, f32, f32),
    pub description: (f32, f32, f32, f32),
    pub a_button: Vec2,
    pub b_button: Vec2,
}

impl Default for Layout {
    fn default() -> Self {
        Layout {
            main_text: Color::srgb_u8(0xE1, 0xE1, 0xE1),
            description_text: Color::srgb_u8(0xC2, 0xC2, 0xC2),
            popup_back: Color::srgba_u8(0x30, 0x72, 0x9E, 0xAA),
            popup_text: Color::srgb_u8(0xC2, 0xC2, 0xC2),
            a_text: Color::srgb_u8(0xC2, 0xC2, 0xC2),
            b_text: Color::srgb_u8(0xC2, 0xC2, 0xC2),
            menu_font: 22.0,
            button_font: 16.0,
            description_font: 17.0,
            popup_font: 18.0,
            up_arrow: Vec2::new(266.0, 119.0),
            down_arrow: Vec2::new(266.0, 402.0),
            item_w: 224.0,
            item_h: 52.0,
            item_vspace: 0.0,
            sel_w: 224.0,
            sel_h: 52.0,
            sel_margin: 1.0,
            text_hmargin: 18.0,
            text_vmargin: 14.0,
            preview: (367.0, 56.0, 210.0, 160.0),
            description: (363.0, 237.0, 216.0, 94.0),
            a_button: Vec2::new(453.0, 390.0),
            b_button: Vec2::new(504.0, 418.0),
        }
    }
}

impl Layout {
    /// Read the `[Layout]` section's fields (cdx.inx's values, with `Default`'s where absent).
    fn from_pairs(pairs: &[(Option<String>, String)]) -> Layout {
        let get = |key: &str| pairs.iter().rev().find(|(k, _)| k.as_deref().is_some_and(|k| k.eq_ignore_ascii_case(key))).map(|(_, v)| v.as_str());
        let num = |key: &str, default: f32| get(key).and_then(|v| v.trim().parse::<f32>().ok()).unwrap_or(default);
        let col = |key: &str, default: Color| get(key).map(|v| parse_color(v, default)).unwrap_or(default);
        let d = Layout::default();
        Layout {
            main_text: col("MainTextColor", d.main_text),
            description_text: col("DescriptionTextColor", d.description_text),
            popup_back: col("PopupBackColor", d.popup_back),
            popup_text: col("PopupTextColor", d.popup_text),
            a_text: col("AButtonTextColor", d.a_text),
            b_text: col("BButtonTextColor", d.b_text),
            menu_font: num("MenuFontHeight", d.menu_font),
            button_font: num("ButtonFontHeight", d.button_font),
            description_font: num("DescriptionFontHeight", d.description_font),
            popup_font: num("PopupFontHeight", d.popup_font),
            up_arrow: Vec2::new(num("UpArrowX", d.up_arrow.x), num("UpArrowY", d.up_arrow.y)),
            down_arrow: Vec2::new(num("DownArrowX", d.down_arrow.x), num("DownArrowY", d.down_arrow.y)),
            item_w: num("MenuItemWidth", d.item_w),
            item_h: num("MenuItemHeight", d.item_h),
            item_vspace: num("MenuItemVSpace", d.item_vspace),
            sel_w: num("MenuSelWidth", d.sel_w),
            sel_h: num("MenuSelHeight", d.sel_h),
            sel_margin: num("MenuSelMargin", d.sel_margin),
            text_hmargin: num("MenuTextHMargin", d.text_hmargin),
            text_vmargin: num("MenuTextVMargin", d.text_vmargin),
            preview: (num("PreviewX", d.preview.0), num("PreviewY", d.preview.1), num("PreviewWidth", d.preview.2), num("PreviewHeight", d.preview.3)),
            description: (num("DescriptionX", d.description.0), num("DescriptionY", d.description.1),
                          num("DescriptionWidth", d.description.2), num("DescriptionHeight", d.description.3)),
            a_button: Vec2::new(num("AButtonX", d.a_button.x), num("AButtonY", d.a_button.y)),
            b_button: Vec2::new(num("BButtonX", d.b_button.x), num("BButtonY", d.b_button.y)),
        }
    }
}

/// One item (or submenu) of cdx.inx: its section's `DisplayName`, `Description`, `Action`,
/// `Preview`, `FileName` and `FullScreenVolume` (percent, as a linear factor).
#[derive(Clone, Debug, Default)]
pub struct Entry {
    pub display: String,
    pub description: String,
    pub action: String,
    pub preview: String,
    pub file: String,
    pub fullscreen_volume: Option<f32>,
}

/// One of the launcher's menus (`[DemosMenu]`, `[VideosMenu]`): its own entry (its words,
/// preview and description on `[MainMenu]`) and its items in the config's order.
#[derive(Clone, Debug, Default)]
pub struct MenuDef {
    pub name: String,
    pub entry: Entry,
    pub items: Vec<Entry>,
}

/// The launcher's config (`cdx.inx`).
#[derive(Clone, Debug, Default)]
pub struct DemosConfig {
    pub layout: Layout,
    pub main: Vec<usize>,
    pub menus: Vec<MenuDef>,
}

/// Parse cdx.inx (UTF-16 LE with BOM, `[Section]`, `Key="Value"` or a bare word a line: bf/cdx.rs
/// `parse`, which the import's conversion reads it with too) into its config.
fn parse_inx(bytes: &[u8]) -> DemosConfig {
    let inx = cdx::parse(bytes);
    let sections: HashMap<String, Vec<(Option<String>, String)>> = inx.sections.into_iter().collect();
    let field = |pairs: &[(Option<String>, String)], key: &str| -> String {
        pairs.iter().find(|(k, _)| k.as_deref().is_some_and(|k| k.eq_ignore_ascii_case(key))).map(|(_, v)| v.clone()).unwrap_or_default()
    };
    let entry_of = |section: &str| -> Entry {
        let pairs = sections.get(section).map(Vec::as_slice).unwrap_or(&[]);
        let display = field(pairs, "DisplayName");
        Entry {
            display: if display.is_empty() { section.to_string() } else { display },
            description: field(pairs, "Description"),
            action: field(pairs, "Action"),
            preview: field(pairs, "Preview"),
            file: field(pairs, "FileName"),
            fullscreen_volume: field(pairs, "FullScreenVolume").trim().parse::<f32>().ok().map(|v| v / 100.0),
        }
    };
    let layout = sections.get("Layout").map(Vec::as_slice).map(Layout::from_pairs).unwrap_or_default();
    let mut config = DemosConfig { layout, ..default() };
    let words = |section: &str| -> Vec<String> {
        sections.get(section).map(|pairs| pairs.iter().filter(|(k, _)| k.is_none()).map(|(_, v)| v.clone()).filter(|v| !v.is_empty()).collect()).unwrap_or_default()
    };
    for name in words("MainMenu") {
        if !sections.contains_key(&name) {
            eprintln!("demos: cdx.inx [MainMenu] names {name}, which has no section");
            continue;
        }
        let mut menu = MenuDef { name: name.clone(), entry: entry_of(&name), items: vec![] };
        for item in words(&name) {
            if !sections.contains_key(&item) {
                eprintln!("demos: cdx.inx [{name}] names {item}, which has no section");
                continue;
            }
            menu.items.push(entry_of(&item));
        }
        let index = config.menus.len();
        config.menus.push(menu);
        config.main.push(index);
    }
    config
}

/// A preview or video path as a key: lower case, `/` separators (bf/cdx.rs `key_of`: the import keeps
/// the previews under it, `media/<key>`).
fn key_of(path: &str) -> String {
    cdx::key_of(path)
}

/// A video path's stem in lower case (`Videos\halo2.bik` -> `halo2`), if it is a video (bf/cdx.rs
/// `video_stem`: its converted folder's name).
fn video_stem(path: &str) -> Option<String> {
    cdx::video_stem(path)
}

/// How the launcher's files are made, for the console when they aren't there: the import, and from
/// source (`cargo run`, CARGO_MANIFEST_DIR set) tools/convert_demos.py too. A player's run never names
/// Python (#790).
fn made_by() -> String {
    let import = format!("importing the disc image again (drop it on {}) converts it", game_dir::exe_name());
    if std::env::var_os("CARGO_MANIFEST_DIR").is_some() { format!("{import}; from source, python tools/convert_demos.py does") } else { import }
}

/// The launcher's raw assets, read on the boot thread (say what is missing if the conversion
/// hasn't run).
#[derive(Default)]
pub struct DemosData {
    pub config: Option<DemosConfig>,
    pub background: Option<Vec<u8>>,
    pub arrow_up: Option<Vec<u8>>,
    pub arrow_down: Option<Vec<u8>>,
    pub select_bar: Option<Vec<u8>>,
    /// The two LOADING cards (`ui/loading_0.png`, `ui/loading_1.png`): the preview box's
    /// pictures during a page slide.
    pub loading_0: Option<Vec<u8>>,
    pub loading_1: Option<Vec<u8>>,
    pub font: Option<Vec<u8>>,
    pub previews: HashMap<String, Vec<u8>>,
    pub videos: HashMap<String, Vec<PathBuf>>,
    pub sounds: Vec<Vec<u8>>,
    pub ambient: Option<Vec<u8>>,
}

/// Read the converted launcher assets: the first `demos` folder of converted files that has the
/// config (game_dir.rs `converted`: the import's `game\converted\demos`, a developer's
/// `decompiled\demos`), and the rest from that folder (so a folder the import left without its config,
/// made without ffmpeg, doesn't hide a whole one further down the lookup).
pub fn gather() -> DemosData {
    let mut data = DemosData::default();
    let Some(dir) = converted(&format!("{}/{}", launcher::DEMOS, launcher::INX)).and_then(|f| f.parent().map(Path::to_path_buf)) else {
        eprintln!("demos: the Game Demos launcher isn't there (no converted {}\\{}), so the title leaves DEMOS out; {}", launcher::DEMOS, launcher::INX,
                  made_by());
        return data;
    };
    let Some(inx) = std::fs::read(dir.join(launcher::INX)).ok() else {
        eprintln!("demos: {} didn't read, so the title leaves DEMOS out; {}", game_dir::shown(&dir.join(launcher::INX)), made_by());
        return data;
    };
    let config = parse_inx(&inx);
    let mut pngs: HashSet<String> = HashSet::new();
    let mut stems: HashSet<String> = HashSet::new();
    for menu in &config.menus {
        let mut consider = |entry: &Entry| {
            if entry.preview.to_ascii_lowercase().ends_with(".png") {
                pngs.insert(key_of(&entry.preview));
            }
            if let Some(stem) = video_stem(&entry.preview) {
                stems.insert(stem);
            }
            if let Some(stem) = video_stem(&entry.file) {
                stems.insert(stem);
            }
        };
        consider(&menu.entry);
        for item in &menu.items {
            consider(item);
        }
    }
    for key in pngs {
        match std::fs::read(dir.join("media").join(&key)) {
            Ok(bytes) => { data.previews.insert(key, bytes); }
            Err(e) => eprintln!("demos: preview demos/media/{key} missing ({e})"),
        }
    }
    for stem in stems {
        let vdir = dir.join("videos").join(&stem);
        let mut files: Vec<PathBuf> = std::fs::read_dir(&vdir).map(|r| r.flatten().map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("jpg"))).collect()).unwrap_or_default();
        files.sort();
        if files.is_empty() {
            eprintln!("demos: no frames in {} (the launcher says so when it is picked); {}", game_dir::shown(&vdir), made_by());
        } else {
            data.videos.insert(stem, files);
        }
    }
    let ui = dir.join("ui");
    let read = |name: &str| std::fs::read(ui.join(name)).ok();
    data.background = read("background.png");
    data.arrow_up = read("arrow_up.png");
    data.arrow_down = read("arrow_down.png");
    data.select_bar = read("select_bar.png");
    data.loading_0 = read("loading_0.png");
    data.loading_1 = read("loading_1.png");
    data.font = read("arialuni.ttf");
    for i in 0..6 {
        if let Some(bytes) = read(&format!("sound_{i}.wav")) {
            data.sounds.push(bytes);
        }
    }
    data.ambient = read("ambient.wav");
    data.config = Some(config);
    data
}

/// The launcher's installed assets: handles to its images, font, sounds and video frame
/// lists, and its parsed config.
#[derive(Resource)]
pub struct Demos {
    pub ready: bool,
    pub config: DemosConfig,
    pub background: Option<Handle<Image>>,
    pub arrow_up: Option<Handle<Image>>,
    pub arrow_down: Option<Handle<Image>>,
    pub select_bar: Option<Handle<Image>>,
    pub loading_0: Option<Handle<Image>>,
    pub loading_1: Option<Handle<Image>>,
    pub font: Option<Handle<Font>>,
    pub previews: HashMap<String, Handle<Image>>,
    pub videos: HashMap<String, Arc<Frames>>,
    pub sounds: Vec<Handle<AudioSource>>,
    pub ambient: Option<Handle<AudioSource>>,
}

impl Default for Demos {
    fn default() -> Self {
        Demos {
            ready: false, config: DemosConfig::default(), background: None, arrow_up: None, arrow_down: None, select_bar: None,
            loading_0: None, loading_1: None, font: None, previews: HashMap::new(), videos: HashMap::new(), sounds: vec![], ambient: None,
        }
    }
}

/// A PNG's bytes as an image (the converted UI pictures and previews).
fn png_image(bytes: &[u8]) -> Option<Image> {
    Image::from_buffer(bytes, ImageType::Extension("png"), CompressedImageFormats::NONE, true, ImageSampler::Default,
                       RenderAssetUsages::default()).ok()
}

/// Put the launcher's assets in the world as handles; returns the `Demos` resource.
pub fn install(world: &mut World, data: DemosData) -> Demos {
    let Some(config) = data.config else { return Demos::default() };
    let DemosData { config: _, background, arrow_up, arrow_down, select_bar, loading_0, loading_1, font, previews, videos, sounds, ambient } = data;
    let (background, arrow_up, arrow_down, select_bar, loading_0, loading_1, previews) = {
        let mut images = world.resource_mut::<Assets<Image>>();
        let add = |images: &mut Assets<Image>, bytes: Option<Vec<u8>>| bytes.as_deref().and_then(png_image).map(|img| images.add(img));
        let previews = previews.into_iter().filter_map(|(k, bytes)| png_image(&bytes).map(|img| (k, images.add(img)))).collect();
        (add(&mut images, background), add(&mut images, arrow_up), add(&mut images, arrow_down), add(&mut images, select_bar),
         add(&mut images, loading_0), add(&mut images, loading_1), previews)
    };
    let font = font.and_then(|bytes| Font::try_from_bytes(bytes).ok()).map(|f| world.resource_mut::<Assets<Font>>().add(f));
    let (sounds, ambient) = {
        let mut sources = world.resource_mut::<Assets<AudioSource>>();
        let sounds = sounds.into_iter().map(|b| sources.add(AudioSource { bytes: Arc::from(b.into_boxed_slice()) })).collect();
        let ambient = ambient.map(|b| sources.add(AudioSource { bytes: Arc::from(b.into_boxed_slice()) }));
        (sounds, ambient)
    };
    let videos = videos.into_iter().map(|(k, files)| (k, Arc::new(Frames::Files(files)))).collect();
    let ready = background.is_some() && font.is_some();
    if !ready {
        eprintln!("demos: the launcher's background or font didn't read, so the title leaves DEMOS out; {}", made_by());
    }
    Demos { ready, config, background, arrow_up, arrow_down, select_bar, loading_0, loading_1, font, previews, videos, sounds, ambient }
}

/// Which list of the launcher is shown: the main list (`Demos`, `Videos`) or one menu's items.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum View {
    #[default]
    Root,
    /// `Sub(t)` is the `t`-th menu of `cdx.inx`'s `[MainMenu]` (0 `DemosMenu`, 1 `VideosMenu`).
    Sub(usize),
}

/// The slide a list plays while the select bar or the window moves (demos.xbe's list control
/// animation state `+0x24`: 1 / 2 list scroll, 3 / 4 select bar slide, 5 / 6 page slide; the
/// times are seconds on `menu_clock`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Anim {
    /// The select bar slides from row `from_slot` to the new pick (`+0x24` 3 / 4): 160,000,000
    /// rdtsc ticks (`FUN_0001b2c2`).
    Bar { from_slot: usize, start: f32 },
    /// The list scrolls one row in `dir` (+1: the pick moved down, the rows move up; -1: up,
    /// the rows move down) (`+0x24` 1 / 2): 300,000,000 ticks (`FUN_0001b2c2`).
    Scroll { dir: i32, start: f32 },
    /// A page change, first part (`+0x24` 5): the old list slides up and out, then the list
    /// becomes `to`'s (`FUN_0001a95c`), 400,000,000 ticks.
    PageOut { to: View, start: f32 },
    /// A page change, second part (`+0x24` 6): the new list slides down from above into
    /// place (`FUN_0001af1a`), 400,000,000 ticks from `start`; `since` is the page change's
    /// own start, which the LOADING cards' toggle (`+0x48`) counts from.
    PageIn { start: f32, since: f32 },
}

impl Anim {
    /// The step's time: demos.xbe's `+0x38` (rdtsc ticks) in seconds (`BAR_SLIDE_TIME` etc.).
    fn duration(self) -> f32 {
        match self {
            Anim::Bar { .. } => BAR_SLIDE_TIME,
            Anim::Scroll { .. } => LIST_SCROLL_TIME,
            Anim::PageOut { .. } | Anim::PageIn { .. } => PAGE_SLIDE_TIME,
        }
    }

    /// The step's start, seconds on `menu_clock`.
    fn start(self) -> f32 {
        match self {
            Anim::Bar { start, .. } | Anim::Scroll { start, .. } | Anim::PageOut { start, .. } | Anim::PageIn { start, .. } => start,
        }
    }
}

/// The launcher's state kept in `Menu` across screens: the list shown, each list's selected
/// entry, the popup's message (an interactive demo that can't run, a missing video), the item
/// whose preview and description show, and the running animation.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    pub view: View,
    pub main_pick: usize,
    /// The picked item of each menu in `[MainMenu]` order (resized to `config.main.len()`).
    pub sub_pick: Vec<usize>,
    pub popup: Option<String>,
    /// The item whose preview and description the screen shows: the pick when the last
    /// animation ended (`None` during a page slide, whose preview box shows the LOADING cards).
    pub preview: Option<(View, usize)>,
    /// The running animation; `None` when the list is settled.
    pub anim: Option<Anim>,
}

impl State {
    fn pick(&self, view: View) -> usize {
        match view {
            View::Root => self.main_pick,
            View::Sub(t) => self.sub_pick.get(t).copied().unwrap_or(0),
        }
    }

    fn set_pick(&mut self, view: View, pick: usize) {
        match view {
            View::Root => self.main_pick = pick,
            View::Sub(t) => {
                if let Some(p) = self.sub_pick.get_mut(t) {
                    *p = pick;
                }
            }
        }
    }
}

/// The number of items in a list: the main menus' own entries, or the picked menu's items.
fn list_len(demos: &Demos, view: View) -> usize {
    match view {
        View::Root => demos.config.main.len(),
        View::Sub(t) => demos.config.main.get(t).and_then(|&i| demos.config.menus.get(i)).map_or(0, |m| m.items.len()),
    }
}

/// The first shown row of a list of `n` items with `pick` selected: demos.xbe's window
/// (`FUN_0002b003`): it scrolls by one row when the item two steps past the new pick is not
/// in the five rows, so the selection stays two rows from the edge of a long list. With five
/// or fewer items it is always 0.
fn window_first(pick: usize, n: usize) -> usize {
    if n <= MAX_ROWS {
        0
    } else {
        pick.saturating_sub(2).min(n - MAX_ROWS)
    }
}

/// Start a move from the current pick to `to` in a list of `len` items (demos.xbe
/// `FUN_0001b2c2`): the pick changes at once; the select bar slides when the window stays,
/// and the list scrolls one row when the window moves. The preview stays on the old item
/// until the animation ends (`state.preview` is not touched).
fn begin_move(state: &mut State, view: View, to: usize, len: usize, now: f32) {
    let from = state.pick(view).min(len.saturating_sub(1));
    let old_first = window_first(from, len);
    let new_first = window_first(to, len);
    state.set_pick(view, to);
    state.anim = Some(if new_first == old_first {
        Anim::Bar { from_slot: from - old_first, start: now }
    } else {
        Anim::Scroll { dir: if new_first > old_first { 1 } else { -1 }, start: now }
    });
}

/// Start a page slide to `to` (`FUN_0001a95c`): the old preview stops, the list slides out
/// with the LOADING cards in the preview box, and `to`'s list slides in after it.
fn begin_page(state: &mut State, to: View, now: f32) {
    state.preview = None;
    state.anim = Some(Anim::PageOut { to, start: now });
}

/// Finish the running step at `now` (demos.xbe `FUN_0001af1a` / `FUN_0001b056`): a bar slide
/// or scroll ends the animation and switches the preview to the new pick; a page slide's
/// first part switches the list and starts its second part; the second part ends it and
/// switches the preview.
fn finish_step(state: &mut State, anim: Anim, now: f32) {
    match anim {
        Anim::Bar { .. } | Anim::Scroll { .. } => {
            state.anim = None;
            let view = state.view;
            state.preview = Some((view, state.pick(view)));
        }
        Anim::PageOut { to, start } => {
            state.view = to;
            state.preview = None;
            state.anim = Some(Anim::PageIn { start: now, since: start });
        }
        Anim::PageIn { .. } => {
            state.anim = None;
            let view = state.view;
            state.preview = Some((view, state.pick(view)));
        }
    }
}

/// Whether the running animation is a page slide (states 5 and 6): its preview box shows the
/// LOADING cards and no description, and the select bar is not drawn.
fn is_page_slide(anim: Option<Anim>) -> bool {
    matches!(anim, Some(Anim::PageOut { .. }) | Some(Anim::PageIn { .. }))
}

/// The LOADING card shown `elapsed` seconds into a page slide (`FUN_0001ab05`): the counter
/// `+0x48` starts at 0 (even: `loading_1.png`, `+0x2a0`) and flips every 30,000,000 ticks to
/// `loading_0.png` (`+0x284`) and back. 0 is `loading_1`, 1 is `loading_0`.
fn loading_card(elapsed: f32) -> usize {
    ((elapsed / LOADING_FRAME_TIME).max(0.0) as usize) & 1
}

/// The y offset (screen units) the list's rows have at `k` (0..=1) of `anim`; `rows` is the
/// list's visible row count (`min(n - first, MAX_ROWS)`). demos.xbe's `FUN_0001a7b8` moves in
/// whole pixels: `start + round(k * (end - start))`.
fn row_offset(anim: Anim, k: f32, rowstep: f32, rows: usize) -> f32 {
    match anim {
        Anim::Bar { .. } => 0.0,
        Anim::Scroll { dir, .. } => {
            if dir > 0 {
                (-k * rowstep).round()
            } else {
                -rowstep + (k * rowstep).round()
            }
        }
        Anim::PageOut { .. } => (-k * rows as f32 * rowstep).round(),
        Anim::PageIn { .. } => -(rows as f32) * rowstep + (k * rows as f32 * rowstep).round(),
    }
}

/// A row's opacity while the list moves (`FUN_0001a686`): a row's box (`y` .. `y + row_h`)
/// fades over one row height as it crosses the list's top (`MENU_Y`) or bottom (`MENU_Y +
/// rowstep * MAX_ROWS`). At rest every row is 1.
fn row_alpha(y: f32, row_h: f32, rowstep: f32, max_rows: usize) -> f32 {
    let top = MENU_Y;
    let bottom = MENU_Y + rowstep * max_rows as f32;
    let mut a = 1.0;
    if y < top {
        a = if y < top - rowstep { 0.0 } else { 1.0 - (top - y) / rowstep };
    }
    if y + row_h > bottom {
        a *= if y + row_h > bottom + rowstep { 0.0 } else { 1.0 - (y + row_h - bottom) / rowstep };
    }
    a
}

/// The select bar's top at `k` (0..=1) of a bar slide: whole pixels from `from` to `to`
/// (`FUN_0001a7b8`).
fn slide_px(from: f32, to: f32, k: f32) -> f32 {
    from + ((to - from) * k).round()
}

/// Enter the launcher from the title, on its first list (`Demos` picked).
pub fn open(menu: &mut Menu) {
    menu.screen = Screen::Demos;
    menu.demos = State { preview: Some((View::Root, 0)), ..default() };
}

/// Jump to a launcher list for a test shot: `demos` (main list, pick 0/1), `demos_menu` (the
/// Demos submenu, pick the item) or `demos_videos` (the Videos submenu, pick the item).
pub fn for_shot(menu: &mut Menu, which: &str, pick: Option<usize>, demos: &Demos) {
    menu.screen = Screen::Demos;
    let mut state = State { sub_pick: vec![0; demos.config.main.len()], ..default() };
    let tab = |name: &str| demos.config.main.iter().position(|&i| demos.config.menus.get(i).is_some_and(|m| m.name == name)).unwrap_or(0);
    match which {
        "demos" => {
            let n = demos.config.main.len();
            state.main_pick = pick.unwrap_or(0).min(n.saturating_sub(1));
        }
        "demos_menu" | "demos_videos" => {
            let t = if which == "demos_videos" { tab("VideosMenu") } else { tab("DemosMenu") };
            let n = demos.config.main.get(t).and_then(|&i| demos.config.menus.get(i)).map_or(0, |m| m.items.len());
            state.view = View::Sub(t);
            state.set_pick(View::Sub(t), pick.unwrap_or(0).min(n.saturating_sub(1)));
        }
        _ => {}
    }
    state.preview = Some((state.view, state.pick(state.view)));
    state.anim = None;
    menu.demos = state;
}

/// Play one of the launcher's sounds (`cdx.xwb`'s waves), quiet under `BF_MUTE`.
fn cdx_sound(commands: &mut Commands, demos: &Demos, wave: usize) {
    let Some(handle) = demos.sounds.get(wave) else { return };
    if sound_started(&format!("cdx sound {wave}")) {
        commands.spawn((AudioPlayer::new(handle.clone()), PlaybackSettings::DESPAWN, Voice::new(SoundClass::Menu, 1.0),
                        super::super::pause_menu::MenuVoice));
    }
}

/// One line of ArialUni text at (x, y) screen units, left-aligned; `width` wraps the line
/// (description, popup), `None` keeps it on one line.
#[allow(clippy::too_many_arguments)]
fn text_at(commands: &mut Commands, parent: Entity, demos: &Demos, text: &str, size: f32, color: Color, x: f32, y: f32,
           width: Option<f32>, centred: bool) -> Option<Entity> {
    let font = demos.font.clone()?;
    let layout = if centred {
        TextLayout::new_with_justify(JustifyText::Center).with_linebreak(LineBreak::WordBoundary)
    } else if width.is_some() {
        TextLayout::new_with_linebreak(LineBreak::WordBoundary)
    } else {
        TextLayout::new_with_no_wrap()
    };
    let mut node = Node { position_type: PositionType::Absolute, left: Val::Px(x), top: Val::Px(y), ..default() };
    if let Some(w) = width {
        node.width = Val::Px(w);
    }
    Some(commands.spawn((Text::new(text), TextFont { font, font_size: size, ..default() }, TextColor(color), layout, node,
                         ChildOf(parent))).id())
}

/// Right-aligned text whose right edge is at `x` (the A / B labels beside the background's
/// baked button icons).
fn text_right(commands: &mut Commands, screen: Entity, demos: &Demos, text: &str, size: f32, color: Color, x: f32, y: f32) {
    let Some(font) = demos.font.clone() else { return };
    commands.spawn((Text::new(text), TextFont { font, font_size: size, ..default() }, TextColor(color),
                    TextLayout::new_with_justify(JustifyText::Right), Node { position_type: PositionType::Absolute,
                    right: Val::Px(W - x), top: Val::Px(y), ..default() }, ChildOf(screen)));
}

/// A video playing in the preview box: its frames, the shown frame, and the GPU image.
#[derive(Component)]
pub struct PreviewMovie {
    /// The item's preview key (`key_of`), which `PreviewClock` keeps the position under.
    key: String,
    frames: Arc<Frames>,
    image: Handle<Image>,
    clock: f32,
    shown: usize,
    step: usize,
}

/// Where the preview video has played to, kept across the launcher's rebuilds: CDX keeps the
/// old item's preview running while the select bar slides or the list scrolls (`FUN_0001b056`
/// draws it until the preview switches at the animation's end). Cleared when no preview is on
/// screen (a page slide, or the launcher closed), so the next preview starts from the start.
#[derive(Resource, Default)]
pub struct PreviewClock {
    key: String,
    clock: f32,
}

/// A list row's text: its top at rest (screen units), which `animate` offsets.
#[derive(Component)]
pub struct DemosRow {
    base_y: f32,
}

/// The select bar: its top at the start and end of a bar slide (equal when static).
#[derive(Component)]
pub struct DemosBar {
    from: f32,
    to: f32,
}

/// One of the two LOADING cards shown in the preview box during a page slide (0 is
/// `loading_1.png`, 1 is `loading_0.png`).
#[derive(Component)]
pub struct DemosLoading(usize);

/// The launcher's looping ambient bed (the CDX screen's music; `AudioPlayer` with `Music`
/// class, so the settings' Music volume applies as it does to the game menu's).
#[derive(Component)]
pub struct Ambient;

/// The video an item picked: `finish_video` plays it fullscreen through the menu's movie
/// player (AppState::Intro, like CREDITS), then opens the launcher again on the same list.
#[derive(Resource)]
pub(super) struct PlayVideo {
    stem: String,
    volume: f32,
}

/// Build the launcher's screen (`play_menu::build` calls it when the menu changes).
pub fn build(commands: &mut Commands, screen: Entity, demos: &Demos, state: &State, images: &mut Assets<Image>,
             clock: Option<&PreviewClock>) {
    if !demos.ready {
        return;
    }
    let layout = &demos.config.layout;
    let rowstep = layout.item_h + layout.item_vspace;
    if let Some(background) = &demos.background {
        commands.spawn((ImageNode::new(background.clone()), Node { position_type: PositionType::Absolute, left: Val::Px(0.0),
                        top: Val::Px(0.0), width: Val::Px(W), height: Val::Px(H), ..default() }, ChildOf(screen)));
    }
    // the current list: the main menus' own entries, or the picked menu's items
    let view = state.view;
    let entries: Vec<&Entry> = match view {
        View::Root => demos.config.main.iter().filter_map(|&i| demos.config.menus.get(i)).map(|m| &m.entry).collect(),
        View::Sub(t) => demos.config.main.get(t).and_then(|&i| demos.config.menus.get(i)).map(|m| m.items.iter().collect()).unwrap_or_default(),
    };
    let n = entries.len();
    let pick = state.pick(view).min(n.saturating_sub(1));
    let first = window_first(pick, n);
    let anim = state.anim;
    // the rows drawn (demos.xbe FUN_0001b056): six while the list moves (MenuMaxItems + 1), so
    // the row coming in at the far edge is there to fade; a scroll down draws from the old
    // first row and a scroll up from the new one, both letting the rows move by the offset.
    let max_drawn = if matches!(anim, Some(Anim::Scroll { .. }) | Some(Anim::PageOut { .. }) | Some(Anim::PageIn { .. })) {
        MAX_ROWS + 1
    } else {
        MAX_ROWS
    };
    let draw_first = match anim {
        Some(Anim::Scroll { dir, .. }) if dir > 0 => first.saturating_sub(1),
        _ => first,
    };
    let draw_count = max_drawn.min(n.saturating_sub(draw_first));
    // the select bar: hidden during a page slide (FUN_0001b056 draws it only outside states
    // 5 / 6); it slides between rows on a Bar step, and stays at the new pick's row on a
    // scroll.
    if !is_page_slide(anim) && n > 0 {
        if let Some(bar) = &demos.select_bar {
            let rest = MENU_Y + pick.saturating_sub(first) as f32 * rowstep - layout.sel_margin;
            let (from, to) = match anim {
                Some(Anim::Bar { from_slot, .. }) => (MENU_Y + from_slot as f32 * rowstep - layout.sel_margin, rest),
                _ => (rest, rest),
            };
            commands.spawn((ImageNode::new(bar.clone()), Node { position_type: PositionType::Absolute,
                            left: Val::Px(MENU_X - layout.sel_margin), top: Val::Px(from),
                            width: Val::Px(layout.sel_w + 2.0 * layout.sel_margin), height: Val::Px(layout.sel_h + 2.0 * layout.sel_margin),
                            ..default() }, DemosBar { from, to }, ChildOf(screen)));
        }
    }
    // the list's clip box (demos.xbe's scissors rectangle) with the rows inside it
    let clip_left = MENU_X - CLIP_SIDE;
    let clip_top = MENU_Y - CLIP_TOP;
    let clip_w = layout.item_w + 2.0 * CLIP_SIDE;
    let clip_h = rowstep * MAX_ROWS as f32 + CLIP_TOP + CLIP_BOTTOM;
    let list = commands.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(clip_left), top: Val::Px(clip_top),
                                      width: Val::Px(clip_w), height: Val::Px(clip_h), overflow: Overflow::clip(), ..default() },
                               ChildOf(screen))).id();
    for slot in 0..draw_count {
        let i = draw_first + slot;
        let y = MENU_Y + slot as f32 * rowstep;
        if let Some(entry) = entries.get(i) {
            if let Some(t) = text_at(commands, list, demos, &entry.display, layout.menu_font, layout.main_text,
                    (MENU_X - clip_left) + layout.text_hmargin, (y - clip_top) + layout.text_vmargin, None, false) {
                commands.entity(t).insert(DemosRow { base_y: y });
            }
        }
        // the mouse's target on the row's own box
        commands.spawn((Button, Item::Demos(i), super::super::hud::at(MENU_X, y, layout.item_w, layout.item_h), ChildOf(screen)));
    }
    // the scroll arrows, when the list goes past the five rows (FUN_0001b056: up when the
    // window's first row has one before it; down when all the drawn rows are there and one
    // follows the last)
    let arrow_size = Vec2::new(32.0, 16.0);
    if first > 0 {
        if let Some(up) = &demos.arrow_up {
            commands.spawn((ImageNode::new(up.clone()), Node { position_type: PositionType::Absolute, left: Val::Px(layout.up_arrow.x),
                            top: Val::Px(layout.up_arrow.y), width: Val::Px(arrow_size.x), height: Val::Px(arrow_size.y), ..default() },
                            ChildOf(screen)));
        }
    }
    if draw_count == max_drawn && draw_first + draw_count < n {
        if let Some(down) = &demos.arrow_down {
            commands.spawn((ImageNode::new(down.clone()), Node { position_type: PositionType::Absolute, left: Val::Px(layout.down_arrow.x),
                            top: Val::Px(layout.down_arrow.y), width: Val::Px(arrow_size.x), height: Val::Px(arrow_size.y), ..default() },
                            ChildOf(screen)));
        }
    }
    let (px, py, pw, ph) = layout.preview;
    let (dx, dy, dw, _dh) = layout.description;
    if is_page_slide(anim) {
        // the preview box's LOADING cards (FUN_0001ab05), flipped by `animate`
        for (i, card) in [(0, demos.loading_1.as_ref()), (1, demos.loading_0.as_ref())] {
            if let Some(card) = card {
                commands.spawn((ImageNode::new(card.clone()), Node { position_type: PositionType::Absolute, left: Val::Px(px), top: Val::Px(py),
                                width: Val::Px(pw), height: Val::Px(ph), ..default() },
                                if i == 0 { Visibility::Inherited } else { Visibility::Hidden }, DemosLoading(i), ChildOf(screen)));
            }
        }
    } else {
        // the shown preview and description: the old item while the bar slides or the list
        // scrolls; the pick itself when settled
        let shown = state.preview.filter(|&(v, _)| v == view).map_or(pick, |(_, p)| p).min(n.saturating_sub(1));
        if let Some(entry) = entries.get(shown) {
            // the preview: a PNG, or the video looping in the box (silent)
            let pkey = key_of(&entry.preview);
            if let Some(image) = demos.previews.get(&pkey) {
                commands.spawn((ImageNode::new(image.clone()), Node { position_type: PositionType::Absolute, left: Val::Px(px), top: Val::Px(py),
                                width: Val::Px(pw), height: Val::Px(ph), ..default() }, ChildOf(screen)));
            } else if let Some(frames) = video_stem(&entry.preview).and_then(|s| demos.videos.get(&s).cloned()) {
                if let Some(first_frame) = frames.image(0) {
                    let image = images.add(first_frame);
                    let step = (VIDEO_FPS / PREVIEW_FPS).round().max(1.0) as usize;
                    let start = clock.filter(|c| c.key == pkey).map_or(0.0, |c| c.clock);
                    commands.spawn((ImageNode::new(image.clone()), Node { position_type: PositionType::Absolute, left: Val::Px(px), top: Val::Px(py),
                                    width: Val::Px(pw), height: Val::Px(ph), ..default() },
                                    PreviewMovie { key: pkey.clone(), frames, image, clock: start, shown: usize::MAX, step }, ChildOf(screen)));
                }
            }
            if !entry.description.is_empty() {
                text_at(commands, screen, demos, &entry.description, layout.description_font, layout.description_text, dx, dy, Some(dw), false);
            }
        }
    }
    if let Some(entry) = entries.get(pick) {
        let a_label = match entry.action.to_ascii_lowercase().as_str() {
            "video" => "Watch Movie",
            "demo" => "Run Demo",
            "submenu" => "Select",
            _ => "Select",
        };
        text_right(commands, screen, demos, a_label, layout.button_font, layout.a_text, layout.a_button.x, layout.a_button.y);
    }
    text_right(commands, screen, demos, "Back", layout.button_font, layout.b_text, layout.b_button.x, layout.b_button.y);
    if let Some(message) = &state.popup {
        let (bx, by, bw, bh) = (100.0, 155.0, 440.0, 150.0);
        // (a dim over the launcher keeps the semi-transparent CDX popup's text readable)
        commands.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), width: Val::Px(W), height: Val::Px(H),
                        ..default() }, BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.45)), ZIndex(9), ChildOf(screen)));
        commands.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(bx), top: Val::Px(by), width: Val::Px(bw), height: Val::Px(bh),
                        border: UiRect::all(Val::Px(1.0)), ..default() }, BackgroundColor(layout.popup_back), BorderColor(layout.main_text),
                        ZIndex(10), ChildOf(screen)));
        let full = format!("{message}\n\nPress A or B to close.");
        if let Some(t) = text_at(commands, screen, demos, &full, layout.popup_font, layout.popup_text, bx + 20.0, by + 24.0, Some(bw - 40.0), true) {
            commands.entity(t).insert(ZIndex(11));
        }
        commands.spawn((Button, Item::DemosPopup, ZIndex(20), super::super::hud::at(0.0, 0.0, W, H), ChildOf(screen)));
    }
}

/// Advance the preview box's looping video (every second converted frame: 15 fps) and keep
/// its position in `PreviewClock` across the launcher's rebuilds.
pub fn preview(time: Res<Time>, mut images: ResMut<Assets<Image>>, mut previews: Query<&mut PreviewMovie>, mut clock: ResMut<PreviewClock>) {
    if previews.is_empty() {
        // (no preview on screen: a page slide, or the launcher closed — the next preview
        // starts from the beginning, as CDX's does when it switches)
        if !clock.key.is_empty() || clock.clock != 0.0 {
            clock.key.clear();
            clock.clock = 0.0;
        }
        return;
    }
    for mut p in &mut previews {
        let len = p.frames.len();
        if len == 0 {
            continue;
        }
        p.clock += time.delta_secs();
        let frame = ((p.clock * PREVIEW_FPS) as usize * p.step) % len;
        if frame != p.shown {
            p.shown = frame;
            if let Some(img) = p.frames.image(frame) {
                let _ = images.insert(&p.image, img);
            }
        }
        if clock.key != p.key || clock.clock != p.clock {
            clock.key = p.key.clone();
            clock.clock = p.clock;
        }
    }
}

/// Run the launcher's animation (`Anim`): move the rows and the select bar, fade the rows at
/// the list's edges, flip the LOADING cards, and finish the step when its time is up (which
/// changes `Menu`, so `play_menu::build` lays the screen out again).
pub fn animate(time: Res<Time>, menu: Option<ResMut<Menu>>, demos: Option<Res<Demos>>,
               mut rows: Query<(&DemosRow, &mut Node, &mut TextColor)>,
               mut bars: Query<(&DemosBar, &mut Node), Without<DemosRow>>,
               mut cards: Query<(&DemosLoading, &mut Visibility)>) {
    let (Some(menu), Some(demos)) = (menu, demos) else { return };
    let (anim, pick, n) = {
        let m: &Menu = &menu;
        if m.screen != Screen::Demos {
            return;
        }
        let Some(anim) = m.demos.anim else { return };
        let view = m.demos.view;
        let n = list_len(&demos, view);
        (anim, m.demos.pick(view).min(n.saturating_sub(1)), n)
    };
    let layout = &demos.config.layout;
    let rowstep = layout.item_h + layout.item_vspace;
    let now = super::menu_clock(&time);
    let elapsed = (now - anim.start()).max(0.0);
    let k = (elapsed / anim.duration()).clamp(0.0, 1.0);
    let first = window_first(pick, n);
    let visible = MAX_ROWS.min(n.saturating_sub(first));
    let offset = row_offset(anim, k, rowstep, visible);
    let base = layout.main_text;
    for (row, mut node, mut color) in &mut rows {
        let y = row.base_y + offset;
        let top = Val::Px(y - (MENU_Y - CLIP_TOP) + layout.text_vmargin);
        if node.top != top {
            node.top = top;
        }
        let c = base.with_alpha(base.alpha() * row_alpha(y, layout.item_h, rowstep, MAX_ROWS));
        if color.0 != c {
            color.0 = c;
        }
    }
    if let Anim::Bar { .. } = anim {
        if let Ok((bar, mut node)) = bars.single_mut() {
            let top = Val::Px(slide_px(bar.from, bar.to, k));
            if node.top != top {
                node.top = top;
            }
        }
    }
    if is_page_slide(Some(anim)) {
        let since = match anim {
            Anim::PageOut { start, .. } => start,
            Anim::PageIn { since, .. } => since,
            _ => 0.0,
        };
        let card = loading_card((now - since).max(0.0));
        for (c, mut vis) in &mut cards {
            let v = if c.0 == card { Visibility::Inherited } else { Visibility::Hidden };
            if *vis != v {
                *vis = v;
            }
        }
    }
    if elapsed >= anim.duration() {
        let mut menu = menu;
        finish_step(&mut menu.demos, anim, now);
    }
}

/// The launcher's keys and pad: popup first (A or B closes it), then Up / Down, A to enter a
/// menu or play the picked item, B back (to the main list, or the title on DEMOS). A move
/// starts CDX's animation (`begin_move` / `begin_page`), and input is ignored until it ends
/// (demos.xbe's list control ignores input while its animation state is not 0).
pub fn input(commands: &mut Commands, menu: &mut Menu, asked: &Asked, demos: &Demos, now: f32) {
    if !demos.ready {
        // (BF_MENU_SCREEN=demos without the launcher: B goes back to the title, whose DEMOS is left out)
        if asked.back {
            menu.screen = Screen::Title;
            menu.title = 0;
        }
        return;
    }
    menu.demos.sub_pick.resize(demos.config.main.len(), 0);
    if menu.demos.popup.is_some() {
        if asked.select || asked.back {
            menu.demos.popup = None;
            cdx_sound(commands, demos, SND_PRESS);
        }
        return;
    }
    if menu.demos.anim.is_some() {
        return;
    }
    let view = menu.demos.view;
    let len = list_len(demos, view);
    if len == 0 {
        if asked.back {
            match view {
                View::Sub(t) => { menu.demos.main_pick = t; begin_page(&mut menu.demos, View::Root, now); }
                View::Root => { menu.screen = Screen::Title; menu.title = 1; }
            }
        }
        return;
    }
    let pick = menu.demos.pick(view).min(len - 1);
    if asked.up || asked.down {
        let to = if asked.up { pick.checked_sub(1) } else { Some(pick + 1).filter(|&i| i < len) };
        match to {
            Some(i) => {
                begin_move(&mut menu.demos, view, i, len, now);
                cdx_sound(commands, demos, SND_MOVE);
            }
            // (this list isn't one of the game's menus, which wrap (#950): demos.xbe's stops at its ends. A held
            // direction stops there in silence, #882)
            None if asked.repeat => {}
            None => cdx_sound(commands, demos, SND_ERROR),
        }
    } else if asked.select {
        match view {
            View::Root => {
                if pick < demos.config.main.len() {
                    begin_page(&mut menu.demos, View::Sub(pick), now);
                    cdx_sound(commands, demos, SND_PRESS);
                } else {
                    cdx_sound(commands, demos, SND_ERROR);
                }
            }
            View::Sub(t) => {
                let Some(entry) = demos.config.main.get(t).and_then(|&i| demos.config.menus.get(i)).and_then(|m| m.items.get(pick)) else {
                    cdx_sound(commands, demos, SND_ERROR);
                    return;
                };
                match entry.action.to_ascii_lowercase().as_str() {
                    "video" => {
                        let path = if entry.file.is_empty() { &entry.preview } else { &entry.file };
                        match video_stem(path).filter(|s| demos.videos.contains_key(s)) {
                            Some(stem) => {
                                cdx_sound(commands, demos, SND_PRESS);
                                commands.insert_resource(PlayVideo { stem, volume: entry.fullscreen_volume.unwrap_or(1.0) });
                            }
                            None => {
                                // (Reloaded's own words: a video the import didn't convert, #790)
                                menu.demos.popup = Some(format!("This video hasn't been converted. Drop the disc image on {} to convert it.",
                                                                game_dir::exe_name()));
                                cdx_sound(commands, demos, SND_ERROR);
                            }
                        }
                    }
                    "demo" => {
                        let file = if entry.file.is_empty() { "its own Xbox game" } else { &entry.file };
                        menu.demos.popup = Some(format!("{} is an interactive Xbox demo ({}). Reloaded cannot run it.", entry.display, file));
                        cdx_sound(commands, demos, SND_ERROR);
                    }
                    _ => cdx_sound(commands, demos, SND_ERROR),
                }
            }
        }
    } else if asked.back {
        match view {
            View::Sub(t) => {
                menu.demos.main_pick = t;
                begin_page(&mut menu.demos, View::Root, now);
                cdx_sound(commands, demos, SND_PRESS);
            }
            View::Root => {
                menu.screen = Screen::Title;
                menu.title = 1;
                cdx_sound(commands, demos, SND_PRESS);
            }
        }
    }
}

/// The mouse over the launcher's rows: pointing picks the row (with the move sound) and
/// starts the move's animation, clicking selects the row (and `play_menu::input`'s
/// `Screen::Demos` branch acts on it); while a popup is up, a click closes it; while an
/// animation runs, the mouse does nothing.
pub fn point(commands: &mut Commands, menu: &mut Menu, demos: &Demos, i: usize, click: bool, moved: bool, asked: &mut Asked, now: f32) {
    if !demos.ready {
        return;
    }
    menu.demos.sub_pick.resize(demos.config.main.len(), 0);
    if menu.demos.popup.is_some() {
        if click {
            asked.select = true;
        }
        return;
    }
    if menu.demos.anim.is_some() {
        return;
    }
    let view = menu.demos.view;
    let len = list_len(demos, view);
    if i >= len {
        return;
    }
    if click || moved {
        if menu.demos.pick(view) != i {
            if click {
                // (a click on another row picks it and acts on it at once: the bar slide
                // would swallow the click, as input waits for the animation to end)
                menu.demos.set_pick(view, i);
                menu.demos.preview = Some((view, i));
            } else {
                begin_move(&mut menu.demos, view, i, len, now);
            }
            cdx_sound(commands, demos, SND_MOVE);
        }
        if click {
            asked.select = true;
        }
    }
}

/// Play the picked video fullscreen: the launcher's screen goes, the video plays through
/// the menu's movie player (AppState::Intro, with its sound), and `open_menu` opens the
/// launcher again on the same list when it ends or is skipped.
#[allow(clippy::too_many_arguments)]
pub(super) fn finish_video(mut commands: Commands, asked: Option<Res<PlayVideo>>, demos: Option<Res<Demos>>, parts: Query<Entity, With<MenuPart>>,
                    mut opening: ResMut<Opening>, mut next: ResMut<NextState<super::super::AppState>>, mut images: ResMut<Assets<Image>>,
                    mut sources: ResMut<Assets<AudioSource>>, mut clock: Option<ResMut<PreviewClock>>) {
    let (Some(asked), Some(demos)) = (asked, demos) else { return };
    commands.remove_resource::<PlayVideo>();
    if let Some(c) = clock.as_deref_mut() {
        c.key.clear();
        c.clock = 0.0;
    }
    let Some(frames) = demos.videos.get(&asked.stem).cloned() else { return };
    let files = match &*frames {
        Frames::Files(f) => f.clone(),
        Frames::Held(_) => vec![],
    };
    if files.is_empty() {
        return;
    }
    // (its sound beside its frames, in the folder `gather` read them from)
    let audio = files[0].parent().and_then(|d| std::fs::read(d.join(movies::AUDIO)).ok());
    for e in &parts {
        commands.entity(e).despawn();
    }
    commands.remove_resource::<Movie>();
    commands.insert_resource(FromDemos);
    commands.spawn((Camera2d, super::BootPart));
    let back = commands.spawn((Node { width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }, super::BootPart)).id();
    let movie = commands.spawn((ImageNode::default(), Node { position_type: PositionType::Absolute, ..default() }, Visibility::Hidden,
                                ChildOf(back))).id();
    let ui = Ui { screen: movie, movie };
    opening.0.push_back(Clip { frames: Frames::Files(files), audio, volume: asked.volume });
    super::next_movie(&mut commands, &mut opening, &mut images, &mut sources, &ui, "demo video sound");
    commands.insert_resource(ui);
    next.set(super::super::AppState::Intro);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn utf16(text: &str) -> Vec<u8> {
        let mut bytes = vec![0xFF, 0xFE];
        for unit in text.encode_utf16() {
            bytes.extend_from_slice(&unit.to_le_bytes());
        }
        bytes
    }

    #[test]
    fn cdx_inx_parses_layout_menus_and_entries() {
        let text = "# comment\n\
            [Layout]\n\
            MainTextColor=\"0xFFE1E1E1\" # a comment\n\
            MenuFontHeight=\"24\"\n\
            PreviewX=\"367\"\n\
            PreviewY=\"56\"\n\
            PreviewWidth=\"210\"\n\
            PreviewHeight=\"160\"\n\
            [MainMenu]\n\
            DemosMenu\n\
            VideosMenu\n\
            [DemosMenu]\n\
            Action=\"Submenu\"\n\
            DisplayName = \"Demos\"\n\
            Preview=\"Mech\\mechassault.png\"\n\
            Description = \"Demos desc\"\n\
            Demo1\n\
            [VideosMenu]\n\
            DisplayName=\"Videos\"\n\
            Preview=\"Videos\\halo2.bik\"\n\
            Description=\"Videos desc\"\n\
            Video1\n\
            [Video1]\n\
            DisplayName=\"Amped 2\"\n\
            Action=\"Video\"\n\
            Preview=\"Videos\\Amped2.xmv\"\n\
            FileName=\"Videos\\Amped2.xmv\"\n\
            FullScreenVolume=\"60\"\n\
            [Demo1]\n\
            DisplayName=\"Tao Feng\"\n\
            Action=\"Demo\"\n\
            Preview=\"FX\\FX.png\"\n\
            FileName=\"FX\\FX.xbe\"\n";
        let config = parse_inx(&utf16(text));
        assert_eq!(config.main, vec![0, 1]);
        assert_eq!(config.menus.len(), 2);
        assert_eq!(config.menus[0].name, "DemosMenu");
        assert_eq!(config.menus[0].entry.display, "Demos");
        assert_eq!(config.menus[0].entry.action, "Submenu");
        assert_eq!(config.menus[0].items.len(), 1);
        assert_eq!(config.menus[0].items[0].display, "Tao Feng");
        assert_eq!(config.menus[0].items[0].file, "FX\\FX.xbe");
        assert_eq!(config.menus[1].entry.description, "Videos desc");
        assert_eq!(config.menus[1].items[0].display, "Amped 2");
        assert_eq!(config.menus[1].items[0].fullscreen_volume, Some(0.6));
        assert_eq!(config.layout.menu_font, 24.0);
        assert_eq!(config.layout.button_font, 16.0);
        assert_eq!(config.layout.preview, (367.0, 56.0, 210.0, 160.0));
        assert_eq!(config.layout.description, (363.0, 237.0, 216.0, 94.0));
        let back = config.layout.popup_back.to_srgba();
        assert!((back.alpha - 0xAA as f32 / 255.0).abs() < 1e-4);
        let main = config.layout.main_text.to_srgba();
        assert!((main.red - 0xE1 as f32 / 255.0).abs() < 1e-4);
    }

    #[test]
    fn preview_keys_and_video_stems() {
        assert_eq!(key_of("Videos\\Amped2.xmv"), "videos/amped2.xmv");
        assert_eq!(video_stem("Videos\\Amped2.xmv").as_deref(), Some("amped2"));
        assert_eq!(video_stem("Videos\\halo2.BIK").as_deref(), Some("halo2"));
        assert_eq!(video_stem("FX\\FX.png"), None);
        assert_eq!(video_stem("Videos\\ps2"), None);
    }

    #[test]
    fn picks_are_per_menu_list() {
        let mut state = State { sub_pick: vec![2, 0], ..default() };
        assert_eq!(state.view, View::Root);
        assert_eq!(state.pick(View::Sub(0)), 2);
        assert_eq!(state.pick(View::Sub(1)), 0);
        assert_eq!(state.pick(View::Sub(9)), 0);
        state.set_pick(View::Sub(1), 3);
        state.set_pick(View::Sub(9), 4);
        state.set_pick(View::Root, 1);
        assert_eq!(state.sub_pick, vec![2, 3]);
        assert_eq!(state.pick(View::Root), 1);
    }

    #[test]
    fn window_keeps_two_rows_below_the_pick() {
        for n in 0..=5 {
            for pick in 0..n.max(1) {
                assert_eq!(window_first(pick, n), 0, "n {n} pick {pick}");
            }
        }
        // seven items: rows 0..4 until the pick is 3, then 1..5 with the pick at row 2
        assert_eq!(window_first(2, 7), 0);
        assert_eq!(window_first(3, 7), 1);
        assert_eq!(window_first(4, 7), 2);
        assert_eq!(window_first(5, 7), 2);
        assert_eq!(window_first(6, 7), 2);
        // eight items scroll to the end
        assert_eq!(window_first(5, 8), 3);
        assert_eq!(window_first(7, 8), 3);
    }

    #[test]
    fn moves_slide_the_bar_or_scroll_one_row() {
        let now = 0.5;
        // five items (Videos): never scrolls, the bar slides; the preview stays on the old item
        let mut state = State { view: View::Sub(1), sub_pick: vec![0, 2], preview: Some((View::Sub(1), 2)), ..default() };
        begin_move(&mut state, View::Sub(1), 3, 5, now);
        assert_eq!(state.sub_pick[1], 3);
        assert_eq!(state.anim, Some(Anim::Bar { from_slot: 2, start: now }));
        assert_eq!(state.preview, Some((View::Sub(1), 2)));
        let anim = state.anim.unwrap();
        finish_step(&mut state, anim, now + BAR_SLIDE_TIME);
        assert_eq!(state.anim, None);
        assert_eq!(state.preview, Some((View::Sub(1), 3)));
        // seven items: 2 -> 3 scrolls down (window 0 -> 1); the preview stays on 2
        let mut state = State { view: View::Sub(0), sub_pick: vec![2], preview: Some((View::Sub(0), 2)), ..default() };
        begin_move(&mut state, View::Sub(0), 3, 7, now);
        assert_eq!(state.anim, Some(Anim::Scroll { dir: 1, start: now }));
        assert_eq!(state.preview, Some((View::Sub(0), 2)));
        let anim = state.anim.unwrap();
        finish_step(&mut state, anim, now + LIST_SCROLL_TIME);
        assert_eq!(state.anim, None);
        assert_eq!(state.preview, Some((View::Sub(0), 3)));
        // 4 -> 5 with seven items stays in the window (the last row): the bar slides
        let mut state = State { view: View::Sub(0), sub_pick: vec![4], preview: Some((View::Sub(0), 4)), ..default() };
        begin_move(&mut state, View::Sub(0), 5, 7, now);
        assert_eq!(state.anim, Some(Anim::Bar { from_slot: 2, start: now }));
        // 4 -> 3 scrolls up (window 2 -> 1)
        let mut state = State { view: View::Sub(0), sub_pick: vec![4], preview: Some((View::Sub(0), 4)), ..default() };
        begin_move(&mut state, View::Sub(0), 3, 7, now);
        assert_eq!(state.anim, Some(Anim::Scroll { dir: -1, start: now }));
    }

    #[test]
    fn a_page_slide_has_two_parts_and_hides_the_preview() {
        let t0 = 1.0;
        let mut state = State { preview: Some((View::Root, 0)), sub_pick: vec![0, 2], ..default() };
        begin_page(&mut state, View::Sub(1), t0);
        assert_eq!(state.preview, None);
        assert_eq!(state.anim, Some(Anim::PageOut { to: View::Sub(1), start: t0 }));
        assert_eq!(state.view, View::Root);
        // the first part ends: the list switches, the second part starts, the preview is off
        let t1 = t0 + PAGE_SLIDE_TIME;
        let anim = state.anim.unwrap();
        finish_step(&mut state, anim, t1);
        assert_eq!(state.view, View::Sub(1));
        assert_eq!(state.anim, Some(Anim::PageIn { start: t1, since: t0 }));
        assert_eq!(state.preview, None);
        // the second part ends: the preview switches to the new list's pick
        let anim = state.anim.unwrap();
        finish_step(&mut state, anim, t1 + PAGE_SLIDE_TIME);
        assert_eq!(state.anim, None);
        assert_eq!(state.preview, Some((View::Sub(1), 2)));
        // B from the submenu slides back to the main list, on the submenu's row
        let mut state = State { view: View::Sub(1), sub_pick: vec![0, 2], main_pick: 1, preview: Some((View::Sub(1), 2)), ..default() };
        begin_page(&mut state, View::Root, t0);
        let anim = state.anim.unwrap();
        finish_step(&mut state, anim, t0 + PAGE_SLIDE_TIME);
        assert_eq!(state.view, View::Root);
        let anim = state.anim.unwrap();
        finish_step(&mut state, anim, t0 + 2.0 * PAGE_SLIDE_TIME);
        assert_eq!(state.preview, Some((View::Root, 1)));
    }

    #[test]
    fn animations_use_cdx_pixels_and_times() {
        // at rest nothing fades
        assert_eq!(row_alpha(MENU_Y, 52.0, 52.0, 5), 1.0);
        assert_eq!(row_alpha(MENU_Y + 4.0 * 52.0, 52.0, 52.0, 5), 1.0);
        // half a row above the top: half opacity; a full row above: gone
        assert!((row_alpha(MENU_Y - 26.0, 52.0, 52.0, 5) - 0.5).abs() < 1e-4);
        assert_eq!(row_alpha(MENU_Y - 52.0, 52.0, 52.0, 5), 0.0);
        // the row entering at the bottom: hidden at the bottom edge's row height below
        assert_eq!(row_alpha(MENU_Y + 5.0 * 52.0, 52.0, 52.0, 5), 0.0);
        // offsets: one row scroll is 52 px; the page slides the visible rows' full height
        let scroll_down = Anim::Scroll { dir: 1, start: 0.0 };
        assert_eq!(row_offset(scroll_down, 0.0, 52.0, 5), 0.0);
        assert_eq!(row_offset(scroll_down, 1.0, 52.0, 5), -52.0);
        let scroll_up = Anim::Scroll { dir: -1, start: 0.0 };
        assert_eq!(row_offset(scroll_up, 0.0, 52.0, 5), -52.0);
        assert_eq!(row_offset(scroll_up, 1.0, 52.0, 5), 0.0);
        let out = Anim::PageOut { to: View::Root, start: 0.0 };
        assert_eq!(row_offset(out, 0.0, 52.0, 2), 0.0);
        assert_eq!(row_offset(out, 1.0, 52.0, 2), -104.0);
        let inn = Anim::PageIn { start: 0.0, since: 0.0 };
        assert_eq!(row_offset(inn, 0.0, 52.0, 5), -260.0);
        assert_eq!(row_offset(inn, 1.0, 52.0, 5), 0.0);
        // the bar slides in whole pixels
        assert_eq!(slide_px(10.0, 62.0, 0.0), 10.0);
        assert_eq!(slide_px(10.0, 62.0, 1.0), 62.0);
        assert_eq!(slide_px(62.0, 10.0, 0.5), 36.0);
        // ticks at 733 MHz: 160M = 0.218 s, 300M = 0.409 s, 400M = 0.546 s, 30M = 0.041 s
        assert!((BAR_SLIDE_TIME - 0.21828).abs() < 1e-4);
        assert!((LIST_SCROLL_TIME - 0.40928).abs() < 1e-4);
        assert!((PAGE_SLIDE_TIME - 0.54570).abs() < 1e-4);
        assert!((LOADING_FRAME_TIME - 0.04093).abs() < 1e-4);
        // the LOADING cards: loading_1 first, loading_0 after one tick's time, and 13 flips by
        // the end of the first slide part (odd: loading_0)
        assert_eq!(loading_card(0.0), 0);
        assert_eq!(loading_card(LOADING_FRAME_TIME * 0.5), 0);
        assert_eq!(loading_card(LOADING_FRAME_TIME * 1.5), 1);
        assert_eq!(loading_card(PAGE_SLIDE_TIME), 1);
    }
}
