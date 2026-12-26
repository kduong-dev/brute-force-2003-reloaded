//! The map editor's lights (#189, of the map creation epic #190): a light tool that places point
//! lights on the map, each lighting what's round it as a level's lamps light their level. Demo
//! tooling, not the game (which has no editor): the keys, the steps, the palette's names, the
//! pictures and the markers are the demo's; how a light lights is the game's lamps' (viewer/docs
//! levels/point-lights.md).
//!
//!  - **The tool** (`KEY`, I; play_editor.rs `TOOLS`, the toolbar's last tool; edit mode's only, as the
//!    selection and the ground are: in play I is the objectives screen's and the Squad Command menu's).
//!    Its list: the levels' lamp colours (`PALETTE`: the most placed colours of the levels' own point
//!    lamps, each with the range most of its lamps have) and, on a level, that level's own lamps by their colour
//!    and range (`level_rows`), each with a picture of its light (`swatch`). A row picked is the next
//!    light's colour and range, at intensity 1. Its buttons: undo and redo (the selection's history: a
//!    light placed is a step), the intensity, the range and the height a step down and up; the wheel over
//!    the world steps the range, Shift + the wheel the height. A click in the world places the next light
//!    `height` m over where the pointer meets the ground (play_testtools.rs `ground_point`). Its
//!    see-through copy (`LightGhost`: its bulb at GHOST_ALPHA, and its light, lighting what it would)
//!    follows the pointer, with a line down to the ground under it and a ring where its reach meets that
//!    ground.
//!  - **A light** (`Lamp`, play_editor.rs `Thing::Light`: its colour, intensity and range) is a bevy
//!    point light (level_scene.rs `lamp_light`, the effects' lamps' since #272) where it's put. Its colour
//!    is its colour x its intensity, each channel held to 0-1 (`Lamp::lit`: the game holds a lamp's colour
//!    so in its lamp pass, FUN_0009cc60 through FUN_000a4d80), so an intensity over 1 brightens it only
//!    until a channel reaches 1 (white not at all; a colour pales) and the tool's note says so ("(held to
//!    1)", `Lamp::held`). src/lighting.wgsl lights a surface by it as
//!    lamps.wgsl lights a level's object by the level's lamps: colour x (1 - (d / range)^2) x N.L, nothing
//!    past the range, no shadow, no specular. That is the falloff (`lamp_attenuation`): the falloff kind a
//!    level's light-object carries (3 or 4 on nearly every one) is read by none of the game's lamp code
//!    (FUN_0009f0b0's notes, code-map effects-ale.md), so a light has none.
//!    It lights both pairs, as a light-object made without a placement does (FUN_0014e550 sets both pair
//!    bits): the level's objects, the placed scenery and objects, the characters, the flat test map's floor
//!    and the editor's ground. A character takes it per pixel (bevy's lights on its own materials), where
//!    the level's lamps reach one as a light at its chest from every direction (play.rs `lamp_characters`).
//!    Not a level's terrain: the demo lights it by no lamp yet (#181).
//!  - **Its marker** (`Bulb`): a small ball in the light's hue, unlit, in edit mode only (the game's
//!    lights have no model). The selection picks a light by it (play_editor_select.rs, #187), outlines
//!    it, and moves, copies, pastes, deletes and undoes it as any placed thing; a light keeps its height
//!    over the ground under it as it's moved across, the tool's height, and the ground sculpted under it
//!    leaves it where it is (`Class::Light`, #189's review). Its ground is the floor under its middle:
//!    one hung under a ceiling stays under it as it's moved or copied, End drops it to the floor, and
//!    taken up it goes through the ceiling (#189's second review). A turn turns it, which a point light
//!    doesn't show.
//!  - **How many** (MAX_LIGHTS, 128, the demo's): bevy's clustered forward lights take every light where
//!    the GPU has storage buffers (DX12, Vulkan, Metal: the demo's), each one costing the pixels in its
//!    reach; without them (WebGL2) the views keep 204 lights in all (bevy_pbr 0.16
//!    MAX_UNIFORM_BUFFER_CLUSTERABLE_OBJECTS, cluster/assign.rs `assign_objects_to_clusters`: every light,
//!    the effects' lamps among them, sorted by its kind (point lights first) and its entity, not by how
//!    near it is, and the first 204 that a view's frustum touches kept; the rest dropped, with one
//!    warning). Past MAX_LIGHTS the tool places none, saying so; nor does a paste (play_editor_select.rs
//!    `paste`, `refusal`), and a map file's light past it is skipped and kept (play_editor_maps.rs).
//!  - **Saved** with the map (play_editor_maps.rs, #188's file): a section of its own, `lights`, each
//!    light's number (the placed things' numbering), colour, intensity, range, place, turn and whether it
//!    hangs; the file's version stays 1 (an older demo keeps the section as it is and writes it back).
//!
//! Test hooks: BF_EDITOR_LIGHT=<s>,<word>[,<values>][;...] (`Op::read`): `row,<n>` (the list's n-th row
//! from 0, as a click on it), `colour,<r>,<g>,<b>` (the next light's colour, 0-1 each), `intensity,<x>`,
//! `range,<m>`, `height,<m>`, `place[,<x>,<z>[,<height>]]` (a light placed as a click places one, at the
//! pointer, or over the ground at x, z, the tool's height or `height` m up) and `lamps,<x>,<z>,<radius>`
//! (a copy of each of the level's lit lamps within `radius` m of x, z across, where it is, with its colour
//! and range: a placed light against the level's own, with BF_NO_LAMPS putting those out). In edit mode
//! and in play (the tool's panel and keys are edit mode's). BF_TOOLS_LOG prints each edit and light made.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use bevy::app::MainScheduleOrder;
use bevy::asset::RenderAssetUsages;
use bevy::ecs::schedule::ScheduleLabel;
use bevy::ecs::system::SystemParam;
use bevy::input::mouse::AccumulatedMouseScroll;
use bevy::pbr::NotShadowCaster;
use bf_viewer::bf::level::Level;
use bf_viewer::level_scene::{lamp_attenuation, lamp_light};

use super::*;
use super::editor::{no_number, EditorMode, PlacedId, Placements, Thing};
use super::editor_screen::{ListRow, ToolButton, ToolLists};
use super::editor_select::{Asks, Selection};
use super::testtools::{aim_word, crosshair, ground_point, Hook, Panel, Script, Session, Tools, AIR_MIN_HEIGHT, GHOST_ALPHA, HANG_MARK, MESSAGE_TIME};
use super::thumbs::{picture_image, Thumb, BACKGROUND, SMALL_PX, THUMB_PX};

