//! The Xbox "Game Demos" launcher (demos.xbe, Microsoft's CDX disc launcher) in the front
//! end: the title's DEMOS opens it, drawn from its own data (`Brute Force/cdxmedia/cdx.inx`,
//! `cdx.xpr`, `cdx.xwb`, `ArialUni.Ttf`, the ambient bed and the preview pictures) converted
//! once by `python tools/convert_demos.py` into `decompiled/demos/` (docs/menu.md).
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
use bf_viewer::game_dir::converted;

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

/// Split a cdx.inx line at its `#` comments: a `#` outside double quotes starts a comment.
fn strip_comment(line: &str) -> &str {
    let mut quoted = false;
    for (i, c) in line.char_indices() {
        if c == '"' {
            quoted = !quoted;
        } else if c == '#' && !quoted {
            return &line[..i];
        }
    }
    line
}

/// Parse cdx.inx (UTF-16 LE with BOM, `[Section]`, `Key="Value"` or a bare word a line) into
/// its config. Text is cut at the first `=` outside quotes; surrounding quotes are removed.
fn parse_inx(bytes: &[u8]) -> DemosConfig {
    let mut units: Vec<u16> = bytes.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
    if units.first() == Some(&0xFEFF) {
        units.remove(0);
    }
    let text = String::from_utf16_lossy(&units);
    let mut sections: HashMap<String, Vec<(Option<String>, String)>> = HashMap::new();
    let mut current: Option<String> = None;
    for raw in text.lines() {
        let line = strip_comment(raw).trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            let name = line[1..line.len() - 1].trim().to_string();
            sections.entry(name.clone()).or_default();
            current = Some(name);
            continue;
        }
        let Some(section) = &current else { continue };
        let mut quoted = false;
        let mut eq = None;
        for (i, c) in line.char_indices() {
            if c == '"' {
                quoted = !quoted;
            } else if c == '=' && !quoted {
                eq = Some(i);
                break;
            }
        }
        let (key, value) = match eq {
            Some(i) => (Some(line[..i].trim().to_string()), line[i + 1..].trim()),
            None => (None, line),
        };
        let value = value.trim().trim_matches('"').trim().to_string();
        if let Some(list) = sections.get_mut(section) {
            list.push((key, value));
        }
    }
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

/// A preview or video path as a key: lower case, `/` separators.
fn key_of(path: &str) -> String {
    path.replace('\\', "/").to_lowercase()
}

/// A video path's stem in lower case (`Videos\halo2.bik` -> `halo2`), if it is a video.
fn video_stem(path: &str) -> Option<String> {
    let low = key_of(path);
    if !(low.ends_with(".bik") || low.ends_with(".xmv")) {
        return None;
    }
    Path::new(&low).file_stem().and_then(|s| s.to_str()).map(str::to_string)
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
    pub font: Option<Vec<u8>>,
    pub previews: HashMap<String, Vec<u8>>,
    pub videos: HashMap<String, Vec<PathBuf>>,
    pub sounds: Vec<Vec<u8>>,
    pub ambient: Option<Vec<u8>>,
}

/// Read the converted launcher assets (`decompiled/demos/`, `tools/convert_demos.py`).
pub fn gather() -> DemosData {
    let mut data = DemosData::default();
    let Some(dir) = converted("demos") else {
        eprintln!("demos: no decompiled/demos (run python tools/convert_demos.py)");
        return data;
    };
    let Some(inx) = std::fs::read(dir.join("cdx.inx")).ok() else {
        eprintln!("demos: decompiled/demos/cdx.inx missing (run python tools/convert_demos.py)");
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
            eprintln!("demos: no frames in decompiled/demos/videos/{stem} (run python tools/convert_demos.py)");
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
            font: None, previews: HashMap::new(), videos: HashMap::new(), sounds: vec![], ambient: None,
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
    let DemosData { config: _, background, arrow_up, arrow_down, select_bar, font, previews, videos, sounds, ambient } = data;
    let (background, arrow_up, arrow_down, select_bar, previews) = {
        let mut images = world.resource_mut::<Assets<Image>>();
        let add = |images: &mut Assets<Image>, bytes: Option<Vec<u8>>| bytes.as_deref().and_then(png_image).map(|img| images.add(img));
        let previews = previews.into_iter().filter_map(|(k, bytes)| png_image(&bytes).map(|img| (k, images.add(img)))).collect();
        (add(&mut images, background), add(&mut images, arrow_up), add(&mut images, arrow_down), add(&mut images, select_bar), previews)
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
        eprintln!("demos: UI assets missing under decompiled/demos (run python tools/convert_demos.py)");
    }
    Demos { ready, config, background, arrow_up, arrow_down, select_bar, font, previews, videos, sounds, ambient }
}

/// Which list of the launcher is shown: the main list (`Demos`, `Videos`) or one menu's items.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum View {
    #[default]
    Root,
    /// `Sub(t)` is the `t`-th menu of `cdx.inx`'s `[MainMenu]` (0 `DemosMenu`, 1 `VideosMenu`).
    Sub(usize),
}

