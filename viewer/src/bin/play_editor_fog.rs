//! The map's fog (#699, of the map creation epic #190): the fog a map is drawn with, set in the map editor
//! and saved with the map. **Demo-own**: the game has no editor, and each of its levels sets its fog in
//! its data (`fog` h_1a467f02: a `<color>`, a start-distance and an end-distance, which its level loader
//! FUN_00198760 reads into the level's record; bf/level.rs `Level::fog`). So the steps, the colour presets'
//! names and the keys here are the demo's; the fogs a preset copies are the levels' own.
//!
//!  - **The map's fog** (`MapFog`): the map's own (`MapFog::own`: a level's from its data, as play.rs
//!    `setup` gives its camera; the flat test floor's TEST_FOG, grey-blue from 25 to 90 m, `test_floor`),
//!    and the one set on the map (`MapFog::set`: by the fog view, BF_EDITOR_FOG or a map file), which
//!    takes its place. A fog is on or off, a colour, and where it starts and ends (`Fog`): bevy's linear
//!    `DistanceFog` on the main camera, as a level's is drawn. Off, it is one that never reaches (its
//!    colour see-through, from OFF_START): taking the camera's `DistanceFog` off would change every
//!    material's pipeline (bevy's view key has the fog in it), and while they compile again the world
//!    isn't drawn. Each map starts with its own (a level switch, IMPORT LEVEL, CREATE LEVEL, TEST
//!    LEVEL): nothing is set.
//!  - **Live** (`apply_fog`): the camera's `DistanceFog` follows the map's fog in edit mode and in play
//!    (one camera for both), so everything that reads the fog follows it: bevy's fog in every material
//!    that has one (the levels' materials, the liquids, the DNA, invis.wgsl), and play_fx.rs `fog_at`,
//!    which fades the game's decals by the fog at them. The camera is written only when its fog isn't
//!    the map's (a map with nothing set keeps the fog `setup` gave it, untouched), and it sees at least as
//!    far as the fog ends (a flat floor's camera has bevy's 1000 m).
//!  - **Over the horizon** (`FogBand`, `band`): the sky isn't fogged (a level's sky layers have no fog,
//!    as the game draws them), so a fog set on the map that isn't its own (Dark under a level's bright
//!    sky) meets the sky in a hard line. A band of the fog's colour, round the camera just past where the
//!    fog ends, covers the ground's edge and the sky's lowest few degrees, fading out upward (BAND_SOLID,
//!    BAND_TOP: guesses set by eye), so the two meet without a line. The product owner's request; the
//!    game has no such band. Only for a fog set on the map that is on and isn't its own (`MapFog::band`):
//!    the levels with their own fog are drawn as before.
//!  - **The fog view** (`FogTool`, edit mode's): the Sky tool's button "Fog..." (play_testworld.rs
//!    `publish`) turns its browser to the fog's list and buttons; Esc, Backspace or its Back button turns
//!    it back to the skies (play_testworld.rs `world_menus`, which passes the Sky tool's requests on here
//!    while it shows: `FogTool::asked`). Its rows: this map's own; the colours (the chosen sky's level's
//!    fog colour, the quick picks Grey and Dark, two levels' own: QUICK, the test floor's grey-blue, and
//!    PALETTE, the levels' fog colours by group), each taken as the colour alone; then every level's
//!    whole fog (colour, start and end, from its level file, listed on a thread the first time the view
//!    opens: `scan`), each taken as it is. A click on a row,
//!    or Enter, takes it; Up / Down pick. Its buttons: the fog on or off, the colour's red, green and
//!    blue CHANNEL_STEP down and up, the start and the end a step of DISTANCES nearer and farther (the
//!    start kept nearer than the end: a step past it takes the other along). Any change but Off turns the
//!    fog on.
//!  - **Saved** with the map (play_editor_maps.rs, the file's `fog`: `to_json`, `from_json`): the fog set
//!    on the map, none where nothing is (the map's own); an older file has none and loads with the map's
//!    own (the test floor's 25-90 m). A file's fog the editor couldn't have made (`check`) is left out.
//!  - **A big ground's fog** (#693, the product owner's decision of 2026-12-11: on a created map the
//!    fog's end grows with the ground's size so the whole map can be seen; today's sizes keep today's
//!    fog): on the flat test map the map's own fog follows the editor's ground (`ground_fog`): TEST_FOG
//!    with none or one up to 192 m, and for a bigger one TEST_FOG's colour to the first of DISTANCES past
//!    the ground's diagonal, so from anywhere on it all of it is nearer than the fog's end, from TEST_FOG's
//!    share of that (25 of 90, down to a step: 512 m, 200 to 800 m; 1024 m, 400 to 1500 m). It is the map's own
//!    (`MapFog::set_own`): a fog set on the map takes its place (`MapFog::now`), so the player's setting
//!    wins over it, and it isn't saved. The camera reaches out to its end even with a fog set off
//!    (`apply_fog`), so a big ground's far side is drawn.
//!  - **Its own schedule** (`FogUpdate`, before the map files' `MapsUpdate`): a system added to `Update`
//!    moves the order of unrelated ones there (play_editor_select.rs `SelectUpdate`), and a new map's
//!    reset here comes before a map file's load sets its fog.
//!
//! Test hooks: BF_EDITOR_FOG=<s>,<word>[,<values>][;...] (`Op::read`): `on`, `off`, `toggle`; `own` (the
//! map's own again); `as,<level>` (that level's whole fog, from its data); `colour,<r>,<g>,<b>` (0-1 each,
//! or 0-255 when one is over 1); `palette,<n|name>` (a colour preset: its place from 0, Grey and Dark
//! first, or its name: `palette,grey`, `palette,dark`);
//! `sky` (the chosen sky's level's colour); `red|green|blue,<+|->`; `start|end,<m|+|->`; `view[,off]` (the
//! Sky tool opened on the fog view, edit mode's). In edit mode and in play. BF_TOOLS_LOG prints each edit,
//! each change of the camera's fog and each of the band over the horizon.

use std::collections::HashMap;
use std::sync::{mpsc::Receiver, Mutex};

use bevy::app::MainScheduleOrder;
use bevy::asset::RenderAssetUsages;
use bevy::ecs::schedule::ScheduleLabel;
use bevy::ecs::system::SystemParam;
use bevy::pbr::NotShadowCaster;
use bevy::render::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::render::storage::ShaderStorageBuffer;
use bevy::render::view::NoFrustumCulling;
use bf_viewer::bf::bxml::SchemaSet;
use bf_viewer::bf::level::Level;
use bf_viewer::json::Value;
use bf_viewer::level_scene::{lamps_of, LevelMaterial, SkyLayer, TERRAIN_LAYER_SORT};

use super::*;
use super::editor_screen::{Ask, ListRow, ToolButton, ToolLists};
use super::testtools::{Hook, Panel, Script, Session, Tools, MESSAGE_TIME};
use super::thumbs::{picture_image, Icon, Thumb, SMALL_PX, THUMB_PX};

/// The flat test floor's own fog (play.rs `test_floor`; the map's fog while nothing is set on it):
/// grey-blue, sRGB 0.47 0.55 0.66, from 25 to 90 m. The demo's own since its first version (the game has
/// no test map); an older map file, with no fog of its own, loads with it. A ground of the map editor's
/// bigger than TEST_FOG_UP_TO gives the test map a farther one (#693, `ground_fog`).
pub(super) const TEST_FOG: Fog = Fog { on: true, colour: [0.47, 0.55, 0.66], start: 25.0, end: 90.0 };
/// The biggest ground (m a side, play_editor_ground.rs SIZES) whose flat test map keeps TEST_FOG (#693,
/// `ground_fog`): the sizes before #693, up to 192 m, keep the fog they had (the product owner's
/// decision of 2026-12-11: "today's sizes keep today's fog").
const TEST_FOG_UP_TO: f32 = 192.0;

/// The distances the fog view's Start and End buttons step through (m), from the camera to 2 km,
/// closer together near: the levels' own starts are 1 to 100 m and their ends 70 to 700 m
/// (levels-*.xml h_1a467f02 start-distance and end-distance; m14_c's 700 the farthest). A value between
/// two (a level's 99 m) steps to the next. The demo's: the ticket asks for about 10 m to at least 1000.
const DISTANCES: [f32; 30] = [0.0, 5.0, 10.0, 15.0, 20.0, 25.0, 30.0, 40.0, 50.0, 60.0, 70.0, 80.0, 90.0, 100.0, 120.0, 150.0, 180.0, 200.0, 250.0,
                              300.0, 350.0, 400.0, 500.0, 600.0, 700.0, 800.0, 1000.0, 1200.0, 1500.0, 2000.0];
