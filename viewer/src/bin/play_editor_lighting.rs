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
//!    down then 150). A level's lighting is read once and kept for the run, one read a level at a time
//!    (a second click on the level being read waits for that read, and so does the indoor light asking
//!    for it, #705: each light takes its own of it, `take_reads`); a value changed while a level is read
//!    is lost when the level's lighting comes in (a row or another level picked meanwhile lets that
//!    light's wait go, and the next map every one).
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
//!  - **The indoor light** (#705, its page `Indoor light...`, `MapLight::indoor`): the pair the indoor
//!    surfaces take in its place (a level's surfaces its level lights from inside, a placed piece's
//!    so, and the selection's Indoor pieces: play_editor_indoor.rs), a key (slot 0), a fill and an
//!    ambient set as the outdoor ones are. Its rows: this map's own (a level's indoor pair, `file_slots`
//!    with its indoor lights, and its object ambient; the test map has none, so its own is its outdoor
//!    light: an indoor surface there is lit as an outdoor one), Dark (`dark`: no pair, Night's ambient)
//!    and each level's indoor pair with its object ambient (`read_level`). On a level it goes in its
//!    light buffers as their indoor pair and indoor ambient (level_scene.rs `indoor_pair_into`, in
//!    `set_level`), on the test map in its placed scenery's (play_editor_indoor.rs `flat_lights`). The
//!    ambient is the demo's: the game's indoor and outdoor surfaces share the view's (c14, 0xda19b), so
//!    a level row's is its object ambient, and with the map's own the indoor surfaces take the map's.
//!  - **What it leaves**: the lava's key colour (BF_LavaMaterial's v0, taken
//!    as the level loads), the sky (the sky tool's) and the fog (#699). A level with no directional
//!    light at all (none of the level list's) keeps the made-up sun `spawn_lighting` gives it.
//!  - **Saved** with the map (play_editor_maps.rs, a member of its own, `lighting`, where the map has a
//!    lighting of its own: `FileLighting`, `lighting_json`, `read_lighting`); a file without one, an
//!    older demo's, lights the map as its own; its indoor light is its member `indoor` (#705: `from`,
//!    `key`, `fill`, `ambient`, `edited`), and a member this demo doesn't know is kept and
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
//! is). `indoor,<word>[,<values>]` does the same to the indoor light (#705: `row`, `own`, `dark`,
//! `level`, `key` or `sun`, `fill`, `ambient`, `colour`, `turn`, `height`); `indoor` alone shows the
//! indoor light's page and `outdoor` the outdoor one's. In edit mode and in play. BF_TOOLS_LOG prints
//! each edit and what it changed.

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
use bf_viewer::level_scene::{indoor_pair_into, light_buffer, outdoor_pair_into, pairs_of, shadow_light, touch_materials, LevelMaterial, TerrainBump};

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
/// Night's fill: m14_a's h_03a7075e, the key of its indoor pair (the light its tunnels take, from
/// below: decompiled/xml/m14_a/levels-m14_a.xml), borrowed for the fill's slot. Its key by `file_slots`:
/// both of m14_a's indoor lights are enable-specular, so the file's second, this one, takes slot 0; the
/// indoor page's `Key` row is it on m14_a (#705).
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