/// The light tool's key (the tool registry's, play_editor.rs `TOOLS`): I, free in edit mode (the demo's
/// choice). In play it's the objectives screen's (play_objectives.rs) and the Squad Command menu's
/// STAND, so the tool is edit mode's only, as the selection's V and the ground's B are.
pub(super) const KEY: KeyCode = KeyCode::KeyI;
/// The most lights a map has (the demo's: see the module's notes). Where the GPU has storage buffers
/// bevy lights them all; where it hasn't, it keeps 204 lights in all, the effects' lamps among them, in
/// its own order (by kind and entity, those in view), not the nearest.
pub(super) const MAX_LIGHTS: usize = 128;
/// The intensity's least and most (a factor on the light's colour), and the buttons' step. The demo's:
/// a level's lamp has no intensity, its colour is its brightness (`Lamp::lit` holds the product to 1).
const INTENSITIES: (f32, f32) = (0.1, 2.0);
const INTENSITY_STEP: f32 = 0.1;
/// The ranges the Range buttons and the wheel step through (m): from the levels' own point lamps'
/// least, 2 m, to their most, 80 m, on the values most of them have (the 1,844 point light-objects the
/// levels place by themselves with a pair bit, decompiled/xml levels-*.xml `range`: 428 of them 10 m,
/// 406 8 m, 185 15 m, 136 7 m, 133 20 m, 118 6 m, 74 9 m, 68 12 m, 66 30 m ...; the 373 hung on effect
/// objects, all 10 m, left out as PALETTE leaves them). A range between two (a level lamp's 11 m) steps
/// to the next.
const RANGES: [f32; 19] = [2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 12.0, 15.0, 20.0, 25.0, 30.0, 35.0, 40.0, 50.0, 60.0, 80.0];
/// How high over the ground under the pointer the next light goes at first (m), the Lower / Higher
/// buttons' (and Shift + the wheel's) step, and the least and most. The demo's: a lamp over a door.
const START_HEIGHT: f32 = 2.5;
const HEIGHT_STEP: f32 = 0.25;
const HEIGHTS: (f32, f32) = (0.0, 20.0);
/// A light's bulb's radius (m): its marker in edit mode (`Bulb`), big enough to click from across a
/// room. The demo's.
const BULB_RADIUS: f32 = 0.2;
/// The bulb's sphere: Bevy's icosphere (`SphereMeshBuilder::ico`, the hexasphere crate's) of this many
/// subdivisions, in place of the 16 by 8 UV sphere it was (#817: Bevy's UV sphere is a port of songho.ca's code,
/// which the release exe now leaves out rather than credit). Two is the count whose outline comes closest to the
/// UV sphere's: 16 to 22 sides over fifteen views against its 16 to 28, where three make 22 to 32 and one 12 to
/// 18 (the vertices' convex hull, counted for #817); the editor's captures show the two balls the same size and
/// look. The effects' markers share it.
pub(super) const BULB_SUBDIVISIONS: u32 = 2;
/// A row's picture (`swatch`): the share of its half the bulb's disc takes, and of the small picture's
/// the colour's disc. The demo's.
const SWATCH_BULB: f32 = 0.14;
const SWATCH_SMALL: f32 = 0.85;
/// How high over the ground the copy's ring is drawn (m), so the ground doesn't hide it. The demo's.
const RING_LIFT: f32 = 0.03;
/// How far over a light's middle the floor it's on is looked for (m): as it's placed (`apply`'s `air`),
/// and for one at the ground where it is (play_editor_select.rs `reach`). A millimetre, for the
/// rounding: a light put at the ground is at its floor's own height (the pointer's `ground_point` and a
/// hook's `floor_y` find the floor `air` finds; a move puts it its height over the floor it finds). Not
/// the object tool's AIR_MIN_HEIGHT: a roof's top that near over a light hung under its ceiling isn't
/// the floor it's on (#189's second review). The demo's.
pub(super) const FLOOR_SLACK: f32 = 0.001;
/// The list's heading of the palette's rows, and of the level's own lamps' (after its zone).
const PALETTE_ROWS: &str = "the levels' lamp colours";
const LEVEL_ROWS: &str = "lamps of";

/// The levels' lamp colours, the tool's first rows: the colours of the levels' own point lamps that
/// light something (the 1,844 point light-objects the levels place by themselves with a pair bit,
/// decompiled/xml levels-*.xml `h_f08eb2f3`; not the 373 hung on effect objects, whose colour, 1 1 1,
/// and range, 10 m, on every one are placeholders their effect's light-effect sets: bf/level.rs
/// `EFFECT_LIGHT`, #258), grouped where they're within 4/255 a channel, the most placed of each hue (white and grey, yellow,
/// orange and red, violet, blue and cyan, green), with the range most of each group's lamps have, how
/// many lamps the group has, and the levels most of them are on (the most first). The names are the
/// demo's.
const PALETTE: [(&str, [f32; 3], f32, u32, &str); 25] = [
    ("White", [1.0, 1.0, 1.0], 7.0, 18, "mp3 mp8 e05 m01_a mp4 mp7 sdm_e10"),
    ("Grey", [0.521569, 0.521569, 0.521569], 10.0, 12, "m08_a m08_b mp8"),
    ("Pale olive", [0.54902, 0.552941, 0.396078], 10.0, 189, "m04_c m02_c m07_a m07_b sdm_m07 m02_a m02_b m04_a m07_c mp7"),
    ("Olive", [0.533333, 0.509804, 0.262745], 10.0, 90, "m07_b m04_c m04_a m07_a m02_c m02_b m07_c m02_a"),
    ("Yellow", [0.976471, 0.768628, 0.129412], 7.0, 14, "m09_c"),
    ("Amber", [0.839216, 0.603922, 0.184314], 10.0, 27, "m09_b"),
    ("Light orange", [0.976471, 0.52549, 0.223529], 10.0, 17, "m05_y m05_b"),
    ("Torch orange", [0.823529, 0.494118, 0.168628], 7.0, 23, "m01_a m01_b"),
    ("Orange", [0.847059, 0.427451, 0.176471], 15.0, 85, "m07_b m07_a mp6"),
    ("Fire orange", [0.941177, 0.321569, 0.047059], 9.0, 132, "m14_c m14_b m14_a m09_b m14_d m09_a m09_c m09_x"),
    ("Red orange", [0.894118, 0.309804, 0.137255], 20.0, 21, "m04_c m02_c"),
    ("Rust", [0.65098, 0.243137, 0.141176], 35.0, 9, "m04_c"),
    ("Red", [0.658824, 0.094118, 0.066667], 10.0, 5, "m09_a m09_x"),
    ("Violet", [0.486275, 0.333333, 0.776471], 7.0, 2, "m09_c"),
    ("Purple", [0.352941, 0.152941, 0.439216], 15.0, 2, "m09_c"),
    ("Blue", [0.337255, 0.529412, 0.847059], 8.0, 240, "m04_c m02_c m02_a m04_a m02_b"),
    ("Deep blue", [0.235294, 0.415686, 0.690196], 8.0, 232, "m07_a m07_b m07_c m02_b m02_c m04_c m02_a m04_a"),
    ("Pale blue", [0.584314, 0.666667, 1.0], 10.0, 10, "mp8"),
    ("Royal blue", [0.282353, 0.337255, 0.858824], 15.0, 9, "m02_b m02_c m02_a m04_a"),
    ("Sky blue", [0.34902, 0.678431, 0.819608], 6.0, 46, "m09_b m09_c m09_x m09_a"),
    ("Teal", [0.376471, 0.694118, 0.694118], 20.0, 20, "m09_x m09_a"),
    ("Aqua", [0.364706, 0.94902, 0.858824], 10.0, 7, "m14_d"),
    ("Lime", [0.643137, 0.784314, 0.266667], 10.0, 11, "m03_a m03_b"),
    ("Pale green", [0.862745, 0.972549, 0.529412], 15.0, 8, "mp6"),
    ("Green", [0.223529, 0.545098, 0.180392], 15.0, 5, "m09_x m09_a"),
];

