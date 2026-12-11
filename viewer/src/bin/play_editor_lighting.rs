//! The map editor's map lighting (#704, part 1 of 2; #705 gives a piece its own indoor light): a
//! map's sun, fill and ambient, set per map and saved with it, so a made map can be night, or dark
//! where the light tool's lanterns don't reach (The Anvil's tunnels, m14_a). Demo tooling, not the
//! game (which has no editor): the page, the presets' names, the steps and the palette are the
//! demo's; what the lights are and how they light is the game's (level_scene.rs `spawn_lighting`).
//!
//!  - **What it sets**: the map's outdoor pair and its ambient. The game lights a surface texture x
//!    (ambient + slot 0's colour x N.L + slot 1's colour x N.L) in gamma terms (vertex program 0x19,
//!    0x3cf840), the slots FUN_000dcc10 fills from the pair (`Level::slots`, `file_slots`): slot 0
//!    the light whose type has enable-specular (a level's key, the "sun" here), slot 1 the other (its
//!    fill). Each of the two is a colour (`PairLight::hue`, its brightest channel 1), a brightness
//!    (that colour's factor: what a level light's colour x its strength comes to,
//!    `LevelLight::lit_color`) and the way toward it; the ambient a colour and a brightness (the
//!    object ambient, `Level::ambient`: the static meshes' c14, 0xda19b).
//!  - **The page** (`Panel::Lighting`, play_testtools.rs): a page of the sky tool's (Y), opened by its
//!    second button (`OPEN_BUTTON`, after #699's Fog...: play_testworld.rs `publish`); Y goes back to the
//!    sky menu's list of skies and Esc closes it (the fog view, play_editor_fog.rs, goes off once the
//!    page is open), and the toolbar keeps the sky tool's entry lit (it has no room for a twelfth tool
//!    at 640 px: play_editor_screen.rs `shown_as`). Edit mode's, as the tools' pages are; the hooks set
//!    the lighting in play too. Its rows: this map's own (`own_of`: the level's pair and ambient as it
//!    loaded, the test map's key, fill and ambient, play.rs `test_floor`), Night (`night`), Day (the test
//!    map's own, `day`) and every level of the level list (play_testworld.rs `level_list`): a level's row
//!    copies its outdoor pair's two slots and its object ambient, read from its level file
//!    (`read_level`). Its buttons (`buttons`): the sun's, the fill's and the ambient's brightness a
//!    step down and up, the sun turned (TURN_STEP) and raised or lowered (HEIGHT_STEP), its colour
//!    (the next of `SUN_COLOURS`), and back to the sky menu. A row picked and then changed keeps its
//!    row's name and is marked edited ("Now: Night, edited"): the note says what the values are. A
//!    step goes to a multiple of itself (`step`, `turn`: from 141 deg, a turn up gives 180 and a turn
//!    down then 150). A level's lighting is read once and kept for the run, one read at a time (a
//!    second click on the level being read waits for that read); a value changed while a level is read
//!    is lost when the level's lighting comes in (a row picked meanwhile lets the read go, and so does
//!    the next map).
//!  - **Each map starts at its own lighting** (`start_map`, from play_editor.rs `start_map` as the map
//!    starts): a level switch, a restart, and a new session's first map, which counts from 1 again.
//!  - **What it lights** (`map_lighting`): bevy's directional lights, a colour and a way each (never
//!    their illuminance: the Vengar view puts the level's out by it, play_vengar.rs `vision_lights`),
//!    which of them casts the characters' shadow (`shadow_slot`: the sun, whenever the map has a
//!    lighting of its own; the level's choice with its own) and the ambient light. On the test map
//!    those are `test_floor`'s key and fill (`FloorLight`); on a level, `spawn_lighting`'s two lights
//!    of its outdoor pair by their slot (a slot the level has no light in gets one of the demo's,
//!    `MadeLight`). They light the characters, the placed scenery and objects, the test map's floor
//!    and the editor's ground, as the level's own pair and ambient do; the light tool's lamps add on
//!    top (play_editor_lights.rs). On a level also: the light buffers made from its lights take the
//!    new pair as their outdoor pair (level_scene.rs `outdoor_pair_into`), so lamps.wgsl's
//!    `indoor_swap` still finds bevy's lights and lights the surfaces the level lights from inside by
//!    its own indoor pair; and the terrain, drawn by its baked light alone (level_scene.rs
//!    `spawn_level`), is scaled by how much the ground's light changes (`terrain_factor`), its bump
//!    map lit by the new sun (`TerrainBump`). Those wait while the Vengar view is on (its lights are
//!    out and its terrain is drawn by copies of the layers, play_vengar.rs `vision_terrain`).
//!  - **What it leaves**: the indoor pair (#705), the lava's key colour (BF_LavaMaterial's v0, taken
//!    as the level loads), the sky (the sky tool's) and the fog (#699). A level with no directional
//!    light at all (none of the level list's) keeps the made-up sun `spawn_lighting` gives it.
//!  - **Saved** with the map (play_editor_maps.rs, a member of its own, `lighting`, where the map has a
//!    lighting of its own: `FileLighting`, `lighting_json`, `read_lighting`); a file without one, an
//!    older demo's, lights the map as its own, and a member this demo doesn't know (#705's) is kept and
//!    written back whatever row is picked after (the map's own too: `MapLight::file`). One the page
//!    couldn't have set is left out and kept by the map file, as #699's fog is (play_editor_maps.rs
//!    `Kept`). A new map (`Session::maps`) starts with its own lighting: an imported level's is the
//!    level's.
//!
//! Test hooks: BF_EDITOR_LIGHTING=<s>,<word>[,<values>][;...] (`Op::read`): `open` (the page, in
//! edit mode), `row,<n>` (the list's n-th row from 0, as a click), `own`, `night`, `day`,
//! `level,<zone or title>` (a level's lighting, as its row), `sun,<b>`, `fill,<b>`, `ambient,<b>` (a
//! brightness, 0-1), `colour,<r>,<g>,<b>` (the sun's colour, as a hue: its brightness stays),
//! `turn,<degrees>` (the way the sun is, round from +z toward +x) and `height,<degrees>` (how high it
//! is). In edit mode and in play. BF_TOOLS_LOG prints each edit and what it changed.

use std::collections::HashMap;
use std::path::Path;
use std::sync::mpsc::Receiver;
use std::sync::Mutex;

use bevy::app::MainScheduleOrder;
use bevy::ecs::schedule::ScheduleLabel;
use bevy::ecs::system::SystemParam;
use bevy::render::storage::ShaderStorageBuffer;
use bf_viewer::bf::archive::Archive;
use bf_viewer::bf::bxml::{self, SchemaSet};
use bf_viewer::bf::character::light_types_of;
use bf_viewer::bf::level::{file_slots, lighting_of, Level, LevelLight};
use bf_viewer::json::Value;
use bf_viewer::level_scene::{light_buffer, outdoor_pair_into, pairs_of, shadow_light, touch_materials, LevelMaterial, TerrainBump};

use super::*;
use super::editor::EditorMode;
use super::editor_screen::{ListRow, ToolButton, ToolLists};
use super::testtools::{Hook, Panel, Script, Session, Tools, MESSAGE_TIME};
use super::testworld::{find_entry, level_list, Entry};
use super::thumbs::{Icon, Thumb};

/// The page's name (the browser's title and the status bar, play_editor_screen.rs `shown_as`), the
/// words for its key there, the tool it's a page of (its toolbar entry is lit) and the sky menu's
/// button that opens it. The demo's.
pub(super) const NAME: &str = "map lighting";
pub(super) const KEY_WORDS: &str = "Y: the sky";
pub(super) const HOST: Panel = Panel::Sky;
pub(super) const OPEN_BUTTON: &str = "Map lighting: sun, fill, ambient";
/// A brightness's least and most (the sun's, the fill's and the ambient's: a factor on its colour).
/// The levels' own are within it but for a hair, held to it as they're taken (`PairLight::of`,
/// `Ambient::of`): of the outdoor pairs' slots, a light-object's colour (0-1 a channel) x its strength
/// (its transform's third column's length) comes to 1.0000082 on mp7's key h_e7c392fd and 1.0000007
/// on m09_a's and m09_x's (white at a column a little over 1), at most 0.988 on every other level
/// (sdm_m03's and sdm_e34's keys); the object ambients reach splash_screen's 1.0 (decompiled/xml
/// levels-*.xml).
const BRIGHTNESS: (f32, f32) = (0.0, 1.0);
/// How far past BRIGHTNESS's most a map file's brightness may be and still be read (as the most): an
/// earlier build of #704 wrote the levels' own as they were (mp7's 1.0000082). The demo's.
const READ_SLACK: f32 = 1e-4;
/// The buttons' steps: the sun's and the fill's brightness, the ambient's (finer: the levels' are
/// 0 to 0.36 but splash_screen's), the sun's turn and its height (degrees). A step goes to a multiple
/// of itself (`step`, `turn`), so a level's own value is left by its first. The demo's.
const LIGHT_STEP: f32 = 0.05;
const AMBIENT_STEP: f32 = 0.02;
const TURN_STEP: f32 = 30.0;
const HEIGHT_STEP: f32 = 10.0;
/// How low and how high the Sun lower and Sun higher buttons put the sun (degrees from level): short
/// of straight up and down, where its way round would be lost. The levels' keys (their outdoor slot 0)
/// are from 2.9 (m05_y's) to 47.2 (sdm_e40's) up but sdm_m07's, from below at -89.4, which is kept as
/// the level has it (turned too) until it's raised or lowered; their fills (slot 1) reach -82.8
/// (m07_c's), -81.1 (m14_a's, m14_b's, m14_d's) and 78.6 (sdm_m07's). decompiled/xml levels-*.xml.
/// The demo's.
const HEIGHTS: (f32, f32) = (-85.0, 85.0);
/// The least a channel of a set light's colour is (sRGB 0-1): lamps.wgsl's `indoor_swap` lights the
/// indoor pair only while one of bevy's lights it takes for the outdoor pair is lit (the Vengar view's
/// rule, which puts them out), so a sun and a fill both at 0 would put out the level's indoor light
/// too. 1/10000 adds nothing to see. The demo's.
const DARKEST: f32 = 1e-4;
/// The most the terrain's light is scaled by (`terrain_factor`, in gamma terms): a lighting much
/// brighter than the level's own brightens its ground this much at most (its baked light holds its
/// shadows). The demo's.
const TERRAIN_MOST: f32 = 2.0;