/// The launcher's state kept in `Menu` across screens: the list shown, each list's selected
/// entry, and the popup's message (an interactive demo that can't run, a missing video).
#[derive(Clone, Debug, Default)]
pub struct State {
    pub view: View,
    pub main_pick: usize,
    /// The picked item of each menu in `[MainMenu]` order (resized to `config.main.len()`).
    pub sub_pick: Vec<usize>,
    pub popup: Option<String>,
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

/// Enter the launcher from the title, on its first list (`Demos` picked).
pub fn open(menu: &mut Menu) {
    menu.screen = Screen::Demos;
    menu.demos = State::default();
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
fn text_at(commands: &mut Commands, screen: Entity, demos: &Demos, text: &str, size: f32, color: Color, x: f32, y: f32,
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
                         ChildOf(screen))).id())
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
    frames: Arc<Frames>,
    image: Handle<Image>,
    clock: f32,
    shown: usize,
    step: usize,
}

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
pub fn build(commands: &mut Commands, screen: Entity, demos: &Demos, state: &State, images: &mut Assets<Image>) {
    if !demos.ready {
        return;
    }
    let layout = &demos.config.layout;
    if let Some(background) = &demos.background {
        commands.spawn((ImageNode::new(background.clone()), Node { position_type: PositionType::Absolute, left: Val::Px(0.0),
                        top: Val::Px(0.0), width: Val::Px(W), height: Val::Px(H), ..default() }, ChildOf(screen)));
    }
    // the current list: the main menus' own entries, or the picked menu's items
    let entries: Vec<&Entry> = match state.view {
        View::Root => demos.config.main.iter().filter_map(|&i| demos.config.menus.get(i)).map(|m| &m.entry).collect(),
        View::Sub(t) => demos.config.main.get(t).and_then(|&i| demos.config.menus.get(i)).map(|m| m.items.iter().collect()).unwrap_or_default(),
    };
    let n = entries.len();
    let pick = state.pick(state.view).min(n.saturating_sub(1));
    let first = if pick >= MAX_ROWS { pick + 1 - MAX_ROWS } else { 0 };
    let rows = MAX_ROWS.min(n.saturating_sub(first));
    for row in 0..rows {
        let i = first + row;
        let y = MENU_Y + row as f32 * (layout.item_h + layout.item_vspace);
        if i == pick {
            if let Some(bar) = &demos.select_bar {
                commands.spawn((ImageNode::new(bar.clone()), Node { position_type: PositionType::Absolute,
                                left: Val::Px(MENU_X - layout.sel_margin), top: Val::Px(y - layout.sel_margin),
                                width: Val::Px(layout.sel_w + 2.0 * layout.sel_margin), height: Val::Px(layout.sel_h + 2.0 * layout.sel_margin),
                                ..default() }, ChildOf(screen)));
            }
        }
        if let Some(entry) = entries.get(i) {
            text_at(commands, screen, demos, &entry.display, layout.menu_font, layout.main_text,
                    MENU_X + layout.text_hmargin, y + layout.text_vmargin, None, false);
        }
        // the mouse's target on the row's own box
        commands.spawn((Button, Item::Demos(i), super::super::hud::at(MENU_X, y, layout.item_w, layout.item_h), ChildOf(screen)));
    }
    // the scroll arrows, when the list goes past the five rows
    let arrow_size = Vec2::new(32.0, 16.0);
    if first > 0 {
        if let Some(up) = &demos.arrow_up {
            commands.spawn((ImageNode::new(up.clone()), Node { position_type: PositionType::Absolute, left: Val::Px(layout.up_arrow.x),
                            top: Val::Px(layout.up_arrow.y), width: Val::Px(arrow_size.x), height: Val::Px(arrow_size.y), ..default() },
                            ChildOf(screen)));
        }
    }
    if first + rows < n {
        if let Some(down) = &demos.arrow_down {
            commands.spawn((ImageNode::new(down.clone()), Node { position_type: PositionType::Absolute, left: Val::Px(layout.down_arrow.x),
                            top: Val::Px(layout.down_arrow.y), width: Val::Px(arrow_size.x), height: Val::Px(arrow_size.y), ..default() },
                            ChildOf(screen)));
        }
    }
    let (px, py, pw, ph) = layout.preview;
    let (dx, dy, dw, _dh) = layout.description;
    if let Some(entry) = entries.get(pick) {
        // the preview: a PNG, or the video looping in the box (silent)
        let pkey = key_of(&entry.preview);
        if let Some(image) = demos.previews.get(&pkey) {
            commands.spawn((ImageNode::new(image.clone()), Node { position_type: PositionType::Absolute, left: Val::Px(px), top: Val::Px(py),
                            width: Val::Px(pw), height: Val::Px(ph), ..default() }, ChildOf(screen)));
        } else if let Some(stem) = video_stem(&entry.preview).and_then(|s| demos.videos.get(&s).map(|f| (s, f.clone()))) {
            if let Some(first_frame) = stem.1.image(0) {
                let image = images.add(first_frame);
                let step = (VIDEO_FPS / PREVIEW_FPS).round().max(1.0) as usize;
                commands.spawn((ImageNode::new(image.clone()), Node { position_type: PositionType::Absolute, left: Val::Px(px), top: Val::Px(py),
                                width: Val::Px(pw), height: Val::Px(ph), ..default() },
                                PreviewMovie { frames: stem.1, image, clock: 0.0, shown: 0, step }, ChildOf(screen)));
            }
        }
        if !entry.description.is_empty() {
            text_at(commands, screen, demos, &entry.description, layout.description_font, layout.description_text, dx, dy, Some(dw), false);
        }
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

/// Advance the preview box's looping video (every second converted frame: 15 fps).
pub fn preview(time: Res<Time>, mut images: ResMut<Assets<Image>>, mut previews: Query<&mut PreviewMovie>) {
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
    }
}

/// The launcher's keys and pad: popup first (A or B closes it), then Up / Down, A to enter a
/// menu or play the picked item, B back (to the main list, or the title on DEMOS).
pub fn input(commands: &mut Commands, menu: &mut Menu, asked: &Asked, demos: &Demos) {
    if !demos.ready {
        if asked.back {
            menu.screen = Screen::Title;
            menu.title = 1;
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
    let view = menu.demos.view;
    let len = match view {
        View::Root => demos.config.main.len(),
        View::Sub(t) => demos.config.main.get(t).and_then(|&i| demos.config.menus.get(i)).map_or(0, |m| m.items.len()),
    };
    if len == 0 {
        if asked.back {
            match view {
                View::Sub(t) => { menu.demos.view = View::Root; menu.demos.main_pick = t; }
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
                menu.demos.set_pick(view, i);
                cdx_sound(commands, demos, SND_MOVE);
            }
            None => cdx_sound(commands, demos, SND_ERROR),
        }
    } else if asked.select {
        match view {
            View::Root => {
                if pick < demos.config.main.len() {
                    menu.demos.view = View::Sub(pick);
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
                                menu.demos.popup = Some("This video has not been converted. Run python tools/convert_demos.py.".into());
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
                menu.demos.view = View::Root;
                menu.demos.main_pick = t;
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

/// The mouse over the launcher's rows: pointing picks (with the move sound), clicking
/// selects the row (and `play_menu::input`'s `Screen::Demos` branch acts on it); while a
/// popup is up, a click closes it.
pub fn point(commands: &mut Commands, menu: &mut Menu, demos: &Demos, i: usize, click: bool, moved: bool, asked: &mut Asked) {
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
    let view = menu.demos.view;
    let len = match view {
        View::Root => demos.config.main.len(),
        View::Sub(t) => demos.config.main.get(t).and_then(|&i| demos.config.menus.get(i)).map_or(0, |m| m.items.len()),
    };
    if i >= len {
        return;
    }
    if click || moved {
        if menu.demos.pick(view) != i {
            menu.demos.set_pick(view, i);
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
                    mut sources: ResMut<Assets<AudioSource>>) {
    let (Some(asked), Some(demos)) = (asked, demos) else { return };
    commands.remove_resource::<PlayVideo>();
    let Some(frames) = demos.videos.get(&asked.stem).cloned() else { return };
    let files = match &*frames {
        Frames::Files(f) => f.clone(),
        Frames::Held(_) => vec![],
    };
    if files.is_empty() {
        return;
    }
    let audio = converted(&format!("demos/videos/{}/audio.wav", asked.stem)).and_then(|p| std::fs::read(p).ok());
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
}