/// A light's values (play_editor.rs `Thing::Light`, a map file's `lights`): its colour (0-1 a channel,
/// as a level lamp's `h_f08eb2f3`), its intensity (a factor on the colour: the demo's) and its range (m).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Lamp {
    pub(super) colour: [f32; 3],
    pub(super) intensity: f32,
    pub(super) range: f32,
}

impl Lamp {
    /// The colour it lights with: its colour x its intensity, each channel held to 0-1, as the game holds
    /// a lamp's colour in its lamp pass (FUN_0009cc60 puts the lamps' colours in pixel constants through
    /// FUN_000a4d80, which clamps each channel to 0-1; `lamp_light` clamps likewise).
    pub(super) fn lit(&self) -> [f32; 3] {
        self.colour.map(|c| (c * self.intensity).clamp(0.0, 1.0))
    }

    /// Its hue: its colour over its brightest channel, whatever its intensity (its bulb's colour and its
    /// picture's middle); white for black.
    fn hue(&self) -> [f32; 3] {
        let top = self.colour.iter().copied().fold(0.0, f32::max);
        if top <= 0.0 { [1.0; 3] } else { self.colour.map(|c| (c / top).clamp(0.0, 1.0)) }
    }

    /// Whether a channel of its colour x its intensity passes 1, which `lit` holds to 1: past it an
    /// intensity brightens the light no more in that channel (white at x1.5 lights as white at x1; an
    /// orange's red stops while its green and blue go on, so it pales). The demo's note of the game's
    /// clamp (`lit`), #189's review.
    pub(super) fn held(&self) -> bool {
        self.colour.iter().any(|&c| c * self.intensity > 1.0 + 1e-4)
    }

    /// "#f0520c x1.5, 9 m": its colour in hex (its 0-1 values x 255), its intensity when it isn't 1, and
    /// its range.
    pub(super) fn words(&self) -> String {
        self.said(false)
    }

    /// Its words with "(held to 1)" after its intensity where it's `held` ("#ffffff x1.5 (held to 1),
    /// 7 m"): the tool's note and its "Next light" and "Placed light" messages, so an intensity that
    /// brightens it no more says so. The selection's rows and the log's lines of the lights made keep
    /// `words`.
    pub(super) fn words_noting_held(&self) -> String {
        self.said(self.held())
    }

    /// `words`, with "(held to 1)" after the intensity when `held`.
    fn said(&self, held: bool) -> String {
        let [r, g, b] = rgb8(self.colour);
        let times = if (self.intensity - 1.0).abs() > 1e-4 { format!(" x{:.1}", self.intensity) } else { String::new() };
        let note = if held { " (held to 1)" } else { "" };
        let range = if self.range.fract().abs() < 1e-3 { format!("{:.0}", self.range) } else { format!("{:.1}", self.range) };
        format!("#{r:02x}{g:02x}{b:02x}{times}{note}, {range} m")
    }
}

/// A colour (0-1 a channel) as 8 bits a channel, rounded: a picture's key and its hex.
fn rgb8(c: [f32; 3]) -> [u8; 3] {
    c.map(|x| (x.clamp(0.0, 1.0) * 255.0).round() as u8)
}

/// The light of the palette's row `i`: its colour and range, at intensity 1.
fn palette_lamp(i: usize) -> Lamp {
    let (_, colour, range, _, _) = PALETTE[i];
    Lamp { colour, intensity: 1.0, range }
}

/// Why `l` isn't a light the tool could have made, if it isn't (#188's map file: a file's light before
/// it's made, play_editor_maps.rs): a colour of three numbers from 0 to 1, an intensity in INTENSITIES
/// and a range in RANGES' span.
pub(super) fn check(l: &Lamp) -> Result<(), String> {
    if !l.colour.iter().all(|c| (0.0..=1.0).contains(c)) {
        return Err(format!("its colour {:?} isn't three numbers from 0 to 1", l.colour));
    }
    if !(INTENSITIES.0 - 1e-4..=INTENSITIES.1 + 1e-4).contains(&l.intensity) {
        return Err(format!("its intensity {} isn't from {} to {}", l.intensity, INTENSITIES.0, INTENSITIES.1));
    }
    let (least, most) = (RANGES[0], RANGES[RANGES.len() - 1]);
    if !(least..=most).contains(&l.range) {
        return Err(format!("its range {} m isn't from {least} to {most} m", l.range));
    }
    Ok(())
}

/// A light's name for the selection's panel, its messages and its logs (play_editor_select.rs
/// `name_of`): "Light #f0520c, 9 m".
pub(super) fn name(l: &Lamp) -> String {
    format!("Light {}", l.words())
}

/// How many lights `placements` has.
fn count(placements: &Placements) -> usize {
    placements.list.iter().filter(|p| matches!(p.thing, Thing::Light(_))).count()
}

/// Why a new light `thing` can't be put on the map, if `thing` is a light and the map has MAX_LIGHTS
/// already (`verb`: the caller's, "paste", "duplicate"): play_editor_select.rs `paste` asks before it
/// numbers a copy, so a copy past the cap isn't waited for.
pub(super) fn refusal(thing: &Thing, placements: &Placements, verb: &str) -> Option<String> {
    (matches!(thing, Thing::Light(_)) && count(placements) >= MAX_LIGHTS).then(|| full(verb))
}

/// What the status bar and the console say when a light isn't put on the map because it has
/// MAX_LIGHTS (`verb`: "place", "paste", "make").
fn full(verb: &str) -> String {
    format!("Can't {verb} a light: the map has {MAX_LIGHTS}, the most it takes")
}

/// The pictures of the lights' colours (`swatch`), by their 8 bits a channel: the tool's rows' and the
/// selection's rows' (`thumb_of`). The session's: each is two small images.
fn swatches() -> &'static Mutex<HashMap<[u8; 3], Thumb>> {
    static SWATCHES: OnceLock<Mutex<HashMap<[u8; 3], Thumb>>> = OnceLock::new();
    SWATCHES.get_or_init(Default::default)
}