/// The Night preset's moon: e34's h_011d2ada (its outdoor pair's second light: the light-object's
/// colour h_f08eb2f3 and its transform's third column, decompiled/xml/e34/levels-e34.xml), at
/// NIGHT_SHARE of its brightness. e34's own pair puts its "key" (0.58 0.34 0.29, a dusk red) in slot 0
/// (two enable-specular lights: the file's second, `file_slots`); the preset keeps its blue one.
const NIGHT_SUN: ([f32; 3], Vec3) = ([0.203922, 0.266667, 0.486275], Vec3::new(-0.073841, 0.697796, -0.712489));
/// The share of the moon's brightness Night keeps. The demo's choice, set by eye (there's no footage
/// of a made map at night): at 0.5 the test map's floor outside three of the light tool's 6 m Fire
/// orange lanterns comes to luma 8 to 9 of 255, a night whose ground can still be seen, where m14_a's
/// tunnel walls are 1 to 4 (BF_MAP=m14_a); the page's buttons reach that (sun 0.1, fill 0.05,
/// ambient 0.02: 2 to 3). viewer/docs/editor.md, "Verified", has the runs.
const NIGHT_SHARE: f32 = 0.5;
/// Night's fill: m14_a's h_03a7075e, the fill of its indoor pair (the light its tunnels take, from
/// below: decompiled/xml/m14_a/levels-m14_a.xml).
const NIGHT_FILL: ([f32; 3], Vec3) = ([0.054902, 0.07451, 0.109804], Vec3::new(0.618564, -0.521814, -0.587442));
/// Night's ambient: e34's object ambient (its `<object-ambient>`).
const NIGHT_AMBIENT: [f32; 3] = [0.054902, 0.05098, 0.047059];

/// The sun colours the Sun colour button steps through: the levels' outdoor keys' colours
/// (h_f08eb2f3 of the light-object in their outdoor pair's slot 0, decompiled/xml levels-*.xml; e34's
/// moon and m14_c's violet are their slot 1: m14_c's slot 0, h_eec4a26b, is a dim blue, and its violet
/// h_e7c392fd the brighter, which casts its characters' shadow), a hue each (taken over its brightest
/// channel, `split`). The names are the demo's.
const SUN_COLOURS: [(&str, [f32; 3], &str); 12] = [
    ("white", [1.0, 1.0, 1.0], "m09_a, mp7, the tutorial"),
    ("cool white", [0.819608, 0.913725, 0.988235], "sdm_e34"),
    ("warm white", [0.956863, 0.866667, 0.8], "e13, sdm_e13"),
    ("pale yellow", [0.901961, 0.819608, 0.592157], "m08_a, m08_b"),
    ("amber", [0.886275, 0.729412, 0.529412], "m04_a"),
    ("orange", [0.752941, 0.454902, 0.152941], "sdm_m07"),
    ("dusk red", [0.580392, 0.337255, 0.294118], "e34's key"),
    ("olive", [0.607843, 0.647059, 0.360784], "m01_a, m05_b"),
    ("lilac", [0.921569, 0.886275, 0.956863], "m14_a, m14_b"),
    ("violet", [0.784314, 0.501961, 0.87451], "m14_c's slot 1"),
    ("sky blue", [0.360784, 0.490196, 0.796078], "m02_a"),
    ("moon blue", [0.203922, 0.266667, 0.486275], "e34's h_011d2ada"),
];

/// The words a lighting's `from` is (a map file's too): this map's own, the presets, and a level's
/// (LEVEL and its zone).
const OWN: &str = "own";
const NIGHT: &str = "night";
const DAY: &str = "day";
const LEVEL: &str = "level:";
/// The list's rows before the levels': this map's own, Night, Day.
const PRESET_ROWS: usize = 3;
/// The members of a map file's `lighting` this demo reads (`read_lighting`); any other is kept.
const MEMBERS: [&str; 5] = ["from", "sun", "fill", "ambient", "edited"];

/// A colour (0-1 a channel) as its hue (the colour over its brightest channel; white for black) and
/// that brightest channel.
fn split(c: [f32; 3]) -> ([f32; 3], f32) {
    let top = c.iter().copied().fold(0.0, f32::max);
    if top <= 0.0 { ([1.0; 3], 0.0) } else { (c.map(|x| (x / top).clamp(0.0, 1.0)), top) }
}

/// A brightness held to BRIGHTNESS (a level's own a hair over 1: see there).
fn within(b: f32) -> f32 {
    b.clamp(BRIGHTNESS.0, BRIGHTNESS.1)
}

/// A colour (0-1 a channel) as 8 bits a channel, rounded: its hex in the note.
fn rgb8(c: [f32; 3]) -> [u8; 3] {
    c.map(|x| (x.clamp(0.0, 1.0) * 255.0).round() as u8)
}

/// The way toward a light `bearing` degrees round from +z toward +x and `height` degrees up.
fn toward_of(bearing: f32, height: f32) -> Vec3 {
    let (b, h) = (bearing.to_radians(), height.to_radians());
    Vec3::new(h.cos() * b.sin(), h.sin(), h.cos() * b.cos())
}

/// One light of the map's outdoor pair (see the module's notes): its hue, its brightness (a factor on
/// the hue, 0-1) and the way toward it (a map file's as it was written; used normalised).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct PairLight {
    hue: [f32; 3],
    brightness: f32,
    toward: Vec3,
}

impl PairLight {
    /// The light of colour `colour` (sRGB 0-1, a level light's colour x its strength) toward `toward`,
    /// its brightness held to BRIGHTNESS (mp7's key is 1.0000082).
    fn of(colour: [f32; 3], toward: Vec3) -> PairLight {
        let (hue, brightness) = split(colour);
        PairLight { hue, brightness: within(brightness), toward: toward.normalize_or(Vec3::Y) }
    }

    /// An empty slot's: black, from straight up.
    fn none() -> PairLight {
        PairLight { hue: [1.0; 3], brightness: 0.0, toward: Vec3::Y }
    }

    /// Its colour as it lights a surface facing it: its hue x its brightness.
    fn lit(&self) -> [f32; 3] {
        self.hue.map(|c| c * self.brightness)
    }

    /// The way toward it, of length 1.
    fn way(&self) -> Vec3 {
        self.toward.normalize_or(Vec3::Y)
    }

    /// Where it is round the map: degrees from +z toward +x, 0-360.
    fn bearing(&self) -> f32 {
        let t = self.way();
        t.x.atan2(t.z).to_degrees().rem_euclid(360.0)
    }

    /// How high it is: degrees from level, up positive (-90 straight below, 90 straight above).
    fn height(&self) -> f32 {
        self.way().y.clamp(-1.0, 1.0).asin().to_degrees()
    }
}

/// The map's ambient: its hue and its brightness (a factor on the hue, 0-1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Ambient {
    hue: [f32; 3],
    brightness: f32,
}

impl Ambient {
    /// The ambient of colour `colour` (sRGB 0-1, a level's object ambient), its brightness held to
    /// BRIGHTNESS.
    fn of(colour: [f32; 3]) -> Ambient {
        let (hue, brightness) = split(colour);
        Ambient { hue, brightness: within(brightness) }
    }

    /// Its colour: its hue x its brightness.
    fn lit(&self) -> [f32; 3] {
        self.hue.map(|c| c * self.brightness)
    }
}

/// A map's lighting of its own (see the module's notes): what it came from (`OWN`, `NIGHT`, `DAY`, or
/// LEVEL and a zone; another word, a later demo's, is shown as it is), its sun (slot 0), its fill
/// (slot 1) and its ambient, and whether a value was changed since (`edited`: the note says so).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct MapLighting {
    from: String,
    sun: PairLight,
    fill: PairLight,
    ambient: Ambient,
    edited: bool,
}

impl MapLighting {
    /// Slot `k`'s light: 0 the sun, 1 the fill.
    fn slot(&self, k: usize) -> &PairLight {
        if k == 0 { &self.sun } else { &self.fill }
    }
}

/// A map file's `lighting` (play_editor_maps.rs `MapFile`): the map's lighting where it has one of its
/// own (None: its own) and the members of it this demo doesn't read (#705's), kept for its save
/// whatever the map's lighting is (`MapLight::kept`).
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct FileLighting {
    pub(super) setting: Option<MapLighting>,
    pub(super) kept: Vec<(String, Value)>,
}

/// The Night preset (the demo's, its values the levels': NIGHT_SUN at NIGHT_SHARE, NIGHT_FILL,
/// NIGHT_AMBIENT).
fn night() -> MapLighting {
    let mut sun = PairLight::of(NIGHT_SUN.0, NIGHT_SUN.1);
    sun.brightness *= NIGHT_SHARE;
    MapLighting { from: NIGHT.into(), sun, fill: PairLight::of(NIGHT_FILL.0, NIGHT_FILL.1), ambient: Ambient::of(NIGHT_AMBIENT), edited: false }
}

/// The Day preset: the flat test map's own key, fill and ambient (play.rs `test_floor`: FLOOR_KEY
/// shining from FLOOR_KEY_FROM at the origin, FLOOR_FILL from FLOOR_FILL_FROM, FLOOR_AMBIENT).
fn day() -> MapLighting {
    MapLighting { from: DAY.into(), sun: PairLight::of(FLOOR_KEY, FLOOR_KEY_FROM), fill: PairLight::of(FLOOR_FILL, FLOOR_FILL_FROM),
                  ambient: Ambient::of(FLOOR_AMBIENT), edited: false }
}

/// A level's lighting from its directional lights (in its file's order) and its object ambient: its
/// outdoor pair's slot 0 the sun, slot 1 the fill (`file_slots`, FUN_000dcc10's rule; an empty slot
/// black), each at its colour x its strength toward minus its `dir` (`PairLight::of`: held to
/// BRIGHTNESS).
fn from_lights(lights: &[LevelLight], ambient: [f32; 3], from: String) -> MapLighting {
    let [sun, fill] = file_slots(lights, false);
    let pair = |l: Option<&LevelLight>| l.map_or(PairLight::none(), |l| PairLight::of(l.lit_color(), -l.dir));
    MapLighting { from, sun: pair(sun), fill: pair(fill), ambient: Ambient::of(ambient), edited: false }
}

/// The map's own lighting as a setting: its level's (`from_lights`), the test map's (`day`).
fn own_of(level: Option<&Level>) -> MapLighting {
    match level {
        Some(l) => from_lights(&l.lights, l.ambient, OWN.into()),
        None => MapLighting { from: OWN.into(), ..day() },
    }
}