/// The farthest a fog may end (m): DISTANCES' last. A map file's fog past it is one the editor couldn't
/// have made (`check`).
const MAX_DISTANCE: f32 = DISTANCES[DISTANCES.len() - 1];
/// How far the Red, Green and Blue buttons move their channel (of 255, as the levels' `<color>`
/// writes it): 64 steps from none to all. The demo's.
const CHANNEL_STEP: i32 = 4;
/// Where a fog that's off starts on the camera (m; `Fog::distance_fog`): far past anything drawn (a
/// level's camera sees 5000 m, the fog's farthest end is MAX_DISTANCE). Off is a fog that never
/// reaches, not the camera's `DistanceFog` taken away: bevy keys every mesh's pipeline on the view
/// having one (bevy_pbr 0.16.1 render/mesh.rs, `Has<DistanceFog>` into `MeshPipelineKey::DISTANCE_FOG`),
/// so taking it off or putting it back built every material's pipeline again, and with them built on
/// worker threads (a live run, `BF_DETERMINISTIC=0`) the world went black for about 0.4 s, then showed
/// its sky alone (#699's tester: m14_c, frames 46 to 69).
const OFF_START: f32 = 1.0e6;
/// Where a fog that's off ends (m): past OFF_START, so the share stays 0 short of it.
const OFF_END: f32 = 2.0e6;
/// The fog view's heading of the colour rows.
const COLOURS: &str = "colours";
/// The colour rows' quick picks, first under the chosen sky's level's (the product owner's ask of
/// 2026-12-11, #699): two named presets of real levels' fog colours (levels-*.xml h_1a467f02 `<color>`,
/// 0-255), each with the level it's from. **Grey**: e05's #627588 (98 117 136), of the levels' fog
/// colours of middle lightness (CIE L* 30 to 70) the least coloured (L* 48, chroma 13; the next are
/// sdm_e34's #4d7582 at 15.5 and sdm_e40's #627491 at 18). **Dark**: mp6's #040302 (4 3 2), the darkest
/// of them all (L* 0.9) and nearly neutral (chroma 0.5); the night levels' m14 #010418 and m09 #02071e
/// come next (L* 1.4 and 2.3, navy: Night blue below). Measured from the level files' colours (sRGB to
/// CIE L*a*b*, D65 white); the names are the product owner's.
const QUICK: [(&str, [u8; 3], &str); 2] = [("Grey", [98, 117, 136], "e05"), ("Dark", [4, 3, 2], "mp6")];
/// The colour presets after the quick picks and the test floor's: the levels' fog colours
/// (levels-*.xml h_1a467f02 `<color>`, 0-255) grouped round the most used ones (the lower colour first on
/// a tie), each colour going to the nearest within 12 a channel; the groups two levels or more share,
/// with those levels. But the group of e05 and sdm_e40 (#627491, sdm_e40's), which Grey stands for
/// (e05's own, 9 of 255 less blue). The names are the demo's.
const PALETTE: [(&str, [u8; 3], &str); 9] = [
    ("Olive", [60, 63, 43], "e06 e10 m01_a m01_b m05_a m05_b m05_c m05_d m05_x m05_y mp4 sdm_e10"),
    ("Night blue", [1, 4, 24], "m09_a m09_b m09_c m09_x m14_a m14_b m14_c m14_d mp1"),
    ("Ember", [61, 22, 3], "e13 m07_a m07_b sdm_e13"),
    ("Dark violet", [21, 18, 33], "e01 e23 sdm_e01"),
    ("Violet", [45, 35, 73], "m03_a m03_b m03_c"),
    ("Brown", [77, 60, 46], "m04_a m04_c mp7"),
    ("Dark earth", [37, 24, 20], "m02_a m02_b"),
    ("Rust", [95, 43, 14], "m07_c sdm_m07"),
    ("Haze blue", [123, 148, 179], "m08_a m08_b"),
];
/// The test floor's grey-blue as a colour preset's name (after the quick picks).
const TEST_COLOUR: &str = "Grey-blue";
/// The big swatch's horizon (`swatch`): the share of the picture over it, the fog's colour alone. The
/// demo's.
const HORIZON: f32 = 0.45;
/// The ground under the swatch's horizon, near (sRGB 0-255): the test floor's checker's middle grey
/// (play.rs `test_floor`: 108 114 112 between its 120 and 96 squares). The demo's.
const SWATCH_GROUND: [f32; 3] = [108.0, 114.0, 112.0];
/// The small swatch's frame (sRGB 0-255), so a dark fog shows on the browser's dark background. The
/// demo's.
const SWATCH_FRAME: [f32; 3] = [120.0, 124.0, 130.0];
/// How high over the horizon the band (`FogBand`) is the fog's colour alone (degrees up from the
/// camera's level). A guess, set by eye on sdm_e34's sky over the flat map, whose background colour
/// shows under its panorama from the floor's edge to 3.3 degrees up (from the edit camera 4 m over the
/// floor): solid to 3 degrees, the band covers it all but a sliver it mostly covers too. Tried against
/// 0.5 and 1.5 (to 8, 10 and 12 degrees), which left a brown line under Dark and a pale one under Grey
/// where the background meets the panorama.
const BAND_SOLID: f32 = 3.0;
/// How high it reaches (degrees up), fading from BAND_SOLID (`band_alpha`): a guess set by eye with
/// BAND_SOLID, over the panorama's foot.
const BAND_TOP: f32 = 10.0;
/// The band's rows that fade it, from BAND_SOLID to BAND_TOP (its alpha is the vertices', in straight
/// lines between them). The demo's.
const BAND_FADE_ROWS: usize = 8;
/// The band's columns round the camera. The demo's: at 64, a side strays from the circle by 0.12 % of
/// its distance.
const BAND_COLUMNS: usize = 64;
/// How far out the band sits, past the fog's end (x its end distance; `band_reach`): where the ground
/// under it is all fog already. The demo's.
const BAND_PAST_END: f32 = 1.05;
/// How far in from the nearest solid sky layer over the horizon the band sits (x its distance;
/// `band_reach`): within the sides between the layer's vertices (a ring of 12 sides comes in to 0.966
/// of its vertices' distance). The demo's.
const BAND_SKY_MARGIN: f32 = 0.9;
/// The band's place among the see-through things (its material's `depth_bias`, which bevy adds to the
/// distance it sorts them by; its depth test unbiased, as the sky's: `Lamps::layer_bias`): after the
/// sky's layers (level_scene.rs SKY_SORT, -2e6 and 10 more a layer) and before the terrain's layers
/// (TERRAIN_LAYER_SORT, -1e6) and everything else, so it lies over the sky and under all the world's.
const BAND_SORT: f32 = TERRAIN_LAYER_SORT - 1.0e5;

/// A fog as the demo draws it (bevy's linear `DistanceFog`, as a level's is drawn): whether it's on, its
/// colour (sRGB, 0-1 a channel) and where it starts and ends (m from the camera).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Fog {
    pub(super) on: bool,
    pub(super) colour: [f32; 3],
    pub(super) start: f32,
    pub(super) end: f32,
}

/// A level's fog as its level file sets it (`Level::fog`, `Level::fog_of`): its colour (0-1), start and
/// end (m).
type LevelFog = ([f32; 3], f32, f32);

/// The flat test map's own fog with the map editor's ground `size` m a side on it (None: no ground; #693,
/// the product owner's decision of 2026-12-11: "on a created map, the fog's end grows with the ground's
/// size so the whole map can be seen; today's sizes keep today's fog"): TEST_FOG with none, or one up to
/// TEST_FOG_UP_TO; past it, TEST_FOG's colour, ending at the first of DISTANCES at or past the ground's
/// diagonal (size x sqrt 2, the farthest one point of the ground is from another: from anywhere on it,
/// the whole ground is nearer than the fog's end, so none of it is fog alone) and starting at the last
/// of DISTANCES at or under TEST_FOG's share of its end (25 of 90: as near the eye as clear, as the test
/// map's own), so the view's buttons step on from it. 256 m: 100 to 400 m; 384 m: 150 to 600; 512 m: 200
/// to 800; 768 m: 300 to 1200; 1024 m: 400 to 1500, within MAX_DISTANCE (a fog set from it is one a map
/// file can keep, `check`). The rule and the steps are the demo's.
pub(super) fn ground_fog(size: Option<f32>) -> Fog {
    let Some(size) = size.filter(|&s| s > TEST_FOG_UP_TO) else { return TEST_FOG };
    let diagonal = size * std::f32::consts::SQRT_2;
    let end = DISTANCES.iter().copied().find(|&d| d >= diagonal).unwrap_or(MAX_DISTANCE);
    let near = end * TEST_FOG.start / TEST_FOG.end;
    let start = DISTANCES.iter().copied().rev().find(|&d| d <= near).unwrap_or(0.0);
    Fog { start, end, ..TEST_FOG }
}

impl Fog {
    /// A level's fog, on.
    fn of_level((colour, start, end): LevelFog) -> Fog {
        Fog { on: true, colour, start, end }
    }

    /// The camera's component for it, as play.rs `setup` makes a level's: on, linear from `start` to
    /// `end`, bevy's defaults for the rest (no light scattering). Off, a fog that never reaches: its
    /// colour's alpha 0 and its distances OFF_START and OFF_END, so it lays nothing anywhere (bevy's
    /// `linear_fog` mixes by the alpha times the share, play_fx.rs `fog_at` gives the share 0), and the
    /// camera keeps a `DistanceFog` (see OFF_START).
    pub(super) fn distance_fog(&self) -> DistanceFog {
        let [r, g, b] = self.colour;
        if self.on {
            DistanceFog { color: Color::srgb(r, g, b), falloff: FogFalloff::Linear { start: self.start, end: self.end }, ..default() }
        } else {
            DistanceFog { color: Color::srgba(r, g, b, 0.0), falloff: FogFalloff::Linear { start: OFF_START, end: OFF_END }, ..default() }
        }
    }

    /// Whether the camera's `f` is this fog's (`distance_fog`, to the bit).
    fn drawn_as(&self, f: &DistanceFog) -> bool {
        let made = self.distance_fog();
        f.color == made.color && f.directional_light_color == made.directional_light_color
            && f.directional_light_exponent == made.directional_light_exponent
            && matches!((&f.falloff, &made.falloff), (FogFalloff::Linear { start: a, end: b }, FogFalloff::Linear { start: c, end: d }) if a == c && b == d)
    }

    /// "#788ca8, 25 to 90 m", with " (off)" after it when it's off.
    pub(super) fn words(&self) -> String {
        format!("{}, {} to {} m{}", hex(self.colour), metres(self.start), metres(self.end), if self.on { "" } else { " (off)" })
    }
}