/// The picture of a light of colour `colour` (`swatch`, at intensity 1), made if it isn't yet.
fn make_thumb(colour: [f32; 3], images: &mut Assets<Image>) -> Thumb {
    let mut all = swatches().lock().unwrap_or_else(|e| e.into_inner());
    all.entry(rgb8(colour)).or_insert_with(|| {
        let l = Lamp { colour, intensity: 1.0, range: 1.0 };
        Thumb::Made { big: images.add(picture_image(swatch(&l, THUMB_PX), THUMB_PX, RenderAssetUsages::RENDER_WORLD)),
                      small: images.add(picture_image(swatch(&l, SMALL_PX), SMALL_PX, RenderAssetUsages::RENDER_WORLD)) }
    }).clone()
}

/// A placed light's row picture in the selection's panel (play_editor_select.rs `placed_thumb`): its
/// colour's, once made (the tool makes it as it makes the light), else none.
pub(super) fn thumb_of(l: &Lamp) -> Thumb {
    swatches().lock().map(|all| all.get(&rgb8(l.colour)).cloned().unwrap_or_default()).unwrap_or_default()
}

/// A light's picture, `size` px a side (RGBA, sRGB): on the browser's dark background (play_thumbs.rs
/// BACKGROUND) its light as it falls on a wall facing it, its colour x (1 - (d / r)^2) added
/// (`lamp_attenuation`, r the picture's half), with its hue in a small disc at the middle (its bulb);
/// the small picture (SMALL_PX) its hue alone, a disc. The demo's.
fn swatch(l: &Lamp, size: u32) -> Vec<u8> {
    let half = size as f32 * 0.5;
    let (lit, hue) = (l.lit(), l.hue());
    let small = size <= SMALL_PX;
    let back = BACKGROUND.map(f32::from);
    let mut px = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let d = Vec2::new(x as f32 + 0.5 - half, y as f32 + 0.5 - half).length() / half;
            let rgb: [f32; 3] = if small {
                if d <= SWATCH_SMALL { hue.map(|c| c * 255.0) } else { back }
            } else if d <= SWATCH_BULB {
                hue.map(|c| c * 255.0)
            } else {
                let a = lamp_attenuation(d, 1.0);
                std::array::from_fn(|k| back[k] + lit[k] * 255.0 * a)
            };
            px.extend(rgb.map(|c| c.round().clamp(0.0, 255.0) as u8));
            px.push(255);
        }
    }
    px
}

/// A row of the tool's list: what the browser shows of it, and the light it gives (its colour and range,
/// intensity 1).
struct Row {
    row: ListRow,
    lamp: Lamp,
}

/// The palette's rows (`PALETTE`), under PALETTE_ROWS: each named, its range and how many lamps of the
/// levels have its colour, its levels and its hex to search by.
fn palette_rows(images: &mut Assets<Image>) -> Vec<Row> {
    PALETTE.iter().enumerate().map(|(i, &(label, colour, range, lamps, levels))| {
        let lamp = palette_lamp(i);
        let [r, g, b] = rgb8(colour);
        Row { row: ListRow { label: label.into(), category: PALETTE_ROWS.into(), detail: format!("{range:.0} m, {lamps} lamps"),
                             keys: format!("#{r:02x}{g:02x}{b:02x} {levels}"), thumb: make_thumb(colour, images) },
              lamp }
    }).collect()
}

/// The rows of the level's own lamps (none on the flat test map; not a ship's that stands on it, #1016), under
/// "lamps of <zone>": each colour and range its lit point lamps have (a pair's: `LevelLamp::indoor` or `outdoor`, as FUN_0009f0b0 takes
/// them), named by its hex, the most placed first (then by colour and range, so the order is the same
/// each time), a range past RANGES' span held to it.
fn level_rows(level: Option<&Level>, zone: &str, images: &mut Assets<Image>) -> Vec<Row> {
    let Some(level) = level else { return vec![] };
    let (least, most) = (RANGES[0], RANGES[RANGES.len() - 1]);
    let mut groups: Vec<([u8; 3], u32, Lamp, usize)> = vec![];
    for l in level.lamps.iter().filter(|l| (l.indoor || l.outdoor) && !super::ships::is_ship_lamp(l)) {
        let lamp = Lamp { colour: l.color.map(|c| c.clamp(0.0, 1.0)), intensity: 1.0, range: l.range.clamp(least, most) };
        let key = (rgb8(lamp.colour), lamp.range.to_bits());
        match groups.iter_mut().find(|g| (g.0, g.1) == key) {
            Some(g) => g.3 += 1,
            None => groups.push((key.0, key.1, lamp, 1)),
        }
    }
    groups.sort_by(|a, b| b.3.cmp(&a.3).then(a.0.cmp(&b.0)).then(a.1.cmp(&b.1)));
    groups.into_iter().map(|(rgb, _, lamp, n)| {
        let [r, g, b] = rgb;
        let hex = format!("#{r:02x}{g:02x}{b:02x}");
        let detail = format!("{}, {n} lamp{}", lamp.words().split(", ").nth(1).unwrap_or(""), if n == 1 { "" } else { "s" });
        Row { row: ListRow { label: hex.clone(), category: format!("{LEVEL_ROWS} {zone}"), detail, keys: format!("{hex} {zone} level"),
                             thumb: make_thumb(lamp.colour, images) },
              lamp }
    }).collect()
}

/// A light's marker in edit mode (see the module's notes): its bulb, a child of its root.
#[derive(Component)]
struct Bulb;

/// The tool's see-through copy's root: its light and, a child, its bulb.
#[derive(Component)]
struct LightGhost;

/// How an edit changes a value: a step down, a step up, or to a value.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Amount {
    Less,
    More,
    To(f32),
}

/// An edit, from a row, a button, the wheel, a click or BF_EDITOR_LIGHT.
#[derive(Clone, Debug, PartialEq)]
enum Op {
    /// the list's row (the pick: the next light's colour and range, intensity 1)
    Row(usize),
    /// the next light's colour, intensity, range; how high it goes
    Colour([f32; 3]),
    Intensity(Amount),
    Range(Amount),
    Height(Amount),
    /// the next light placed: at the pointer (None), or over the ground at x, z, the tool's height or
    /// that many m up
    Place(Option<(Vec2, Option<f32>)>),
    /// a copy of each of the level's lit lamps within that many m of x, z across
    Lamps(Vec2, f32),
    /// the selection's undo, or its redo (the buttons)
    Undo,
    Redo,
}