/// What a lighting's `from` reads as in the note and the messages.
fn from_words(from: &str) -> String {
    match from {
        OWN => "this map's own".into(),
        NIGHT => "Night".into(),
        DAY => "Day".into(),
        w => w.strip_prefix(LEVEL).map_or_else(|| w.to_string(), |z| format!("as {z}")),
    }
}

/// What a lighting reads as in the note and the log: its `from`'s words, and "edited" once a value
/// was changed (the tester's note on #704: "this map's own" after Ambient + said nothing of it).
fn lighting_words(l: &MapLighting) -> String {
    if l.edited { format!("{}, edited", from_words(&l.from)) } else { from_words(&l.from) }
}

/// The name of the palette's colour (`SUN_COLOURS`) that `hue` is, if it's one.
fn colour_name(hue: [f32; 3]) -> Option<&'static str> {
    SUN_COLOURS.iter().find(|c| split(c.1).0.iter().zip(hue).all(|(a, b)| (a - b).abs() < 1e-3)).map(|c| c.0)
}

// ---------------------------------------------------------------------------------------------
// The map file's member

/// A map file's `lighting` (play_editor_maps.rs `MapFile::to_json`): `from` (the map's own, `OWN`,
/// where it has no lighting of its own), then its lighting's sun and fill (`colour`: the hue,
/// `brightness`, `toward`), its ambient (`colour`, `brightness`) and `edited` where it was, then the
/// members kept, as they were.
pub(super) fn lighting_json(f: &FileLighting) -> Value {
    let colour = |c: [f32; 3]| Value::Array(c.iter().map(|&x| Value::f32(x)).collect());
    let pair = |p: &PairLight| Value::object(vec![("colour", colour(p.hue)), ("brightness", Value::f32(p.brightness)),
                                                  ("toward", Value::Array(p.toward.to_array().iter().map(|&x| Value::f32(x)).collect()))]);
    let from = f.setting.as_ref().map_or(OWN, |l| l.from.as_str());
    let mut members = vec![("from".to_string(), Value::text(from.to_string()))];
    if let Some(l) = &f.setting {
        members.extend([("sun".to_string(), pair(&l.sun)), ("fill".into(), pair(&l.fill)),
                        ("ambient".into(), Value::object(vec![("colour", colour(l.ambient.hue)), ("brightness", Value::f32(l.ambient.brightness))]))]);
        if l.edited {
            members.push(("edited".into(), Value::Bool(true)));
        }
    }
    members.extend(f.kept.iter().cloned());
    Value::Object(members)
}

/// A map file's `lighting` read back (play_editor_maps.rs `MapFile::from_json`), or why it isn't one
/// the page could have set: each colour three numbers from 0 to 1, each brightness within BRIGHTNESS
/// (or past its most by no more than READ_SLACK, read as the most), each way three numbers not all 0.
/// A missing `from` reads as the map's own, and the map's own with no sun, fill or ambient is its own
/// lighting (a file that keeps members alone); `edited`, a true or false, is false where it's missing;
/// members it doesn't know are kept.
pub(super) fn read_lighting(v: &Value) -> Result<FileLighting, String> {
    let members = v.members().ok_or("it isn't an object")?;
    let from = match v.get("from") {
        None | Some(Value::Null) => OWN.to_string(),
        Some(f) => f.as_str().ok_or("its from isn't a text")?.to_string(),
    };
    let kept = members.iter().filter(|(k, _)| !MEMBERS.contains(&k.as_str())).cloned().collect();
    let has = |key: &str| v.get(key).is_some_and(|x| !x.is_null());
    if from == OWN && !has("sun") && !has("fill") && !has("ambient") {
        return Ok(FileLighting { setting: None, kept });
    }
    let ambient = want(v, "ambient")?;
    let ambient = Ambient { hue: colour_at(ambient, "ambient")?, brightness: brightness_at(ambient, "ambient")? };
    let edited = match v.get("edited") {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(_) => return Err("its edited isn't a true or false".into()),
    };
    Ok(FileLighting { setting: Some(MapLighting { from, sun: pair_at(v, "sun")?, fill: pair_at(v, "fill")?, ambient, edited }), kept })
}

/// Member `key` of `v`, not null.
fn want<'a>(v: &'a Value, key: &str) -> Result<&'a Value, String> {
    v.get(key).filter(|x| !x.is_null()).ok_or_else(|| format!("it has no {key}"))
}

/// `v` as `n` numbers.
fn numbers(v: &Value, n: usize) -> Option<Vec<f32>> {
    v.items().filter(|a| a.len() == n).and_then(|a| a.iter().map(Value::as_f32).collect())
}

/// `v`'s `colour`: three numbers from 0 to 1 (`what`: whose, for the error).
fn colour_at(v: &Value, what: &str) -> Result<[f32; 3], String> {
    v.get("colour").and_then(|c| numbers(c, 3)).filter(|c| c.iter().all(|x| (0.0..=1.0).contains(x))).map(|c| [c[0], c[1], c[2]])
        .ok_or_else(|| format!("its {what}'s colour isn't three numbers from 0 to 1"))
}

/// `v`'s `brightness`: a number within BRIGHTNESS, or past its most by no more than READ_SLACK (read
/// as the most).
fn brightness_at(v: &Value, what: &str) -> Result<f32, String> {
    let b = v.get("brightness").and_then(Value::as_f32).ok_or_else(|| format!("its {what}'s brightness isn't a number"))?;
    if !(BRIGHTNESS.0..=BRIGHTNESS.1 + READ_SLACK).contains(&b) {
        return Err(format!("its {what}'s brightness {b} isn't from {} to {}", BRIGHTNESS.0, BRIGHTNESS.1));
    }
    Ok(within(b))
}

/// `v`'s member `key` as a light of the pair: its colour, brightness and way.
fn pair_at(v: &Value, key: &str) -> Result<PairLight, String> {
    let p = want(v, key)?;
    let (hue, brightness) = (colour_at(p, key)?, brightness_at(p, key)?);
    let t = p.get("toward").and_then(|t| numbers(t, 3)).ok_or_else(|| format!("its {key}'s toward isn't three numbers"))?;
    let toward = Vec3::new(t[0], t[1], t[2]);
    if toward.length_squared() < 1e-12 {
        return Err(format!("its {key}'s toward is no way at all"));
    }
    Ok(PairLight { hue, brightness, toward })
}

// ---------------------------------------------------------------------------------------------
// A level's lighting, read from its level file

/// Level `zone`'s lighting as its row gives it (`from_lights`): its level file's directional lights
/// and object ambient (level.rs `lighting_of`), each light's type by `known` (the running game's
/// light types and enable-specular, `Game::light_types`: common's and the map's level's, or on the
/// test map every TEST_LEVELS archive's) or else by the level's own objecttypes (`light_types_of`: a
/// level's archive can define light types of its own; no type is defined two ways in the game's
/// archives, checked over every objecttypes-*.xml, so the order doesn't matter). Its archive is
/// unpacked as far as its level file (`Archive::open_until`), which comes before the models
/// (objects-*.ipn and .ivd) in every level's archive, within its first 1.9 MB (m07_c's; the archives
/// unpack to 6 to 20 MB); and again as far as its objecttypes, which come after the models (1.1 to
/// 10.3 MB in), only where one of its light-objects' types isn't one `known` has. Any light-object's
/// counts, a point light's too: a type `known` doesn't have might be a directional one.
fn read_level(schemas: &SchemaSet, dir: &Path, zone: &str, known: &HashMap<u32, (i64, bool)>) -> Result<MapLighting, String> {
    let path = dir.join(format!("{zone}.tgz"));
    let member = |name: &str| -> bxml::R<Option<bxml::Element>> {
        let ar = Archive::open_until(&path, |n| n == name, 1)?;
        ar.get(name).map(|d| bxml::parse(d, schemas).map_err(|e| format!("{name}: {e}"))).transpose()
    };
    let levels = format!("levels-{zone}.xmb");
    let root = member(&levels)?.ok_or_else(|| format!("{zone}.tgz has no {levels}"))?;
    let unknown = std::cell::Cell::new(false);
    let (mut lights, mut ambient) = lighting_of(&root, |k| {
        let t = known.get(&k).copied();
        unknown.set(unknown.get() || t.is_none());
        t
    });
    if unknown.get() {
        let own = member(&format!("objecttypes-{zone}.xmb"))?.map(|r| light_types_of(&r)).unwrap_or_default();
        (lights, ambient) = lighting_of(&root, |k| known.get(&k).copied().or_else(|| own.iter().find(|t| t.0 == k).map(|t| (t.1, t.2))));
    }
    Ok(from_lights(&lights, ambient, format!("{LEVEL}{zone}")))
}

/// A level's lighting being read (`read_level`, on a thread; in a run made to repeat in the frame it's
/// asked, play_determinism.rs): its zone, the map it was asked on, and the answer.
struct LevelRead {
    zone: String,
    map: usize,
    rx: Mutex<Receiver<Result<MapLighting, String>>>,
}

// ---------------------------------------------------------------------------------------------
// The state

/// The flat test map's key and fill (play.rs `test_floor`), as the map lighting finds them: its sun
/// (slot 0) and its fill (slot 1).
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FloorLight {
    Key,
    Fill,
}

/// A light the map lighting made for a slot a level has no light in (mp3 has no fill, mp2 no outdoor
/// pair at all): its slot (0 the sun, 1 the fill). The map's, gone with it; gone when the map's own
/// lighting comes back.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
struct MadeLight(usize);

/// The map lighting's state: the map it's for (`Session::maps`) and its lighting there (None: its own),
/// the members of its map file's `lighting` this demo doesn't read (#705's: kept whatever row is
/// picked, and written back), whether the map's lights were ever set on it (`touched`: it keeps them
/// as wanted from then on), the lighting the light buffers and the terrain were last set to
/// (`applied`), the light buffers that hold the map's level's pairs (by their id) and how many level
/// materials there were when they were last looked for, the terrain layers' materials with their own
/// colour and bump light, a level's lighting being read (`start_map` starts them anew with each map);
/// and the run's, kept from map to map and from one session to the next (a level's data doesn't
/// change): the level list's levels (but the test map) and each level's lighting once read.
#[derive(Resource, Default)]
pub(super) struct MapLight {
    map: usize,
    setting: Option<MapLighting>,
    kept: Vec<(String, Value)>,
    touched: bool,
    applied: Option<MapLighting>,
    buffers: Vec<AssetId<ShaderStorageBuffer>>,
    scanned: usize,
    terrain: Vec<(AssetId<LevelMaterial>, Color, TerrainBump)>,
    reading: Option<LevelRead>,
    levels: Vec<Entry>,
    read: HashMap<String, MapLighting>,
}