/// A colour as "#rrggbb" (its 0-1 values x 255, rounded).
fn hex(c: [f32; 3]) -> String {
    let [r, g, b] = rgb8(c);
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// A colour (0-1 a channel) as 8 bits a channel, rounded.
fn rgb8(c: [f32; 3]) -> [u8; 3] {
    c.map(|x| (x.clamp(0.0, 1.0) * 255.0).round() as u8)
}

/// A colour of 8 bits a channel (a level's `<color>`) as 0-1 a channel, as bf/level.rs makes a level's.
fn rgb_of(c: [u8; 3]) -> [f32; 3] {
    c.map(|x| x as f32 / 255.0)
}

/// A distance in words: whole metres, else to a tenth.
fn metres(m: f32) -> String {
    if (m - m.round()).abs() < 1e-3 { format!("{m:.0}") } else { format!("{m:.1}") }
}

/// Why `f` isn't a fog the editor could have made, if it isn't (a map file's, before it's loaded:
/// play_editor_maps.rs): a colour of three numbers from 0 to 1, a start from 0 and an end past it, up to
/// MAX_DISTANCE.
pub(super) fn check(f: &Fog) -> Result<(), String> {
    if !f.colour.iter().all(|c| (0.0..=1.0).contains(c)) {
        return Err(format!("its colour {:?} isn't three numbers from 0 to 1", f.colour));
    }
    if !(0.0..=MAX_DISTANCE).contains(&f.start) || !(0.0..=MAX_DISTANCE).contains(&f.end) {
        return Err(format!("its start {} m and end {} m aren't from 0 to {MAX_DISTANCE} m", f.start, f.end));
    }
    if f.start >= f.end {
        return Err(format!("its start {} m isn't nearer than its end {} m", f.start, f.end));
    }
    Ok(())
}

/// The map file's `fog` (play_editor_maps.rs; viewer/docs/editor.md "The file"): `on`, `colour` (red,
/// green, blue, 0 to 1 each), `start` and `end` (m).
pub(super) fn to_json(f: &Fog) -> Value {
    Value::object(vec![("on", Value::Bool(f.on)), ("colour", Value::Array(f.colour.iter().map(|&c| Value::f32(c)).collect())),
                       ("start", Value::f32(f.start)), ("end", Value::f32(f.end))])
}

/// A map file's `fog` read (`to_json`'s members; `on` missing: true) and checked (`check`), or why not.
pub(super) fn from_json(v: &Value) -> Result<Fog, String> {
    if v.members().is_none() {
        return Err("it isn't an object of on, colour, start and end".into());
    }
    let on = match v.get("on") {
        None | Some(Value::Null) => true,
        Some(x) => x.as_bool().ok_or("its on isn't true or false")?,
    };
    let colour: Vec<f32> = v.get("colour").and_then(Value::items).filter(|a| a.len() == 3)
        .and_then(|a| a.iter().map(Value::as_f32).collect()).ok_or("its colour isn't three numbers")?;
    let number = |k: &str| v.get(k).and_then(Value::as_f32).ok_or_else(|| format!("its {k} isn't a number"));
    let fog = Fog { on, colour: [colour[0], colour[1], colour[2]], start: number("start")?, end: number("end")? };
    check(&fog)?;
    Ok(fog)
}

/// The map's fog (see the module's notes): the map it's of (`Session::maps`), its own and the one set on
/// it.
#[derive(Resource, Default)]
pub(super) struct MapFog {
    map: usize,
    own: Option<Fog>,
    set: Option<Fog>,
}

impl MapFog {
    /// The fog the map is drawn with (on or off): the one set on it, else its own; None: none at all (a
    /// level without one, with nothing set).
    pub(super) fn now(&self) -> Option<Fog> {
        self.set.or(self.own)
    }

    /// The fog set on the map, which its map file saves (None: its own).
    pub(super) fn set(&self) -> Option<Fog> {
        self.set
    }

    /// A map file's fog, set on the map as it loads (play_editor_maps.rs `load_start`).
    pub(super) fn load(&mut self, fog: Fog) {
        self.set = Some(fog);
    }

    /// The map's own fog, the one it's drawn with while nothing is set on it (each new map's, `fog_tool`):
    /// #693's hook for the fog a bigger created map is to have for its ground's size. A fog set on the
    /// map stays in its place.
    pub(super) fn set_own(&mut self, own: Option<Fog>) {
        self.own = own;
    }

    /// The fog in words for the notes: "#788ca8, 25 to 90 m (this map's own)", "none (this map's own)".
    pub(super) fn words(&self) -> String {
        let fog = self.now().map_or("none".to_string(), |f| f.words());
        if self.set.is_some() { fog } else { format!("{fog} (this map's own)") }
    }

    /// The fog the band over the horizon is drawn for (`FogBand`): one set on the map, on, and not its
    /// own. None for the map's own fog, which a level's data made for its own sky (and the test floor's
    /// has none): the frames of a map with nothing set stay as they were.
    fn band(&self) -> Option<Fog> {
        self.set.filter(|f| f.on && Some(*f) != self.own)
    }
}

/// The band of the fog's colour over the horizon (the product owner's ask of 2026-12-11, #699): with a
/// fog set on the map (`MapFog::band`), the foot of the sky is that colour, fading out over it, so the
/// far ground, fogged to the colour, meets the sky without a seam (Dark's black ground under sdm_e34's
/// sky met its beige background in a hard line). The demo's own: the game draws its sky without fog,
/// each level's fog colour chosen for its own sky. A piece of a sphere round the camera (`band_mesh`:
/// from straight down to BAND_TOP over the horizon), BAND_PAST_END past the fog's end (`band_reach`),
/// drawn in the fog's colour unlit and unfogged, blended by its vertices' alpha (`band_alpha`), after
/// the sky's layers and before everything else see-through (BAND_SORT), and behind every solid thing
/// nearer than it (its depth test): where it lies over the ground, the ground is all fog already.
#[derive(Component)]
struct FogBand;

/// What a row of the fog view's list gives when it's taken.
#[derive(Clone, Debug, PartialEq)]
enum Does {
    /// the map's own fog again
    Own,
    /// the colour of the chosen sky's level's fog
    Sky,
    /// a colour (a preset's)
    Colour([f32; 3]),
    /// a level's whole fog, by its zone
    Level(String),
}

/// A row of the fog view: what the browser shows, and what it gives.
struct Row {
    row: ListRow,
    does: Does,
}

/// The levels' fogs read on a thread (`scan`): each level's zone and its fog (None: none, or its level
/// file wasn't read), and how long it took (s).
type Scan = (Vec<(String, Option<LevelFog>)>, f32);

/// The fog view's state (edit mode's; see the module's notes): whether it shows (the Sky tool's), its
/// pick, the Sky tool's requests play_testworld.rs passed on while it shows, its rows and what they were
/// made from, and the session's levels' fogs (read once: `scan`, or a level alone as a hook or a row
/// needs it), and the swatches made (by colour); and the band over the horizon's mesh and material (made
/// once a session, `band`), the colour its material has and whether it shows.
#[derive(Resource, Default)]
pub(super) struct FogTool {
    band_mesh: Option<Handle<Mesh>>,
    band_material: Option<Handle<LevelMaterial>>,
    band_colour: Option<[f32; 3]>,
    band_shown: bool,
    pub(super) view: bool,
    pick: usize,
    /// the Sky tool's row asked for and button pressed this frame, while the view shows
    /// (play_testworld.rs `world_menus` takes them off the screen and puts them here)
    pub(super) asked: (Option<Ask>, Option<usize>),
    rows: Vec<Row>,
    /// what `rows` were made from (`rows_key`): made again when it changes
    made_from: String,
    /// the levels' fogs read so far, by zone (None: no fog)
    levels: HashMap<String, Option<LevelFog>>,
    /// whether the scan of every level is in, and its thread while it runs
    listed: bool,
    scan: Option<Mutex<Receiver<Scan>>>,
    swatches: HashMap<[u8; 3], Thumb>,
}

/// The fog's schedule: after the ground's (`GroundUpdate`) and before the map files' (`MapsUpdate`, so a
/// new map's reset comes before a load sets the file's fog), outside `Update` (a system added there moves
/// the order of unrelated ones: play_editor_select.rs `SelectUpdate`). The Sky tool's requests are passed
/// on from `Update` (play_testworld.rs `world_menus`), so the screen's drop at its frame's end
/// (play_editor_screen.rs `ToolLists::drop_untaken`) never meets them.
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub struct FogUpdate;

/// The fog's state and its system, in `FogUpdate` each frame of a test session. Added after
/// play_editor_maps.rs's plugin (its schedule goes in before that one's).
pub fn plugin(app: &mut App) {
    app.init_schedule(FogUpdate);
    app.world_mut().resource_mut::<MainScheduleOrder>().insert_before(super::editor_maps::MapsUpdate, FogUpdate);
    app.init_resource::<MapFog>().init_resource::<FogTool>()
        .add_systems(FogUpdate, fog_tool.run_if(super::testtools::active));
}

/// How an edit changes a distance: a step nearer, a step farther, or to a value.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Amount {
    Less,
    More,
    To(f32),
}

/// An edit, from a row, a button, Enter or BF_EDITOR_FOG.
#[derive(Clone, Debug, PartialEq)]
enum Op {
    /// on (Some(true)), off, or the other of the two (None)
    On(Option<bool>),
    /// the map's own fog again
    Own,
    /// a level's whole fog, by its zone or a word of its name
    Level(String),
    /// the colour alone
    Colour([f32; 3]),
    /// a colour preset by its place in the list's colours after the sky's level's (0 Grey and 1 Dark,
    /// QUICK's; 2 the test floor's; then PALETTE's), or by its name
    Palette(String),
    /// the chosen sky's level's fog colour
    Sky,
    /// a channel (0 red, 1 green, 2 blue) a CHANNEL_STEP down (false) or up
    Channel(usize, bool),
    Start(Amount),
    End(Amount),
    /// the fog view shown (the Sky tool opened on it), or turned back to the skies
    View(bool),
    /// the view's row taken (a click, Enter)
    Row(usize),
}