impl Op {
    /// The edits BF_EDITOR_LIGHT's entry names (its word and values, the module's notes); none, and a
    /// line saying so, for one it doesn't read.
    fn read(word: &str, args: &[String]) -> Vec<Op> {
        let num = |i: usize| args.get(i).and_then(|x| x.trim().parse::<f32>().ok()).filter(|x| x.is_finite());
        let ops = match word {
            "row" => args.first().and_then(|x| x.trim().parse::<usize>().ok()).map(Op::Row).into_iter().collect(),
            "colour" | "color" => match (num(0), num(1), num(2)) {
                (Some(r), Some(g), Some(b)) => vec![Op::Colour([r, g, b].map(|c| c.clamp(0.0, 1.0)))],
                _ => vec![],
            },
            "intensity" => num(0).map(|x| Op::Intensity(Amount::To(x))).into_iter().collect(),
            "range" => num(0).map(|x| Op::Range(Amount::To(x))).into_iter().collect(),
            "height" => num(0).map(|x| Op::Height(Amount::To(x))).into_iter().collect(),
            "place" => match (num(0), num(1)) {
                (Some(x), Some(z)) => vec![Op::Place(Some((Vec2::new(x, z), num(2))))],
                _ if args.iter().all(|a| a.trim().is_empty()) => vec![Op::Place(None)],
                _ => vec![],
            },
            "lamps" => match (num(0), num(1), num(2)) {
                (Some(x), Some(z), Some(r)) => vec![Op::Lamps(Vec2::new(x, z), r)],
                _ => vec![],
            },
            _ => vec![],
        };
        if ops.is_empty() {
            println!("test tools: BF_EDITOR_LIGHT: {word} {args:?}? (row, colour, intensity, range, height, place, lamps)");
        }
        ops
    }
}

/// A light to make: its values, where (its middle), its turn, whether it hangs in the air, and the
/// number it's made under (the selection's undo, redo or paste, a map file's; None: a new one's, from
/// `Placements::reserve`).
struct Make {
    lamp: Lamp,
    at: Vec3,
    yaw: f32,
    air: bool,
    id: Option<u32>,
}

/// The light tool's state: the next light's values and how high over the ground it goes, the row they
/// came from, the list's rows (the palette's and the map's level's lamps', made as the tool first wants
/// them on a map, `rows_for`), the bulbs' mesh and looks (the session's), and the see-through copy with
/// the light it shows (the map's: it goes with the map's entities).
#[derive(Resource)]
pub(super) struct Lighter {
    next: Lamp,
    height: f32,
    pick: Option<usize>,
    rows: Vec<Row>,
    /// the map the rows were made on (`Session::maps`), and whether they're made
    rows_for: usize,
    bulb: Option<Handle<Mesh>>,
    looks: HashMap<([u8; 3], bool), Handle<StandardMaterial>>,
    ghost: Option<(Entity, Lamp)>,
}

impl Default for Lighter {
    /// The palette's first row (white), START_HEIGHT over the ground.
    fn default() -> Self {
        Lighter { next: palette_lamp(0), height: START_HEIGHT, pick: Some(0), rows: vec![], rows_for: 0, bulb: None, looks: HashMap::new(), ghost: None }
    }
}

impl Lighter {
    /// The list's rows for this map, made if they aren't (the palette's, then its level's lamps': a new
    /// map's level has its own, and a pick of the last one's level's row goes).
    fn ensure_rows(&mut self, maps: usize, map: Option<&Level>, zone: &str, images: &mut Assets<Image>) {
        if self.rows_for == maps && !self.rows.is_empty() {
            return;
        }
        if self.rows_for != maps {
            self.pick = self.pick.filter(|&i| i < PALETTE.len());
        }
        self.rows_for = maps;
        self.rows = palette_rows(images);
        self.rows.extend(level_rows(map, zone, images));
    }

    /// A bulb's mesh (made once).
    fn bulb(&mut self, meshes: &mut Assets<Mesh>) -> Handle<Mesh> {
        self.bulb.get_or_insert_with(|| meshes.add(Sphere::new(BULB_RADIUS).mesh().ico(BULB_SUBDIVISIONS).expect("a small icosphere"))).clone()
    }

    /// A bulb's look: unlit, in the light's hue (`Lamp::hue`), the see-through copy's at GHOST_ALPHA
    /// (play_testtools.rs's copies'); made once a colour.
    fn look(&mut self, materials: &mut Assets<StandardMaterial>, l: &Lamp, ghost: bool) -> Handle<StandardMaterial> {
        let hue = l.hue();
        self.looks.entry((rgb8(hue), ghost)).or_insert_with(|| materials.add(StandardMaterial {
            base_color: Color::srgba(hue[0], hue[1], hue[2], if ghost { GHOST_ALPHA } else { 1.0 }),
            unlit: true,
            alpha_mode: if ghost { AlphaMode::Blend } else { AlphaMode::Opaque },
            ..default()
        })).clone()
    }
}

/// The lights' schedule: after the map files' (`MapsUpdate`, after the selection's and the ground's) and
/// before `PostUpdate`, outside `Update` for the same reason as theirs (a system added there moves the
/// order of unrelated ones: play_editor_select.rs `SelectUpdate`). The selection's asks (an undo, a redo,
/// a paste) and a map file's (its things asked for in `MapsUpdate`) are made here in the frame they're
/// asked; the click (`Tools::click`) and the screen's requests are this frame's (the screen keeps the
/// tool's past `Update`: play_editor_screen.rs `ToolLists::drop_untaken`).
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub struct LightsUpdate;

/// The lights' state and systems, in `LightsUpdate` each frame of a test session: the tool, then the
/// bulbs shown or hidden. Added after play_editor_maps.rs's (its schedule is put after that one's).
pub fn plugin(app: &mut App) {
    app.init_schedule(LightsUpdate);
    app.world_mut().resource_mut::<MainScheduleOrder>().insert_after(super::editor_maps::MapsUpdate, LightsUpdate);
    app.init_resource::<Lighter>()
        .add_systems(LightsUpdate, (light_tool.run_if(super::testtools::active), bulbs.run_if(super::testtools::active)).chain());
}

/// What the tool reads: the keys and the wheel, the hooks, the mode, the controlled character (the
/// clock; in edit mode the stand-in at the edit camera), the map's level (its lamps) and the session's
/// count of maps.
#[derive(SystemParam)]
struct Input<'w> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    scroll: Res<'w, AccumulatedMouseScroll>,
    script: Res<'w, Script>,
    mode: Res<'w, State<EditorMode>>,
    player: Res<'w, Player>,
    map: Res<'w, MapLevel>,
    current: Res<'w, CurrentMap>,
    session: Res<'w, Session>,
}

/// What the tool makes its lights, their bulbs, their pictures and its copy with.
#[derive(SystemParam)]
struct Making<'w, 's> {
    commands: Commands<'w, 's>,
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: ResMut<'w, Assets<StandardMaterial>>,
    images: ResMut<'w, Assets<Image>>,
    ghosts: Query<'w, 's, &'static mut Transform, With<LightGhost>>,
}

/// What the edits report through: the clock, the status bar and whether BF_TOOLS_LOG logs.
struct Say<'a> {
    time: f32,
    status: &'a mut UsePanel,
    log: bool,
}