impl MapLight {
    /// What a save of map `maps` writes as its `lighting` (play_editor_maps.rs `gather`): its lighting
    /// where it has one of its own, and the members kept; None where it has neither (its own lighting
    /// and nothing kept: no member).
    pub(super) fn file(&self, maps: usize) -> Option<FileLighting> {
        let f = FileLighting { setting: self.setting.clone(), kept: self.kept.clone() };
        (self.map == maps && f != FileLighting::default()).then_some(f)
    }

    /// A map file's lighting, set on map `maps` (play_editor_maps.rs `load_start`, on the map its file
    /// loaded): None (an older file's) leaves the map its own. A level being read is let go.
    pub(super) fn load(&mut self, lighting: Option<FileLighting>, maps: usize) {
        if self.map != maps {
            self.start(maps);
        }
        let f = lighting.unwrap_or_default();
        (self.setting, self.kept) = (f.setting, f.kept);
        self.reading = None;
    }

    /// A new map (`maps`): its own lighting, nothing set on it or kept, none of the last map's light
    /// buffers or terrain held, and a level's lighting being read let go (it was asked on the last
    /// map: its thread's answer goes nowhere).
    fn start(&mut self, maps: usize) {
        self.map = maps;
        self.setting = None;
        self.kept.clear();
        self.touched = false;
        self.applied = None;
        self.buffers.clear();
        self.scanned = 0;
        self.terrain.clear();
        self.reading = None;
    }
}

/// A map starts (play_editor.rs `start_map`, in `OnEnter(AppState::Playing)` after testtools.rs
/// `reset` has counted it in `Session::maps`): its lighting is its own (`MapLight::start`), before a
/// map file's load can set one on it later in the frame (play_editor_maps.rs `load_start`, in
/// `MapsUpdate`; `LightingUpdate` comes after). Started here, as the map starts, and not by the count
/// alone: a new session (the main menu's EDITOR, play_editor.rs `open_from_menu`) counts its maps from
/// 1 again, so the count didn't tell its first map from the last session's, whose lighting (and a level
/// read asked there) carried into it (#704's third review).
pub(super) fn start_map(ml: &mut MapLight, maps: usize) {
    ml.start(maps);
}

/// How an edit changes a value: a step down, a step up, or to a value.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Amount {
    Less,
    More,
    To(f32),
}

/// An edit, from a row, a button or BF_EDITOR_LIGHTING.
#[derive(Clone, Debug, PartialEq)]
enum Op {
    /// the list's row (a click: its lighting)
    Row(usize),
    /// the map's own lighting, the presets, a level's (its zone or title)
    Own,
    Night,
    Day,
    Level(String),
    /// the sun's, the fill's and the ambient's brightness
    Sun(Amount),
    Fill(Amount),
    Ambient(Amount),
    /// the sun turned round, raised or lowered (degrees)
    Turn(Amount),
    Height(Amount),
    /// the sun's colour: a hue, or the palette's next
    Colour([f32; 3]),
    NextColour,
    /// the page opened (edit mode), or the sky menu back
    Open,
    Back,
}

impl Op {
    /// The edits BF_EDITOR_LIGHTING's entry names (its word and values, the module's notes); none, and a
    /// line saying so, for one it doesn't read.
    fn read(word: &str, args: &[String]) -> Vec<Op> {
        let num = |i: usize| args.get(i).and_then(|x| x.trim().parse::<f32>().ok()).filter(|x| x.is_finite());
        let to = |f: fn(Amount) -> Op| num(0).map(|x| f(Amount::To(x))).into_iter().collect::<Vec<Op>>();
        let ops = match word {
            "open" => vec![Op::Open],
            "row" => args.first().and_then(|x| x.trim().parse::<usize>().ok()).map(Op::Row).into_iter().collect(),
            "own" => vec![Op::Own],
            "night" => vec![Op::Night],
            "day" => vec![Op::Day],
            "level" => args.first().map(|x| x.trim()).filter(|x| !x.is_empty()).map(|x| Op::Level(x.to_string())).into_iter().collect(),
            "sun" => to(Op::Sun),
            "fill" => to(Op::Fill),
            "ambient" => to(Op::Ambient),
            "turn" => to(Op::Turn),
            "height" => to(Op::Height),
            "colour" | "color" => match (num(0), num(1), num(2)) {
                (Some(r), Some(g), Some(b)) => vec![Op::Colour([r, g, b].map(|c| c.clamp(0.0, 1.0)))],
                _ => vec![],
            },
            _ => vec![],
        };
        if ops.is_empty() {
            println!("test tools: BF_EDITOR_LIGHTING: {word} {args:?}? (open, row, own, night, day, level, sun, fill, ambient, colour, turn, height)");
        }
        ops
    }
}

/// The page's buttons (play_editor_screen.rs `ToolButton`) and the edit each does, two to a row: the
/// sun's, the fill's and the ambient's brightness a step down and up, the sun turned and moved down and
/// up, its colour, and back to the sky menu.
fn buttons() -> Vec<(ToolButton, Op)> {
    let b = |text: &str, op: Op| (ToolButton { text: text.into(), on: false }, op);
    vec![b("Sun -", Op::Sun(Amount::Less)), b("Sun +", Op::Sun(Amount::More)),
         b("Fill -", Op::Fill(Amount::Less)), b("Fill +", Op::Fill(Amount::More)),
         b("Ambient -", Op::Ambient(Amount::Less)), b("Ambient +", Op::Ambient(Amount::More)),
         b("Sun turn -", Op::Turn(Amount::Less)), b("Sun turn +", Op::Turn(Amount::More)),
         b("Sun lower", Op::Height(Amount::Less)), b("Sun higher", Op::Height(Amount::More)),
         b("Sun colour", Op::NextColour), b("Back to the sky", Op::Back)]
}

/// `now` a `step` down or up, or to a value, within `span`. A step goes to the multiple of `by` nearest
/// `now` plus or minus it, so a value between multiples (a level's own) isn't come back to: 0.87 up
/// and down by 0.05 is 0.90 and 0.85. The demo's, as the light tool's steps are.
fn step(now: f32, a: Amount, by: f32, span: (f32, f32)) -> f32 {
    let round = |x: f32| (x / by).round() * by;
    match a {
        Amount::Less => round(now - by).clamp(span.0, span.1),
        Amount::More => round(now + by).clamp(span.0, span.1),
        Amount::To(v) => v.clamp(span.0, span.1),
    }
}

/// The sun's bearing `now` turned a TURN_STEP or to a value, 0-360. A turn goes to a multiple of the
/// step, as `step` does: from 141, Sun turn + gives 180 and Sun turn - then 150.
fn turn(now: f32, a: Amount) -> f32 {
    let round = |x: f32| (x / TURN_STEP).round() * TURN_STEP;
    match a {
        Amount::Less => round(now - TURN_STEP),
        Amount::More => round(now + TURN_STEP),
        Amount::To(v) => v,
    }.rem_euclid(360.0)
}

/// What the edits report through: the clock, whether BF_TOOLS_LOG logs, and the status bar's message
/// (put up after them).
struct Say {
    time: f32,
    log: bool,
    said: Option<String>,
}

impl Say {
    /// A message on the status bar (and the log's line).
    fn say(&mut self, s: String) {
        if self.log {
            println!("t {:.2}: map lighting: {s}", self.time);
        }
        self.said = Some(s);
    }
}

/// The lighting's schedule: after the staying effects' (play_editor_effects.rs `StaysUpdate`, #691,
/// after the lights' and the map files', whose load sets a file's lighting in the frame it's put on its
/// map, `MapLight::load`) and before `PostUpdate`, outside `Update` for the same reason as theirs (a
/// system added there moves the order of unrelated ones: play_editor_select.rs `SelectUpdate`). The
/// screen keeps the page's row and button past `Update` (play_editor_screen.rs
/// `ToolLists::drop_untaken`).
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub struct LightingUpdate;

/// The map lighting's state and system, in `LightingUpdate` each frame of a test session. Added after
/// play_editor_effects.rs's (its schedule is put after that one's).
pub fn plugin(app: &mut App) {
    app.init_schedule(LightingUpdate);
    app.world_mut().resource_mut::<MainScheduleOrder>().insert_after(super::editor_effects::StaysUpdate, LightingUpdate);
    app.init_resource::<MapLight>().add_systems(LightingUpdate, map_lighting.run_if(super::testtools::active));
}

/// What the page reads: the hooks, the mode, the clock, the map's level, its name, the session's count
/// of maps, the game (the level list, the light types, the schemas) and the Vengar view (whether it's
/// on).
#[derive(SystemParam)]
struct Input<'w> {
    script: Res<'w, Script>,
    mode: Res<'w, State<EditorMode>>,
    player: Res<'w, Player>,
    map: Res<'w, MapLevel>,
    current: Res<'w, CurrentMap>,
    session: Res<'w, Session>,
    game: Res<'w, GameData>,
    vengar: Option<Res<'w, super::vengar::VengarView>>,
}