impl Op {
    /// The edits BF_EDITOR_FOG's entry names (its word and values: the module's notes); none, and a line
    /// saying so, for one it doesn't read.
    fn read(word: &str, args: &[String]) -> Vec<Op> {
        let num = |i: usize| args.get(i).and_then(|x| x.trim().parse::<f32>().ok()).filter(|x| x.is_finite());
        let first = args.first().map(|a| a.trim().to_ascii_lowercase()).unwrap_or_default();
        let amount = || match first.as_str() {
            "+" | "more" | "farther" => Some(Amount::More),
            "-" | "less" | "nearer" => Some(Amount::Less),
            _ => num(0).map(Amount::To),
        };
        let step = || match first.as_str() {
            "+" | "up" | "more" => Some(true),
            "-" | "down" | "less" => Some(false),
            _ => None,
        };
        let op = match word {
            "on" => Some(Op::On(Some(true))),
            "off" => Some(Op::On(Some(false))),
            "toggle" => Some(Op::On(None)),
            "own" | "map" => Some(Op::Own),
            "as" | "level" => (!first.is_empty()).then(|| Op::Level(first.clone())),
            "colour" | "color" => match (num(0), num(1), num(2)) {
                (Some(r), Some(g), Some(b)) => {
                    // (0-255 when one is over 1, as a level's <color> writes it)
                    let scale = if [r, g, b].iter().any(|&c| c > 1.0) { 255.0 } else { 1.0 };
                    Some(Op::Colour([r, g, b].map(|c| (c / scale).clamp(0.0, 1.0))))
                }
                _ => None,
            },
            "palette" | "preset" => (!first.is_empty()).then(|| Op::Palette(first.clone())),
            "sky" => Some(Op::Sky),
            "red" => step().map(|up| Op::Channel(0, up)),
            "green" => step().map(|up| Op::Channel(1, up)),
            "blue" => step().map(|up| Op::Channel(2, up)),
            "start" => amount().map(Op::Start),
            "end" => amount().map(Op::End),
            "view" => Some(Op::View(!matches!(first.as_str(), "off" | "0" | "false" | "close"))),
            _ => None,
        };
        if op.is_none() {
            println!("test tools: BF_EDITOR_FOG: {word} {args:?}? (on, off, toggle, own, as, colour, palette, sky, red, green, blue, start, end, view)");
        }
        op.into_iter().collect()
    }
}

/// The step after `now` through DISTANCES, farther (`up`) or nearer; None past the last or before the
/// first.
fn step_distance(now: f32, up: bool) -> Option<f32> {
    if up {
        DISTANCES.iter().copied().find(|&d| d > now + 1e-3)
    } else {
        DISTANCES.iter().rev().copied().find(|&d| d < now - 1e-3)
    }
}

/// The fog's start moved (`a`), its end taken along past it where the start would reach it; Err: why it
/// can't (at its nearest or farthest: a step farther with the end at the farthest and the start a step
/// short of it, where it already is, is one it can't take).
fn move_start(f: &mut Fog, a: Amount) -> Result<(), String> {
    const FARTHEST: &str = "The fog starts as far as it can";
    let start = match a {
        Amount::More => step_distance(f.start, true).ok_or(FARTHEST)?,
        Amount::Less => step_distance(f.start, false).ok_or("The fog starts at the camera already")?,
        Amount::To(v) => v.clamp(0.0, MAX_DISTANCE),
    };
    let (start, end) = if start < f.end - 1e-3 {
        (start, f.end)
    } else {
        match step_distance(start, true) {
            Some(end) => (start, end),
            // (at the farthest: the start a step short of it)
            None => (step_distance(MAX_DISTANCE, false).unwrap_or(0.0), MAX_DISTANCE),
        }
    };
    if matches!(a, Amount::More) && (start, end) == (f.start, f.end) {
        return Err(FARTHEST.into());
    }
    (f.start, f.end) = (start, end);
    Ok(())
}

/// The fog's end moved (`a`), its start taken along before it where the end would reach it; Err: why it
/// can't (at its nearest or farthest).
fn move_end(f: &mut Fog, a: Amount) -> Result<(), String> {
    let end = match a {
        Amount::More => step_distance(f.end, true).ok_or("The fog ends as far as it can")?,
        Amount::Less => step_distance(f.end, false).filter(|&e| e > 0.0).ok_or("The fog ends as near as it can")?,
        Amount::To(v) => v.clamp(DISTANCES[1], MAX_DISTANCE),
    };
    if end <= f.start + 1e-3 {
        f.start = step_distance(end, false).unwrap_or(0.0);
    }
    f.end = end;
    Ok(())
}

/// A channel of `c` a CHANNEL_STEP of 255 down or up, held to 0-255 and kept on the 255 steps a level's
/// colour is written in.
fn step_channel(c: f32, up: bool) -> f32 {
    let now = (c.clamp(0.0, 1.0) * 255.0).round() as i32;
    (now + if up { CHANNEL_STEP } else { -CHANNEL_STEP }).clamp(0, 255) as f32 / 255.0
}

/// A colour preset by a hook's word: its place after the sky's level's (0 and 1 QUICK's Grey and Dark,
/// 2 the test floor's grey-blue, then PALETTE's), else its name in any case, else the first whose name
/// has the word in it.
fn palette_named(word: &str) -> Option<(String, [f32; 3])> {
    let all: Vec<(&str, [f32; 3])> = QUICK.iter().map(|p| (p.0, rgb_of(p.1))).chain(std::iter::once((TEST_COLOUR, TEST_FOG.colour)))
        .chain(PALETTE.iter().map(|p| (p.0, rgb_of(p.1)))).collect();
    let w = word.trim().to_ascii_lowercase();
    let i = w.parse::<usize>().ok().filter(|&i| i < all.len())
        .or_else(|| all.iter().position(|p| p.0.to_ascii_lowercase() == w))
        .or_else(|| (!w.is_empty()).then(|| all.iter().position(|p| p.0.to_ascii_lowercase().contains(&w))).flatten())?;
    Some((all[i].0.to_string(), all[i].1))
}

/// The levels the fog view lists, with their game names and groups (play_testworld.rs `level_list`: the
/// level tool's, but the test map).
fn levels(game: &Game) -> Vec<super::testworld::Entry> {
    super::testworld::level_list(game).into_iter().filter(|e| e.zone != "flat").collect()
}

/// A level by a hook's word: its zone, else the first whose game name has the word in it (any case).
fn find_level(game: &Game, word: &str) -> Option<String> {
    let w = word.trim().to_ascii_lowercase();
    let all = levels(game);
    all.iter().find(|e| e.zone == w).or_else(|| all.iter().find(|e| !w.is_empty() && e.title.to_ascii_lowercase().contains(&w))).map(|e| e.zone.clone())
}

/// Reads each level's fog from its level file alone (`Game::level_file_of`, `Level::fog_of`), on a
/// thread: the fog view's level rows.
fn scan(schemas: SchemaSet, zones: Vec<String>) -> Mutex<Receiver<Scan>> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let t = std::time::Instant::now();
        let dir = data_dir();
        let out = zones.into_iter().map(|z| {
            let fog = Game::level_file_of(&schemas, &dir, &z).ok().flatten().and_then(|root| Level::fog_of(&root));
            (z, fog)
        }).collect();
        let _ = tx.send((out, t.elapsed().as_secs_f32()));
    });
    Mutex::new(rx)
}

impl FogTool {
    /// Level `zone`'s fog: read already (the scan's, or an earlier read), else read now from its level
    /// file alone (a hook's `as`, a row taken before the scan is in: a few hundredths of a second).
    fn level_fog(&mut self, game: &Game, zone: &str) -> Result<Option<LevelFog>, String> {
        if let Some(f) = self.levels.get(zone) {
            return Ok(*f);
        }
        let root = Game::level_file_of(&game.schemas, &data_dir(), zone)?.ok_or_else(|| format!("{zone} has no level file"))?;
        let fog = Level::fog_of(&root);
        self.levels.insert(zone.to_string(), fog);
        Ok(fog)
    }

    /// The swatch of colour `c` (`swatch`), made once a colour for the session.
    fn swatch(&mut self, c: [f32; 3], images: &mut Assets<Image>) -> Thumb {
        self.swatches.entry(rgb8(c)).or_insert_with(|| Thumb::Made {
            big: images.add(picture_image(swatch(c, THUMB_PX), THUMB_PX, RenderAssetUsages::RENDER_WORLD)),
            small: images.add(picture_image(swatch(c, SMALL_PX), SMALL_PX, RenderAssetUsages::RENDER_WORLD)),
        }).clone()
    }
}

/// A fog colour's picture, `size` px a side (RGBA, sRGB): the big one (THUMB_PX) a view over flat ground
/// into the fog, the colour alone over the horizon (HORIZON) and under it the ground (SWATCH_GROUND) going
/// into the colour toward the horizon; the small one (SMALL_PX, a list row's) the colour framed
/// (SWATCH_FRAME), so a dark fog shows on the browser's background. The demo's.
fn swatch(c: [f32; 3], size: u32) -> Vec<u8> {
    let fog = c.map(|x| x.clamp(0.0, 1.0) * 255.0);
    let small = size <= SMALL_PX;
    let horizon = HORIZON * size as f32;
    let mut px = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let rgb: [f32; 3] = if small {
                let edge = x == 0 || y == 0 || x == size - 1 || y == size - 1;
                if edge { SWATCH_FRAME } else { fog }
            } else if (y as f32 + 0.5) < horizon {
                fog
            } else {
                // (the share of fog: all of it at the horizon, none at the picture's foot, more of it
                // farther, as a ground's rows go away from the eye)
                let near = (y as f32 + 0.5 - horizon) / (size as f32 - horizon);
                let k = (1.0 - near).powi(2);
                std::array::from_fn(|i| SWATCH_GROUND[i] + (fog[i] - SWATCH_GROUND[i]) * k)
            };
            px.extend(rgb.map(|v| v.round().clamp(0.0, 255.0) as u8));
            px.push(255);
        }
    }
    px
}