impl Say<'_> {
    /// A message on the status bar (and the log's line).
    fn say(&mut self, s: String) {
        if self.log {
            println!("t {:.2}: lights: {s}", self.time);
        }
        self.status.message = Some((s, MESSAGE_TIME));
    }
}

/// The light tool each frame (see the module's notes): the hooks, the panel's row and buttons, the wheel
/// over the world and a click made into edits and done in turn; the selection's asks and the map file's
/// lights made (`Asks::remake`), each under its number; the lights placed, MAX_LIGHTS at most; the
/// see-through copy at the pointer, its line and ring; and the panel's list, note and buttons. With the
/// tool closed or out of edit mode only the hooks and the asks.
#[allow(clippy::too_many_arguments)]
fn light_tool(mut lighter: ResMut<Lighter>, mut tools: ResMut<Tools>, mut seam: ResMut<ToolLists>, mut status: ResMut<UsePanel>,
              mut placements: ResMut<Placements>, mut asks: ResMut<Asks>, mut sel: ResMut<Selection>, input: Input, mut making: Making,
              mut gizmos: Gizmos) {
    let l = &mut *lighter;
    let mut say = Say { time: input.player.sim_time, status: &mut status, log: std::env::var("BF_TOOLS_LOG").is_ok() };
    let edit = *input.mode.get() == EditorMode::Edit;
    let open = edit && tools.panel == Panel::Lights;
    // (the copy went with the last map's entities)
    if l.ghost.is_some_and(|(e, _)| making.ghosts.get(e).is_err()) {
        l.ghost = None;
    }
    let (maps, level, zone) = (input.session.maps, input.map.0.as_ref(), input.current.0.as_str());
    if open || l.rows_for != maps {
        l.ensure_rows(maps, level, zone, &mut making.images);
    }
    // the edits: the screen's row and button, the hooks, the wheel over the world (the screen takes it over
    // a panel) and a click in it
    let (want, press) = seam.of(Panel::Lights).take();
    let mut ops: Vec<Op> = want.map(|a| Op::Row(a.row())).into_iter().collect();
    ops.extend(press.and_then(|b| buttons(&sel).into_iter().nth(b)).map(|b| b.1));
    for h in &input.script.now {
        if let Hook::EditorLight(word, args) = h {
            ops.extend(Op::read(word, args));
        }
    }
    let shift = input.keys.pressed(KeyCode::ShiftLeft) || input.keys.pressed(KeyCode::ShiftRight);
    let wheel = input.scroll.delta.y;
    if open && wheel != 0.0 {
        let a = if wheel > 0.0 { Amount::More } else { Amount::Less };
        ops.push(if shift { Op::Height(a) } else { Op::Range(a) });
    }
    if open && tools.click {
        ops.push(Op::Place(None));
    }
    // where the next light goes: `height` m over where the pointer (with none, the crosshair) meets the ground
    let (origin, dir) = crosshair(&input.player, &tools);
    let ground = ground_point(origin, dir);
    let mut make: Vec<Make> = vec![];
    for op in ops {
        if say.log {
            println!("t {:.2}: lights: edit {op:?}", input.player.sim_time);
        }
        if matches!(op, Op::Row(_)) {
            l.ensure_rows(maps, level, zone, &mut making.images);
        }
        apply(op, l, &mut sel, ground, (&input.player, level), &mut make, &mut say);
    }
    // the selection's asks and a map file's: each made again under its number
    for r in asks.take(|t| matches!(t, Thing::Light(_))) {
        if let Thing::Light(lamp) = r.thing {
            make.push(Make { lamp, at: r.at, yaw: r.yaw, air: r.air, id: Some(r.id) });
        }
    }
    for m in make {
        // (past the cap: not made, saying so; an asked one is given up on, which a map file's load counts
        // as done, play_editor_maps.rs)
        if count(&placements) >= MAX_LIGHTS {
            let why = full(if m.id.is_some() { "make" } else { "place" });
            match m.id {
                Some(id) => {
                    println!("lights: light {id} not made: {why}");
                    asks.unmade.push((id, why));
                }
                None => {
                    println!("lights: {why}");
                    say.say(why);
                }
            }
            continue;
        }
        let Some(id) = m.id.or_else(|| placements.reserve()) else {
            let why = no_number("place", "a light");
            println!("lights: {why}");
            say.say(why);
            continue;
        };
        let root = spawn_light(&mut making, l, id, &m, edit);
        placements.add_as(id, Thing::Light(m.lamp), m.at, m.yaw, m.air, Some(root));
        // (the selection says what its undo or paste did: play_editor_select.rs)
        if m.id.is_none() {
            say.say(format!("Placed light {} ({} of {MAX_LIGHTS})", m.lamp.words_noting_held(), count(&placements)));
        }
        if say.log {
            println!("t {:.2}: lights: light {id} {} made at {:.2}{}", input.player.sim_time, m.lamp.words(), m.at, if m.air { " (hangs)" } else { "" });
        }
    }
    // the see-through copy: the next light at the pointer, with the tool open
    let spot = ground.map(|g| (g + Vec3::Y * l.height, g)).filter(|_| open);
    if let Some((e, shows)) = l.ghost {
        if spot.is_none() || shows != l.next {
            making.commands.entity(e).despawn();
            l.ghost = None;
        }
    }
    if let Some((at, below)) = spot {
        match l.ghost {
            Some((e, _)) => {
                if let Ok(mut t) = making.ghosts.get_mut(e) {
                    t.translation = at;
                }
            }
            None => {
                let next = l.next;
                let bulb = l.bulb(&mut making.meshes);
                let look = l.look(&mut making.materials, &next, true);
                let root = making.commands.spawn((Name::new("light ghost"), LightGhost, Transform::from_translation(at), Visibility::default(),
                                                  lamp_light(next.lit(), next.range))).id();
                making.commands.spawn((Name::new("light ghost bulb"), Mesh3d(bulb), MeshMaterial3d(look), NotShadowCaster, Transform::IDENTITY, ChildOf(root)));
                l.ghost = Some((root, next));
            }
        }
        // a line down to the ground under it, and a ring where its reach meets that ground
        gizmos.line(at, below, HANG_MARK);
        let up = at.y - below.y;
        if l.next.range > up {
            let hue = l.next.hue();
            let flat = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
            gizmos.circle(Isometry3d::new(below + Vec3::Y * RING_LIFT, flat), (l.next.range * l.next.range - up * up).sqrt(), Color::srgb(hue[0], hue[1], hue[2]));
        }
    }
    // the panel: the list, the pick, the next light, the buttons
    if open {
        let list = seam.of(Panel::Lights);
        let rows = &l.rows;
        list.rows_of(&format!("lights {}", l.rows_for), rows.len(), || rows.iter().map(|r| r.row.clone()).collect());
        list.pick = l.pick.filter(|&i| i < l.rows.len());
        let n = count(&placements);
        let room = if n >= MAX_LIGHTS { format!("{n} lights: the most a map takes") } else { format!("{n} of {MAX_LIGHTS} lights on the map") };
        let note = format!("{}, {:.2} m up\na click: placed at {}\n{room}", l.next.words_noting_held(), l.height, aim_word(&tools));
        list.show(buttons(&sel).into_iter().map(|b| b.0).collect(), note);
    }
    // (the tool's click is taken)
    if open {
        tools.click = false;
    }
}