/// The words a lighting's `from` is (a map file's too): this map's own, the presets (#705's Dark an
/// indoor light's), a level's (LEVEL and its zone), and the test map's own indoor light, its outdoor
/// one (`own_indoor_of`, #705).
const OWN: &str = "own";
const NIGHT: &str = "night";
const DAY: &str = "day";
const DARK: &str = "dark";
const LEVEL: &str = "level:";
const OUTDOORS: &str = "outdoors";
/// The list's rows before the levels': this map's own, Night, Day; for the indoor light (#705), this
/// map's own and Dark.
const PRESET_ROWS: usize = 3;
const INDOOR_PRESET_ROWS: usize = 2;
/// The members of a map file's `lighting` this demo reads (`read_lighting`; #705's `indoor`); any other
/// is kept.
const MEMBERS: [&str; 6] = ["from", "sun", "fill", "ambient", "edited", "indoor"];
/// The buttons that show the page's other light (#705): the outdoor page's and the indoor page's. The
/// demo's.
const INDOOR_BUTTON: &str = "Indoor light...";
const OUTDOOR_BUTTON: &str = "Outdoor light...";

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
/// own (None: its own), its indoor light where it has one (#705; None: its own) and the members of it
/// this demo doesn't read, kept for its save whatever the map's lighting is (`MapLight::kept`).
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct FileLighting {
    pub(super) setting: Option<MapLighting>,
    pub(super) indoor: Option<MapLighting>,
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

/// The indoor light's Dark preset (#705, the demo's): no pair, so the indoor surfaces take Night's
/// ambient (NIGHT_AMBIENT, e34's) and the lamps alone: a tunnel the light tool's lanterns light.
fn dark() -> MapLighting {
    MapLighting { from: DARK.into(), sun: PairLight::none(), fill: PairLight::none(), ambient: Ambient::of(NIGHT_AMBIENT), edited: false }
}

/// A level's lighting from its directional lights (in its file's order) and its object ambient: its
/// outdoor pair's slot 0 the sun, slot 1 the fill (`file_slots`, FUN_000dcc10's rule; an empty slot
/// black), each at its colour x its strength toward minus its `dir` (`PairLight::of`: held to
/// BRIGHTNESS).
fn from_lights(lights: &[LevelLight], ambient: [f32; 3], from: String) -> MapLighting {
    pair_lighting(lights, ambient, from, false)
}

/// A level's lighting by its outdoor pair (`from_lights`) or by its indoor pair (`indoor`, #705: the
/// lights of the types flagged h_e02aba1c, slot 0 its key, as FUN_000dcc10 fills the slots of either),
/// with its object ambient (the game's indoor surfaces take the same, 0xda19b).
fn pair_lighting(lights: &[LevelLight], ambient: [f32; 3], from: String, indoor: bool) -> MapLighting {
    let [sun, fill] = file_slots(lights, indoor);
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

/// The map's own indoor light as a setting (#705): its level's indoor pair (`pair_lighting`) and the
/// ambient the view has now (`outdoor`: the map's lighting now, its own or a row's), as its indoor
/// surfaces are drawn while the indoor light is the map's own (the level's light buffers hold no
/// indoor ambient then, `set_level`: the game's indoor and outdoor surfaces share the view's one
/// ambient, c14), so the page's note says what is drawn and a value changed starts from it (#705's
/// review: it showed the level's object ambient, which the view has only while the map's lighting is
/// its own). The test map, which has no indoor pair, lights its indoor surfaces as its outdoor ones, so
/// its own is its lighting now (`OUTDOORS`).
fn own_indoor_of(level: Option<&Level>, outdoor: &MapLighting) -> MapLighting {
    match level {
        Some(l) => MapLighting { ambient: outdoor.ambient, ..pair_lighting(&l.lights, l.ambient, OWN.into(), true) },
        None => MapLighting { from: OUTDOORS.into(), edited: false, ..outdoor.clone() },
    }
}

/// What a lighting's `from` reads as in the note and the messages.
fn from_words(from: &str) -> String {
    match from {
        OWN => "this map's own".into(),
        NIGHT => "Night".into(),
        DAY => "Day".into(),
        DARK => "Dark".into(),
        OUTDOORS => "its outdoor light".into(),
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
/// where it has no lighting of its own), then its lighting's members (`setting_members`: its sun
/// first), then its indoor light where it has one (#705: `indoor`, its `from` and its members, its key
/// first), then the members kept, as they were.
pub(super) fn lighting_json(f: &FileLighting) -> Value {
    let from = f.setting.as_ref().map_or(OWN, |l| l.from.as_str());
    let mut members = vec![("from".to_string(), Value::text(from.to_string()))];
    if let Some(l) = &f.setting {
        members.extend(setting_members(l, "sun"));
    }
    if let Some(l) = &f.indoor {
        let mut m = vec![("from".to_string(), Value::text(l.from.clone()))];
        m.extend(setting_members(l, "key"));
        members.push(("indoor".into(), Value::Object(m)));
    }
    members.extend(f.kept.iter().cloned());
    Value::Object(members)
}

/// A lighting's members as a map file writes them: its slot 0's light (`first`: the sun, or an indoor
/// light's key) and its fill (each `colour`: the hue, `brightness`, `toward`), its ambient (`colour`,
/// `brightness`) and `edited` where it was.
fn setting_members(l: &MapLighting, first: &str) -> Vec<(String, Value)> {
    let colour = |c: [f32; 3]| Value::Array(c.iter().map(|&x| Value::f32(x)).collect());
    let pair = |p: &PairLight| Value::object(vec![("colour", colour(p.hue)), ("brightness", Value::f32(p.brightness)),
                                                  ("toward", Value::Array(p.toward.to_array().iter().map(|&x| Value::f32(x)).collect()))]);
    let mut members = vec![(first.to_string(), pair(&l.sun)), ("fill".into(), pair(&l.fill)),
                           ("ambient".into(), Value::object(vec![("colour", colour(l.ambient.hue)), ("brightness", Value::f32(l.ambient.brightness))]))];
    if l.edited {
        members.push(("edited".into(), Value::Bool(true)));
    }
    members
}

/// A map file's `lighting` read back (play_editor_maps.rs `MapFile::from_json`), or why it isn't one
/// the page could have set (`read_setting`; its indoor light's, #705, said as such); members it
/// doesn't know are kept.
pub(super) fn read_lighting(v: &Value) -> Result<FileLighting, String> {
    let members = v.members().ok_or("it isn't an object")?;
    let kept = members.iter().filter(|(k, _)| !MEMBERS.contains(&k.as_str())).cloned().collect();
    let setting = read_setting(v, "sun")?;
    let indoor = match v.get("indoor") {
        None | Some(Value::Null) => None,
        Some(i) if i.members().is_none() => return Err("its indoor light isn't an object".into()),
        Some(i) => read_setting(i, "key").map_err(|w| format!("its indoor light: {w}"))?,
    };
    Ok(FileLighting { setting, indoor, kept })
}

/// A lighting read from its members (`setting_members`, slot 0's light named `first`), or why it isn't
/// one the page could have set: each colour three numbers from 0 to 1, each brightness within
/// BRIGHTNESS (or past its most by no more than READ_SLACK, read as the most), each way three numbers
/// not all 0. A missing `from` reads as the map's own, and the map's own with none of its lights and no
/// ambient is None, the map's own (a file that keeps members alone); `edited`, a true or false, is false
/// where it's missing.
fn read_setting(v: &Value, first: &str) -> Result<Option<MapLighting>, String> {
    let from = match v.get("from") {
        None | Some(Value::Null) => OWN.to_string(),
        Some(f) => f.as_str().ok_or("its from isn't a text")?.to_string(),
    };
    let has = |key: &str| v.get(key).is_some_and(|x| !x.is_null());
    if from == OWN && !has(first) && !has("fill") && !has("ambient") {
        return Ok(None);
    }
    let ambient = want(v, "ambient")?;
    let ambient = Ambient { hue: colour_at(ambient, "ambient")?, brightness: brightness_at(ambient, "ambient")? };
    let edited = match v.get("edited") {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(_) => return Err("its edited isn't a true or false".into()),
    };
    Ok(Some(MapLighting { from, sun: pair_at(v, first)?, fill: pair_at(v, "fill")?, ambient, edited }))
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
/// counts, a point light's too: a type `known` doesn't have might be a directional one. With it, its
/// indoor light (#705: its indoor pair and the same object ambient, `pair_lighting`).
fn read_level(schemas: &SchemaSet, dir: &Path, zone: &str, known: &HashMap<u32, (i64, bool)>) -> Result<(MapLighting, MapLighting), String> {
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
    let from = format!("{LEVEL}{zone}");
    Ok((from_lights(&lights, ambient, from.clone()), pair_lighting(&lights, ambient, from, true)))
}

/// A level's lighting being read (`read_level`, on a thread; in a run made to repeat in the frame it's
/// asked, play_determinism.rs): its zone, the map it was asked on, the lights waiting for it (the map's
/// lighting, `outdoor`, and its indoor light, `indoor`, #705: one read of a level gives both, each its
/// own light of it), and the answer.
struct LevelRead {
    zone: String,
    map: usize,
    outdoor: bool,
    indoor: bool,
    rx: Mutex<Receiver<Result<(MapLighting, MapLighting), String>>>,
}

impl LevelRead {
    /// Whether the indoor light (`indoor`) or the map's lighting waits for this read.
    fn wants(&self, indoor: bool) -> bool {
        if indoor { self.indoor } else { self.outdoor }
    }

    /// The indoor light (`indoor`) or the map's lighting waits for this read (`on`), or no longer.
    fn want(&mut self, indoor: bool, on: bool) {
        if indoor {
            self.indoor = on;
        } else {
            self.outdoor = on;
        }
    }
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

/// The map lighting's state: the map it's for (`Session::maps`), its lighting there (None: its own) and
/// its indoor light (#705; None: its own), the members of its map file's `lighting` this demo doesn't
/// read (kept whatever row is picked, and written back), whether the map's lights were ever set on it
/// (`touched`: it keeps them as wanted from then on), the lighting and the indoor light the light
/// buffers and the terrain were last set to (`applied`, `applied_indoor`), the light buffers that hold
/// the map's level's pairs (by their id) and how many level materials there were when they were last
/// looked for, the terrain layers' materials with their own colour and bump light, the levels' lighting
/// being read (one a level, each for the lights waiting for it: `LevelRead`; `start_map` starts them
/// anew with each map); the page's light (`indoor_page`: the
/// indoor light's, #705); and the run's, kept from map to map and from one session to the next (a
/// level's data doesn't change): the level list's levels (but the test map) and each level's lighting
/// and indoor light once read.
#[derive(Resource, Default)]
pub(super) struct MapLight {
    map: usize,
    setting: Option<MapLighting>,
    indoor: Option<MapLighting>,
    kept: Vec<(String, Value)>,
    touched: bool,
    applied: Option<MapLighting>,
    applied_indoor: Option<MapLighting>,
    buffers: Vec<AssetId<ShaderStorageBuffer>>,
    scanned: usize,
    terrain: Vec<(AssetId<LevelMaterial>, Color, TerrainBump)>,
    reading: Vec<LevelRead>,
    indoor_page: bool,
    levels: Vec<Entry>,
    read: HashMap<String, (MapLighting, MapLighting)>,
}

impl MapLight {
    /// What a save of map `maps` writes as its `lighting` (play_editor_maps.rs `gather`): its lighting
    /// and its indoor light where it has one of its own, and the members kept; None where it has none
    /// (its own lighting and nothing kept: no member).
    pub(super) fn file(&self, maps: usize) -> Option<FileLighting> {
        let f = FileLighting { setting: self.setting.clone(), indoor: self.indoor.clone(), kept: self.kept.clone() };
        (self.map == maps && f != FileLighting::default()).then_some(f)
    }

    /// A map file's lighting, set on map `maps` (play_editor_maps.rs `load_start`, on the map its file
    /// loaded): None (an older file's) leaves the map its own. A level being read is let go.
    pub(super) fn load(&mut self, lighting: Option<FileLighting>, maps: usize) {
        if self.map != maps {
            self.start(maps);
        }
        let f = lighting.unwrap_or_default();
        (self.setting, self.indoor, self.kept) = (f.setting, f.indoor, f.kept);
        self.reading.clear();
    }

    /// The indoor light (`indoor`) or the map's lighting waits for no level's read (a row picked for it,
    /// or another level asked): a read no light waits for any more is let go.
    fn stop_waiting(&mut self, indoor: bool) {
        for r in &mut self.reading {
            r.want(indoor, false);
        }
        self.reading.retain(|r| r.outdoor || r.indoor);
    }

    /// The indoor light (`indoor`) or the map's lighting waits for level `zone`'s lighting, not read yet:
    /// for the read of it under way if there is one (true: this light asked for it before, a second
    /// click on its row, or the other light did), and no longer for another level's; false where it
    /// needs a read of its own (`start_read`). The zone's own read keeps this light's wait while the
    /// others' are let go: let go first, a second ask dropped the read it waited for and started
    /// another (#705's review).
    fn wait_for(&mut self, zone: &str, indoor: bool) -> bool {
        for r in self.reading.iter_mut().filter(|r| r.zone != zone) {
            r.want(indoor, false);
        }
        self.reading.retain(|r| r.outdoor || r.indoor);
        match self.reading.iter_mut().find(|r| r.zone == zone) {
            Some(r) => {
                r.want(indoor, true);
                true
            }
            None => false,
        }
    }

    /// The level whose lighting the indoor light (`indoor`) or the map's lighting waits for, if any (the
    /// page's note).
    fn reading_for(&self, indoor: bool) -> Option<&str> {
        self.reading.iter().find(|r| r.wants(indoor)).map(|r| r.zone.as_str())
    }

    /// The map's indoor light where it has one of its own (#705), as the indoor surfaces' light buffer
    /// takes it (play_editor_indoor.rs `flat_lights`, level_scene.rs `indoor_pair_into`): its key and
    /// fill (the way toward each, its colour: hue x brightness), and its ambient.
    pub(super) fn indoor_pair(&self) -> Option<(Vec<(Vec3, [f32; 3])>, [f32; 3])> {
        self.indoor.as_ref().map(|s| (vec![(s.sun.way(), s.sun.lit()), (s.fill.way(), s.fill.lit())], s.ambient.lit()))
    }

    /// A new map (`maps`): its own lighting and indoor light, nothing set on it or kept, none of the
    /// last map's light buffers or terrain held, and a level's lighting being read let go (it was asked
    /// on the last map: its thread's answer goes nowhere).
    fn start(&mut self, maps: usize) {
        self.map = maps;
        self.setting = None;
        self.indoor = None;
        self.kept.clear();
        self.touched = false;
        self.applied = None;
        self.applied_indoor = None;
        self.buffers.clear();
        self.scanned = 0;
        self.terrain.clear();
        self.reading.clear();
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
    /// the indoor light's Dark preset (#705)
    Dark,
    /// the page opened (edit mode), or the sky menu back
    Open,
    Back,
    /// the page's light shown: the indoor light's (true, #705) or the outdoor one's
    Page(bool),
    /// an edit of the indoor light (#705): its row, its own, Dark, a level's, its key (the `Sun` ops),
    /// its fill, its ambient
    Indoor(Box<Op>),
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
            // (#705: the indoor light's page, and its edits: the outdoor light's words, its key the sun's)
            "outdoor" => vec![Op::Page(false)],
            "indoor" => match args.split_first() {
                None => vec![Op::Page(true)],
                Some((w, rest)) => {
                    let w = w.trim().to_ascii_lowercase();
                    let inner = match w.as_str() {
                        "dark" => vec![Op::Dark],
                        "key" => Op::read("sun", rest),
                        "night" | "day" | "open" | "indoor" | "outdoor" => vec![],
                        w => Op::read(w, rest),
                    };
                    inner.into_iter().map(|op| Op::Indoor(Box::new(op))).collect()
                }
            },
            _ => vec![],
        };
        if ops.is_empty() {
            println!("test tools: BF_EDITOR_LIGHTING: {word} {args:?}? (open, row, own, night, day, level, sun, fill, ambient, colour, turn, height, \
                      outdoor, indoor[,<row, own, dark, level, key, fill, ambient, colour, turn, height>])");
        }
        ops
    }
}

/// The page's buttons (play_editor_screen.rs `ToolButton`) and the edit each does, two to a row: the
/// sun's, the fill's and the ambient's brightness a step down and up, the sun turned and moved down and
/// up, its colour, the indoor light's page (#705) and back to the sky menu. On the indoor light's page
/// (`indoor`) the same for its key, its fill and its ambient, and the outdoor light's page.
fn buttons(indoor: bool) -> Vec<(ToolButton, Op)> {
    let b = |text: &str, op: Op| (ToolButton { text: text.into(), on: false }, if indoor { Op::Indoor(Box::new(op)) } else { op });
    let first = if indoor { "Key" } else { "Sun" };
    let mut list = vec![b(&format!("{first} -"), Op::Sun(Amount::Less)), b(&format!("{first} +"), Op::Sun(Amount::More)),
                        b("Fill -", Op::Fill(Amount::Less)), b("Fill +", Op::Fill(Amount::More)),
                        b("Ambient -", Op::Ambient(Amount::Less)), b("Ambient +", Op::Ambient(Amount::More)),
                        b(&format!("{first} turn -"), Op::Turn(Amount::Less)), b(&format!("{first} turn +"), Op::Turn(Amount::More)),
                        b(&format!("{first} lower"), Op::Height(Amount::Less)), b(&format!("{first} higher"), Op::Height(Amount::More)),
                        b(&format!("{first} colour"), Op::NextColour)];
    let plain = |text: &str, op: Op| (ToolButton { text: text.into(), on: false }, op);
    list.push(if indoor { plain(OUTDOOR_BUTTON, Op::Page(false)) } else { plain(INDOOR_BUTTON, Op::Page(true)) });
    list.push(plain("Back to the sky", Op::Back));
    list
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

/// The map lighting's system in `LightingUpdate` (`map_lighting`): what goes after it there does so by
/// it (play_editor_indoor.rs, #705: the test map's indoor light and the pieces switched).
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub(super) struct MapLit;

/// The map lighting's state and system, in `LightingUpdate` each frame of a test session. Added after
/// play_editor_effects.rs's (its schedule is put after that one's).
pub fn plugin(app: &mut App) {
    app.init_schedule(LightingUpdate);
    app.world_mut().resource_mut::<MainScheduleOrder>().insert_after(super::editor_effects::StaysUpdate, LightingUpdate);
    app.init_resource::<MapLight>().add_systems(LightingUpdate, map_lighting.in_set(MapLit).run_if(super::testtools::active));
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
/// wants them (`set_lights`) and, on a level, its light buffers (their outdoor pair, and their indoor
/// pair as its indoor light wants it, #705) and terrain (`set_level`, not while the Vengar view is on);
/// and the page's list, pick, note and buttons, while it's open, for the light it shows (the outdoor
/// one's or the indoor one's, `MapLight::indoor_page`). A map's own lighting is set as it starts
/// (`start_map`). The test map's indoor light is play_editor_indoor.rs `flat_lights`'s, after this.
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
    // frame the page closed isn't kept for its next opening. On the indoor light's page (#705) its row
    // is the indoor light's.
    let mut ops: Vec<Op> = vec![];
    let (want, press) = seam.of(Panel::Lighting).take();
    if open {
        let page = ml.indoor_page;
        ops.extend(want.map(|a| if page { Op::Indoor(Box::new(Op::Row(a.row()))) } else { Op::Row(a.row()) }));
        ops.extend(press.and_then(|b| buttons(page).into_iter().nth(b)).map(|b| b.1));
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
        // (the map's own indoor light as its lighting is now: the test map's is its outdoor light)
        let own_indoor = own_indoor_of(level, ml.setting.as_ref().unwrap_or(&own));
        match op {
            Op::Open if edit => tools.panel = Panel::Lighting,
            Op::Open => say.say("The map lighting's page is edit mode's (F5)".into()),
            Op::Back => tools.panel = Panel::Sky,
            Op::Page(indoor) => {
                ml.indoor_page = indoor;
                if edit {
                    tools.panel = Panel::Lighting;
                }
            }
            op => edit_lighting(op, &mut ml, &own, &own_indoor, &input.game.0, &mut say),
        }
    }
    take_reads(&mut ml, maps, &mut say);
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
    let set = ml.setting.is_some() || ml.indoor.is_some();
    let changed = ml.applied != ml.setting || ml.applied_indoor != ml.indoor;
    if !vision && (changed || (set && lights.materials.len() != ml.scanned)) {
        let (buffers, terrain) = match level {
            Some(l) => set_level(&mut ml, l, &own, &mut lights),
            // (the test map has no level's buffers or terrain to look for: its placed scenery's buffer is
            // play_editor_indoor.rs `flat_lights`'s)
            None => {
                ml.scanned = lights.materials.len();
                (0, 0)
            }
        };
        if say.log {
            let what = ml.setting.as_ref().map_or(from_words(OWN), lighting_words);
            let inside = ml.indoor.as_ref().map_or(from_words(OWN), lighting_words);
            if changed {
                println!("t {:.2}: map lighting: now {what}, indoors {inside}: {buffers} light buffers, {terrain} terrain layers", say.time);
            } else if buffers > 0 {
                // (a level material made since with the level's pairs: a scenery piece placed)
                println!("t {:.2}: map lighting: {what}, indoors {inside}, put in {buffers} more light buffers", say.time);
            }
        }
        ml.applied = ml.setting.clone();
        ml.applied_indoor = ml.indoor.clone();
    }
    // the page: the outdoor light's, or the indoor light's (#705)
    if edit && tools.panel == Panel::Lighting {
        // (`open` was before the edits: Back to the sky closes it)
        let list = seam.of(Panel::Lighting);
        let zone = input.current.0.as_str();
        let levels = &ml.levels;
        let reading = ml.reading_for(ml.indoor_page);
        if ml.indoor_page {
            let own_indoor = own_indoor_of(level, ml.setting.as_ref().unwrap_or(&own));
            list.rows_of(&format!("indoor lighting {zone}"), INDOOR_PRESET_ROWS + levels.len(), || indoor_rows(levels, zone, level.is_none()));
            list.pick = indoor_pick_of(ml.indoor.as_ref(), levels);
            list.show(buttons(true).into_iter().map(|b| b.0).collect(), note(ml.indoor.as_ref().unwrap_or(&own_indoor), reading, true));
        } else {
            list.rows_of(&format!("lighting {zone}"), PRESET_ROWS + levels.len(), || rows(levels, zone));
            list.pick = pick_of(ml.setting.as_ref(), levels);
            list.show(buttons(false).into_iter().map(|b| b.0).collect(), note(ml.setting.as_ref().unwrap_or(&own), reading, false));
        }
    }
    if let Some(s) = say.said {
        status.message = Some((s, MESSAGE_TIME));
    }
}

/// Does an edit to the map's lighting (see `Op`), or to its indoor light (#705: `Op::Indoor`, its key
/// slot 0 as the sun is, its rows this map's own, Dark and the levels), and says what it did. A value
/// changed on the map's own lighting starts from it (`own`; the indoor light's from `own_indoor`), and
/// marks the lighting edited; a level's lighting not read yet is read (`read_level`, its indoor light
/// with it), once: the map's lighting and its indoor light asking for one level wait for its one read,
/// and each takes its own light of it (`take_reads`). A value changed while a level is read for that
/// light is lost when the level's lighting comes in; a row or another level picked for it meanwhile
/// lets it wait no more (`MapLight::stop_waiting`: the other light's wait goes on). The members kept
/// from the map's file (`MapLight::kept`) stay whatever is picked.
fn edit_lighting(op: Op, ml: &mut MapLight, own: &MapLighting, own_indoor: &MapLighting, game: &Game, say: &mut Say) {
    let (indoor, op) = match op {
        Op::Indoor(op) => (true, *op),
        op => (false, op),
    };
    let (title, presets) = if indoor { ("Indoor light", INDOOR_PRESET_ROWS) } else { ("Map lighting", PRESET_ROWS) };
    // (a row's lighting set, or the map's own: None)
    let set = |ml: &mut MapLight, l: Option<MapLighting>, say: &mut Say| {
        say.say(format!("{title}: {}", from_words(l.as_ref().map_or(OWN, |l| l.from.as_str()))));
        if indoor {
            ml.indoor = l;
        } else {
            ml.setting = l;
        }
        ml.stop_waiting(indoor);
    };
    let op = match op {
        Op::Row(0) => Op::Own,
        Op::Row(1) if indoor => Op::Dark,
        Op::Row(1) => Op::Night,
        Op::Row(2) if !indoor => Op::Day,
        Op::Row(i) => match ml.levels.get(i - presets) {
            Some(e) => Op::Level(e.zone.clone()),
            None => {
                say.say(format!("No row {i} in the {}'s list (it has {})", title.to_lowercase(), presets + ml.levels.len()));
                return;
            }
        },
        op => op,
    };
    match op {
        Op::Own => set(ml, None, say),
        Op::Night | Op::Day if indoor => say.say(format!("{title}: no such preset (this map's own, Dark or a level's)")),
        Op::Dark if !indoor => say.say(format!("{title}: no such preset (this map's own, Night, Day or a level's)")),
        Op::Night => set(ml, Some(night()), say),
        Op::Day => set(ml, Some(day()), say),
        Op::Dark => set(ml, Some(dark()), say),
        Op::Level(name) => {
            let Some(zone) = find_entry(&ml.levels, &name).map(|i| ml.levels[i].zone.clone()) else {
                say.say(format!("{title}: no level \"{name}\" in the level list"));
                return;
            };
            match ml.read.get(&zone).cloned() {
                Some((outdoor, inside)) => set(ml, Some(if indoor { inside } else { outdoor }), say),
                // (already being read, for this light or the other: it waits for that read too)
                None if ml.wait_for(&zone, indoor) => say.say(format!("{title}: as {zone} (still reading its level file...)")),
                None => {
                    say.say(format!("{title}: as {zone} (reading its level file...)"));
                    start_read(ml, &zone, game, indoor);
                }
            }
        }
        // (the page's own ops, done by `map_lighting`: none reaches here)
        Op::Open | Op::Back | Op::Page(_) | Op::Indoor(_) | Op::Row(_) => {}
        op => {
            let (s, first) = if indoor {
                (ml.indoor.get_or_insert_with(|| own_indoor.clone()), "key")
            } else {
                (ml.setting.get_or_insert_with(|| own.clone()), "sun")
            };
            let what = match op {
                Op::Sun(a) => {
                    s.sun.brightness = step(s.sun.brightness, a, LIGHT_STEP, BRIGHTNESS);
                    format!("{first} x{:.2}", s.sun.brightness)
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
                    format!("{first} from {:.0} deg", s.sun.bearing())
                }
                Op::Height(a) => {
                    s.sun.toward = toward_of(s.sun.bearing(), step(s.sun.height(), a, HEIGHT_STEP, HEIGHTS));
                    format!("{first} {:.0} deg up", s.sun.height())
                }
                Op::Colour(c) => {
                    s.sun.hue = split(c).0;
                    format!("{first} colour {}", colour_name(s.sun.hue).map_or_else(|| hex(s.sun.hue), str::to_string))
                }
                Op::NextColour => {
                    let now = SUN_COLOURS.iter().position(|c| colour_name(s.sun.hue) == Some(c.0));
                    let (name, colour, _) = SUN_COLOURS[now.map_or(0, |i| (i + 1) % SUN_COLOURS.len())];
                    s.sun.hue = split(colour).0;
                    format!("{first} colour {name}")
                }
                _ => return,
            };
            s.edited = true;
            say.say(format!("{title}: {what}"));
        }
    }
}

/// A colour's hex in the note and the messages ("#80adff"): its 8 bits a channel.
fn hex(c: [f32; 3]) -> String {
    let [r, g, b] = rgb8(c);
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// Starts reading level `zone`'s lighting (`read_level`), for the map's indoor light (`indoor`, #705) or
/// its outdoor one (the other may wait for it too after, `MapLight::wait_for`): on a thread, or in this
/// frame in a run made to repeat (play_determinism.rs `on`, as the ground tool reads its archives: a
/// thread's timing would move the frame it lands in).
fn start_read(ml: &mut MapLight, zone: &str, game: &Game, indoor: bool) {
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
    ml.reading.push(LevelRead { zone: zone.to_string(), map: ml.map, outdoor: !indoor, indoor, rx: Mutex::new(rx) });
}

/// The levels' lighting read since the last frame (`start_read`), each kept (`MapLight::read`) and given
/// to the lights waiting for it if it's still the map it was asked on: the map's lighting its outdoor
/// lighting, the indoor light (#705) its indoor one.
fn take_reads(ml: &mut MapLight, maps: usize, say: &mut Say) {
    let mut i = 0;
    while i < ml.reading.len() {
        let Some(got) = super::editor_paint::poll(&ml.reading[i].rx, || Err("the reading stopped".to_string())) else {
            i += 1;
            continue;
        };
        let r = ml.reading.remove(i);
        match got {
            Ok((outdoor, indoor)) => {
                ml.read.insert(r.zone.clone(), (outdoor.clone(), indoor.clone()));
                if r.map == maps {
                    let what = match (r.outdoor, r.indoor) {
                        (true, true) => "Map lighting and indoor light",
                        (true, false) => "Map lighting",
                        _ => "Indoor light",
                    };
                    say.say(format!("{what}: as {}", r.zone));
                    if r.outdoor {
                        ml.setting = Some(outdoor);
                    }
                    if r.indoor {
                        ml.indoor = Some(indoor);
                    }
                }
            }
            Err(e) => {
                eprintln!("map lighting: {}'s lighting not read: {e}", r.zone);
                say.say(format!("Map lighting: {}'s lighting couldn't be read", r.zone));
            }
        }
    }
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

/// A level's light buffers and terrain as the map's lighting and its indoor light (#705) want them (see
/// the module's notes); how many buffers and terrain layers were set. The buffers made from the level's
/// lights (their pairs are `light_buffer`'s: the level's, the test tools' placed scenery's, #185) take
/// the lighting's pair as their outdoor pair and the indoor light's pair and ambient as their indoor
/// ones (`indoor_pair_into`; the level's own pairs where the map has its own of either), looked for again
/// as level materials come (a new scenery piece's); the terrain's layers drawn by their baked light
/// (unlit) are scaled by `terrain_factor`, and those with a bump map take the sun as its light
/// (`TerrainBump`: toward it, at its colour), by the outdoor lighting alone (the terrain takes no
/// indoor pair: vertex program 0x38 at 0x3d8bf8). With the map's own lighting and indoor light back,
/// each is put back as it was.
fn set_level(ml: &mut MapLight, level: &Level, own: &MapLighting, lights: &mut Lights) -> (usize, usize) {
    let outdoor_changed = ml.applied != ml.setting;
    let changed = outdoor_changed || ml.applied_indoor != ml.indoor;
    let own_pair: Vec<(Vec3, [f32; 3])> = level.pair(false).iter().map(|l| (-l.dir, l.lit_color())).collect();
    let own_indoor: Vec<(Vec3, [f32; 3])> = level.pair(true).iter().map(|l| (-l.dir, l.lit_color())).collect();
    let mut written = 0;
    if ml.setting.is_some() || ml.indoor.is_some() {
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
        let pair = match &ml.setting {
            Some(s) => vec![(s.sun.way(), colour_of(s.sun.lit())), (s.fill.way(), colour_of(s.fill.lit()))],
            None => own_pair.clone(),
        };
        let (inside, ambient) = match ml.indoor_pair() {
            Some((p, a)) => (p, Some(a)),
            None => (own_indoor.clone(), None),
        };
        for id in if changed { ml.buffers.clone() } else { fresh } {
            if let Some(b) = lights.buffers.get_mut(id) {
                outdoor_pair_into(b, &pair);
                indoor_pair_into(b, &inside, ambient);
                written += 1;
            }
        }
    } else {
        for &id in &ml.buffers {
            if let Some(b) = lights.buffers.get_mut(id) {
                outdoor_pair_into(b, &own_pair);
                indoor_pair_into(b, &own_indoor, None);
                written += 1;
            }
        }
        ml.buffers.clear();
        ml.scanned = 0;
    }
    if outdoor_changed {
        match ml.setting.clone() {
            Some(s) => {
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
            None => {
                for &(id, colour, bump) in &ml.terrain {
                    if let Some(m) = lights.materials.get_mut(id) {
                        m.base.base_color = colour;
                        m.extension.bump = bump;
                    }
                }
            }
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

/// The indoor light's rows (#705): this map's own (its level's indoor pair; the test map's, its outdoor
/// light), Dark, then the levels as `rows` lists them (each its indoor pair).
fn indoor_rows(levels: &[Entry], zone: &str, flat: bool) -> Vec<ListRow> {
    let plain = |label: String, keys: &str| ListRow { label, keys: keys.into(), thumb: Thumb::Icon(Icon::Sky), ..default() };
    let own = if flat { "This map's own (its outdoor light)".to_string() } else { format!("This map's own ({zone}'s indoor pair)") };
    [plain(own, "own level indoor"), plain("Dark (the lamps alone)".into(), "dark night tunnel lamps")]
        .into_iter()
        .chain(rows(levels, zone).into_iter().skip(PRESET_ROWS))
        .collect()
}

/// The row of the indoor light the map has (#705, `indoor`; None, its own), if it's one of the list's.
fn indoor_pick_of(indoor: Option<&MapLighting>, levels: &[Entry]) -> Option<usize> {
    match indoor.map(|s| s.from.as_str()) {
        None | Some(OWN) | Some(OUTDOORS) => Some(0),
        Some(DARK) => Some(1),
        Some(w) => w.strip_prefix(LEVEL).and_then(|z| levels.iter().position(|e| e.zone == z)).map(|i| INDOOR_PRESET_ROWS + i),
    }
}

/// The page's note (`note_lines`, each kept to the panel's width), for the outdoor light or the indoor
/// one (`indoor`).
fn note(l: &MapLighting, reading: Option<&str>, indoor: bool) -> String {
    note_lines(l, reading, indoor).map(|s| super::editor_screen::note_line(&s)).join("\n")
}

/// The note's three lines: what the lighting came from, edited or not (`lighting_words`), and a level
/// being read, then the sun (its colour, brightness, where it is and how high), then the fill and the
/// ambient (their colour and brightness). The indoor light's (#705) says "Indoor" and its key.
fn note_lines(l: &MapLighting, reading: Option<&str>, indoor: bool) -> [String; 3] {
    let (now, first) = if indoor { ("Indoor", "Key") } else { ("Now", "Sun") };
    let from = match (reading, indoor) {
        (Some(z), _) => format!("{now}: {} (reading {z}...)", lighting_words(l)),
        (None, false) => format!("{now}: {}; the lamps add on top", lighting_words(l)),
        (None, true) => format!("{now}: {}; on the indoor parts", lighting_words(l)),
    };
    let sun = format!("{first} {} x{:.2}, from {:.0} deg, {:.0} deg up", colour_name(l.sun.hue).map_or_else(|| hex(l.sun.hue), str::to_string),
                      l.sun.brightness, l.sun.bearing(), l.sun.height());
    let rest = format!("Fill {} x{:.2}, ambient {} x{:.2}", hex(l.fill.hue), l.fill.brightness, hex(l.ambient.hue), l.ambient.brightness);
    [from, sun, rest]
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A map file's lighting with every member set, its indoor light (#705) too, numbers that don't
    /// round-trip through f64 text written short, and a member this demo doesn't read (a later demo's):
    /// play_editor_maps.rs's map file takes it as its `lighting`.
    pub(crate) fn sample() -> FileLighting {
        FileLighting {
            setting: Some(MapLighting {
                from: format!("{LEVEL}sdm_e34"),
                sun: PairLight { hue: [0.830_085, 0.925_101, 1.0], brightness: 0.1 + 0.2, toward: Vec3::new(-0.33, 0.7, 1.0 / 3.0) },
                fill: PairLight { hue: [1.0 / 3.0, 0.5, 1.0], brightness: 0.0, toward: Vec3::new(0.0, -1.0, 1e-7) },
                ambient: Ambient { hue: [1.0, 0.928_571_4, 0.857_142_9], brightness: 0.054_902 },
                edited: true,
            }),
            indoor: Some(MapLighting {
                from: format!("{LEVEL}m14_a"),
                sun: PairLight { hue: [1.0, 0.4, 0.2], brightness: 0.15, toward: Vec3::new(-0.73, 0.62, 0.27) },
                fill: PairLight { hue: [0.454_545_5, 0.636_363_6, 1.0], brightness: 0.11, toward: Vec3::new(0.62, -0.52, -0.59) },
                ambient: Ambient { hue: [0.691_176_5, 0.348_039_2, 1.0], brightness: 0.204 },
                edited: false,
            }),
            kept: vec![("later".into(), Value::object(vec![("note", Value::text("a later demo's")), ("brightness", Value::f32(0.25))]))],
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
        round(&FileLighting { setting: Some(MapLighting { edited: false, ..sample().setting.expect("set") }), indoor: None, kept: vec![] });
        let text = round(&FileLighting { setting: None, ..sample() });
        assert!(!text.contains("sun") && text.contains("own") && text.contains("\"indoor\"") && text.contains("\"key\"") && text.contains("later"), "{text}");
        let text = round(&FileLighting { setting: None, indoor: None, ..sample() });
        assert!(!text.contains("indoor") && text.contains("later"), "{text}");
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
        // (#705: an indoor light that isn't one is refused, saying it's the indoor light's)
        assert!(read(r#"{ "indoor": { "from": "dark" } }"#).unwrap_err().contains("indoor light: it has no ambient"));
        assert!(read(&format!(r#"{{ "indoor": {} }}"#, whole(pair, pair, ambient))).unwrap_err().contains("indoor light: it has no key"));
        assert!(read(r#"{ "indoor": 3 }"#).unwrap_err().contains("indoor light isn't an object"));
        let inside = read(&format!(r#"{{ "indoor": {} }}"#, whole(pair, pair, ambient).replace("\"sun\"", "\"key\""))).expect("an indoor light");
        assert!(inside.setting.is_none() && inside.indoor.is_some_and(|l| l.from == OWN && l.sun.brightness == 0.5));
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
        let f = FileLighting { setting: Some(l), indoor: None, kept: vec![] };
        let back = read_lighting(&bf_viewer::json::parse(&bf_viewer::json::write(&lighting_json(&f))).expect("json")).expect("read back");
        assert_eq!(back, f);
    }

    /// The presets: Day is the test map's own lighting (its key and fill shine from where test_floor
    /// puts them, at their colours); Night is the levels' moon at its share, m14_a's tunnel key as its
    /// fill and e34's ambient; a level's lighting puts its enable-specular light in the sun's slot
    /// whichever the file lists first, an empty slot black.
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
        let inside = own_indoor_of(None, &own);
        let game = Game::empty(SchemaSet::default());
        edit_lighting(Op::NextColour, &mut ml, &own, &inside, &game, &mut say);
        assert_eq!(colour_name(ml.setting.as_ref().expect("set").sun.hue), Some(SUN_COLOURS[0].0));
        edit_lighting(Op::NextColour, &mut ml, &own, &inside, &game, &mut say);
        assert_eq!(colour_name(ml.setting.as_ref().expect("set").sun.hue), Some(SUN_COLOURS[1].0));
        assert_eq!(ml.setting.as_ref().expect("set").from, OWN);
        // (a value changed: the note says the map's own is edited; a row picked again isn't)
        assert!(ml.setting.as_ref().expect("set").edited);
        assert_eq!(note_lines(ml.setting.as_ref().expect("set"), None, false)[0], "Now: this map's own, edited; the lamps add on top");
        edit_lighting(Op::Row(1), &mut ml, &own, &inside, &game, &mut say);
        assert_eq!(ml.setting, Some(night()));
        assert_eq!(note_lines(&night(), None, false)[0], "Now: Night; the lamps add on top");
        edit_lighting(Op::Row(0), &mut ml, &own, &inside, &game, &mut say);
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
        let inside = own_indoor_of(None, &own);
        let game = Game::empty(SchemaSet::default());
        let mut say = Say { time: 0.0, log: false, said: None };
        for op in [Op::Night, Op::Day, Op::Row(1), Op::Sun(Amount::More), Op::Row(0), Op::Ambient(Amount::Less), Op::Own] {
            edit_lighting(op.clone(), &mut ml, &own, &inside, &game, &mut say);
            assert_eq!(ml.file(0).expect("written").kept, sample().kept, "{op:?}");
        }
        assert_eq!(ml.file(0), Some(FileLighting { setting: None, indoor: sample().indoor, kept: sample().kept }));
        edit_lighting(Op::Indoor(Box::new(Op::Own)), &mut ml, &own, &inside, &game, &mut say);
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
        let inside = own_indoor_of(None, &own);
        let game = Game::empty(SchemaSet::default());
        let mut say = Say { time: 0.0, log: false, said: None };
        edit_lighting(Op::Night, &mut ml, &own, &inside, &game, &mut say);
        edit_lighting(Op::Indoor(Box::new(Op::Dark)), &mut ml, &own, &inside, &game, &mut say);
        ml.kept = sample().kept;
        (ml.touched, ml.applied, ml.applied_indoor, ml.scanned) = (true, ml.setting.clone(), ml.indoor.clone(), 3);
        let (_tx, rx) = std::sync::mpsc::channel();
        ml.reading.push(LevelRead { zone: "m14_a".into(), map: 1, outdoor: true, indoor: false, rx: Mutex::new(rx) });
        assert!(ml.file(1).is_some_and(|f| f.setting.is_some_and(|s| s.from == NIGHT)));
        // the next session's first map
        start_map(&mut ml, 1);
        assert_eq!(ml.file(1), None);
        assert!(ml.setting.is_none() && ml.kept.is_empty() && !ml.touched && ml.applied.is_none() && ml.scanned == 0 && ml.reading.is_empty());
        assert!(ml.indoor.is_none() && ml.applied_indoor.is_none());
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
        // (#705: the indoor light's page and edits)
        let inside = |op: Op| Op::Indoor(Box::new(op));
        assert_eq!((words("indoor", &[]), words("outdoor", &[])), (vec![Op::Page(true)], vec![Op::Page(false)]));
        assert_eq!(words("indoor", &["level", "m14_a"]), vec![inside(Op::Level("m14_a".into()))]);
        assert_eq!(words("indoor", &["Key", "0.3"]), vec![inside(Op::Sun(Amount::To(0.3)))]);
        assert_eq!(words("indoor", &["sun", "0.3"]), vec![inside(Op::Sun(Amount::To(0.3)))]);
        assert_eq!(words("indoor", &["dark"]), vec![inside(Op::Dark)]);
        assert_eq!(words("indoor", &["row", "2"]), vec![inside(Op::Row(2))]);
        assert!(words("indoor", &["night"]).is_empty() && words("indoor", &["indoor", "dark"]).is_empty() && words("dark", &[]).is_empty());
    }

    /// #705: the indoor light. Its rows are this map's own, Dark and the levels; Dark is no pair and
    /// Night's ambient, which the indoor surfaces' buffer takes (`MapLight::indoor_pair`); a value
    /// changed starts from the map's own indoor light (the test map's: its outdoor light) and leaves
    /// the outdoor lighting as it is; the outdoor presets aren't its, nor its Dark the outdoor one's.
    /// A level's indoor light is its indoor pair (the lights of the indoor types, its key slot 0) and
    /// its object ambient.
    #[test]
    fn the_indoor_light() {
        let mut ml = MapLight::default();
        let own = own_of(None);
        let inside = own_indoor_of(None, &own);
        assert_eq!((inside.from.as_str(), inside.sun, inside.ambient), (OUTDOORS, own.sun, own.ambient));
        let game = Game::empty(SchemaSet::default());
        let mut say = Say { time: 0.0, log: false, said: None };
        let mut edit = |op: Op, ml: &mut MapLight| edit_lighting(Op::Indoor(Box::new(op)), ml, &own, &inside, &game, &mut say);
        edit(Op::Row(1), &mut ml);
        assert_eq!((ml.indoor.clone(), ml.setting.clone()), (Some(dark()), None));
        let (pair, ambient) = ml.indoor_pair().expect("an indoor light");
        assert!(pair.iter().all(|p| p.1 == [0.0; 3]) && (ambient[0] - NIGHT_AMBIENT[0]).abs() < 1e-6);
        assert_eq!(indoor_pick_of(ml.indoor.as_ref(), &[]), Some(1));
        edit(Op::Sun(Amount::More), &mut ml);
        let lit = ml.indoor.clone().expect("set");
        assert!(lit.edited && lit.from == DARK && (lit.sun.brightness - LIGHT_STEP).abs() < 1e-6 && ml.setting.is_none());
        edit(Op::Night, &mut ml);
        assert_eq!(ml.indoor, Some(lit));
        edit(Op::Row(0), &mut ml);
        assert_eq!((ml.indoor.clone(), indoor_pick_of(None, &[])), (None, Some(0)));
        assert!(ml.indoor_pair().is_none());
        edit(Op::Ambient(Amount::Less), &mut ml);
        let from_own = ml.indoor.clone().expect("set");
        assert!(from_own.from == OUTDOORS && from_own.edited && from_own.sun == own.sun);
        assert_eq!(note_lines(&from_own, None, true)[0], "Indoor: its outdoor light, edited; on the indoor parts");
        assert!(note_lines(&from_own, None, true)[1].starts_with("Key "));
        let mut say = Say { time: 0.0, log: false, said: None };
        edit_lighting(Op::Dark, &mut ml, &own, &inside, &game, &mut say);
        assert!(ml.setting.is_none() && say.said.is_some_and(|s| s.contains("no such preset")));
        assert_eq!(indoor_rows(&[], "flat", true).len(), INDOOR_PRESET_ROWS);
        // (a level's: its indoor lights, the enable-specular one its key, whichever the file lists first)
        let light = |name: u32, to: Vec3, indoor: bool, specular: bool| LevelLight {
            kind: 0, name, color: [0.5; 3], dir: -to.normalize(), strength: 1.0, indoor, outdoor: !indoor, specular,
        };
        let lights = [light(1, Vec3::Y, false, true), light(2, Vec3::X, true, false), light(3, Vec3::Z, true, true)];
        let l = pair_lighting(&lights, [0.1, 0.05, 0.2], "level:m14_a".into(), true);
        assert!((l.sun.way() - Vec3::Z).length() < 1e-6 && (l.fill.way() - Vec3::X).length() < 1e-6);
        assert!((l.ambient.brightness - 0.2).abs() < 1e-6);
        assert!((from_lights(&lights, [0.0; 3], "x".into()).sun.way() - Vec3::Y).length() < 1e-6);
    }

    /// #705: the map's lighting and its indoor light asking for one level wait for its one read, and each
    /// takes its own light of it (a capture's `level,m14_a;indoor,level,m14_a` in one frame had the
    /// indoor light's ask take the read from the map's lighting, which stayed its own); a light given a
    /// row or another level waits no more for the first, and the other light's wait goes on.
    #[test]
    fn each_light_takes_the_level_it_asked_for() {
        let mut ml = MapLight::default();
        start_map(&mut ml, 1);
        let read = |ml: &mut MapLight, zone: &str, indoor: bool| {
            let (tx, rx) = std::sync::mpsc::channel();
            ml.reading.push(LevelRead { zone: zone.into(), map: 1, outdoor: !indoor, indoor, rx: Mutex::new(rx) });
            tx
        };
        let lit = |from: &str| MapLighting { from: from.into(), ..day() };
        let mut say = Say { time: 0.0, log: false, said: None };
        // the map's lighting asks for m14_a (a read of its own), then the indoor light (the same read)
        assert!(!ml.wait_for("m14_a", false));
        let tx = read(&mut ml, "m14_a", false);
        assert!(ml.wait_for("m14_a", true));
        assert_eq!((ml.reading.len(), ml.reading_for(false), ml.reading_for(true)), (1, Some("m14_a"), Some("m14_a")));
        tx.send(Ok((lit("level:m14_a"), lit("m14_a's indoors")))).expect("sent");
        take_reads(&mut ml, 1, &mut say);
        assert!(ml.reading.is_empty());
        assert_eq!((ml.setting.as_ref().map(|l| l.from.as_str()), ml.indoor.as_ref().map(|l| l.from.as_str())),
                   (Some("level:m14_a"), Some("m14_a's indoors")));
        assert_eq!(say.said.as_deref(), Some("Map lighting and indoor light: as m14_a"));
        // each its own level: the indoor light's ask for another leaves the map's lighting waiting
        let (outdoor_tx, indoor_tx) = (read(&mut ml, "sdm_e34", false), read(&mut ml, "m09_a", true));
        assert!(!ml.wait_for("e01", true));
        assert_eq!((ml.reading.len(), ml.reading_for(false), ml.reading_for(true)), (1, Some("sdm_e34"), None));
        drop(indoor_tx);
        // a row picked for the map's lighting lets its read go; the indoor light's goes on
        let indoor_tx = read(&mut ml, "m09_a", true);
        let game = Game::empty(SchemaSet::default());
        let own = own_of(None);
        let inside = own_indoor_of(None, &own);
        edit_lighting(Op::Night, &mut ml, &own, &inside, &game, &mut say);
        assert_eq!((ml.reading.len(), ml.reading_for(false), ml.reading_for(true)), (1, None, Some("m09_a")));
        drop(outdoor_tx);
        indoor_tx.send(Ok((lit("level:m09_a"), lit("m09_a's indoors")))).expect("sent");
        take_reads(&mut ml, 1, &mut say);
        assert_eq!((ml.setting.as_ref().map(|l| l.from.as_str()), ml.indoor.as_ref().map(|l| l.from.as_str())),
                   (Some(NIGHT), Some("m09_a's indoors")));
        // (asked on the last map, a read gives nothing)
        let tx = read(&mut ml, "e01", false);
        tx.send(Ok((lit("level:e01"), lit("e01's indoors")))).expect("sent");
        take_reads(&mut ml, 2, &mut say);
        assert!(ml.reading.is_empty() && ml.setting.as_ref().is_some_and(|l| l.from == NIGHT) && ml.read.contains_key("e01"));
    }

    /// #705's review: a light asking again for the level it waits for (a second click on its row, or the
    /// hook's word again) waits for the read under way, "still reading", where it started a second read
    /// and dropped the first's answer, never kept; the other light's ask for it waits for the same read,
    /// and the one answer lights both.
    #[test]
    fn a_second_ask_waits_for_the_read_under_way() {
        let mut game = Game::empty(SchemaSet::default());
        game.campaign.push(bf_viewer::bf::character::CampaignLevel { file: "m14_a".into(), zones: vec!["m14_a".into()], name: 0, description: 0,
                                                                     preview: 0, planet: 0, kind: 0, players: (0, 0), id: 0, movies: vec![] });
        let mut ml = MapLight::default();
        start_map(&mut ml, 1);
        ml.levels = level_list(&game).into_iter().filter(|e| e.zone != "flat").collect();
        let own = own_of(None);
        let inside = own_indoor_of(None, &own);
        // (the map's lighting's first ask: its read as `start_read` leaves it, without the thread)
        let (tx, rx) = std::sync::mpsc::channel();
        ml.reading.push(LevelRead { zone: "m14_a".into(), map: 1, outdoor: true, indoor: false, rx: Mutex::new(rx) });
        let mut say = Say { time: 0.0, log: false, said: None };
        for op in [Op::Level("m14_a".into()), Op::Row(PRESET_ROWS), Op::Indoor(Box::new(Op::Level("m14_a".into()))),
                   Op::Indoor(Box::new(Op::Row(INDOOR_PRESET_ROWS)))] {
            edit_lighting(op.clone(), &mut ml, &own, &inside, &game, &mut say);
            assert_eq!(ml.reading.len(), 1, "{op:?}");
            assert!(say.said.as_ref().is_some_and(|s| s.ends_with("as m14_a (still reading its level file...)")), "{op:?}: {:?}", say.said);
        }
        assert_eq!((ml.reading_for(false), ml.reading_for(true)), (Some("m14_a"), Some("m14_a")));
        let lit = |from: &str| MapLighting { from: from.into(), ..day() };
        tx.send(Ok((lit("level:m14_a"), lit("m14_a's indoors")))).expect("the first read still waited for");
        take_reads(&mut ml, 1, &mut say);
        assert_eq!((ml.setting.as_ref().map(|l| l.from.as_str()), ml.indoor.as_ref().map(|l| l.from.as_str())),
                   (Some("level:m14_a"), Some("m14_a's indoors")));
        assert!(ml.reading.is_empty() && ml.read.contains_key("m14_a"));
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
        let lines = [note_lines(&l, Some("sdm_m07"), false), note_lines(&l, None, false), note_lines(&named, None, false),
                     note_lines(&own, Some("tutorial"), false), note_lines(&own, None, false), note_lines(&l, Some("sdm_m07"), true),
                     note_lines(&l, None, true), note_lines(&MapLighting { from: OUTDOORS.into(), ..l.clone() }, None, true)];
        for line in lines.iter().flatten() {
            assert_eq!(&super::super::editor_screen::note_line(line), line);
        }
        // (the panel's note has three lines and room for 14 buttons, two to a row: play_editor_screen.rs
        // NOTE_LINES, MAX_BUTTONS; the two pages have the same, so the panel stays the same size)
        assert_eq!(note(&l, None, false).lines().count(), 3);
        assert_eq!(note(&l, None, true).lines().count(), 3);
        assert!(buttons(false).len() <= 14 && buttons(true).len() == buttons(false).len());
        assert!(buttons(true).iter().all(|b| matches!(b.1, Op::Indoor(_) | Op::Page(false) | Op::Back)));
    }
}