/// What it lights: bevy's directional lights (with what marks the map's), the ambient light, the
/// terrain's layers, the level materials and their light buffers.
#[derive(SystemParam)]
struct Lights<'w, 's> {
    commands: Commands<'w, 's>,
    lights: Query<'w, 's, (Entity, &'static mut DirectionalLight, &'static mut Transform, Option<&'static FloorLight>, Option<&'static Name>,
                           Option<&'static MadeLight>)>,
    ambient: Option<ResMut<'w, AmbientLight>>,
    terrain: Query<'w, 's, (&'static Name, &'static MeshMaterial3d<LevelMaterial>)>,
    materials: ResMut<'w, Assets<LevelMaterial>>,
    buffers: ResMut<'w, Assets<ShaderStorageBuffer>>,
}

/// The map lighting each frame (see the module's notes): the page's row and button and the hooks made
/// into edits and done in turn; a level's lighting read, once in; the map's lights set as its lighting
/// wants them (`set_lights`) and, on a level, its light buffers and terrain (`set_level`, not while the
/// Vengar view is on); and the page's list, pick, note and buttons, while it's open. A map's own
/// lighting is set as it starts (`start_map`).
fn map_lighting(mut ml: ResMut<MapLight>, mut tools: ResMut<Tools>, mut seam: ResMut<ToolLists>, mut status: ResMut<UsePanel>, input: Input,
                mut lights: Lights) {
    let maps = input.session.maps;
    // (`start_map` has started this map already, and a map file's load keeps to it, `MapLight::load`:
    // this is for a count that moved on without them)
    if ml.map != maps {
        ml.start(maps);
    }
    if ml.levels.is_empty() {
        ml.levels = level_list(&input.game.0).into_iter().filter(|e| e.zone != "flat").collect();
    }
    let mut say = Say { time: input.player.sim_time, log: std::env::var("BF_TOOLS_LOG").is_ok(), said: None };
    let edit = *input.mode.get() == EditorMode::Edit;
    let open = edit && tools.panel == Panel::Lighting;
    let level = input.map.0.as_ref();
    let own = own_of(level);
    let vision = input.vengar.as_ref().is_some_and(|v| v.on());
    // the edits: the page's row and button, and the hooks. The page's are taken every frame, as the
    // light tool's are (play_editor_lights.rs), and done while it's open: one the screen had from the
    // frame the page closed isn't kept for its next opening.
    let mut ops: Vec<Op> = vec![];
    let (want, press) = seam.of(Panel::Lighting).take();
    if open {
        ops.extend(want.map(|a| Op::Row(a.row())));
        ops.extend(press.and_then(|b| buttons().into_iter().nth(b)).map(|b| b.1));
    }
    for h in &input.script.now {
        if let Hook::EditorLighting(word, args) = h {
            ops.extend(Op::read(word, args));
        }
    }
    for op in ops {
        if say.log {
            println!("t {:.2}: map lighting: edit {op:?}", say.time);
        }
        match op {
            Op::Open if edit => tools.panel = Panel::Lighting,
            Op::Open => say.say("The map lighting's page is edit mode's (F5)".into()),
            Op::Back => tools.panel = Panel::Sky,
            op => edit_lighting(op, &mut ml, &own, &input.game.0, &mut say),
        }
    }
    // a level's lighting, once read: the map's if it's still the map it was asked on
    let got = ml.reading.as_ref().and_then(|r| super::editor_paint::poll(&r.rx, || Err("the reading stopped".to_string())));
    if let Some(got) = got {
        let r = ml.reading.take().expect("a level being read");
        match got {
            Ok(l) => {
                ml.read.insert(r.zone.clone(), l.clone());
                if r.map == maps {
                    say.say(format!("Map lighting: as {}", r.zone));
                    ml.setting = Some(l);
                }
            }
            Err(e) => {
                eprintln!("map lighting: {}'s lighting not read: {e}", r.zone);
                say.say(format!("Map lighting: {}'s lighting couldn't be read", r.zone));
            }
        }
    }
    // the map's lights, then a level's light buffers and terrain (once the Vengar view is off: its
    // terrain is drawn by copies of the layers meanwhile, play_vengar.rs `vision_terrain`, and its
    // lights are out)
    if ml.setting.is_some() {
        ml.touched = true;
    }
    if ml.touched && set_lights(ml.setting.as_ref(), level, vision, &mut lights) > 0 && say.log {
        let by = match shadow_slot(ml.setting.as_ref(), level) {
            Some(0) => "the sun (slot 0)",
            Some(_) => "the fill (slot 1)",
            None => "no light",
        };
        println!("t {:.2}: map lighting: the characters' shadow now cast by {by}", say.time);
    }
    if !vision && (ml.applied != ml.setting || (ml.setting.is_some() && lights.materials.len() != ml.scanned)) {
        let (buffers, terrain) = match level {
            Some(l) => set_level(&mut ml, l, &own, &mut lights),
            // (the test map has no level's buffers or terrain to look for)
            None => {
                ml.scanned = lights.materials.len();
                (0, 0)
            }
        };
        if say.log {
            let what = ml.setting.as_ref().map_or(from_words(OWN), lighting_words);
            if ml.applied != ml.setting {
                println!("t {:.2}: map lighting: now {what}: {buffers} light buffers, {terrain} terrain layers", say.time);
            } else if buffers > 0 {
                // (a level material made since with the level's pairs: a scenery piece placed)
                println!("t {:.2}: map lighting: {what} put in {buffers} more light buffers", say.time);
            }
        }
        ml.applied = ml.setting.clone();
    }
    // the page
    if edit && tools.panel == Panel::Lighting {
        // (`open` was before the edits: Back to the sky closes it)
        let list = seam.of(Panel::Lighting);
        let zone = input.current.0.as_str();
        let levels = &ml.levels;
        list.rows_of(&format!("lighting {zone}"), PRESET_ROWS + levels.len(), || rows(levels, zone));
        list.pick = pick_of(ml.setting.as_ref(), levels);
        list.show(buttons().into_iter().map(|b| b.0).collect(), note(ml.setting.as_ref().unwrap_or(&own), ml.reading.as_ref().map(|r| r.zone.as_str())));
    }
    if let Some(s) = say.said {
        status.message = Some((s, MESSAGE_TIME));
    }
}

/// Does an edit to the map's lighting (see `Op`) and says what it did. A value changed on the map's
/// own lighting starts from it (`own`), and marks the lighting edited; a level's lighting not read yet
/// is read (`read_level`), once: a second click on the level being read waits for that read. A value
/// changed while a level is read is lost when the level's lighting comes in (`map_lighting`); a row
/// picked meanwhile lets the read go. The members kept from the map's file (`MapLight::kept`) stay
/// whatever is picked.
fn edit_lighting(op: Op, ml: &mut MapLight, own: &MapLighting, game: &Game, say: &mut Say) {
    let set = |ml: &mut MapLight, l: MapLighting, say: &mut Say| {
        say.say(format!("Map lighting: {}", from_words(&l.from)));
        ml.setting = Some(l);
        ml.reading = None;
    };
    let op = match op {
        Op::Row(0) => Op::Own,
        Op::Row(1) => Op::Night,
        Op::Row(2) => Op::Day,
        Op::Row(i) => match ml.levels.get(i - PRESET_ROWS) {
            Some(e) => Op::Level(e.zone.clone()),
            None => {
                say.say(format!("No row {i} in the map lighting's list (it has {})", PRESET_ROWS + ml.levels.len()));
                return;
            }
        },
        op => op,
    };
    match op {
        Op::Own => {
            say.say(format!("Map lighting: {}", from_words(OWN)));
            ml.setting = None;
            ml.reading = None;
        }
        Op::Night => set(ml, night(), say),
        Op::Day => set(ml, day(), say),
        Op::Level(name) => {
            let Some(zone) = find_entry(&ml.levels, &name).map(|i| ml.levels[i].zone.clone()) else {
                say.say(format!("Map lighting: no level \"{name}\" in the level list"));
                return;
            };
            match ml.read.get(&zone).cloned() {
                Some(l) => set(ml, l, say),
                // (already being read: that read's lighting comes in)
                None if ml.reading.as_ref().is_some_and(|r| r.zone == zone) => say.say(format!("Map lighting: as {zone} (still reading its level file...)")),
                None => {
                    say.say(format!("Map lighting: as {zone} (reading its level file...)"));
                    start_read(ml, &zone, game);
                }
            }
        }
        op => {
            let s = ml.setting.get_or_insert_with(|| own.clone());
            let what = match op {
                Op::Sun(a) => {
                    s.sun.brightness = step(s.sun.brightness, a, LIGHT_STEP, BRIGHTNESS);
                    format!("sun x{:.2}", s.sun.brightness)
                }
                Op::Fill(a) => {
                    s.fill.brightness = step(s.fill.brightness, a, LIGHT_STEP, BRIGHTNESS);
                    format!("fill x{:.2}", s.fill.brightness)
                }
                Op::Ambient(a) => {
                    s.ambient.brightness = step(s.ambient.brightness, a, AMBIENT_STEP, BRIGHTNESS);
                    format!("ambient x{:.2}", s.ambient.brightness)
                }
                Op::Turn(a) => {
                    s.sun.toward = toward_of(turn(s.sun.bearing(), a), s.sun.height());
                    format!("sun from {:.0} deg", s.sun.bearing())
                }
                Op::Height(a) => {
                    s.sun.toward = toward_of(s.sun.bearing(), step(s.sun.height(), a, HEIGHT_STEP, HEIGHTS));
                    format!("sun {:.0} deg up", s.sun.height())
                }
                Op::Colour(c) => {
                    s.sun.hue = split(c).0;
                    format!("sun colour {}", colour_name(s.sun.hue).map_or_else(|| hex(s.sun.hue), str::to_string))
                }
                Op::NextColour => {
                    let now = SUN_COLOURS.iter().position(|c| colour_name(s.sun.hue) == Some(c.0));
                    let (name, colour, _) = SUN_COLOURS[now.map_or(0, |i| (i + 1) % SUN_COLOURS.len())];
                    s.sun.hue = split(colour).0;
                    format!("sun colour {name}")
                }
                _ => return,
            };
            s.edited = true;
            say.say(format!("Map lighting: {what}"));
        }
    }
}

/// A colour's hex in the note and the messages ("#80adff"): its 8 bits a channel.
fn hex(c: [f32; 3]) -> String {
    let [r, g, b] = rgb8(c);
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// Starts reading level `zone`'s lighting (`read_level`): on a thread, or in this frame in a run made to
/// repeat (play_determinism.rs `on`, as the ground tool reads its archives: a thread's timing would
/// move the frame it lands in).
fn start_read(ml: &mut MapLight, zone: &str, game: &Game) {
    let (tx, rx) = std::sync::mpsc::channel();
    let schemas = game.schemas.clone();
    let known: HashMap<u32, (i64, bool)> = game.light_types.iter().map(|(&k, &t)| (k, (t, game.light_specular.contains(&k)))).collect();
    let name = zone.to_string();
    let run = move || {
        let _ = tx.send(read_level(&schemas, &data_dir(), &name, &known));
    };
    if super::determinism::on() {
        run();
    } else {
        std::thread::spawn(run);
    }
    ml.reading = Some(LevelRead { zone: zone.to_string(), map: ml.map, rx: Mutex::new(rx) });
}

/// A light's colour as bevy's light takes it (sRGB, x its illuminance of PI: level_scene.rs
/// `console_look`), each channel at least DARKEST.
fn colour_of(c: [f32; 3]) -> [f32; 3] {
    c.map(|x| x.max(DARKEST))
}

/// A directional light's transform shining toward minus `toward` (`spawn_lighting`'s).
fn aimed(toward: Vec3) -> Transform {
    Transform::default().looking_to((-toward).normalize_or(Vec3::NEG_Y), Vec3::Y)
}

/// Which slot's light casts the characters' shadow (0 the sun, 1 the fill; None, neither): with a
/// lighting of the map's own (`setting`), the sun, the key; with its own, the level's choice
/// (`caster_slot`) or the test map's, its key (play.rs `test_floor`). The game's lights cast none
/// (level_scene.rs `shadow_light`): a level that gives the shadow to its brighter fill (m14_c's slot
/// 1, mp6's from 70 degrees below) would keep it on its fill at Night or as another level, its
/// characters' shadows thrown up off the ground.
fn shadow_slot(setting: Option<&MapLighting>, level: Option<&Level>) -> Option<usize> {
    match (setting, level) {
        (None, Some(l)) => caster_slot(&l.pair(false), l.slots(false)),
        _ => Some(0),
    }
}

/// The slot (of `slots`, `Level::slots`) of the light of a level's outdoor pair (`pair`, `Level::pair`)
/// that `spawn_lighting` lets cast the characters' shadow (`shadow_light`); None where it's in neither.
fn caster_slot(pair: &[&LevelLight], slots: [Option<&LevelLight>; 2]) -> Option<usize> {
    let caster = shadow_light(pair).map(|i| pair[i]);
    (0..2).find(|&k| matches!((slots[k], caster), (Some(a), Some(b)) if std::ptr::eq(a, b)))
}

/// The map's lights as its lighting (`setting`; None, its own) wants them: each light of the pair (the
/// test map's key and fill, a level's by its slot, `Level::slots`, or one the lighting made) its colour,
/// its way and whether it casts the characters' shadow (`shadow_slot`), where they aren't already (a
/// light the Vengar view put back at its off as it was is set again); the ambient's colour. While the
/// view is on (`vision`) a light's shadow is left as the view has it (off, the light out) and no light
/// is made (the view would keep it out: it puts back each light as it found it). A level's slot with no
/// light gets one (`MadeLight`), and those go when the map's own comes back, every light as
/// `spawn_lighting` or `test_floor` made it. How many lights' shadows it turned on or off (for the log).
fn set_lights(setting: Option<&MapLighting>, level: Option<&Level>, vision: bool, lights: &mut Lights) -> usize {
    let mut turned = 0;
    let slots = level.map(|l| l.slots(false));
    let named = |k: usize| slots.and_then(|s| s[k]).map(|l| format!("outdoor light h_{:08x}", l.name));
    let names = [named(0), named(1)];
    let shadow = shadow_slot(setting, level);
    let wanted = |k: usize| -> (Color, Transform) {
        match (setting, slots) {
            (Some(s), _) => {
                let [r, g, b] = colour_of(s.slot(k).lit());
                (Color::srgb(r, g, b), aimed(s.slot(k).way()))
            }
            (None, Some(slots)) => {
                let l = slots[k].expect("a level's light in its slot");
                let [r, g, b] = l.lit_color();
                (Color::srgb(r, g, b), Transform::default().looking_to(l.dir.normalize_or(Vec3::NEG_Y), Vec3::Y))
            }
            (None, None) => {
                let (c, from) = if k == 0 { (FLOOR_KEY, FLOOR_KEY_FROM) } else { (FLOOR_FILL, FLOOR_FILL_FROM) };
                (Color::srgb(c[0], c[1], c[2]), Transform::from_translation(from).looking_at(Vec3::ZERO, Vec3::Y))
            }
        }
    };
    let mut found = [false; 2];
    for (e, mut light, mut at, floor, name, made) in lights.lights.iter_mut() {
        let k = match (floor, made, name) {
            (Some(FloorLight::Key), _, _) if level.is_none() => 0,
            (Some(FloorLight::Fill), _, _) if level.is_none() => 1,
            (_, Some(&MadeLight(k)), _) => {
                if setting.is_none() {
                    lights.commands.entity(e).despawn();
                    continue;
                }
                k
            }
            (_, _, Some(n)) if names[0].as_deref() == Some(n.as_str()) && !found[0] => 0,
            (_, _, Some(n)) if names[1].as_deref() == Some(n.as_str()) && !found[1] => 1,
            _ => continue,
        };
        found[k] = true;
        let (colour, place) = wanted(k);
        if light.color != colour {
            light.color = colour;
        }
        if *at != place {
            *at = place;
        }
        if !vision && light.shadows_enabled != (shadow == Some(k)) {
            light.shadows_enabled = shadow == Some(k);
            turned += 1;
        }
    }
    // (a level's slot with no light of its own: one made for it)
    if let (Some(_), Some(_), false) = (setting, level, vision) {
        for k in (0..2).filter(|&k| !found[k]) {
            let (color, place) = wanted(k);
            lights.commands.spawn((DirectionalLight { illuminance: std::f32::consts::PI, color, shadows_enabled: shadow == Some(k), ..default() },
                                   place, MadeLight(k), Name::new(format!("map lighting {}", if k == 0 { "sun" } else { "fill" }))));
        }
    }
    let [r, g, b] = match (setting, level) {
        (Some(s), _) => s.ambient.lit(),
        (None, Some(l)) => l.ambient,
        (None, None) => FLOOR_AMBIENT,
    };
    let colour = Color::srgb(r, g, b);
    if let Some(ambient) = lights.ambient.as_mut().filter(|a| a.color != colour) {
        ambient.color = colour;
    }
    turned
}

/// How much the ground's light changes from the level's own lighting (`own`) to `new`, a factor a
/// channel (gamma terms), within 0 and TERRAIN_MOST: the light each gives a level surface facing up
/// (its ambient + each light's colour x the up component of the way toward it, as vertex program
/// 0x19, 0x3cf840, gives N.L; the game's terrain, vertex program 0x38 at 0x3d8bf8, takes its own
/// ambient, slot 1's light and, through its bump map, slot 0's: level_scene.rs `terrain_bump`), the
/// new over the own. The demo's: the terrain's light is its baked light map alone, which holds the
/// level's own light (level_scene.rs `spawn_level`).
fn terrain_factor(own: &MapLighting, new: &MapLighting) -> [f32; 3] {
    let up = |l: &MapLighting| -> [f32; 3] {
        let face = |p: &PairLight| p.way().y.max(0.0);
        let (a, s, f) = (l.ambient.lit(), l.sun.lit(), l.fill.lit());
        std::array::from_fn(|k| a[k] + s[k] * face(&l.sun) + f[k] * face(&l.fill))
    };
    let (was, now) = (up(own), up(new));
    std::array::from_fn(|k| if was[k] <= 1e-4 { 1.0 } else { (now[k] / was[k]).clamp(0.0, TERRAIN_MOST) })
}

/// A level's light buffers and terrain as the map's lighting wants them (see the module's notes); how
/// many buffers and terrain layers were set. The buffers made from the level's lights (their pairs
/// are `light_buffer`'s: the level's, the test tools' placed scenery's, #185) take the lighting's pair
/// as their outdoor pair, looked for again as level materials come (a new scenery piece's); the
/// terrain's layers drawn by their baked light (unlit) are scaled by `terrain_factor`, and those with a
/// bump map take the sun as its light (`TerrainBump`: toward it, at its colour). With the map's own
/// lighting back, each is put back as it was.
fn set_level(ml: &mut MapLight, level: &Level, own: &MapLighting, lights: &mut Lights) -> (usize, usize) {
    let changed = ml.applied != ml.setting;
    let own_pair: Vec<(Vec3, [f32; 3])> = level.pair(false).iter().map(|l| (-l.dir, l.lit_color())).collect();
    let mut written = 0;
    match ml.setting.clone() {
        Some(s) => {
            // (the buffers with the level's pairs: those made from its lights, before a pair of the
            // lighting's is put in them)
            let mut fresh: Vec<AssetId<ShaderStorageBuffer>> = vec![];
            if changed || lights.materials.len() != ml.scanned {
                ml.scanned = lights.materials.len();
                let header = pairs_of(&light_buffer(level)).map(<[u8]>::to_vec);
                let mut ids: Vec<AssetId<ShaderStorageBuffer>> = vec![];
                for (_, m) in lights.materials.iter() {
                    let id = m.extension.lamps.id();
                    if !ids.contains(&id) {
                        ids.push(id);
                    }
                }
                for id in ids {
                    if !ml.buffers.contains(&id) && header.is_some() && lights.buffers.get(id).and_then(pairs_of) == header.as_deref() {
                        ml.buffers.push(id);
                        fresh.push(id);
                    }
                }
            }
            let pair = [(s.sun.way(), colour_of(s.sun.lit())), (s.fill.way(), colour_of(s.fill.lit()))];
            for id in if changed { ml.buffers.clone() } else { fresh } {
                if let Some(b) = lights.buffers.get_mut(id) {
                    outdoor_pair_into(b, &pair);
                    written += 1;
                }
            }
            if changed {
                // (the terrain's layers, their own looks kept the first time)
                for (name, m) in lights.terrain.iter() {
                    let id = m.0.id();
                    if name.as_str().starts_with("terrain layer ") && !ml.terrain.iter().any(|t| t.0 == id) {
                        if let Some(m) = lights.materials.get(id) {
                            ml.terrain.push((id, m.base.base_color, m.extension.bump));
                        }
                    }
                }
                let f = terrain_factor(own, &s).map(|x| x.powf(2.2));
                for &(id, colour, bump) in &ml.terrain {
                    let Some(m) = lights.materials.get_mut(id) else { continue };
                    if m.base.unlit {
                        let c = colour.to_linear();
                        m.base.base_color = Color::linear_rgba(c.red * f[0], c.green * f[1], c.blue * f[2], c.alpha);
                    }
                    if m.extension.bump_texture.is_some() {
                        m.extension.bump = TerrainBump { key: s.sun.way().extend(bump.key.w), key_colour: Vec3::from(s.sun.lit()).extend(bump.key_colour.w) };
                    }
                }
            }
        }
        None => {
            for &id in &ml.buffers {
                if let Some(b) = lights.buffers.get_mut(id) {
                    outdoor_pair_into(b, &own_pair);
                    written += 1;
                }
            }
            for &(id, colour, bump) in &ml.terrain {
                if let Some(m) = lights.materials.get_mut(id) {
                    m.base.base_color = colour;
                    m.extension.bump = bump;
                }
            }
            ml.buffers.clear();
            ml.scanned = 0;
        }
    }
    let terrain = ml.terrain.len();
    if ml.setting.is_none() {
        ml.terrain.clear();
    }
    // (the materials' bind groups hold the buffers as they were prepared: made again)
    if written > 0 {
        touch_materials(&mut lights.materials);
    }
    (written, terrain)
}

/// The page's rows: this map's own (its level's zone), Night, Day, then the levels under the level
/// list's groups (each "zone  title", as the sky menu lists them), each with the sky's icon.
fn rows(levels: &[Entry], zone: &str) -> Vec<ListRow> {
    let plain = |label: String, keys: &str| ListRow { label, keys: keys.into(), thumb: Thumb::Icon(Icon::Sky), ..default() };
    [plain(format!("This map's own ({zone})"), "own level"), plain("Night".into(), "night moon dark"), plain("Day (the test map's)".into(), "day test flat")]
        .into_iter()
        .chain(levels.iter().map(|e| ListRow { label: format!("{}  {}", e.zone, e.title), category: e.group.to_string(), keys: format!("{} level", e.zone),
                                               thumb: Thumb::Icon(Icon::Sky), ..default() }))
        .collect()
}

/// The row of the lighting the map has (`setting`; None, its own), if it's one of the list's.
fn pick_of(setting: Option<&MapLighting>, levels: &[Entry]) -> Option<usize> {
    match setting.map(|s| s.from.as_str()) {
        None | Some(OWN) => Some(0),
        Some(NIGHT) => Some(1),
        Some(DAY) => Some(2),
        Some(w) => w.strip_prefix(LEVEL).and_then(|z| levels.iter().position(|e| e.zone == z)).map(|i| PRESET_ROWS + i),
    }
}

/// The page's note (`note_lines`, each kept to the panel's width).
fn note(l: &MapLighting, reading: Option<&str>) -> String {
    note_lines(l, reading).map(|s| super::editor_screen::note_line(&s)).join("\n")
}

/// The note's three lines: what the lighting came from, edited or not (`lighting_words`), and a level
/// being read, then the sun (its colour, brightness, where it is and how high), then the fill and the
/// ambient (their colour and brightness).
fn note_lines(l: &MapLighting, reading: Option<&str>) -> [String; 3] {
    let from = match reading {
        Some(z) => format!("Now: {} (reading {z}...)", lighting_words(l)),
        None => format!("Now: {}; the lamps add on top", lighting_words(l)),
    };
    let sun = format!("Sun {} x{:.2}, from {:.0} deg, {:.0} deg up", colour_name(l.sun.hue).map_or_else(|| hex(l.sun.hue), str::to_string),
                      l.sun.brightness, l.sun.bearing(), l.sun.height());
    let rest = format!("Fill {} x{:.2}, ambient {} x{:.2}", hex(l.fill.hue), l.fill.brightness, hex(l.ambient.hue), l.ambient.brightness);
    [from, sun, rest]
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A map file's lighting with every member set, numbers that don't round-trip through f64 text
    /// written short, and a member this demo doesn't read (#705's): play_editor_maps.rs's map file takes
    /// it as its `lighting`.
    pub(crate) fn sample() -> FileLighting {
        FileLighting {
            setting: Some(MapLighting {
                from: format!("{LEVEL}sdm_e34"),
                sun: PairLight { hue: [0.830_085, 0.925_101, 1.0], brightness: 0.1 + 0.2, toward: Vec3::new(-0.33, 0.7, 1.0 / 3.0) },
                fill: PairLight { hue: [1.0 / 3.0, 0.5, 1.0], brightness: 0.0, toward: Vec3::new(0.0, -1.0, 1e-7) },
                ambient: Ambient { hue: [1.0, 0.928_571_4, 0.857_142_9], brightness: 0.054_902 },
                edited: true,
            }),
            kept: vec![("indoor".into(), Value::object(vec![("note", Value::text("#705's")), ("brightness", Value::f32(0.25))]))],
        }
    }

    /// A lighting written as a map file's member and read back is the same, to the bit, its unknown
    /// member kept after its own; the map's own with a kept member alone is written as `from` and that
    /// member and read back as its own; a member missing, a brightness past 1 (but a hair past it, read
    /// as 1), a colour past 1, a way of no length or an `edited` that isn't a true or false is refused,
    /// saying what; a missing `from` is the map's own, a missing `edited` false.
    #[test]
    fn a_lighting_round_trips_and_bad_ones_are_refused() {
        let round = |l: &FileLighting| {
            let text = bf_viewer::json::write(&lighting_json(l));
            let back = read_lighting(&bf_viewer::json::parse(&text).expect("json")).expect("read back");
            assert_eq!(&back, l);
            assert_eq!(bf_viewer::json::write(&lighting_json(&back)), text);
            text
        };
        round(&sample());
        round(&FileLighting { setting: Some(MapLighting { edited: false, ..sample().setting.expect("set") }), kept: vec![] });
        let text = round(&FileLighting { setting: None, ..sample() });
        assert!(!text.contains("sun") && text.contains("own") && text.contains("indoor"), "{text}");
        let read = |s: &str| read_lighting(&bf_viewer::json::parse(s).expect("json"));
        let pair = r#"{ "colour": [1, 1, 1], "brightness": 0.5, "toward": [0, 1, 0] }"#;
        let ambient = r#"{ "colour": [1, 1, 1], "brightness": 0.1 }"#;
        let whole = |sun: &str, fill: &str, ambient: &str| format!(r#"{{ "sun": {sun}, "fill": {fill}, "ambient": {ambient} }}"#);
        let good = read(&whole(pair, pair, ambient)).expect("good").setting.expect("set");
        assert!(good.from == OWN && !good.edited);
        assert!(read(&format!(r#"{{ "sun": {pair}, "ambient": {ambient} }}"#)).unwrap_err().contains("fill"));
        assert!(read(r#"{ "from": "night", "x": 1 }"#).unwrap_err().contains("ambient"));
        assert!(read(&whole(&pair.replace("0.5", "1.5"), pair, ambient)).unwrap_err().contains("sun's brightness 1.5"));
        assert!(read(&whole(&pair.replace("0.5", "1.001"), pair, ambient)).unwrap_err().contains("sun's brightness 1.001"));
        assert_eq!(read(&whole(&pair.replace("0.5", "1.0000082"), pair, ambient)).expect("a hair over").setting.expect("set").sun.brightness, 1.0);
        assert!(read(&whole(pair, &pair.replace("[1, 1, 1]", "[1, 2, 1]"), ambient)).unwrap_err().contains("fill's colour"));
        assert!(read(&whole(pair, &pair.replace("[0, 1, 0]", "[0, 0, 0]"), ambient)).unwrap_err().contains("no way"));
        assert!(read(&whole(pair, pair, &ambient.replace("0.1", "-0.1"))).unwrap_err().contains("ambient's brightness"));
        let edited = whole(pair, pair, ambient);
        let edited = format!("{}, \"edited\": 1 }}", edited.trim_end().trim_end_matches('}'));
        assert!(read(&edited).unwrap_err().contains("edited"), "{edited}");
        assert!(read("[1, 2]").is_err());
    }

    /// A level light a hair brighter than 1 (mp7's key h_e7c392fd: white at a strength of 1.0000082) is
    /// taken at 1, so a lighting started from mp7's own (Ambient -) is saved and loaded back as it was
    /// (#704's review: its load refused the 1.0000082 it had written).
    #[test]
    fn a_level_light_over_1_is_held_to_1() {
        let key = LevelLight { kind: 0, name: 0xe7c3_92fd, color: [1.0; 3], dir: -Vec3::new(0.1, 0.7, 0.2).normalize(), strength: 1.000_008_2,
                               indoor: false, outdoor: true, specular: true };
        assert!(key.lit_color()[0] > 1.0);
        let mut l = from_lights(&[key], [1.000_01, 0.5, 0.5], "level:mp7".into());
        assert_eq!((l.sun.brightness, l.sun.hue, l.ambient.brightness), (1.0, [1.0; 3], 1.0));
        l.ambient.brightness = step(l.ambient.brightness, Amount::Less, AMBIENT_STEP, BRIGHTNESS);
        let f = FileLighting { setting: Some(l), kept: vec![] };
        let back = read_lighting(&bf_viewer::json::parse(&bf_viewer::json::write(&lighting_json(&f))).expect("json")).expect("read back");
        assert_eq!(back, f);
    }

    /// The presets: Day is the test map's own lighting (its key and fill shine from where test_floor
    /// puts them, at their colours); Night is the levels' moon at its share, m14_a's tunnel fill and
    /// e34's ambient; a level's lighting puts its enable-specular light in the sun's slot whichever the
    /// file lists first, an empty slot black.
    #[test]
    fn the_presets() {
        let d = day();
        assert!(d.sun.lit().iter().zip(FLOOR_KEY).all(|(a, b)| (a - b).abs() < 1e-6), "{:?}", d.sun.lit());
        assert!((d.sun.way() - FLOOR_KEY_FROM.normalize()).length() < 1e-6);
        assert!(d.fill.lit().iter().zip(FLOOR_FILL).all(|(a, b)| (a - b).abs() < 1e-6));
        assert!(d.ambient.lit().iter().zip(FLOOR_AMBIENT).all(|(a, b)| (a - b).abs() < 1e-6));
        let n = night();
        assert!((n.sun.brightness - NIGHT_SUN.0[2] * NIGHT_SHARE).abs() < 1e-6 && n.sun.hue[2] == 1.0);
        assert!((n.ambient.brightness - NIGHT_AMBIENT[0]).abs() < 1e-6);
        let light = |name: u32, color: [f32; 3], to: Vec3, specular: bool| LevelLight {
            kind: 0, name, color, dir: -to.normalize(), strength: 0.5, indoor: false, outdoor: true, specular,
        };
        let fill = light(1, [0.2, 0.4, 0.4], Vec3::new(1.0, 1.0, 0.0), false);
        let key = light(2, [1.0, 0.8, 0.6], Vec3::Y, true);
        let l = from_lights(&[fill, key], [0.1, 0.1, 0.2], "level:x".into());
        assert_eq!(l.sun.hue, [1.0, 0.8, 0.6]);
        assert!((l.sun.brightness - 0.5).abs() < 1e-6 && (l.sun.way() - Vec3::Y).length() < 1e-6);
        assert!((l.fill.brightness - 0.2).abs() < 1e-6 && (l.fill.hue[0] - 0.5).abs() < 1e-6);
        assert!((l.ambient.brightness - 0.2).abs() < 1e-6 && (l.ambient.hue[0] - 0.5).abs() < 1e-6);
        let alone = from_lights(&[key], [0.0; 3], "level:y".into());
        assert_eq!(alone.fill.brightness, 0.0);
        assert_eq!(alone.ambient.lit(), [0.0; 3]);
    }

    /// The steps: a brightness by its step within 0-1, the sun turned round (past 360 back to 0) and
    /// raised within HEIGHTS, the way kept to its length; the colour button steps through the palette,
    /// from white after a colour that isn't one of it.
    #[test]
    fn the_steps() {
        assert!((step(0.24, Amount::More, LIGHT_STEP, BRIGHTNESS) - 0.3).abs() < 1e-6);
        assert_eq!(step(0.02, Amount::Less, LIGHT_STEP, BRIGHTNESS), 0.0);
        assert_eq!(step(0.99, Amount::More, LIGHT_STEP, BRIGHTNESS), 1.0);
        assert_eq!(step(0.3, Amount::To(7.0), AMBIENT_STEP, BRIGHTNESS), 1.0);
        assert_eq!(turn(340.0, Amount::More), 0.0);
        assert_eq!(turn(10.0, Amount::Less), 330.0);
        assert_eq!(turn(0.0, Amount::To(-90.0)), 270.0);
        assert_eq!(step(80.0, Amount::More, HEIGHT_STEP, HEIGHTS), HEIGHTS.1);
        let p = PairLight { toward: toward_of(120.0, 40.0), ..PairLight::none() };
        assert!((p.bearing() - 120.0).abs() < 1e-3 && (p.height() - 40.0).abs() < 1e-3);
        assert!((toward_of(33.0, -20.0).length() - 1.0).abs() < 1e-6);
        let mut ml = MapLight::default();
        let mut say = Say { time: 0.0, log: false, said: None };
        let own = own_of(None);
        let game = Game::empty(SchemaSet::default());
        edit_lighting(Op::NextColour, &mut ml, &own, &game, &mut say);
        assert_eq!(colour_name(ml.setting.as_ref().expect("set").sun.hue), Some(SUN_COLOURS[0].0));
        edit_lighting(Op::NextColour, &mut ml, &own, &game, &mut say);
        assert_eq!(colour_name(ml.setting.as_ref().expect("set").sun.hue), Some(SUN_COLOURS[1].0));
        assert_eq!(ml.setting.as_ref().expect("set").from, OWN);
        // (a value changed: the note says the map's own is edited; a row picked again isn't)
        assert!(ml.setting.as_ref().expect("set").edited);
        assert_eq!(note_lines(ml.setting.as_ref().expect("set"), None)[0], "Now: this map's own, edited; the lamps add on top");
        edit_lighting(Op::Row(1), &mut ml, &own, &game, &mut say);
        assert_eq!(ml.setting, Some(night()));
        assert_eq!(note_lines(&night(), None)[0], "Now: Night; the lamps add on top");
        edit_lighting(Op::Row(0), &mut ml, &own, &game, &mut say);
        assert_eq!(ml.setting, None);
        assert_eq!(say.said.as_deref(), Some("Map lighting: this map's own"));
        // (each step to a multiple of itself: a level's own value isn't come back to)
        assert_eq!(turn(turn(141.0, Amount::More), Amount::Less), 150.0);
        assert!((step(step(0.87, Amount::More, LIGHT_STEP, BRIGHTNESS), Amount::Less, LIGHT_STEP, BRIGHTNESS) - 0.85).abs() < 1e-6);
    }

    /// The members a map file's `lighting` has that this demo doesn't read (#705's) stay whatever row is
    /// picked or value changed, the map's own too (written then as `from` and those members); a new map
    /// has none, and a map's are no other map's.
    #[test]
    fn kept_members_stay_whatever_is_picked() {
        let mut ml = MapLight::default();
        ml.load(Some(sample()), 0);
        let own = own_of(None);
        let game = Game::empty(SchemaSet::default());
        let mut say = Say { time: 0.0, log: false, said: None };
        for op in [Op::Night, Op::Day, Op::Row(1), Op::Sun(Amount::More), Op::Row(0), Op::Ambient(Amount::Less), Op::Own] {
            edit_lighting(op.clone(), &mut ml, &own, &game, &mut say);
            assert_eq!(ml.file(0).expect("written").kept, sample().kept, "{op:?}");
        }
        assert_eq!(ml.file(0), Some(FileLighting { setting: None, kept: sample().kept }));
        assert_eq!(ml.file(1), None);
        ml.load(None, 1);
        assert_eq!(ml.file(1), None);
    }

    /// #704's third review: a new session (the main menu's EDITOR) counts its maps from 1 again, so its
    /// first map has the last session's number. Started as it starts (`start_map`), it's at its own
    /// lighting whatever that map had (Night set, a member kept, the buffers set, a level being read),
    /// and a map file's lighting loaded on it after is kept.
    #[test]
    fn each_map_starts_at_its_own_lighting() {
        let mut ml = MapLight::default();
        start_map(&mut ml, 1);
        let own = own_of(None);
        let game = Game::empty(SchemaSet::default());
        let mut say = Say { time: 0.0, log: false, said: None };
        edit_lighting(Op::Night, &mut ml, &own, &game, &mut say);
        ml.kept = sample().kept;
        (ml.touched, ml.applied, ml.scanned) = (true, ml.setting.clone(), 3);
        let (_tx, rx) = std::sync::mpsc::channel();
        ml.reading = Some(LevelRead { zone: "m14_a".into(), map: 1, rx: Mutex::new(rx) });
        assert!(ml.file(1).is_some_and(|f| f.setting.is_some_and(|s| s.from == NIGHT)));
        // the next session's first map
        start_map(&mut ml, 1);
        assert_eq!(ml.file(1), None);
        assert!(ml.setting.is_none() && ml.kept.is_empty() && !ml.touched && ml.applied.is_none() && ml.scanned == 0 && ml.reading.is_none());
        // LOAD LEVEL's file, loaded on it in the same frame (after the start)
        ml.load(Some(sample()), 1);
        assert_eq!(ml.file(1), Some(sample()));
    }

    /// The characters' shadow: a level that gives it to its brighter light gives it to its fill where
    /// that's the brighter (m14_c: its slot 0 a dim blue, its slot 1 a violet), to its key otherwise,
    /// to neither without an outdoor pair (mp2); a lighting of the map's own gives it to the sun, as the
    /// test map's own does (its key).
    #[test]
    fn the_shadow_goes_to_the_sun() {
        let light = |name: u32, color: [f32; 3], to: Vec3, specular: bool| LevelLight {
            kind: 0, name, color, dir: -to.normalize(), strength: 1.0, indoor: false, outdoor: true, specular,
        };
        let m14_c = [light(1, [0.075, 0.086, 0.329], Vec3::new(0.3, 0.6, 0.2), true), light(2, [0.784, 0.502, 0.875], Vec3::new(-0.2, 0.35, 0.5), false)];
        let pair: Vec<&LevelLight> = m14_c.iter().take(2).collect();
        let slots = file_slots(&m14_c, false);
        assert_eq!(slots.map(|l| l.map(|l| l.name)), [Some(1), Some(2)]);
        assert_eq!(caster_slot(&pair, slots), Some(1));
        let usual = [light(1, [0.2; 3], Vec3::X, false), light(2, [0.9; 3], Vec3::Y, true)];
        let pair: Vec<&LevelLight> = usual.iter().take(2).collect();
        assert_eq!(caster_slot(&pair, file_slots(&usual, false)), Some(0));
        assert_eq!(caster_slot(&[], [None, None]), None);
        assert_eq!(shadow_slot(Some(&night()), None), Some(0));
        assert_eq!(shadow_slot(None, None), Some(0));
    }

    /// The terrain's factor: 1 for the level's own lighting, under 1 a channel for a darker one, held
    /// to TERRAIN_MOST for a much brighter one, and a light from below changes nothing.
    #[test]
    fn the_terrain_factor() {
        let own = day();
        assert!(terrain_factor(&own, &own).iter().all(|&f| (f - 1.0).abs() < 1e-6));
        assert!(terrain_factor(&own, &night()).iter().all(|&f| f < 0.5));
        let dim = MapLighting { ambient: Ambient { hue: [1.0; 3], brightness: 0.1 }, sun: PairLight::none(), fill: PairLight::none(), ..own.clone() };
        let bright = MapLighting { ambient: Ambient { hue: [1.0; 3], brightness: 1.0 }, ..own.clone() };
        assert!(terrain_factor(&dim, &bright).iter().all(|&f| f == TERRAIN_MOST));
        let under = MapLighting { fill: PairLight { toward: -Vec3::Y, ..own.fill }, ..own.clone() };
        let from_below = MapLighting { fill: PairLight { brightness: 1.0, ..under.fill }, ..under.clone() };
        assert_eq!(terrain_factor(&under, &from_below), [1.0; 3]);
    }

    /// The hooks' words read as their edits; a word or a value it doesn't read gives none.
    #[test]
    fn the_hooks_words() {
        let words = |w: &str, a: &[&str]| Op::read(w, &a.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(words("night", &[]), vec![Op::Night]);
        assert_eq!(words("row", &["4"]), vec![Op::Row(4)]);
        assert_eq!(words("level", &["m14_a"]), vec![Op::Level("m14_a".into())]);
        assert_eq!(words("sun", &["0.3"]), vec![Op::Sun(Amount::To(0.3))]);
        assert_eq!(words("turn", &["-45"]), vec![Op::Turn(Amount::To(-45.0))]);
        assert_eq!(words("colour", &["2", "0.5", "0"]), vec![Op::Colour([1.0, 0.5, 0.0])]);
        assert!(words("sun", &["bright"]).is_empty() && words("level", &[]).is_empty() && words("glow", &["1"]).is_empty());
    }

    /// The note's lines at their longest (a level's lighting, edited, while another is read, a colour by
    /// its hex, a turn of three figures from below) keep to the panel's width, so its three lines stay
    /// three; the buttons fit the screen's room for them.
    #[test]
    fn the_note_and_the_buttons_fit() {
        let l = MapLighting { from: format!("{LEVEL}sdm_e40"), sun: PairLight { hue: [0.123, 0.456, 1.0], brightness: 0.95, toward: toward_of(275.0, -85.0) },
                              ..sample().setting.expect("set") };
        assert!(l.edited);
        let named = MapLighting { sun: PairLight { hue: split(SUN_COLOURS[3].1).0, ..l.sun }, ..l.clone() };
        let own = MapLighting { from: OWN.into(), ..l.clone() };
        let lines = [note_lines(&l, Some("sdm_m07")), note_lines(&l, None), note_lines(&named, None), note_lines(&own, Some("tutorial")),
                     note_lines(&own, None)];
        for line in lines.iter().flatten() {
            assert_eq!(&super::super::editor_screen::note_line(line), line);
        }
        // (the panel's note has three lines and room for 13 buttons, two to a row: play_editor_screen.rs
        // NOTE_LINES, MAX_BUTTONS)
        assert_eq!(note(&l, None).lines().count(), 3);
        assert!(buttons().len() <= 13 && buttons().len() % 2 == 0);
    }
}