/// The option buttons (play_editor_screen.rs `ToolButton`) and the edit each does, two to a row: undo
/// and redo (the selection's history's: lit with a step to take), the intensity, the range (the
/// wheel's) and the height (Shift + the wheel's) a step down and up.
fn buttons(sel: &Selection) -> Vec<(ToolButton, Op)> {
    let b = |text: &str, on: bool, op: Op| (ToolButton { text: text.into(), on }, op);
    vec![b("Undo (Ctrl+Z)", sel.can_undo(), Op::Undo), b("Redo (Ctrl+Y)", sel.can_redo(), Op::Redo),
         b("Intensity -", false, Op::Intensity(Amount::Less)), b("Intensity +", false, Op::Intensity(Amount::More)),
         b("Range - (wheel)", false, Op::Range(Amount::Less)), b("Range + (wheel)", false, Op::Range(Amount::More)),
         b("Lower (Shift+wheel)", false, Op::Height(Amount::Less)), b("Higher (Shift+wheel)", false, Op::Height(Amount::More))]
}

/// The next step of the range through RANGES (`Amount::To`: held to their span).
fn step_range(now: f32, a: Amount) -> f32 {
    let (least, most) = (RANGES[0], RANGES[RANGES.len() - 1]);
    match a {
        Amount::More => RANGES.iter().copied().find(|&r| r > now + 1e-3).unwrap_or(most),
        Amount::Less => RANGES.iter().rev().copied().find(|&r| r < now - 1e-3).unwrap_or(least),
        Amount::To(v) => v.clamp(least, most),
    }
}

/// `now` a `step` down or up (a step's tenths kept round), or to a value, within `span`.
fn step_value(now: f32, a: Amount, step: f32, span: (f32, f32)) -> f32 {
    let round = |x: f32| (x / step).round() * step;
    match a {
        Amount::Less => round(now - step).clamp(span.0, span.1),
        Amount::More => round(now + step).clamp(span.0, span.1),
        Amount::To(v) => v.clamp(span.0, span.1),
    }
}

/// Does an edit (see `Op`) and says what it did; a light to place goes into `make`. `ground`: where
/// the pointer meets the ground; `player`: the clock and, for a hook's place, the height the floor is
/// looked for under (the stand-in's, at the edit camera); `level`: the map's level (its lamps).
fn apply(op: Op, l: &mut Lighter, sel: &mut Selection, ground: Option<Vec3>, (player, level): (&Player, Option<&Level>), make: &mut Vec<Make>, say: &mut Say) {
    let next = |l: &Lighter| format!("Next light: {}, {:.2} m up", l.next.words_noting_held(), l.height);
    // (in the air: its middle over the floor under it by more than AIR_MIN_HEIGHT; the floor under its
    // middle, FLOOR_SLACK, not one just over it)
    let air = |at: Vec3| at.y - floor_y(at.x, at.z, at.y + FLOOR_SLACK, world::Body::Character) > AIR_MIN_HEIGHT;
    match op {
        Op::Row(i) => match l.rows.get(i) {
            Some(r) => {
                l.next = r.lamp;
                l.pick = Some(i);
                say.say(format!("{}: {}", r.row.label, next(l)));
            }
            None => say.say(format!("No row {i} in the light tool's list (it has {})", l.rows.len())),
        },
        Op::Colour(c) => {
            l.next.colour = c;
            l.pick = None;
            say.say(next(l));
        }
        Op::Intensity(a) => {
            l.next.intensity = step_value(l.next.intensity, a, INTENSITY_STEP, INTENSITIES);
            say.say(next(l));
        }
        Op::Range(a) => {
            l.next.range = step_range(l.next.range, a);
            say.say(next(l));
        }
        Op::Height(a) => {
            l.height = step_value(l.height, a, HEIGHT_STEP, HEIGHTS);
            say.say(next(l));
        }
        Op::Place(None) => match ground {
            Some(g) => {
                let at = g + Vec3::Y * l.height;
                make.push(Make { lamp: l.next, at, yaw: 0.0, air: air(at), id: None });
            }
            None => say.say("Nothing under the pointer to put a light over".into()),
        },
        Op::Place(Some((xz, up))) => {
            let below = floor_y(xz.x, xz.y, player.position.y + GROUND + 50.0, world::Body::Character);
            let at = Vec3::new(xz.x, below + up.unwrap_or(l.height).clamp(HEIGHTS.0, HEIGHTS.1), xz.y);
            make.push(Make { lamp: l.next, at, yaw: 0.0, air: air(at), id: None });
        }
        Op::Lamps(xz, radius) => {
            let (least, most) = (RANGES[0], RANGES[RANGES.len() - 1]);
            let lamps: Vec<Make> = level.map_or(&[][..], |v| &v.lamps[..]).iter()
                .filter(|x| (x.indoor || x.outdoor) && Vec2::new(x.at.x - xz.x, x.at.z - xz.y).length() <= radius)
                .map(|x| Make { lamp: Lamp { colour: x.color.map(|c| c.clamp(0.0, 1.0)), intensity: 1.0, range: x.range.clamp(least, most) }, at: x.at, yaw: 0.0,
                                air: air(x.at), id: None })
                .collect();
            say.say(format!("{} of the level's lamps copied within {radius} m of {:.1}, {:.1}", lamps.len(), xz.x, xz.y));
            make.extend(lamps);
        }
        Op::Undo | Op::Redo => sel.ask_undo(op == Op::Redo, 1),
    }
}

/// A light made at `m`'s place under number `id` (see the module's notes): its root (its point light,
/// `lamp_light` of its lit colour and its range; marked `PlacedId`) and its bulb (shown in edit mode),
/// and its picture for the selection's panel (`make_thumb`).
fn spawn_light(making: &mut Making, l: &mut Lighter, id: u32, m: &Make, edit: bool) -> Entity {
    let bulb = l.bulb(&mut making.meshes);
    let look = l.look(&mut making.materials, &m.lamp, false);
    let root = making.commands.spawn((Name::new(format!("placed light {id}")), Transform::from_translation(m.at).with_rotation(Quat::from_rotation_y(m.yaw)),
                                      Visibility::default(), lamp_light(m.lamp.lit(), m.lamp.range), PlacedId(id))).id();
    making.commands.spawn((Name::new("light bulb"), Bulb, Mesh3d(bulb), MeshMaterial3d(look), NotShadowCaster, Transform::IDENTITY,
                           if edit { Visibility::Inherited } else { Visibility::Hidden }, ChildOf(root)));
    make_thumb(m.lamp.colour, &mut making.images);
    root
}