/// What the fog's system reads: the keys, the hooks, the clock (the controlled character's, the
/// stand-in's in edit mode), the map's level and name, the session's count of maps, the game's data (the
/// levels' list and their files), the sky chosen (play_testworld.rs `World::picked`) and the map
/// editor's ground (#693: its size, `ground_fog`).
#[derive(SystemParam)]
struct Input<'w> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    script: Res<'w, Script>,
    player: Res<'w, Player>,
    map: Res<'w, MapLevel>,
    current: Res<'w, CurrentMap>,
    session: Res<'w, Session>,
    game: Res<'w, GameData>,
    world: Res<'w, super::testworld::World>,
    ground: Res<'w, super::editor_ground::Ground>,
}

/// What it changes: the tools (the Sky tool opened on the view), the screen's lists, the status bar, the
/// swatches' images, the camera's fog and its reach (and its place, the band's centre), and the band over
/// the horizon (its mesh, material and lights' buffer, made once; the sky's layers it keeps inside).
#[derive(SystemParam)]
struct Making<'w, 's> {
    commands: Commands<'w, 's>,
    tools: ResMut<'w, Tools>,
    seam: ResMut<'w, ToolLists>,
    status: ResMut<'w, UsePanel>,
    images: ResMut<'w, Assets<Image>>,
    cameras: Query<'w, 's, (Entity, Option<&'static mut DistanceFog>, &'static mut Projection, &'static Transform), With<MainCamera>>,
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: ResMut<'w, Assets<LevelMaterial>>,
    buffers: ResMut<'w, Assets<ShaderStorageBuffer>>,
    bands: Query<'w, 's, (&'static mut Transform, &'static mut Visibility), (With<FogBand>, Without<MainCamera>)>,
    skies: Query<'w, 's, (&'static Mesh3d, &'static MeshMaterial3d<LevelMaterial>, &'static GlobalTransform), With<SkyLayer>>,
}

/// The fog each frame of a test session (see the module's notes): a new map's own fog (nothing set, the
/// view turned back); the levels' scan taken in; the hooks, and with the view showing its row and button
/// and Enter, made into edits and done in turn; the view turned back with the Sky tool closed or out of
/// edit mode; the view's list, pick, buttons and note; the camera's fog made the map's; and the band over
/// the horizon (`band`).
fn fog_tool(mut fog: ResMut<MapFog>, mut tool: ResMut<FogTool>, input: Input, mut making: Making) {
    let (fog, t) = (&mut *fog, &mut *tool);
    let log = std::env::var("BF_TOOLS_LOG").is_ok();
    let now = super::editor_freeze::hooks_clock(&input.player);
    // a new map: its own fog, nothing set on it (a level's from its data, as `setup` gave its camera; the
    // flat floor's TEST_FOG). (A new session, the main menu's EDITOR, counts its maps from 1 again,
    // play_editor.rs `open_from_menu`: its `Session` is new, so changed, as each map's count is.)
    if fog.map != input.session.maps || input.session.is_changed() {
        *fog = MapFog { map: input.session.maps, ..default() };
        fog.set_own(match &input.map.0 {
            Some(level) => level.fog.map(Fog::of_level),
            None => Some(TEST_FOG),
        });
        t.view = false;
        t.pick = 0;
        t.asked = (None, None);
        t.made_from.clear();
    }
    // (#693) the flat test map's own fog for the size of the ground on it (`ground_fog`: TEST_FOG up to
    // 192 m): the map's own, so a fog set on the map keeps its place
    if input.map.0.is_none() {
        let own = Some(ground_fog(input.ground.shape().map(|s| s.grid.spacing * s.grid.cells as f32)));
        if fog.own != own {
            if log {
                println!("t {now:.2}: fog: the map's own fog is now {} (its ground's size)", own.map_or(String::new(), |f| f.words()));
            }
            fog.set_own(own);
        }
    }
    // the levels' scan, once in (a thread that ended without its list gives none, so the view's list
    // doesn't wait on it for ever: play_editor_paint.rs `poll`)
    let got = t.scan.as_ref().and_then(|r| super::editor_paint::poll(r, || (vec![], 0.0)));
    if let Some((found, secs)) = got {
        let n = found.iter().filter(|f| f.1.is_some()).count();
        println!("test tools: fogs of {} levels, {n} with a fog, listed in {secs:.1} s", found.len());
        t.levels.extend(found);
        t.listed = true;
        t.scan = None;
    }
    let edit = making.tools.edit;
    let shows = edit && making.tools.panel == Panel::Sky && t.view;
    // the edits: the hooks, then the view's row (a click, or Enter, takes the pick; Up / Down move it) and
    // button, passed on by play_testworld.rs
    let mut ops: Vec<Op> = vec![];
    for h in &input.script.now {
        if let Hook::EditorFog(word, args) = h {
            ops.extend(Op::read(word, args));
        }
    }
    let (want, press) = std::mem::take(&mut t.asked);
    if shows {
        let mut take = input.keys.just_pressed(KeyCode::Enter);
        match want {
            Some(Ask::Move(i)) => t.pick = i,
            Some(Ask::Click(i)) => {
                t.pick = i;
                take = true;
            }
            None => {}
        }
        if take {
            ops.push(Op::Row(t.pick));
        }
        if let Some(b) = press {
            match buttons(fog.now()).into_iter().nth(b) {
                Some((_, op)) => ops.push(op),
                None => println!("test tools: the fog view has no button {b}"),
            }
        }
    }
    let say = |s: String, status: &mut UsePanel| {
        if log {
            println!("t {now:.2}: fog: {s}");
        }
        status.message = Some((s, MESSAGE_TIME));
    };
    for op in ops {
        if log {
            println!("t {now:.2}: fog: edit {op:?}");
        }
        if let Some(s) = apply(op, fog, t, &input, &mut making.tools, edit) {
            say(s, &mut making.status);
        }
    }
    // (the view is the Sky tool's, in edit mode: it goes with it)
    if !edit || making.tools.panel != Panel::Sky {
        t.view = false;
    }
    if edit && making.tools.panel == Panel::Sky && t.view {
        if !t.listed && t.scan.is_none() {
            let zones = levels(&input.game.0).into_iter().map(|e| e.zone).collect();
            t.scan = Some(scan(input.game.0.schemas.clone(), zones));
        }
        publish(fog, t, &input, &mut making);
    }
    apply_fog(fog, &mut making, log, now);
    band(fog, t, &mut making, log, now);
}

/// The chosen sky's level (play_testworld.rs `World::picked`: a level's sky picked, else on a level the
/// level's own; none on the flat floor with none picked, or with "none" picked).
fn sky_level(input: &Input) -> Option<String> {
    match input.world.picked().0 {
        Some("none") => None,
        Some("map") | None => (input.current.0 != "flat").then(|| input.current.0.clone()),
        Some(z) => Some(z.to_string()),
    }
}

/// Does an edit (see `Op`) on the map's fog and says what it did (the status bar's line), or what it
/// couldn't. A change but Off turns the fog on (the change shows).
fn apply(op: Op, fog: &mut MapFog, t: &mut FogTool, input: &Input, tools: &mut Tools, edit: bool) -> Option<String> {
    let game = &input.game.0;
    // (the map's fog now, else none: the test floor's, off)
    let base = fog.now().unwrap_or(Fog { on: false, ..TEST_FOG });
    let set = |fog: &mut MapFog, f: Fog, what: &str| {
        fog.set = Some(f);
        Some(if f.on { format!("Fog{what}: {}", f.words()) } else { format!("Fog off{what}") })
    };
    match op {
        Op::On(b) => {
            let on = b.unwrap_or(!base.on);
            set(fog, Fog { on, ..base }, "")
        }
        Op::Own => {
            fog.set = None;
            Some(format!("Fog: {}", fog.words()))
        }
        Op::Level(word) => {
            let Some(zone) = find_level(game, &word) else { return Some(format!("No level {word} to take the fog of")) };
            match t.level_fog(game, &zone) {
                Ok(Some(f)) => set(fog, Fog::of_level(f), &format!(" as {zone}")),
                Ok(None) => Some(format!("{zone} has no fog")),
                Err(why) => {
                    eprintln!("fog: no fog from {zone}: {why}");
                    Some(format!("No fog from {zone}"))
                }
            }
        }
        Op::Colour(c) => set(fog, Fog { on: true, colour: c, ..base }, ""),
        Op::Palette(word) => match palette_named(&word) {
            Some((name, c)) => set(fog, Fog { on: true, colour: c, ..base }, &format!(" {name}")),
            None => Some(format!("No colour preset {word}")),
        },
        Op::Sky => {
            let Some(zone) = sky_level(input) else { return Some("No sky of a level is chosen (the sky tool)".into()) };
            match t.level_fog(game, &zone) {
                Ok(Some((c, ..))) => set(fog, Fog { on: true, colour: c, ..base }, &format!(" in {zone}'s colour")),
                Ok(None) => Some(format!("{zone} has no fog")),
                Err(why) => {
                    eprintln!("fog: no fog from {zone}: {why}");
                    Some(format!("No fog from {zone}"))
                }
            }
        }
        Op::Channel(k, up) => {
            let mut f = Fog { on: true, ..base };
            f.colour[k] = step_channel(f.colour[k], up);
            set(fog, f, "")
        }
        Op::Start(a) | Op::End(a) => {
            let mut f = Fog { on: true, ..base };
            let moved = if matches!(op, Op::Start(_)) { move_start(&mut f, a) } else { move_end(&mut f, a) };
            match moved {
                Ok(()) => set(fog, f, ""),
                Err(why) => Some(why),
            }
        }
        Op::View(show) if edit => {
            t.view = show;
            if show {
                tools.panel = Panel::Sky;
            }
            None
        }
        Op::View(_) => {
            println!("test tools: the fog view is edit mode's (the Sky tool's)");
            None
        }
        Op::Row(i) => {
            let Some(does) = t.rows.get(i).map(|r| r.does.clone()) else { return Some(format!("No row {i} in the fog's list (it has {})", t.rows.len())) };
            t.pick = i;
            let op = match does {
                Does::Own => Op::Own,
                Does::Sky => Op::Sky,
                Does::Colour(c) => Op::Colour(c),
                Does::Level(z) => Op::Level(z),
            };
            apply(op, fog, t, input, tools, edit)
        }
    }
}

/// The view's buttons (play_editor_screen.rs `ToolButton`) and the edit each does, two to a row: the fog
/// on or off (lit while on) and back to the skies; red, green and blue a step down and up; the start and
/// the end a step nearer and farther.
fn buttons(now: Option<Fog>) -> Vec<(ToolButton, Op)> {
    let b = |text: &str, on: bool, op: Op| (ToolButton { text: text.into(), on }, op);
    let on = now.is_some_and(|f| f.on);
    vec![b(if on { "Fog: on" } else { "Fog: off" }, on, Op::On(None)), b("Back (Esc)", false, Op::View(false)),
         b("Red -", false, Op::Channel(0, false)), b("Red +", false, Op::Channel(0, true)),
         b("Green -", false, Op::Channel(1, false)), b("Green +", false, Op::Channel(1, true)),
         b("Blue -", false, Op::Channel(2, false)), b("Blue +", false, Op::Channel(2, true)),
         b("Start nearer", false, Op::Start(Amount::Less)), b("Start farther", false, Op::Start(Amount::More)),
         b("End nearer", false, Op::End(Amount::Less)), b("End farther", false, Op::End(Amount::More))]
}

/// The view's rows (see the module's notes): this map's own; the colours (the chosen sky's level's, the
/// quick picks Grey and Dark, the test floor's, PALETTE); and, once read, each level's whole fog under
/// its group of the level list.
fn rows(fog: &MapFog, t: &mut FogTool, input: &Input, images: &mut Assets<Image>) -> Vec<Row> {
    let mut out = vec![];
    let own = fog.own;
    out.push(Row {
        row: ListRow { label: "this map's own".into(), detail: own.map_or("no fog".into(), |f| format!("{}-{} m", metres(f.start), metres(f.end))),
                       keys: "own map".into(), thumb: own.map_or(Thumb::Icon(Icon::Off), |f| t.swatch(f.colour, images)), ..default() },
        does: Does::Own,
    });
    let sky = sky_level(input);
    let sky_colour = sky.as_ref().and_then(|z| t.levels.get(z).copied().flatten()).map(|f| f.0);
    out.push(Row {
        row: ListRow { label: "the sky's level's".into(), category: COLOURS.into(),
                       detail: match (&sky, sky_colour) { (Some(z), Some(c)) => format!("{z} {}", hex(c)), (Some(z), None) => z.clone(), (None, _) => "no sky".into() },
                       keys: "sky chosen".into(), thumb: sky_colour.map_or(Thumb::Icon(Icon::Sky), |c| t.swatch(c, images)) },
        does: Does::Sky,
    });
    // (the quick picks, each with the level it's from: "#040302, mp6's")
    for (name, c, from) in QUICK {
        let c = rgb_of(c);
        out.push(Row {
            row: ListRow { label: name.into(), category: COLOURS.into(), detail: format!("{}, {from}'s", hex(c)), keys: format!("{} {from}", hex(c)),
                           thumb: t.swatch(c, images) },
            does: Does::Colour(c),
        });
    }
    out.push(Row {
        row: ListRow { label: TEST_COLOUR.into(), category: COLOURS.into(), detail: format!("{}, the test map's", hex(TEST_FOG.colour)),
                       keys: format!("{} test flat", hex(TEST_FOG.colour)), thumb: t.swatch(TEST_FOG.colour, images) },
        does: Does::Colour(TEST_FOG.colour),
    });
    for (name, c, of) in PALETTE {
        let c = rgb_of(c);
        let n = of.split_whitespace().count();
        out.push(Row {
            row: ListRow { label: name.into(), category: COLOURS.into(), detail: format!("{}, {n} levels", hex(c)), keys: format!("{} {of}", hex(c)),
                           thumb: t.swatch(c, images) },
            does: Does::Colour(c),
        });
    }
    if t.listed {
        for e in levels(&input.game.0) {
            let Some(Some((c, start, end))) = t.levels.get(&e.zone).copied() else { continue };
            out.push(Row {
                row: ListRow { label: format!("{}  {}", e.zone, e.title), category: e.group.to_string(), detail: format!("{}-{} m", metres(start), metres(end)),
                               keys: format!("{} fog", hex(c)), thumb: t.swatch(c, images) },
                does: Does::Level(e.zone.clone()),
            });
        }
    }
    out
}

/// The status bar's name and hints while the fog view shows (play_editor_screen.rs `ToolList::status`, in
/// place of the Sky tool's "Sky" and "a row: show that sky"). The demo's words.
const STATUS: (&str, &str) = ("Fog", "a row: take it   Esc: the skies");

/// The view on the editor's screen (play_editor_screen.rs `ToolLists`, the Sky tool's list), each frame it
/// shows: its rows (made again when what they show changes: the levels' list in, the sky chosen, the
/// map's own fog), its pick, its buttons, its note (the fog now) and the status bar's words (STATUS).
fn publish(fog: &MapFog, t: &mut FogTool, input: &Input, making: &mut Making) {
    let sky = sky_level(input);
    let key = format!("{:?} {sky:?} {:?} {}", fog.own, sky.as_ref().map(|z| t.levels.get(z).copied()), t.listed);
    let list = making.seam.of(Panel::Sky);
    if t.made_from != key || t.rows.is_empty() {
        t.rows = rows(fog, t, input, &mut making.images);
        t.made_from = key;
        list.rows_anew("fog", t.rows.iter().map(|r| r.row.clone()).collect());
    } else {
        // (the same rows: published again only if the list was another's, the skies')
        let made = &t.rows;
        list.rows_of("fog", made.len(), || made.iter().map(|r| r.row.clone()).collect());
    }
    t.pick = t.pick.min(t.rows.len().saturating_sub(1));
    list.pick = Some(t.pick);
    list.partial = !t.listed;
    list.status = Some((STATUS.0.to_string(), STATUS.1.to_string()));
    let listing = if t.listed { "" } else { "\n(listing the levels' fogs...)" };
    let note = format!("fog: {}\na level: its whole fog; a colour: the colour{listing}", fog.words());
    list.show(buttons(fog.now()).into_iter().map(|b| b.0).collect(), note);
}

/// The camera's fog made the map's (`MapFog::now`): its `DistanceFog` changed in place where it isn't the
/// map's already (a map with nothing set keeps the fog `setup` gave its camera), never taken off (a fog
/// that's off is one that never reaches: OFF_START), and put on only on a camera without one (a map
/// whose own fog is none, then one set on it: none of the game's levels is without one); the camera's
/// reach out to the fog's end where that's farther (never in; not for a fog that's off), and to the map's
/// own fog's end (#693: a big ground's, `ground_fog`, past its far corners, so they're drawn with a fog
/// set off or nearer too; a level's camera sees 5000 m, past every level's own). BF_TOOLS_LOG prints each
/// change.
fn apply_fog(fog: &MapFog, making: &mut Making, log: bool, now: f32) {
    let want = fog.now();
    let reach = [want, fog.own].into_iter().flatten().filter(|f| f.on).map(|f| f.end).fold(0.0, f32::max);
    for (e, have, mut projection, _) in &mut making.cameras {
        let changed = match (want, have) {
            (Some(f), None) => {
                making.commands.entity(e).insert(f.distance_fog());
                true
            }
            (Some(f), Some(mut d)) if !f.drawn_as(&d) => {
                *d = f.distance_fog();
                true
            }
            _ => false,
        };
        // (read first: the projection is written, and marked changed, only when it must reach farther)
        if let Projection::Perspective(p) = &*projection {
            if p.far < reach {
                if let Projection::Perspective(p) = projection.as_mut() {
                    p.far = reach;
                }
            }
        }
        if changed && log {
            let words = match want {
                Some(f) if f.on => f.words(),
                Some(_) => "off (a fog that never reaches)".to_string(),
                None => "none".to_string(),
            };
            println!("t {now:.2}: fog: the camera's fog is now {words}");
        }
    }
}

/// The band's alpha at `up` degrees over the camera's level (`FogBand`): 1 up to BAND_SOLID (and all the
/// way down), fading smoothly (a smoothstep) to 0 at BAND_TOP.
fn band_alpha(up: f32) -> f32 {
    let x = ((up - BAND_SOLID) / (BAND_TOP - BAND_SOLID)).clamp(0.0, 1.0);
    1.0 - x * x * (3.0 - 2.0 * x)
}

/// The band's mesh (`FogBand`): a piece of a sphere of radius 1 round its centre, from straight down to
/// BAND_TOP over the level, BAND_COLUMNS round, its rows (degrees up) closer together where it fades
/// (BAND_FADE_ROWS from BAND_SOLID to BAND_TOP), each vertex white with the band's alpha there
/// (`band_alpha`: the material's colour is the fog's) and its normal toward the centre. Kept in the main
/// world too (as level_scene.rs keeps the sky's meshes): the one mesh serves each map's band.
fn band_mesh() -> Mesh {
    let mut rows: Vec<f32> = vec![-90.0, -60.0, -30.0, -10.0, -3.0, 0.0, BAND_SOLID];
    rows.extend((1..=BAND_FADE_ROWS).map(|k| BAND_SOLID + (BAND_TOP - BAND_SOLID) * k as f32 / BAND_FADE_ROWS as f32));
    let (mut at, mut normals, mut colours, mut indices) = (vec![], vec![], vec![], vec![]);
    for &up in &rows {
        let (sin, cos) = up.to_radians().sin_cos();
        for c in 0..=BAND_COLUMNS {
            let (s, k) = (c as f32 / BAND_COLUMNS as f32 * std::f32::consts::TAU).sin_cos();
            let p = Vec3::new(cos * k, sin, cos * s);
            at.push(p.to_array());
            normals.push((-p).to_array());
            colours.push([1.0, 1.0, 1.0, band_alpha(up)]);
        }
    }
    let across = (BAND_COLUMNS + 1) as u32;
    for r in 0..rows.len() as u32 - 1 {
        for c in 0..BAND_COLUMNS as u32 {
            let (a, b) = (r * across + c, (r + 1) * across + c);
            indices.extend([a, b, a + 1, a + 1, b, b + 1]);
        }
    }
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
        .with_inserted_indices(Indices::U32(indices))
}

/// The band's material (`FogBand`): the level materials' kind (level_scene.rs `LevelMaterial`, as the
/// sky's layers are drawn: no new pipeline kind), colour `c`, unlit and unfogged, blended, both sides,
/// sorted by BAND_SORT with its depth test unbiased (`Lamps::layer_bias` 0, which the sort's bias would
/// otherwise set), and lit by no lamps.
fn band_material(c: [f32; 3], buffers: &mut Assets<ShaderStorageBuffer>) -> LevelMaterial {
    LevelMaterial {
        base: StandardMaterial { base_color: Color::srgb(c[0], c[1], c[2]), unlit: true, fog_enabled: false, alpha_mode: AlphaMode::Blend,
                                 double_sided: true, cull_mode: None, depth_bias: BAND_SORT, ..default() },
        extension: bf_viewer::level_scene::Lamps { layer_bias: Some(0), ..lamps_of(None, buffers) },
    }
}

/// How far from the camera at `eye` the band sits (m; `FogBand`): BAND_PAST_END past the fog's `end`,
/// where the ground it lies over is all fog already; but within the nearest solid (opaque) sky layer
/// over the horizon, at BAND_SKY_MARGIN of that layer's nearest vertex up to BAND_TOP and a little
/// over, as a solid layer writes its depth and would hide the band behind it. (The see-through layers
/// write none: the band is drawn over them wherever it lies.) Over the game's levels' skies (their level
/// files' sky meshes, measured from each sky's centre) the solid ones nearest over the horizon are mp2's
/// ring at 1660 m and e01's (and sdm_e01's) dome at 2512 m; the others are 8.9 km away or farther, or
/// are flat tops high over the horizon (sdm_e34's, 24 degrees up), so the band sits past the fog's end
/// but under those two with a fog ending beyond them.
fn band_reach(end: f32, eye: Vec3, making: &Making) -> f32 {
    let over = (BAND_TOP + 2.0).to_radians().tan();
    let mut near = f32::INFINITY;
    for (mesh, material, at) in &making.skies {
        if making.materials.get(&material.0).is_none_or(|m| m.base.alpha_mode != AlphaMode::Opaque) {
            continue;
        }
        let Some(VertexAttributeValues::Float32x3(points)) = making.meshes.get(&mesh.0).and_then(|m| m.attribute(Mesh::ATTRIBUTE_POSITION)) else { continue };
        for p in points {
            let d = at.transform_point(Vec3::from(*p)) - eye;
            if d.y <= Vec2::new(d.x, d.z).length() * over {
                near = near.min(d.length());
            }
        }
    }
    (end * BAND_PAST_END).min(near * BAND_SKY_MARGIN)
}

/// The band over the horizon each frame (`FogBand`): while the map's fog is one set on it that isn't its
/// own (`MapFog::band`), round the camera at `band_reach`, in the fog's colour; hidden otherwise. Its mesh
/// and material are made the first time it's wanted in the session, the entity the first time on a map
/// (a map's end takes it with the map's other things: play.rs `end_play`). BF_TOOLS_LOG prints it shown,
/// recoloured and hidden.
fn band(fog: &MapFog, t: &mut FogTool, making: &mut Making, log: bool, now: f32) {
    let eye = making.cameras.iter().next().map(|c| c.3.translation);
    let (Some(f), Some(eye)) = (fog.band(), eye) else {
        for (_, mut seen) in &mut making.bands {
            if *seen != Visibility::Hidden {
                *seen = Visibility::Hidden;
            }
        }
        if t.band_shown && log {
            println!("t {now:.2}: fog: the band over the horizon is hidden");
        }
        t.band_shown = false;
        return;
    };
    let reach = band_reach(f.end, eye, making);
    // (the material made once a session, its colour set when the fog's changes)
    let material = match &t.band_material {
        Some(m) => m.clone(),
        None => {
            let m = band_material(f.colour, &mut making.buffers);
            let handle = making.materials.add(m);
            t.band_material = Some(handle.clone());
            t.band_colour = Some(f.colour);
            handle
        }
    };
    if t.band_colour != Some(f.colour) {
        if let Some(m) = making.materials.get_mut(&material) {
            m.base.base_color = Color::srgb(f.colour[0], f.colour[1], f.colour[2]);
        }
        t.band_colour = Some(f.colour);
        if t.band_shown && log {
            println!("t {now:.2}: fog: the band over the horizon is {} now", hex(f.colour));
        }
    }
    let place = Transform::from_translation(eye).with_scale(Vec3::splat(reach));
    if making.bands.is_empty() {
        let mesh = t.band_mesh.get_or_insert_with(|| making.meshes.add(band_mesh())).clone();
        making.commands.spawn((FogBand, Mesh3d(mesh), MeshMaterial3d(material), place, Visibility::Visible, NotShadowCaster, NoFrustumCulling));
    }
    for (mut tr, mut seen) in &mut making.bands {
        if *tr != place {
            *tr = place;
        }
        if *seen != Visibility::Visible {
            *seen = Visibility::Visible;
        }
    }
    if !t.band_shown && log {
        println!("t {now:.2}: fog: the band over the horizon shows: {}, to {BAND_TOP} degrees up, {} m out", hex(f.colour), metres(reach.round()));
    }
    t.band_shown = true;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The flat test floor's camera keeps the fog play.rs `test_floor` gave it before #699, to the bit,
    /// so a map with nothing set draws main's frames; a fog a step off it isn't taken for it.
    #[test]
    fn the_test_floors_fog_is_the_one_it_had() {
        let before = DistanceFog { color: Color::srgb(0.47, 0.55, 0.66), falloff: FogFalloff::Linear { start: 25.0, end: 90.0 }, ..default() };
        assert!(TEST_FOG.drawn_as(&before));
        assert!(!Fog { end: 91.0, ..TEST_FOG }.drawn_as(&before));
        assert!(!Fog { colour: [0.47, 0.55, 0.67], ..TEST_FOG }.drawn_as(&before));
    }

    /// A fog that's off is still a `DistanceFog` on the camera (taking it off built every pipeline
    /// again: OFF_START), one that lays nothing anywhere: its alpha 0, and its share 0 out past where
    /// anything is drawn, by bevy's linear formula and by play_fx.rs `fog_at`'s. It isn't taken for the
    /// same fog on, nor the other way round.
    #[test]
    fn a_fog_that_is_off_never_reaches() {
        let off = Fog { on: false, ..TEST_FOG };
        let d = off.distance_fog();
        assert_eq!(d.color.alpha(), 0.0);
        let FogFalloff::Linear { start, end } = d.falloff else { panic!("not linear") };
        for at in [0.0, 90.0, 2000.0, 5000.0, 47918.0] {
            // (bevy_pbr fog.wgsl linear_fog: alpha x (1 - clamp((end - d) / (end - start), 0, 1)))
            assert_eq!(1.0 - ((end - at) / (end - start)).clamp(0.0, 1.0), 0.0, "bevy's share at {at} m");
            // (play_fx.rs fog_at)
            assert_eq!(((at - start) / (end - start)).clamp(0.0, 1.0), 0.0, "fog_at's share at {at} m");
        }
        assert!(off.drawn_as(&d) && !TEST_FOG.drawn_as(&d) && !off.drawn_as(&TEST_FOG.distance_fog()));
        assert_eq!(TEST_FOG.distance_fog().color.alpha(), 1.0);
    }

    /// The start and the end keep their order as either moves (the other taken along), a level's own
    /// distance between two steps goes to the next, and a step past the nearest or the farthest is
    /// refused with a line saying so, the start's farther step at the far end too.
    #[test]
    fn the_start_stays_nearer_than_the_end() {
        let mut f = Fog { start: 80.0, end: 90.0, ..TEST_FOG };
        move_start(&mut f, Amount::More).unwrap();
        assert_eq!((f.start, f.end), (90.0, 100.0), "the end is taken along");
        move_end(&mut f, Amount::Less).unwrap();
        assert_eq!((f.start, f.end), (80.0, 90.0), "the start is taken along");
        let mut f = Fog { start: 1.0, end: 99.0, ..TEST_FOG };
        move_end(&mut f, Amount::More).unwrap();
        assert_eq!(f.end, 100.0, "a level's 99 m steps to the next");
        move_start(&mut f, Amount::Less).unwrap();
        assert_eq!(f.start, 0.0);
        assert!(move_start(&mut f, Amount::Less).is_err(), "nothing nearer than the camera");
        let mut f = Fog { start: 1200.0, end: 1500.0, ..TEST_FOG };
        move_start(&mut f, Amount::More).unwrap();
        assert_eq!((f.start, f.end), (1500.0, 2000.0), "the end taken to the farthest");
        assert_eq!(move_end(&mut f, Amount::More), Err("The fog ends as far as it can".to_string()));
        assert_eq!(move_start(&mut f, Amount::More), Err("The fog starts as far as it can".to_string()));
        assert_eq!((f.start, f.end), (1500.0, 2000.0), "the start stays a step short of the farthest end");
        let mut f = TEST_FOG;
        move_end(&mut f, Amount::To(500.0)).unwrap();
        move_start(&mut f, Amount::To(600.0)).unwrap();
        assert_eq!((f.start, f.end), (600.0, 700.0));
        move_end(&mut f, Amount::To(10.0)).unwrap();
        assert_eq!((f.start, f.end), (5.0, 10.0));
        let mut f = TEST_FOG;
        move_end(&mut f, Amount::To(1000.0)).unwrap();
        assert_eq!(f.end, 1000.0, "out to 1000 m and past it");
        assert!(check(&f).is_ok());
    }

    /// The Red, Green and Blue buttons step a channel by CHANNEL_STEP of 255, on the 255 steps a level's
    /// colour is written in, and stop at 0 and 255.
    #[test]
    fn the_channels_step_in_255ths() {
        assert_eq!(step_channel(60.0 / 255.0, true), 64.0 / 255.0);
        assert_eq!(step_channel(2.0 / 255.0, false), 0.0);
        assert_eq!(step_channel(1.0, true), 1.0);
        // (the test floor's 0.47 is 119.85 of 255: it steps from 120)
        assert_eq!(step_channel(0.47, false), 116.0 / 255.0);
    }

    /// A map file's fog comes back as it was written, off too; `on` missing reads as on; a colour,
    /// distances or `on` the editor couldn't have written are refused.
    #[test]
    fn a_fog_round_trips_and_a_bad_one_is_refused() {
        let f = Fog { on: false, colour: [1.0 / 255.0, 4.0 / 255.0, 24.0 / 255.0], start: 100.0, end: 700.0 };
        let text = bf_viewer::json::write(&to_json(&f));
        let back = from_json(&bf_viewer::json::parse(&text).unwrap()).unwrap();
        assert_eq!(back, f);
        let read = |s: &str| from_json(&bf_viewer::json::parse(s).unwrap());
        assert_eq!(read(r#"{"colour": [0.47, 0.55, 0.66], "start": 25, "end": 90}"#).unwrap(), TEST_FOG, "on is true when it's missing");
        assert!(read(r#"{"colour": [0.47, 0.55, 2], "start": 25, "end": 90}"#).is_err());
        assert!(read(r#"{"colour": [0.47, 0.55], "start": 25, "end": 90}"#).is_err());
        assert!(read(r#"{"colour": [0.47, 0.55, 0.66], "start": 90, "end": 25}"#).is_err());
        assert!(read(r#"{"colour": [0.47, 0.55, 0.66], "start": 25, "end": 5000}"#).is_err());
        assert!(read(r#"{"colour": [0.47, 0.55, 0.66], "start": "near", "end": 90}"#).is_err());
        assert!(read(r#"{"colour": [0.47, 0.55, 0.66], "on": 1, "start": 25, "end": 90}"#).is_err());
        assert!(read(r#"[1, 2, 3]"#).is_err());
    }

    /// BF_EDITOR_FOG's words and values (`Op::read`), and the colour presets by place and by name
    /// (`palette_named`): the quick picks Grey and Dark first, then Grey-blue, then the nine groups.
    #[test]
    fn the_hooks_words() {
        let a = |s: &[&str]| s.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(Op::read("colour", &a(&["28", "28", "51"])), vec![Op::Colour([28.0 / 255.0, 28.0 / 255.0, 51.0 / 255.0])]);
        assert_eq!(Op::read("colour", &a(&["0.5", "1", "0"])), vec![Op::Colour([0.5, 1.0, 0.0])]);
        assert_eq!(Op::read("end", &a(&["500"])), vec![Op::End(Amount::To(500.0))]);
        assert_eq!(Op::read("start", &a(&["+"])), vec![Op::Start(Amount::More)]);
        assert_eq!(Op::read("red", &a(&["-"])), vec![Op::Channel(0, false)]);
        assert_eq!(Op::read("view", &a(&["off"])), vec![Op::View(false)]);
        assert_eq!(Op::read("as", &a(&["M14_C"])), vec![Op::Level("m14_c".into())]);
        assert!(Op::read("fog", &a(&[])).is_empty());
        // (the quick picks first, by place and by name: a name whole before a name with the word in it,
        // so "grey" is Grey, not Grey-blue, and "dark" Dark, not Dark violet)
        assert_eq!(palette_named("0").map(|p| p.1), Some(rgb_of([98, 117, 136])));
        assert_eq!(palette_named("grey"), Some(("Grey".to_string(), rgb_of([98, 117, 136]))));
        assert_eq!(palette_named("Dark"), Some(("Dark".to_string(), rgb_of([4, 3, 2]))));
        assert_eq!(palette_named("2").map(|p| p.1), Some(TEST_FOG.colour));
        assert_eq!(palette_named("grey-blue").map(|p| p.1), Some(TEST_FOG.colour));
        assert_eq!(palette_named("night").map(|p| p.1), Some(rgb_of([1, 4, 24])));
        assert_eq!(palette_named("Haze blue").map(|p| p.0), Some("Haze blue".to_string()));
        assert_eq!(palette_named("11").map(|p| p.0), Some("Haze blue".to_string()), "the last of 12");
        assert!(palette_named("12").is_none() && palette_named("plaid").is_none());
    }

    /// The distance steps run from the camera out to 2 km and past 1000 m, in order, and hold every
    /// level's own start and end (m14_c's 700 m the farthest).
    #[test]
    fn the_steps_reach_from_the_camera_to_2_km() {
        assert_eq!(DISTANCES[0], 0.0);
        assert!(DISTANCES.windows(2).all(|w| w[0] < w[1]));
        assert!(DISTANCES.contains(&1000.0) && MAX_DISTANCE >= 1000.0);
        assert!(check(&Fog { start: 100.0, end: 700.0, ..TEST_FOG }).is_ok());
    }

    /// #693: the test map's own fog with the editor's ground on it: TEST_FOG with none and up to 192 m (to
    /// the bit: today's frames), and past that the test map's colour ending at a step of DISTANCES past the
    /// ground's diagonal and starting at one about TEST_FOG's share of it, a fog a map file can keep.
    #[test]
    fn a_big_grounds_fog_ends_past_its_far_corners() {
        assert_eq!(ground_fog(None), TEST_FOG);
        for size in [16.0, 64.0, 128.0, 192.0] {
            assert_eq!(ground_fog(Some(size)), TEST_FOG, "{size} m");
        }
        let got: Vec<(f32, f32)> = [256.0, 384.0, 512.0, 768.0, 1024.0].iter().map(|&s| ground_fog(Some(s))).map(|f| (f.start, f.end)).collect();
        assert_eq!(got, [(100.0, 400.0), (150.0, 600.0), (200.0, 800.0), (300.0, 1200.0), (400.0, 1500.0)]);
        for size in [256.0, 384.0, 512.0, 768.0, 1024.0] {
            let f = ground_fog(Some(size));
            assert!(f.end >= size * std::f32::consts::SQRT_2 && f.on && f.colour == TEST_FOG.colour, "{size} m");
            assert!(DISTANCES.contains(&f.start) && DISTANCES.contains(&f.end) && check(&f).is_ok(), "{size} m");
        }
    }

    /// The band over the horizon is drawn for a fog set on the map that's on and isn't the map's own,
    /// and for nothing else: the map's own fog, one set to the same values, one that's off.
    #[test]
    fn the_band_is_for_a_fog_set_that_isnt_the_maps_own() {
        let grey = Fog { colour: rgb_of([98, 117, 136]), ..TEST_FOG };
        let mut fog = MapFog::default();
        fog.set_own(Some(TEST_FOG));
        assert_eq!(fog.band(), None, "the map's own");
        fog.load(grey);
        assert_eq!(fog.band(), Some(grey));
        fog.load(TEST_FOG);
        assert_eq!(fog.band(), None, "set to the map's own values");
        fog.load(Fog { on: false, ..grey });
        assert_eq!(fog.band(), None, "off");
        let mut none = MapFog::default();
        none.load(grey);
        assert_eq!(none.band(), Some(grey), "a map with no fog of its own");
    }

    /// The band is the fog's colour alone up to BAND_SOLID (and below the horizon), fades out smoothly
    /// to BAND_TOP and no higher; its mesh is a piece of the unit sphere, each row's vertices with that
    /// row's alpha, from straight down to BAND_TOP.
    #[test]
    fn the_band_fades_over_the_horizon() {
        assert_eq!(band_alpha(-90.0), 1.0);
        assert_eq!(band_alpha(0.0), 1.0);
        assert_eq!(band_alpha(BAND_SOLID), 1.0);
        assert_eq!(band_alpha(BAND_TOP), 0.0);
        assert_eq!(band_alpha(30.0), 0.0);
        let steps: Vec<f32> = (0..=40).map(|k| band_alpha(BAND_SOLID + (BAND_TOP - BAND_SOLID) * k as f32 / 40.0)).collect();
        assert!(steps.windows(2).all(|w| w[1] < w[0]), "{steps:?}");
        let mesh = band_mesh();
        let Some(VertexAttributeValues::Float32x3(at)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else { panic!("no positions") };
        let Some(VertexAttributeValues::Float32x4(colours)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR) else { panic!("no colours") };
        let rows = 7 + BAND_FADE_ROWS;
        assert_eq!(at.len(), rows * (BAND_COLUMNS + 1));
        assert_eq!(mesh.indices().map(|i| i.len()), Some((rows - 1) * BAND_COLUMNS * 6));
        assert!(at.iter().all(|p| (Vec3::from(*p).length() - 1.0).abs() < 1e-5));
        let top = BAND_TOP.to_radians().sin();
        assert!(at.iter().all(|p| p[1] >= -1.0 - 1e-6 && p[1] <= top + 1e-6));
        for (p, c) in at.iter().zip(colours) {
            assert!((c[3] - band_alpha(p[1].clamp(-1.0, 1.0).asin().to_degrees())).abs() < 1e-3, "{p:?} {c:?}");
        }
    }
}