/// The lights' bulbs shown in edit mode and hidden in play (the game's lights have no model), where it
/// changed.
fn bulbs(tools: Res<Tools>, mut bulbs: Query<&mut Visibility, With<Bulb>>) {
    let want = if tools.edit { Visibility::Inherited } else { Visibility::Hidden };
    for mut v in &mut bulbs {
        if *v != want {
            *v = want;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A light's lit colour is its colour x its intensity held to 1 a channel, its hue its colour over its
    /// brightest channel; its words name its hex, an intensity that isn't 1, and its range.
    #[test]
    fn a_lights_colour_and_words() {
        let l = Lamp { colour: [0.941177, 0.321569, 0.047059], intensity: 1.5, range: 9.0 };
        let lit = l.lit();
        assert_eq!(lit[0], 1.0);
        assert!((lit[1] - 0.482_353_5).abs() < 1e-5 && (lit[2] - 0.070_588_5).abs() < 1e-5, "{lit:?}");
        assert_eq!(l.hue()[0], 1.0);
        assert_eq!(l.words(), "#f0520c x1.5, 9 m");
        assert_eq!(Lamp { intensity: 1.0, range: 12.5, ..l }.words(), "#f0520c, 12.5 m");
        // (held: a channel past 1; white at once past x1, the orange's red at x1.1, its 0.94 x 1.1)
        assert!(l.held() && Lamp { intensity: 1.1, ..l }.held() && !Lamp { intensity: 1.0, ..l }.held());
        assert_eq!(l.words_noting_held(), "#f0520c x1.5 (held to 1), 9 m");
        let white = palette_lamp(0);
        assert!(!white.held() && Lamp { intensity: 1.1, ..white }.held() && !Lamp { intensity: 0.5, ..white }.held());
        assert_eq!(Lamp { intensity: 1.5, ..white }.lit(), white.lit());
        assert_eq!(white.words_noting_held(), "#ffffff, 7 m");
        assert_eq!(Lamp { intensity: 2.0, ..white }.words_noting_held(), "#ffffff x2.0 (held to 1), 7 m");
        assert_eq!(Lamp { colour: [0.0; 3], ..l }.hue(), [1.0; 3]);
        assert_eq!(name(&palette_lamp(0)), "Light #ffffff, 7 m");
    }

    /// The note's first line at its longest (an intensity with "(held to 1)", a range of 12.5 m, the
    /// most height) keeps to the panel's width, so the note's three lines stay three.
    #[test]
    fn the_notes_next_light_keeps_to_a_line() {
        let l = Lamp { colour: [1.0; 3], intensity: 2.0, range: 12.5 };
        let first = format!("{}, {:.2} m up", l.words_noting_held(), HEIGHTS.1);
        assert_eq!(super::super::editor_screen::note_line(&first), first);
    }

    /// The range steps through RANGES, a value between two going to the next; the intensity and the
    /// height step within their spans, their tenths kept round.
    #[test]
    fn the_steps() {
        assert_eq!(step_range(10.0, Amount::More), 12.0);
        assert_eq!(step_range(11.0, Amount::More), 12.0);
        assert_eq!(step_range(11.0, Amount::Less), 10.0);
        assert_eq!(step_range(80.0, Amount::More), 80.0);
        assert_eq!(step_range(2.0, Amount::Less), 2.0);
        assert_eq!(step_range(500.0, Amount::To(500.0)), 80.0);
        let mut x = 1.0;
        for _ in 0..7 {
            x = step_value(x, Amount::Less, INTENSITY_STEP, INTENSITIES);
        }
        assert!((x - 0.3).abs() < 1e-6, "{x}");
        for _ in 0..5 {
            x = step_value(x, Amount::Less, INTENSITY_STEP, INTENSITIES);
        }
        assert_eq!(x, INTENSITIES.0);
        assert_eq!(step_value(19.9, Amount::More, HEIGHT_STEP, HEIGHTS), HEIGHTS.1);
    }

    /// The palette's lights are lights the tool could have made (a map file's check passes them), the
    /// checks refuse what it couldn't, and the hooks' words read as their edits.
    #[test]
    fn the_palette_and_the_checks() {
        for i in 0..PALETTE.len() {
            assert!(check(&palette_lamp(i)).is_ok(), "{}", PALETTE[i].0);
            assert!(RANGES.contains(&PALETTE[i].2), "{}: its range is a step", PALETTE[i].0);
        }
        let l = palette_lamp(3);
        assert!(check(&Lamp { colour: [1.2, 0.0, 0.0], ..l }).unwrap_err().contains("colour"));
        assert!(check(&Lamp { colour: [f32::NAN, 0.0, 0.0], ..l }).is_err());
        assert!(check(&Lamp { intensity: 3.0, ..l }).unwrap_err().contains("intensity"));
        assert!(check(&Lamp { range: 0.5, ..l }).unwrap_err().contains("range"));
        let words = |w: &str, a: &[&str]| Op::read(w, &a.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(words("place", &[]), vec![Op::Place(None)]);
        assert_eq!(words("place", &["3", "-4"]), vec![Op::Place(Some((Vec2::new(3.0, -4.0), None)))]);
        assert_eq!(words("place", &["3", "-4", "1.5"]), vec![Op::Place(Some((Vec2::new(3.0, -4.0), Some(1.5))))]);
        assert_eq!(words("colour", &["1", "0.5", "2"]), vec![Op::Colour([1.0, 0.5, 1.0])]);
        assert_eq!(words("lamps", &["1", "2", "30"]), vec![Op::Lamps(Vec2::new(1.0, 2.0), 30.0)]);
        assert!(words("range", &["far"]).is_empty() && words("glow", &["1"]).is_empty());
    }

    /// A row's picture is its light round its bulb: the middle its hue, the light falling off to the
    /// background at the edge; the small one its hue in a disc.
    #[test]
    fn a_rows_picture() {
        let l = palette_lamp(15);
        let big = swatch(&l, THUMB_PX);
        let at = |px: &[u8], size: u32, x: u32, y: u32| -> [u8; 3] {
            let k = ((y * size + x) * 4) as usize;
            [px[k], px[k + 1], px[k + 2]]
        };
        assert_eq!(at(&big, THUMB_PX, THUMB_PX / 2, THUMB_PX / 2), rgb8(l.hue()));
        assert_eq!(at(&big, THUMB_PX, 0, 0), BACKGROUND);
        let mid = at(&big, THUMB_PX, THUMB_PX / 2 + 32, THUMB_PX / 2);
        assert!(mid[2] > BACKGROUND[2] + 50, "{mid:?}");
        let small = swatch(&l, SMALL_PX);
        assert_eq!(at(&small, SMALL_PX, SMALL_PX / 2, SMALL_PX / 2), rgb8(l.hue()));
        assert_eq!(at(&small, SMALL_PX, 0, 0), BACKGROUND);
    }
}
