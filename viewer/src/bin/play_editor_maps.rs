//! Saving and loading a map (#188): the demo's own map file, JSON, in a `maps` folder of the
//! player's, which the map editor's level tool lists and loads. Not a game format: the game has no
//! editor and no map files of its own; its levels are its archives (out of scope).
//!
//!  - **What a map file holds** (`MapFile`; the format is in viewer/docs/editor.md, "Saving and
//!    loading a map"): the level it's made on; what the tools placed (play_editor.rs `Placements`:
//!    objects, scenery, NPCs, each with its number, its place and turn and whether it hangs or drops;
//!    an NPC's number, type, team, behaviour, level placement and gun; a turret's team); the level's
//!    own objects the selection moved or deleted (play_editor_select.rs `LevelEdits`); the ground, its
//!    paint and its pools (#194, #195, #186, the test map's); the sky and the music picked
//!    (play_testworld.rs `World::picked`); the squad's slots and their guns (play_testsquad.rs `Roster`,
//!    play_gun_choice.rs `Guns::squad`); and the edit camera. Lights (#189), the editor's scripting
//!    (#532) and tunnel pieces (#652) are later tickets': each a section of its own.
//!  - **Versioned and open**: `format` says it's a map file, `version` which (VERSION). A reader passes
//!    over the members and the sections it doesn't know, so a file of a later version is read for what
//!    this demo knows of it (with a note), and an entry it can't make (a kind it doesn't know, a type the
//!    loaded data hasn't) is reported and skipped: never a crash. A file that isn't JSON, or isn't a map
//!    file, is refused whole and says why (the line and column, json.rs).
//!  - **Where** (`folder`): BF_MAPS_DIR, else `maps` beside the settings file (play_settings.rs
//!    `user_folder`: %APPDATA%\BruteForceReloaded\maps on Windows). A test run (play_settings.rs
//!    `test_run`, or a BF_EDITOR_* hook) without BF_MAPS_DIR has none: it lists nothing and saves
//!    nothing, so an agent's run never writes into the player's folder, as it never touches the
//!    player's settings (#506). A map is `<name>.json` (`file_name`).
//!  - **Saving** (Ctrl+S in edit mode, the level tool's Save button, BF_EDITOR_SAVE): the map as it's
//!    made, under the name typed in the level tool's search box (the tool open), else the map's own (the
//!    file it was loaded from or last saved to), else `<level> <n>` (`MapFiles::save_name`). What play
//!    did to the placed things (taken, dead) isn't the map's: each is saved where it was put.
//!  - **Loading** (a saved map picked in the level tool, BF_EDITOR_LOAD, BF_TEST_MAP_FILE at the start):
//!    the file is read whole and checked (`MapFile::from_json`), its level switched to (play_testworld.rs
//!    `Hook::Level`, the level tool's own switch; at the start the session's map is the file's level),
//!    then on its map, a frame at a time (`Stage`): the ground and the pools put in place, the camera,
//!    and the sky, the music and the squad's slots asked of their hooks, its guns given; the frame after,
//!    with the ground in the arena, the placed things asked of their tools as the selection's undo asks
//!    (`Asks::remake`, each under its own number, an NPC under its own NPC number) and the level's objects
//!    moved and deleted (play_editor_select.rs `load_edits`); then, once they're made and the lists are
//!    in, what couldn't be made (a piece, a pool's liquid or a paint's texture the lists haven't) is
//!    reported, on the status bar and line by line on the console. Nothing loaded is a step of the
//!    undo: the loaded map is where it starts.
//!
//! Test hooks: BF_EDITOR_SAVE=<s>[,<name>] and BF_EDITOR_LOAD=<s>,<name or path> (play_testtools.rs
//! `Script`), BF_TEST_MAP_FILE=<path> (`start_file`) and BF_MAPS_DIR=<folder> (`folder`).

use std::collections::BTreeSet;
use std::io::Read;
use std::path::{Path, PathBuf};

use bevy::app::MainScheduleOrder;
use bevy::ecs::schedule::ScheduleLabel;
use bevy::ecs::system::SystemParam;
use bf_viewer::arena::GroundGrid;
use bf_viewer::json::{self, Value};
use bf_viewer::level_scene::{LevelObject, Placed as LevelPlaced};

use super::*;
use super::editor::{EditorMode, Placements, Thing};
use super::editor_ground::{Ground, Layer, PaintKey, Shape};
use super::editor_paint::Painter;
use super::editor_pools::{LiquidKey, Pool, Pourer};
use super::editor_select::{Asks, LevelEdit, LevelEdits, Remake, Selection};
use super::gun_choice::{gun_usable, Guns, Holder};
use super::testtools::{object_label, Catalogue, FreeCam, Hook, Kind, Panel, Script, Session, Tools, MESSAGE_TIME};

/// What a map file's `format` member says: the demo's.
pub(super) const FORMAT: &str = "bf_play map";
/// The map file's version: 1, #188's. A later ticket that adds a section an older demo can pass over
/// leaves it; one that changes what a member means raises it.
pub(super) const VERSION: u32 = 1;
/// The level menu's group of the saved maps, after the levels (play_testworld.rs).
pub(super) const SAVED_GROUP: &str = "saved maps";
/// The longest map name (characters), the file's name being made from it. The demo's.
const MAX_NAME: usize = 60;
/// The most bytes a map file may have (it's read whole before it's parsed): the biggest ground, 256
/// cells a side with 8 layers of paint (play_editor_ground.rs MAX_CELLS, MAX_LAYERS), is about 6 MB of
/// text. The demo's.
const MAX_FILE_BYTES: u64 = 64 << 20;
/// How much of a file the folder's listing reads for its name and level (bytes): the writer puts them
/// first. The demo's.
const PEEK_BYTES: u64 = 4096;
/// How long a load waits for the things it asked for (s, the map's clock): the lists of every level's
/// pieces, textures and liquids are read on threads (some seconds), then the pieces are built one a
/// frame. The demo's.
const LOAD_WAIT: f32 = 60.0;
/// The file names Windows keeps for its devices: a map named so is saved as `<name>_.json` (and
/// COM1-9, LPT1-9, `reserved`).
const RESERVED: [&str; 4] = ["CON", "PRN", "AUX", "NUL"];

// ---------------------------------------------------------------------------------------------
// The file: what it holds, written and read

/// A map file's contents (see the module's notes), as read or to be written: the version it was
/// written as, its name, the level, the edit camera, the sky and music picked (their hooks' words:
/// play_testworld.rs `World::picked`; None, the map's own), the squad, what the tools placed, the
/// level's objects changed, the ground and the pools.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct MapFile {
    pub(super) version: u32,
    pub(super) name: String,
    pub(super) level: String,
    pub(super) camera: Option<FileCamera>,
    pub(super) sky: Option<String>,
    pub(super) music: Option<String>,
    pub(super) squad: Option<FileSquad>,
    pub(super) placed: Vec<FilePlacement>,
    pub(super) level_objects: Vec<LevelEdit>,
    pub(super) ground: Option<Shape>,
    pub(super) pools: Vec<Pool>,
}

/// The edit camera (play_testtools.rs `FreeCam`): where it is, its turn and its pitch (rad).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct FileCamera {
    pub(super) at: Vec3,
    pub(super) yaw: f32,
    pub(super) pitch: f32,
}

/// The squad: each slot's character type (play_testsquad.rs `Roster`; None, empty) and the gun the
/// editor gave it (play_gun_choice.rs `Guns::squad`; None, its type's own), by CHARACTERS index.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct FileSquad {
    pub(super) types: [Option<u32>; SQUAD],
    pub(super) guns: [Option<u32>; SQUAD],
}

/// A placed thing (play_editor.rs `Placement`): its number, what it is, where it was put (an object's
/// lowest point, a piece's origin, an NPC's feet) and its turn (rad), and whether it was put in the air.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct FilePlacement {
    pub(super) id: u32,
    pub(super) thing: FileThing,
    pub(super) at: Vec3,
    pub(super) yaw: f32,
    pub(super) air: bool,
}

/// What a placed thing is (play_editor.rs `Thing`, with a grenade by its type's name, not its place in
/// the map's grenade list): an object of the object tool's (its kind, key, a turret's team, and the
/// menu's label, for a reader), a level's piece of scenery (its level, type and archetype), or an NPC
/// (its number, type, team, behaviour, level placement and gun).
#[derive(Clone, Debug, PartialEq)]
pub(super) enum FileThing {
    Object { what: ObjectKind, key: u32, team: Option<u8>, label: String },
    Scenery { zone: String, kind: u32, archetype: u32 },
    Npc { number: u32, kind: u32, team: u8, fight: bool, follow: bool, frozen: bool, placement: Option<u32>, gun: Option<u32> },
}

/// The object tool's kinds that are placed (play_testtools.rs `Kind`: an effect is put on a body or
/// played, never placed), as the file names them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ObjectKind {
    Pickup,
    Weapon,
    Grenade,
    Breakable,
    Turret,
    Stand,
    TurretOnStand,
}

/// Each object kind's word in the file.
const OBJECT_WORDS: [(ObjectKind, &str); 7] = [
    (ObjectKind::Pickup, "pickup"),
    (ObjectKind::Weapon, "weapon"),
    (ObjectKind::Grenade, "grenade"),
    (ObjectKind::Breakable, "breakable"),
    (ObjectKind::Turret, "turret"),
    (ObjectKind::Stand, "stand"),
    (ObjectKind::TurretOnStand, "turret_on_stand"),
];

impl ObjectKind {
    /// Its word in the file.
    fn word(self) -> &'static str {
        OBJECT_WORDS.iter().find(|w| w.0 == self).map_or("", |w| w.1)
    }

    /// The kind a file's word names.
    fn named(word: &str) -> Option<ObjectKind> {
        OBJECT_WORDS.iter().find(|w| w.1 == word).map(|w| w.0)
    }

    /// An object tool's kind as the file has it: its kind and key (a grenade's: its type's name,
    /// `GrenadeKit::def`), None for one never placed (an effect) or a grenade not in `kits`.
    fn of(kind: Kind, kits: Option<&super::grenade::GrenadeKits>) -> Option<(ObjectKind, u32)> {
        Some(match kind {
            Kind::Pickup(k) => (ObjectKind::Pickup, k),
            Kind::Weapon(k) => (ObjectKind::Weapon, k),
            Kind::Grenade(i) => (ObjectKind::Grenade, kits?.0.get(i)?.def.name),
            Kind::Breakable(k) => (ObjectKind::Breakable, k),
            Kind::Turret(k) => (ObjectKind::Turret, k),
            Kind::Stand(k) => (ObjectKind::Stand, k),
            Kind::OnStand(k) => (ObjectKind::TurretOnStand, k),
            Kind::Body(_) | Kind::Ale(_) => return None,
        })
    }

    /// The object tool's kind for this kind and key, None for a grenade type not in `kits`.
    fn kind(self, key: u32, kits: &super::grenade::GrenadeKits) -> Option<Kind> {
        Some(match self {
            ObjectKind::Pickup => Kind::Pickup(key),
            ObjectKind::Weapon => Kind::Weapon(key),
            ObjectKind::Grenade => Kind::Grenade(kits.0.iter().position(|k| k.def.name == key)?),
            ObjectKind::Breakable => Kind::Breakable(key),
            ObjectKind::Turret => Kind::Turret(key),
            ObjectKind::Stand => Kind::Stand(key),
            ObjectKind::TurretOnStand => Kind::OnStand(key),
        })
    }
}

/// A hash as the file writes it: `h_` and eight lower-case hex digits.
fn hash(k: u32) -> Value {
    Value::text(format!("h_{k:08x}"))
}

/// A hash the file wrote (`h_` or `H_` and one to eight hex digits).
fn hash_of(v: &Value) -> Option<u32> {
    let s = v.as_str()?;
    let digits = s.strip_prefix("h_").or_else(|| s.strip_prefix("H_"))?;
    (!digits.is_empty() && digits.len() <= 8 && digits.bytes().all(|b| b.is_ascii_hexdigit())).then(|| u32::from_str_radix(digits, 16).ok()).flatten()
}

/// A point as three numbers.
fn vec3(v: Vec3) -> Value {
    Value::Array(vec![Value::f32(v.x), Value::f32(v.y), Value::f32(v.z)])
}

/// A point on the ground (x, z) as two numbers.
fn vec2(v: Vec2) -> Value {
    Value::Array(vec![Value::f32(v.x), Value::f32(v.y)])
}

/// A grid's values (heights, a layer's weights) as rows of `side` numbers.
fn rows(values: &[f32], side: usize) -> Value {
    Value::Array(values.chunks(side.max(1)).map(|r| Value::Array(r.iter().map(|&x| Value::f32(x)).collect())).collect())
}

/// `n` numbers.
fn numbers(v: &Value, n: usize) -> Option<Vec<f32>> {
    let items = v.items().filter(|a| a.len() == n)?;
    items.iter().map(Value::as_f32).collect()
}

/// Member `key`, which has to be there.
fn want<'a>(v: &'a Value, key: &str) -> Result<&'a Value, String> {
    v.get(key).ok_or_else(|| format!("no {key}"))
}

/// Member `key` as a hash.
fn hash_at(v: &Value, key: &str) -> Result<u32, String> {
    hash_of(want(v, key)?).ok_or_else(|| format!("its {key} isn't a hash (h_ and 8 hex digits)"))
}

/// Member `key` as a hash, or none (missing or null).
fn maybe_hash(v: &Value, key: &str) -> Result<Option<u32>, String> {
    match v.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(x) => hash_of(x).map(Some).ok_or_else(|| format!("its {key} isn't a hash (h_ and 8 hex digits)")),
    }
}

/// Member `key` as a number.
fn number_at(v: &Value, key: &str) -> Result<f32, String> {
    want(v, key)?.as_f32().ok_or_else(|| format!("its {key} isn't a number"))
}

/// Member `key` as a whole number from 0.
fn count_at(v: &Value, key: &str) -> Result<u32, String> {
    want(v, key)?.as_u32().ok_or_else(|| format!("its {key} isn't a whole number"))
}

/// Member `key` as true or false, `or` if it's missing.
fn flag_at(v: &Value, key: &str, or: bool) -> Result<bool, String> {
    match v.get(key) {
        None => Ok(or),
        Some(x) => x.as_bool().ok_or_else(|| format!("its {key} isn't true or false")),
    }
}

/// Member `key` as a string.
fn text_at(v: &Value, key: &str) -> Result<String, String> {
    want(v, key)?.as_str().map(str::to_string).ok_or_else(|| format!("its {key} isn't a string"))
}

/// Member `key` as a point.
fn vec3_at(v: &Value, key: &str) -> Result<Vec3, String> {
    numbers(want(v, key)?, 3).map(|n| Vec3::new(n[0], n[1], n[2])).ok_or_else(|| format!("its {key} isn't three numbers"))
}

/// Member `key` as a point on the ground.
fn vec2_at(v: &Value, key: &str) -> Result<Vec2, String> {
    numbers(want(v, key)?, 2).map(|n| Vec2::new(n[0], n[1])).ok_or_else(|| format!("its {key} isn't two numbers"))
}

/// Member `key` as a grid's values: `side` rows of `side` numbers each.
fn rows_at(v: &Value, key: &str, side: usize) -> Result<Vec<f32>, String> {
    let rows = want(v, key)?.items().ok_or_else(|| format!("its {key} isn't rows of numbers"))?;
    if rows.len() != side {
        return Err(format!("its {key} has {} rows for a grid {side} vertices a side", rows.len()));
    }
    let mut out = Vec::with_capacity(side * side);
    for (j, r) in rows.iter().enumerate() {
        out.extend(numbers(r, side).ok_or_else(|| format!("its {key}' row {j} isn't {side} numbers"))?);
    }
    Ok(out)
}

impl MapFile {
    /// The file's text (the module's notes; the format in viewer/docs/editor.md, "Saving and loading a
    /// map"): `format`, `version`, `name` and `level` first (the folder's listing reads them, `peek`),
    /// then the camera, the sky, the music, the squad, the placed things, the level's objects, the
    /// ground and the pools.
    pub(super) fn to_json(&self) -> String {
        let mut top: Vec<(&str, Value)> = vec![
            ("format", Value::text(FORMAT)),
            ("version", Value::uint(VERSION as u64)),
            ("name", Value::text(self.name.clone())),
            ("level", Value::text(self.level.clone())),
        ];
        if let Some(c) = self.camera {
            top.push(("camera", Value::object(vec![("at", vec3(c.at)), ("yaw", Value::f32(c.yaw)), ("pitch", Value::f32(c.pitch))])));
        }
        if let Some(s) = &self.sky {
            top.push(("sky", Value::text(s.clone())));
        }
        if let Some(m) = &self.music {
            top.push(("music", Value::text(m.clone())));
        }
        if let Some(s) = self.squad {
            let keys = |k: &[Option<u32>; SQUAD]| Value::Array(k.iter().map(|k| k.map_or(Value::Null, hash)).collect());
            top.push(("squad", Value::object(vec![("types", keys(&s.types)), ("guns", keys(&s.guns))])));
        }
        top.push(("placed", Value::Array(self.placed.iter().map(placement_json).collect())));
        top.push(("level_objects", Value::Array(self.level_objects.iter().map(|e| {
            let mut m = vec![("index", Value::uint(e.index as u64)), ("type", hash(e.kind)), ("name", hash(e.name))];
            match e.pose {
                Some((at, turn)) => {
                    m.push(("at", vec3(at)));
                    m.push(("rotation", Value::Array(turn.to_array().iter().map(|&x| Value::f32(x)).collect())));
                }
                None => m.push(("deleted", Value::Bool(true))),
            }
            Value::object(m)
        }).collect())));
        if let Some(g) = &self.ground {
            let side = g.grid.side();
            top.push(("ground", Value::object(vec![
                ("origin", vec2(g.grid.origin)),
                ("spacing", Value::f32(g.grid.spacing)),
                ("cells", Value::uint(g.grid.cells as u64)),
                ("heights", rows(&g.heights, side)),
                ("paint", Value::Array(g.paint.iter().map(|l| Value::object(vec![
                    ("level", Value::text(l.key.zone.clone())),
                    ("material", hash(l.key.material)),
                    ("weights", rows(&l.weights, side)),
                ])).collect())),
            ])));
        }
        top.push(("pools", Value::Array(self.pools.iter().map(|p| Value::object(vec![
            ("level", Value::text(p.key.zone.clone())),
            ("liquid", hash(p.key.name)),
            ("lo", vec2(p.lo)),
            ("hi", vec2(p.hi)),
            ("round", Value::Bool(p.round)),
            ("surface", Value::f32(p.surface)),
            ("depth", Value::f32(p.depth)),
        ])).collect())));
        json::write(&Value::object(top))
    }

    /// A map file read from its text, and what in it was passed over and why (a later version's note,
    /// each entry it couldn't read, a ground or a pool the editor couldn't have made: play_editor_ground.rs
    /// and play_editor_pools.rs `check`). Err: not a map file at all (not JSON, another `format`, no
    /// level), and why.
    pub(super) fn from_json(text: &str) -> Result<(MapFile, Vec<String>), String> {
        // (where first: the status bar cuts a long reason short)
        let top = json::parse(text).map_err(|e| format!("it isn't JSON at line {}, column {}: {}", e.line, e.column, e.what))?;
        if top.members().is_none() {
            return Err("it isn't a map file: not a JSON object".into());
        }
        match top.get("format").and_then(Value::as_str) {
            Some(FORMAT) => {}
            Some(other) => return Err(format!("it isn't a map file: its format is \"{other}\", not \"{FORMAT}\"")),
            None => return Err(format!("it isn't a map file: no \"format\": \"{FORMAT}\"")),
        }
        let mut problems = vec![];
        let version = top.get("version").and_then(Value::as_u32).unwrap_or(0);
        if version > VERSION {
            problems.push(format!("it's version {version}, newer than this demo's {VERSION}: what this demo doesn't know of it is passed over"));
        }
        let level = top.get("level").and_then(Value::as_str).map(str::trim).filter(|l| !l.is_empty())
            .ok_or("it names no level")?.to_ascii_lowercase();
        let name = top.get("name").and_then(Value::as_str).unwrap_or("").to_string();
        let mut file = MapFile { version, name, level, ..default() };
        // (each section on its own: one that can't be read is left out, the rest is still loaded)
        let mut section = |what: &str, r: Result<(), String>| {
            if let Err(why) = r {
                problems.push(format!("the {what}: {why} (left out)"));
            }
        };
        if let Some(c) = top.get("camera") {
            section("camera", (|| {
                file.camera = Some(FileCamera { at: vec3_at(c, "at")?, yaw: number_at(c, "yaw")?, pitch: number_at(c, "pitch")? });
                Ok(())
            })());
        }
        for (key, slot) in [("sky", &mut file.sky), ("music", &mut file.music)] {
            match top.get(key) {
                None | Some(Value::Null) => {}
                Some(v) => match v.as_str() {
                    Some(s) => *slot = Some(s.to_string()),
                    None => section(key, Err("it isn't a string".into())),
                },
            }
        }
        if let Some(s) = top.get("squad") {
            section("squad", (|| {
                let keys = |key: &str| -> Result<[Option<u32>; SQUAD], String> {
                    let items = want(s, key)?.items().filter(|a| a.len() == SQUAD).ok_or_else(|| format!("its {key} isn't {SQUAD} slots"))?;
                    let mut out = [None; SQUAD];
                    for (c, v) in items.iter().enumerate() {
                        out[c] = match v {
                            Value::Null => None,
                            v => Some(hash_of(v).ok_or_else(|| format!("its {key}' slot {c} isn't a hash or null"))?),
                        };
                    }
                    Ok(out)
                };
                file.squad = Some(FileSquad { types: keys("types")?, guns: keys("guns")? });
                Ok(())
            })());
        }
        let list = |key: &str| top.get(key).and_then(Value::items).unwrap_or(&[]);
        // (an entry is named by its own number when it has one a reader can see, else by its place in
        // the list: "placed thing 20", "placed thing (entry 3)")
        let named = |v: &Value, n: usize, what: &str, key: &str| match v.get(key).and_then(Value::as_u32) {
            Some(i) => format!("{what} {i}"),
            None => format!("{what} (entry {})", n + 1),
        };
        let (mut ids, mut numbers) = (BTreeSet::new(), BTreeSet::new());
        for (n, v) in list("placed").iter().enumerate() {
            let it = named(v, n, "placed thing", "id");
            match read_placement(v) {
                Ok(p) if !ids.insert(p.id) => problems.push(format!("{it}: its number is used twice (skipped)")),
                Ok(FilePlacement { thing: FileThing::Npc { number, .. }, .. }) if !numbers.insert(number) => {
                    problems.push(format!("{it}: NPC number {number} is used twice (skipped)"));
                }
                Ok(p) => file.placed.push(p),
                Err(why) => problems.push(format!("{it}: {why} (skipped)")),
            }
        }
        let mut objects = BTreeSet::new();
        for (n, v) in list("level_objects").iter().enumerate() {
            let it = named(v, n, "level object", "index");
            match read_level_edit(v) {
                Ok(e) if !objects.insert(e.index) => problems.push(format!("{it}: it's in the list twice (skipped)")),
                Ok(e) => file.level_objects.push(e),
                Err(why) => problems.push(format!("{it}: {why} (skipped)")),
            }
        }
        if let Some(g) = top.get("ground").filter(|g| !g.is_null()) {
            match read_ground(g) {
                Ok(shape) => file.ground = Some(shape),
                Err(why) => problems.push(format!("the ground: {why} (left out)")),
            }
        }
        for (n, v) in list("pools").iter().enumerate() {
            let pool = read_pool(v).and_then(|p| super::editor_pools::check(std::slice::from_ref(&p)).map(|_| p));
            match pool {
                Ok(_) if file.pools.len() >= super::editor_pools::MAX_POOLS => {
                    problems.push(format!("pool {}: more than {} pools (left out)", n + 1, super::editor_pools::MAX_POOLS));
                }
                Ok(p) => file.pools.push(p),
                Err(why) => problems.push(format!("pool {}: {why} (left out)", n + 1)),
            }
        }
        Ok((file, problems))
    }
}

/// A placed thing as the file writes it: its number and kind, what it is, then where.
fn placement_json(p: &FilePlacement) -> Value {
    let mut m: Vec<(&str, Value)> = vec![("id", Value::uint(p.id as u64))];
    match &p.thing {
        FileThing::Object { what, key, team, label } => {
            m.push(("kind", Value::text("object")));
            m.push(("object", Value::text(what.word())));
            m.push(("type", hash(*key)));
            if let Some(t) = team {
                m.push(("team", Value::uint(*t as u64)));
            }
            m.push(("label", Value::text(label.clone())));
        }
        FileThing::Scenery { zone, kind, archetype } => {
            m.push(("kind", Value::text("scenery")));
            m.push(("level", Value::text(zone.clone())));
            m.push(("type", hash(*kind)));
            m.push(("archetype", hash(*archetype)));
        }
        FileThing::Npc { number, kind, team, fight, follow, frozen, placement, gun } => {
            m.push(("kind", Value::text("npc")));
            m.push(("number", Value::uint(*number as u64)));
            m.push(("type", hash(*kind)));
            m.push(("team", Value::uint(*team as u64)));
            m.push(("fight", Value::Bool(*fight)));
            m.push(("follow", Value::Bool(*follow)));
            m.push(("frozen", Value::Bool(*frozen)));
            if let Some(p) = placement {
                m.push(("placement", hash(*p)));
            }
            if let Some(g) = gun {
                m.push(("gun", hash(*g)));
            }
        }
    }
    m.push(("at", vec3(p.at)));
    m.push(("yaw", Value::f32(p.yaw)));
    m.push(("air", Value::Bool(p.air)));
    Value::object(m)
}

/// A placed thing read (`placement_json`), or why it can't be.
fn read_placement(v: &Value) -> Result<FilePlacement, String> {
    let id = count_at(v, "id").ok().filter(|&i| i > 0).ok_or("no number (id, from 1)")?;
    let kind = text_at(v, "kind")?;
    let thing = match kind.as_str() {
        "object" => {
            let word = text_at(v, "object")?;
            let what = ObjectKind::named(&word).ok_or_else(|| format!("an object of a kind this demo doesn't know (\"{word}\")"))?;
            let team = match v.get("team") {
                None | Some(Value::Null) => None,
                Some(t) => Some(t.as_u32().and_then(|t| u8::try_from(t).ok()).ok_or("its team isn't 0 to 255")?),
            };
            FileThing::Object { what, key: hash_at(v, "type")?, team, label: v.get("label").and_then(Value::as_str).unwrap_or("").to_string() }
        }
        "scenery" => FileThing::Scenery { zone: text_at(v, "level")?.to_ascii_lowercase(), kind: hash_at(v, "type")?, archetype: hash_at(v, "archetype")? },
        "npc" => FileThing::Npc {
            number: count_at(v, "number").ok().filter(|&n| n > 0).ok_or("no NPC number (from 1)")?,
            kind: hash_at(v, "type")?,
            team: count_at(v, "team").ok().and_then(|t| u8::try_from(t).ok()).ok_or("its team isn't 0 to 255")?,
            fight: flag_at(v, "fight", true)?,
            follow: flag_at(v, "follow", false)?,
            frozen: flag_at(v, "frozen", false)?,
            placement: maybe_hash(v, "placement")?,
            gun: maybe_hash(v, "gun")?,
        },
        other => return Err(format!("a thing of a kind this demo doesn't know (\"{other}\")")),
    };
    let yaw = match v.get("yaw") {
        None => 0.0,
        Some(y) => y.as_f32().ok_or("its yaw isn't a number")?,
    };
    Ok(FilePlacement { id, thing, at: vec3_at(v, "at")?, yaw, air: flag_at(v, "air", false)? })
}

/// A level object's change read (its place in the level, type and name; moved to `at` turned
/// `rotation`, or `deleted`), or why it can't be.
fn read_level_edit(v: &Value) -> Result<LevelEdit, String> {
    let (index, kind, name) = (count_at(v, "index")?, hash_at(v, "type")?, hash_at(v, "name")?);
    if flag_at(v, "deleted", false)? {
        return Ok(LevelEdit { index, kind, name, pose: None });
    }
    let at = vec3_at(v, "at")?;
    let r = numbers(want(v, "rotation")?, 4).ok_or("its rotation isn't four numbers")?;
    let turn = Quat::from_xyzw(r[0], r[1], r[2], r[3]);
    // (as written: a root's rotation is a unit quaternion; one that isn't is refused, not mended, so a
    // saved one reads back to the bit)
    if (turn.length() - 1.0).abs() > 1e-3 {
        return Err("its rotation isn't a turn (a unit quaternion)".into());
    }
    Ok(LevelEdit { index, kind, name, pose: Some((at, turn)) })
}

/// The ground read, and checked as the editor makes one (play_editor_ground.rs `check`).
fn read_ground(g: &Value) -> Result<Shape, String> {
    let cells = count_at(g, "cells")?;
    let grid = GroundGrid { origin: vec2_at(g, "origin")?, spacing: number_at(g, "spacing")?, cells };
    // (the grid's size first: rows of a grid of 0 or 100,000 cells aren't read)
    if cells == 0 || cells > 4096 {
        return Err(format!("its grid has {cells} cells a side"));
    }
    let side = grid.side();
    let heights = rows_at(g, "heights", side)?;
    let mut paint = vec![];
    for (k, l) in g.get("paint").and_then(Value::items).unwrap_or(&[]).iter().enumerate() {
        let key = PaintKey { zone: text_at(l, "level").map_err(|w| format!("paint layer {}: {w}", k + 1))?.to_ascii_lowercase(),
                             material: hash_at(l, "material").map_err(|w| format!("paint layer {}: {w}", k + 1))? };
        paint.push(Layer { key, weights: rows_at(l, "weights", side).map_err(|w| format!("paint layer {}: {w}", k + 1))? });
    }
    let shape = Shape { grid, heights, paint };
    super::editor_ground::check(&shape)?;
    Ok(shape)
}

/// A pool read (its liquid by its level and type, its box, its shape, surface and depth), or why it
/// can't be.
fn read_pool(v: &Value) -> Result<Pool, String> {
    Ok(Pool {
        key: LiquidKey { zone: text_at(v, "level")?.to_ascii_lowercase(), name: hash_at(v, "liquid")? },
        lo: vec2_at(v, "lo")?,
        hi: vec2_at(v, "hi")?,
        round: flag_at(v, "round", false)?,
        surface: number_at(v, "surface")?,
        depth: number_at(v, "depth")?,
    })
}

/// A map file read from `path`: its contents and what in it was passed over (`MapFile::from_json`), or
/// why it can't be (not there, too big, not a map file), in words that don't name it (the caller does:
/// its full path on the console, `shown` on the status bar).
pub(super) fn read_file(path: &Path) -> Result<(MapFile, Vec<String>), String> {
    let size = std::fs::metadata(path).map_err(|e| format!("it can't be read: {e}"))?.len();
    if size > MAX_FILE_BYTES {
        return Err(format!("it's {} MB: a map file is {} MB at most", size >> 20, MAX_FILE_BYTES >> 20));
    }
    let text = std::fs::read_to_string(path).map_err(|e| format!("it can't be read: {e}"))?;
    MapFile::from_json(&text)
}

/// A map file as the status bar names it: its file name (the console has its full path).
fn shown(path: &Path) -> String {
    path.file_name().map_or_else(|| path.display().to_string(), |n| n.to_string_lossy().into_owned())
}

// ---------------------------------------------------------------------------------------------
// The folder

/// The maps' folder: BF_MAPS_DIR (any run), else `maps` in the player's settings folder
/// (play_settings.rs `user_folder`), but not in a test run (play_settings.rs `test_run`: a capture, a
/// background run, a BF_TEST_* hook ...; or a BF_EDITOR_* hook, which drives the editor): None there, so
/// nothing is listed and nothing saved, and an agent's run never writes into the player's folder.
///
/// Test hook: BF_MAPS_DIR=<folder> (made when the first map is saved).
fn folder() -> Option<PathBuf> {
    if let Some(d) = std::env::var_os("BF_MAPS_DIR").filter(|d| !d.is_empty()) {
        return Some(PathBuf::from(d));
    }
    let editor_hook = std::env::vars_os().any(|(k, _)| k.to_string_lossy().to_ascii_uppercase().starts_with("BF_EDITOR_"));
    if editor_hook || super::settings::test_run(&super::settings::Env::current()).is_some() {
        return None;
    }
    super::settings::user_folder().map(|d| d.join("maps"))
}

/// The file a map named `name` is saved in: its name with every character but letters, digits,
/// spaces, `_` and `-` made `_` (a file name holds them on every system), MAX_NAME of them, `map` for
/// none, and `_` after a name Windows keeps for a device (RESERVED, COM1-9, LPT1-9); `.json`.
pub(super) fn file_name(name: &str) -> String {
    let clean: String = name.trim().chars().take(MAX_NAME).map(|c| if c.is_ascii_alphanumeric() || matches!(c, ' ' | '_' | '-') { c } else { '_' }).collect();
    let mut stem = clean.trim().to_string();
    if stem.is_empty() {
        stem = "map".into();
    }
    if reserved(&stem) {
        stem.push('_');
    }
    format!("{stem}.json")
}

/// Whether Windows keeps `stem` for a device (RESERVED, COM1-9, LPT1-9, any case).
fn reserved(stem: &str) -> bool {
    let up = stem.to_ascii_uppercase();
    RESERVED.contains(&up.as_str()) || (up.len() == 4 && (up.starts_with("COM") || up.starts_with("LPT")) && up.as_bytes()[3].is_ascii_digit() && up.as_bytes()[3] != b'0')
}

/// A saved map of the folder's: its name, its level and its file.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Saved {
    pub(super) name: String,
    pub(super) level: String,
    path: PathBuf,
}

/// The first string member `key` in `text` (the start of a file, `peek`): its value, if it's a string.
fn string_member(text: &str, key: &str) -> Option<String> {
    let pattern = format!("\"{key}\"");
    let mut from = 0;
    while let Some(i) = text[from..].find(&pattern) {
        let after = from + i + pattern.len();
        let rest = text[after..].trim_start();
        if let Some(rest) = rest.strip_prefix(':') {
            let rest = rest.trim_start();
            if !rest.starts_with('"') {
                return None;
            }
            // (the string up to its closing quote, an escaped one not being it)
            let mut escaped = false;
            for (k, b) in rest.bytes().enumerate().skip(1) {
                match b {
                    b'\\' if !escaped => escaped = true,
                    b'"' if !escaped => return json::parse(&rest[..=k]).ok()?.as_str().map(str::to_string),
                    _ => escaped = false,
                }
            }
            return None;
        }
        from = after;
    }
    None
}

/// A map file's name and level from the start of its text (`PEEK_BYTES`, which the writer puts them
/// in), if it's a map file: what the folder's listing shows without reading the whole file.
fn peek(text: &str) -> Option<(Option<String>, String)> {
    (string_member(text, "format")? == FORMAT).then_some(())?;
    Some((string_member(text, "name").filter(|n| !n.trim().is_empty()), string_member(text, "level")?))
}

/// The folder's maps (`.json` files that are map files, `peek`), by name (any case); none without a
/// folder or with none there yet.
fn list(dir: Option<&Path>) -> Vec<Saved> {
    let Some(entries) = dir.and_then(|d| std::fs::read_dir(d).ok()) else { return vec![] };
    let mut out: Vec<Saved> = entries.filter_map(|e| e.ok()).map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().is_some_and(|x| x.eq_ignore_ascii_case("json")))
        .filter_map(|path| {
            let mut head = vec![];
            std::fs::File::open(&path).ok()?.take(PEEK_BYTES).read_to_end(&mut head).ok()?;
            let (name, level) = peek(&String::from_utf8_lossy(&head))?;
            let name = name.unwrap_or_else(|| path.file_stem().map_or(String::new(), |s| s.to_string_lossy().into_owned()));
            Some(Saved { name, level, path })
        }).collect();
    out.sort_by(|a, b| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()).then(a.path.cmp(&b.path)));
    out
}

// ---------------------------------------------------------------------------------------------
// The state and its system

/// The maps' state (the session's): the folder (`folder`) and its maps, a number new with each change
/// of the listing (the level menu makes its rows anew by it, play_testworld.rs), the map's name (the
/// file it was loaded from or saved to; None: neither), the map count the listing was made on, a map
/// file being loaded, the level menu's asks (a saved map to load, a save), and a message for when the
/// first map is up (BF_TEST_MAP_FILE's problem, `start_file`).
#[derive(Resource)]
pub(super) struct MapFiles {
    dir: Option<PathBuf>,
    saved: Vec<Saved>,
    stamp: u64,
    name: Option<String>,
    seen: usize,
    pending: Option<Pending>,
    want_load: Option<PathBuf>,
    want_save: bool,
    notice: Option<String>,
}

impl Default for MapFiles {
    fn default() -> Self {
        MapFiles { dir: folder(), saved: vec![], stamp: 0, name: None, seen: 0, pending: None, want_load: None, want_save: false, notice: None }
    }
}

impl MapFiles {
    /// The folder's maps, by name.
    pub(super) fn saved(&self) -> &[Saved] {
        &self.saved
    }

    /// A number new with each change of the folder's listing.
    pub(super) fn stamp(&self) -> u64 {
        self.stamp
    }

    /// The map's name: the file it was loaded from or last saved to.
    pub(super) fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// The level menu's Load on saved map `k` (play_testworld.rs): loaded in this frame's `maps`.
    pub(super) fn ask_load(&mut self, k: usize) {
        self.want_load = self.saved.get(k).map(|m| m.path.clone());
    }

    /// The level menu's Save (play_testworld.rs): done in this frame's `maps`, as Ctrl+S.
    pub(super) fn ask_save(&mut self) {
        self.want_save = true;
    }

    /// The name a save takes: `typed` (the level tool's search box), else the map's own, else
    /// `<level> <n>` with the first n no saved map has (`test map <n>` on the test map), MAX_NAME
    /// characters at most.
    pub(super) fn save_name(&self, typed: &str, level: &str) -> String {
        let typed: String = typed.trim().chars().take(MAX_NAME).collect();
        if !typed.trim().is_empty() {
            return typed.trim().to_string();
        }
        if let Some(n) = &self.name {
            return n.clone();
        }
        let base = if level == "flat" { "test map" } else { level };
        (1..).map(|n| format!("{base} {n}")).find(|n| !self.saved.iter().any(|m| m.name.eq_ignore_ascii_case(n))).unwrap_or_default()
    }

    /// The folder listed again; the stamp moves on if it changed.
    fn refresh(&mut self) {
        let saved = list(self.dir.as_deref());
        if saved != self.saved {
            self.saved = saved;
            self.stamp += 1;
        }
    }

    /// The file a load names: a saved map by its name (any case), else a file at that path, else a
    /// file of that name in the folder.
    fn resolve(&self, what: &str) -> Result<PathBuf, String> {
        let w = what.trim();
        if let Some(m) = self.saved.iter().find(|m| m.name.eq_ignore_ascii_case(w)) {
            return Ok(m.path.clone());
        }
        let path = PathBuf::from(w);
        if path.is_file() {
            return Ok(path);
        }
        if let Some(p) = self.dir.as_ref().map(|d| d.join(file_name(w))).filter(|p| p.is_file()) {
            return Ok(p);
        }
        Err(format!("no saved map or map file \"{w}\""))
    }
}

/// How far a map file's load has come on its map: nothing done yet (`Start`: the ground, the camera,
/// the hooks), its things asked for (`Things`, the frame after, with the ground in the arena), waiting
/// for them and the lists (`Wait`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Start,
    Things,
    Wait,
}

/// A map file being loaded: the file and where it was read from, the map count it waits to be over
/// (its level's map is the next: `Session::maps`) and the map it's put on, how far it's come, the
/// placed things asked for (by number, with what each is, a piece's level and type), whether the
/// level's objects were asked to change, when the things were asked for (the map's clock), and what
/// went wrong so far.
struct Pending {
    file: MapFile,
    path: PathBuf,
    after: usize,
    on: Option<usize>,
    stage: Stage,
    asked: Vec<(u32, String, Option<(String, u32)>)>,
    edits: bool,
    asked_at: f32,
    problems: Vec<String>,
}

impl Pending {
    /// `file`, read from `path` with `problems`, to be loaded on the first map after map count `after`.
    fn new(file: MapFile, path: PathBuf, problems: Vec<String>, after: usize) -> Pending {
        Pending { file, path, after, on: None, stage: Stage::Start, asked: vec![], edits: false, asked_at: 0.0, problems }
    }
}

/// Whether BF_TEST_MAP_FILE asks for a map file at the start: the test session starts for it (play_testmap.rs
/// `requested`).
pub(super) fn requested() -> bool {
    std::env::var("BF_TEST_MAP_FILE").is_ok_and(|p| !p.trim().is_empty())
}

/// The map file BF_TEST_MAP_FILE names, read as the session starts (play.rs `main`, with the game data
/// in and before the first map loads): `map` becomes its level, and the maps' state comes back with the
/// file waiting for that map (BF_MAP is passed over). One that can't be read, isn't a map file, or is
/// made on a level the game's list hasn't (play_testworld.rs `level_list`) is reported (on the console
/// now, on the status bar once the map is up) and `map` stays as it was (BF_MAP's, else the test map's).
///
/// Test hook: BF_TEST_MAP_FILE=<path>.
pub(super) fn start_file(game: &Game, map: &mut String) -> Option<MapFiles> {
    let path = PathBuf::from(std::env::var("BF_TEST_MAP_FILE").ok()?.trim());
    let mut files = MapFiles::default();
    match read_file(&path) {
        Ok((file, problems)) if super::testworld::level_list(game).iter().any(|e| e.zone == file.level) => {
            if std::env::var("BF_MAP").is_ok_and(|m| m.trim() != file.level) {
                println!("map file: BF_MAP is passed over: the map is the file's level, {}", file.level);
            }
            println!("map file: {} (\"{}\") to be loaded on {}", path.display(), file.name, file.level);
            map.clone_from(&file.level);
            files.pending = Some(Pending::new(file, path, problems, 0));
        }
        Ok((file, _)) => {
            eprintln!("map file {} not loaded: its level {} isn't one the level list has", path.display(), file.level);
            files.notice = Some(format!("Map file {} not loaded: no level {}", shown(&path), file.level));
        }
        Err(why) => {
            eprintln!("map file {} not loaded: {why}", path.display());
            files.notice = Some(format!("Map file {} not loaded: {}", shown(&path), short(&why)));
        }
    }
    Some(files)
}

/// The first line of a reason, cut for the status bar.
fn short(why: &str) -> String {
    let line = why.lines().next().unwrap_or("");
    let cut: String = line.chars().take(90).collect();
    if cut.len() < line.len() { format!("{cut}...") } else { cut }
}

/// The maps' schedule: after the ground's (`GroundUpdate`, itself after the selection's) and before
/// `PostUpdate`, outside `Update` for the same reason as theirs (a system added there moves the order
/// of unrelated ones: play_editor_select.rs `SelectUpdate`). A map file's ground is put in here and is
/// in the arena by the next frame's `GroundUpdate`, before its things are asked for here. The level
/// objects' changes a load asks for are made right after (play_editor_select.rs `load_edits`).
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
pub struct MapsUpdate;

/// The maps' state and systems, in `MapsUpdate` each frame of a test session: `maps`, then the level
/// objects' changes a load asked for; `forget` as the front end opens. Added after
/// play_editor_ground.rs's (its schedule is put after that one's).
pub fn plugin(app: &mut App) {
    app.init_schedule(MapsUpdate);
    app.world_mut().resource_mut::<MainScheduleOrder>().insert_after(super::editor_ground::GroundUpdate, MapsUpdate);
    app.init_resource::<MapFiles>()
        .add_systems(MapsUpdate, (maps.run_if(super::testtools::active), super::editor_select::load_edits_system().run_if(super::testtools::active)).chain())
        .add_systems(OnEnter(AppState::Menu), forget);
}

/// The front end opened (play_editor.rs `leave_for_menu`): the session's maps are over. The next
/// session (the main menu's EDITOR) counts its maps from 1 again (play_editor.rs `open_from_menu`: a
/// new `Session`), which `seen` may hold already, so the maps' state starts anew here: its first map
/// lists the folder again and is nameless, and a load or a save asked for and not made goes.
fn forget(mut files: ResMut<MapFiles>) {
    files.seen = 0;
    files.name = None;
    files.pending = None;
    files.want_load = None;
    files.want_save = false;
}

/// What `maps` reads of the session and the input.
#[derive(SystemParam)]
struct Input<'w> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    mode: Res<'w, State<EditorMode>>,
    session: Res<'w, Session>,
    player: Res<'w, Player>,
    current: Res<'w, CurrentMap>,
    game: Res<'w, GameData>,
    screen: Res<'w, super::editor_screen::EditorScreen>,
}

/// What a map is made of, as `maps` saves it and a load puts it back: the placed things, the
/// selection (a load's things aren't its steps) and its asks of the tools, the level's objects'
/// changes, the ground and its pools, the guns given, the tools (the edit camera), the hooks (the
/// sky, the music, the squad's slots and a level switch are theirs) and the status bar.
#[derive(SystemParam)]
struct Making<'w> {
    placements: ResMut<'w, Placements>,
    selection: ResMut<'w, Selection>,
    asks: ResMut<'w, Asks>,
    edits: ResMut<'w, LevelEdits>,
    ground: ResMut<'w, Ground>,
    guns: ResMut<'w, Guns>,
    tools: ResMut<'w, Tools>,
    script: ResMut<'w, Script>,
    status: ResMut<'w, UsePanel>,
}

/// What `maps` reads to save a map and check a loaded one: the menus' picks (the sky, the music), the
/// squad's roster, the object tool's list and the grenade types, the lists of pieces, textures and
/// liquids, and the level's objects (each root's place in the level, type and name, and pose).
#[derive(SystemParam)]
struct Reading<'w, 's> {
    world: Res<'w, super::testworld::World>,
    roster: Res<'w, super::testsquad::Roster>,
    catalogue: Res<'w, Catalogue>,
    kits: Option<Res<'w, super::grenade::GrenadeKits>>,
    pieces: Res<'w, super::testscenery::Lists>,
    painter: Res<'w, Painter>,
    pourer: Res<'w, Pourer>,
    levels: Query<'w, 's, (&'static LevelObject, &'static LevelPlaced, &'static Transform)>,
}

/// The maps each frame of a test session: on a new map the folder listed again (and BF_TEST_MAP_FILE's
/// problem shown); a save asked for (Ctrl+S in edit mode, the level menu's Save, BF_EDITOR_SAVE) made;
/// a load asked for (the level menu's saved map, BF_EDITOR_LOAD) read and its level switched to; and a
/// load under way taken a stage on (see the module's notes).
fn maps(mut files: ResMut<MapFiles>, input: Input, mut making: Making, reading: Reading) {
    let files = &mut *files;
    let log = std::env::var("BF_TOOLS_LOG").is_ok();
    let now = input.player.sim_time;
    // a new map: the folder listed again, the map nameless until a load names it
    if input.session.maps != files.seen {
        files.seen = input.session.maps;
        files.refresh();
        files.name = None;
        if let Some(n) = files.notice.take() {
            making.status.message = Some((n, MESSAGE_TIME * 2.0));
        }
    }
    let edit = *input.mode.get() == EditorMode::Edit;
    // the asks: the hooks, Ctrl+S, the level menu's buttons (a save named, or by `save_name`)
    let mut save: Option<Option<String>> = None;
    let mut load: Option<Result<PathBuf, String>> = None;
    for h in &making.script.now {
        match h {
            Hook::MapSave(n) => save = Some(n.clone()),
            Hook::MapLoad(w) => load = Some(files.resolve(w)),
            _ => {}
        }
    }
    let ctrl = input.keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);
    if (edit && ctrl && input.keys.just_pressed(KeyCode::KeyS)) || std::mem::take(&mut files.want_save) {
        save = Some(None);
    }
    if let Some(p) = files.want_load.take() {
        load = Some(Ok(p));
    }
    if let Some(name) = save {
        let typed = if making.tools.panel == Panel::Levels { input.screen.search(Panel::Levels, "levels") } else { "" };
        let name = name.unwrap_or_else(|| files.save_name(typed, &input.current.0));
        let message = match save_map(files, &name, &input, &making, &reading) {
            Ok((path, n)) => {
                println!("map file: saved \"{name}\" ({n}) to {}", path.display());
                files.name = Some(name.clone());
                files.refresh();
                format!("Saved map \"{name}\"")
            }
            Err(why) => {
                let into = files.dir.as_ref().map_or_else(String::new, |d| format!(" in {}", d.display()));
                println!("map file: \"{name}\" not saved{into}: {why}");
                format!("Map not saved: {}", short(&why))
            }
        };
        making.status.message = Some((message, MESSAGE_TIME));
    }
    if let Some(load) = load {
        let message = match load {
            Err(why) => {
                println!("map file not loaded: {why}");
                format!("Map not loaded: {}", short(&why))
            }
            Ok(path) => match start_load(files, &path, &input) {
                Ok((name, level)) => {
                    // (the level menu's own switch: what's on the map goes, the file's level loads)
                    making.script.insert(now, vec![Hook::Level(level.clone())]);
                    format!("Loading map \"{name}\" ({level})")
                }
                Err(why) => {
                    println!("map file {} not loaded: {why}", path.display());
                    format!("Map file {} not loaded: {}", shown(&path), short(&why))
                }
            },
        };
        making.status.message = Some((message, MESSAGE_TIME));
    }
    // a load under way, on its map
    let Some(p) = files.pending.as_mut() else { return };
    if input.session.maps <= p.after {
        return;
    }
    let on = *p.on.get_or_insert(input.session.maps);
    let gone = if on != input.session.maps {
        Some("the map changed before it was all made".to_string())
    } else if input.current.0 != p.file.level {
        Some(format!("its level {} didn't load (the map is {})", p.file.level, input.current.0))
    } else {
        None
    };
    if let Some(why) = gone {
        println!("map file {}: not loaded: {why}", p.path.display());
        making.status.message = Some((format!("Map \"{}\" not loaded: {why}", p.file.name), MESSAGE_TIME * 2.0));
        files.pending = None;
        return;
    }
    match p.stage {
        Stage::Start => {
            files.name = Some(p.file.name.clone());
            load_start(p, edit, &input, &mut making, &reading);
            p.stage = Stage::Things;
            if log {
                println!("t {now:.2}: map file: \"{}\": its ground, camera, sky, music and squad", p.file.name);
            }
        }
        Stage::Things => {
            // (the object tool's list, built in its first frame on the map with the grenade types in)
            let Some(kits) = reading.kits.as_deref().filter(|_| reading.catalogue.ready()) else { return };
            load_things(p, kits, &input, &mut making, &reading);
            p.stage = Stage::Wait;
            if log {
                println!("t {now:.2}: map file: \"{}\": {} placed things asked for, {} level objects", p.file.name, p.asked.len(), p.file.level_objects.len());
            }
        }
        Stage::Wait => {
            if load_done(p, &input, &mut making, &reading) {
                files.pending = None;
            }
        }
    }
}

/// A save: the map gathered (`gather`) and written to its file in the folder (play_settings.rs
/// `write_atomically`: a crash mid-write leaves the last one); where, and what it holds in words. Not
/// while a map file is loading (its things are still coming), nor with no folder.
fn save_map(files: &MapFiles, name: &str, input: &Input, making: &Making, reading: &Reading) -> Result<(PathBuf, String), String> {
    if let Some(p) = &files.pending {
        return Err(format!("still loading map \"{}\"", p.file.name));
    }
    let dir = files.dir.as_ref().ok_or("no maps folder: a test run saves only into BF_MAPS_DIR")?;
    let file = gather(name, input, making, reading);
    let path = dir.join(file_name(name));
    super::settings::write_atomically(&path, &file.to_json()).map_err(|e| format!("{} can't be written: {e}", shown(&path)))?;
    Ok((path, summary(&file)))
}

/// The map as it's made now (see `MapFile`): its things where they were put, whatever play did to them;
/// the level's objects moved (each root's pose now) and deleted; the camera in edit mode.
fn gather(name: &str, input: &Input, making: &Making, reading: &Reading) -> MapFile {
    let kits = reading.kits.as_deref();
    let mut placed = vec![];
    for p in &making.placements.list {
        let thing = match &p.thing {
            Thing::Object { label, kind, team } => match ObjectKind::of(*kind, kits) {
                Some((what, key)) => FileThing::Object { what, key, team: *team, label: label.trim().to_string() },
                None => {
                    println!("map file: placed thing {} ({label}) isn't saved: its kind {kind:?} has no word in the file", p.id);
                    continue;
                }
            },
            Thing::Scenery { zone, kind, archetype } => FileThing::Scenery { zone: zone.clone(), kind: *kind, archetype: *archetype },
            &Thing::Npc { id, kind, team, fight, follow, frozen, placement, weapon } => {
                FileThing::Npc { number: id, kind, team, fight, follow, frozen, placement, gun: weapon }
            }
        };
        placed.push(FilePlacement { id: p.id, thing, at: p.at, yaw: p.yaw, air: p.air });
    }
    // the level's objects: those deleted, and those moved (and not deleted) at their roots' poses now
    let deleted: BTreeSet<u32> = making.edits.deleted().collect();
    let mut level_objects = vec![];
    for index in making.edits.moved().chain(deleted.iter().copied()).collect::<BTreeSet<u32>>() {
        let Some((_, placed, root)) = reading.levels.iter().find(|(o, ..)| o.0 == index) else { continue };
        let pose = (!deleted.contains(&index)).then_some((root.translation, root.rotation));
        level_objects.push(LevelEdit { index, kind: placed.kind, name: placed.name, pose });
    }
    let (sky, music) = reading.world.picked();
    let edit = *input.mode.get() == EditorMode::Edit;
    MapFile {
        version: VERSION,
        name: name.to_string(),
        level: input.current.0.clone(),
        camera: making.tools.freecam.filter(|_| edit).map(|c| FileCamera { at: c.pos, yaw: c.yaw, pitch: c.pitch }),
        sky: sky.map(str::to_string),
        music: music.map(str::to_string),
        squad: Some(FileSquad { types: reading.roster.0, guns: making.guns.squad }),
        placed,
        level_objects,
        ground: making.ground.shape().cloned(),
        pools: making.ground.pools().to_vec(),
    }
}

/// What a map file holds, in words: "6 placed, 2 level objects changed, a ground of 64 cells a side
/// with 1 texture, 1 pool".
fn summary(f: &MapFile) -> String {
    let count = |n: usize, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
    let mut s = format!("{} placed", f.placed.len());
    if !f.level_objects.is_empty() {
        s += &format!(", {} changed", count(f.level_objects.len(), "level object", "level objects"));
    }
    if let Some(g) = &f.ground {
        s += &format!(", a ground of {} cells a side with {}", g.grid.cells, count(g.paint.len(), "texture", "textures"));
    }
    if !f.pools.is_empty() {
        s += &format!(", {}", count(f.pools.len(), "pool", "pools"));
    }
    s
}

/// A load asked for: the file read and checked, and kept to be put on its level's next map (the caller
/// switches to it); its name and level, or why not (another load under way, the file's problem, a
/// level the list hasn't).
fn start_load(files: &mut MapFiles, path: &Path, input: &Input) -> Result<(String, String), String> {
    if let Some(p) = &files.pending {
        return Err(format!("map \"{}\" is still loading", p.file.name));
    }
    let (file, problems) = read_file(path)?;
    if !super::testworld::level_list(&input.game.0).iter().any(|e| e.zone == file.level) {
        return Err(format!("its level {} isn't one the level list has", file.level));
    }
    println!("map file: loading {} (\"{}\", {}): {}", path.display(), file.name, file.level, summary(&file));
    let out = (file.name.clone(), file.level.clone());
    files.pending = Some(Pending::new(file, path.to_path_buf(), problems, input.session.maps));
    Ok(out)
}

/// A load's first frame on its map: the ground and its pools put in (`Ground::load`; the test map's
/// alone: a level's arena has no editor ground), the edit camera put where it was, the sky, the music
/// and each squad slot that differs asked of their hooks (due next frame), each slot's gun given.
fn load_start(p: &mut Pending, edit: bool, input: &Input, making: &mut Making, reading: &Reading) {
    let f = &p.file;
    if f.ground.is_some() || !f.pools.is_empty() {
        if input.current.0 == "flat" {
            making.ground.load(f.ground.clone(), f.pools.clone());
        } else {
            p.problems.push(format!("its ground and pools are the test map's: left out on {}", f.level));
        }
    }
    if let Some(c) = f.camera.filter(|_| edit) {
        making.tools.freecam = Some(FreeCam { pos: c.at, yaw: c.yaw, pitch: c.pitch });
    }
    let mut hooks = vec![];
    hooks.extend(f.sky.clone().map(Hook::Sky));
    hooks.extend(f.music.clone().map(Hook::Music));
    if let Some(s) = f.squad {
        for c in 0..SQUAD {
            if s.types[c] != reading.roster.0[c] {
                hooks.push(Hook::SquadSlot { slot: c.to_string(), kind: s.types[c].map(|k| format!("h_{k:08x}")) });
            }
            if let Some(g) = s.guns[c] {
                match gun_usable(&input.game.0, g) {
                    Ok(()) => making.guns.give(Holder::Slot(c), Some(g)),
                    Err(why) => p.problems.push(format!("slot {}'s gun h_{g:08x}: {why} (left out)", c + 1)),
                }
            }
        }
    }
    if !hooks.is_empty() {
        making.script.insert(input.player.sim_time, hooks);
    }
    making.status.message = Some((format!("Loading map \"{}\"", f.name), MESSAGE_TIME));
}

/// A load's things asked for, the frame after its start (the ground in the arena by then): each placed
/// thing of the file that the loaded data can make, of its tool (`Asks::remake`, under its own number:
/// the NPC tool, the object tool, the scenery tool once its list and piece are in), not steps of the
/// selection's history (`Selection::loading`); the level's objects' changes, made right after
/// (play_editor_select.rs `load_edits`). One that can't be made is reported: an object or NPC type the
/// data hasn't, a piece the scenery list hasn't (once it's in), a grenade type the map's list hasn't;
/// an NPC's level placement or gun that isn't there is left off it.
fn load_things(p: &mut Pending, kits: &super::grenade::GrenadeKits, input: &Input, making: &mut Making, reading: &Reading) {
    let game = &input.game.0;
    let mut remakes = vec![];
    for e in &p.file.placed {
        let made = match &e.thing {
            FileThing::Object { what, key, team, .. } => match what.kind(*key, kits) {
                Some(kind) => match object_label(&reading.catalogue, kind) {
                    Some(label) => Ok((Thing::Object { label: label.clone(), kind, team: *team }, label, None)),
                    None => Err(format!("no {} h_{key:08x} in the object tool's list", what.word())),
                },
                None => Err(format!("no grenade type h_{key:08x} in the loaded data")),
            },
            FileThing::Scenery { zone, kind, archetype } => {
                if reading.pieces.scanned() && !reading.pieces.has(zone, *kind) {
                    Err(format!("no piece {zone}:h_{kind:08x} in the scenery list"))
                } else {
                    Ok((Thing::Scenery { zone: zone.clone(), kind: *kind, archetype: *archetype }, format!("{zone}:h_{kind:08x}"), Some((zone.clone(), *kind))))
                }
            }
            &FileThing::Npc { number, kind, team, fight, follow, frozen, mut placement, mut gun } => {
                let known = super::squad_of(kind) != OTHER || game.character_type(kind).is_some_and(|t| game.has_model(t));
                if !known {
                    Err(format!("no character type h_{kind:08x} with its model in the loaded data"))
                } else {
                    if let Some(q) = placement.filter(|q| !game.placements.iter().any(|x| x.name == *q)) {
                        p.problems.push(format!("placed thing {}: its level placement h_{q:08x} isn't in the loaded data (spawned without it)", e.id));
                        placement = None;
                    }
                    if let Some(Err(why)) = gun.map(|g| gun_usable(game, g)) {
                        p.problems.push(format!("placed thing {}: its gun: {why} (its own instead)", e.id));
                        gun = None;
                    }
                    Ok((Thing::Npc { id: number, kind, team, fight, follow, frozen, placement, weapon: gun }, format!("NPC {number}"), None))
                }
            }
        };
        match made {
            Ok((thing, what, piece)) => {
                p.asked.push((e.id, what, piece));
                remakes.push(Remake { id: e.id, thing, at: e.at, yaw: e.yaw, air: e.air, same: true });
            }
            Err(why) => p.problems.push(format!("placed thing {}: {why} (skipped)", e.id)),
        }
    }
    making.selection.loading(remakes.iter().map(|r| r.id), input.player.sim_time);
    making.asks.remake.extend(remakes);
    if !p.file.level_objects.is_empty() {
        making.edits.ask(p.file.level_objects.clone());
        p.edits = true;
    }
    p.asked_at = input.player.sim_time;
}

/// A load waiting: done once every thing asked for is made (or its piece isn't in the scenery list) and
/// the lists its ground and pools are checked by are in, or LOAD_WAIT s after they were asked for. Then
/// what came of it: the level objects' changes made, a paint's texture the list hasn't (kept and not
/// drawn, play_editor_paint.rs `Painter::unknown`), a pool whose liquid the list hasn't (taken off:
/// `Ground::drop_pools`, else no pool would be put in the arena), each thing not made; on the status bar,
/// and line by line on the console. Whether it's done.
fn load_done(p: &mut Pending, input: &Input, making: &mut Making, reading: &Reading) -> bool {
    if p.edits {
        if let Some((_, failed)) = making.edits.outcome() {
            p.problems.extend(failed);
            p.edits = false;
        }
    }
    let unmakeable = |piece: &Option<(String, u32)>| piece.as_ref().is_some_and(|(z, k)| reading.pieces.scanned() && !reading.pieces.has(z, *k));
    let things = p.asked.iter().all(|(id, _, piece)| making.placements.get(*id).is_some() || unmakeable(piece));
    let painted = making.ground.shape().is_some_and(|s| !s.paint.is_empty());
    let lists = (!painted || reading.painter.scanned()) && (making.ground.pools().is_empty() || reading.pourer.scanned());
    let late = input.player.sim_time - p.asked_at > LOAD_WAIT;
    if !(things && lists && !p.edits) && !late {
        return false;
    }
    if reading.painter.scanned() {
        for l in making.ground.shape().map_or(&[][..], |s| &s.paint[..]) {
            if reading.painter.entry_of(&l.key).is_none() {
                p.problems.push(format!("the ground's paint of {} h_{:08x}: no such texture in the list (kept, not drawn)", l.key.zone, l.key.material));
            }
        }
    }
    if reading.pourer.scanned() {
        for pool in making.ground.drop_pools(|pool| reading.pourer.entry_of(&pool.key).is_some()) {
            p.problems.push(format!("a pool of {} h_{:08x}: no such liquid in the list (left out)", pool.key.zone, pool.key.name));
        }
    }
    let mut made = 0;
    for (id, what, piece) in &p.asked {
        if making.placements.get(*id).is_some() {
            made += 1;
        } else if unmakeable(piece) {
            // (the scenery list came in after the things were asked for: its tool passes the piece over)
            p.problems.push(format!("placed thing {id}: no piece {what} in the scenery list (skipped)"));
        } else {
            p.problems.push(format!("placed thing {id} ({what}) wasn't made"));
        }
    }
    making.selection.loaded();
    let name = &p.file.name;
    println!("map file {}: \"{name}\" loaded on {}: {made} of {} placed things made{}", p.path.display(), p.file.level, p.file.placed.len(),
             if late { format!(" (gave up waiting after {LOAD_WAIT:.0} s)") } else { String::new() });
    for why in &p.problems {
        println!("map file: {why}");
    }
    let message = match p.problems.len() {
        0 => format!("Loaded map \"{name}\""),
        1 => format!("Loaded map \"{name}\": 1 problem (on the console)"),
        n => format!("Loaded map \"{name}\": {n} problems (on the console)"),
    };
    making.status.message = Some((message, MESSAGE_TIME * 2.0));
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A map file with something in every section, and numbers that don't round-trip through f64 text
    /// written short (0.1, 1/3, -0, a denormal's neighbourhood).
    fn sample() -> MapFile {
        let grid = GroundGrid { origin: Vec2::new(-2.0, -2.0), spacing: 1.0, cells: 4 };
        let side = grid.side();
        let heights: Vec<f32> = (0..side * side).map(|i| GROUND + (i as f32 * 0.1).sin() / 3.0).collect();
        let weights: Vec<f32> = (0..side * side).map(|i| (i % 3) as f32 / 3.0).collect();
        MapFile {
            version: VERSION,
            name: "My \"first\" map".into(),
            level: "flat".into(),
            camera: Some(FileCamera { at: Vec3::new(0.1, 12.345_679, -7.0), yaw: -0.0, pitch: -0.785_398_2 }),
            sky: Some("sdm_e34".into()),
            music: Some("track:sdm_e34:2".into()),
            squad: Some(FileSquad { types: [Some(0x1234_abcd), None, Some(7), Some(0xffff_ffff)], guns: [None, Some(0xfa9e_169d), None, None] }),
            placed: vec![
                FilePlacement { id: 1, thing: FileThing::Object { what: ObjectKind::Turret, key: 0x13e0_90b2, team: Some(1), label: "Human turret (e05)".into() },
                                at: Vec3::new(3.0, -1.05, 4.5), yaw: 1.0 / 3.0, air: false },
                FilePlacement { id: 2, thing: FileThing::Object { what: ObjectKind::Grenade, key: 0x0000_0001, team: None, label: String::new() },
                                at: Vec3::new(1e-7, 2.5, -3.25), yaw: 0.0, air: true },
                FilePlacement { id: 4, thing: FileThing::Scenery { zone: "sdm_e34".into(), kind: 0xdead_beef, archetype: 0x0bad_f00d },
                                at: Vec3::new(-10.0, -1.05, 10.0), yaw: std::f32::consts::PI, air: false },
                FilePlacement { id: 5, thing: FileThing::Npc { number: 3, kind: 0x5555_aaaa, team: 1, fight: false, follow: true, frozen: true,
                                                               placement: Some(0x0102_0304), gun: Some(0x0a0b_0c0d) },
                                at: Vec3::new(6.0, -1.05, -6.0), yaw: -2.0, air: false },
            ],
            level_objects: vec![
                LevelEdit { index: 3, kind: 0xe04e_5a0e, name: 0x0000_0042, pose: Some((Vec3::new(1.5, 0.25, -9.0), Quat::from_rotation_y(0.7))) },
                LevelEdit { index: 9, kind: 0xfbdc_d828, name: 0x0000_0043, pose: None },
            ],
            ground: Some(Shape { grid, heights, paint: vec![Layer { key: PaintKey { zone: "sdm_e34".into(), material: 0x0c0f_fee0 }, weights }] }),
            pools: vec![Pool { key: LiquidKey { zone: "sdm_e13".into(), name: 0x0001_0203 }, lo: Vec2::new(-1.5, -1.0), hi: Vec2::new(1.25, 2.0),
                               round: true, surface: GROUND - 0.25, depth: 1.5 }],
        }
    }

    /// A map written and read back is the same map, to the bit (`MapFile`'s numbers are f32s compared
    /// exactly), with nothing passed over.
    #[test]
    fn a_map_round_trips() {
        let map = sample();
        let text = map.to_json();
        let (back, problems) = MapFile::from_json(&text).expect("read back");
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(back, map);
        // (and written again, the same text)
        assert_eq!(back.to_json(), text);
        assert!(text.starts_with("{\n  \"format\": \"bf_play map\",\n  \"version\": 1,\n  \"name\": \"My \\\"first\\\" map\",\n  \"level\": \"flat\",\n"), "{text}");
    }

    /// What a reader doesn't know is passed over: a member, a section, a member of an entry.
    #[test]
    fn what_it_doesnt_know_is_passed_over() {
        let text = r#"{ "format": "bf_play map", "version": 1, "level": "sdm_e34", "lights": [ { "at": [1, 2, 3] } ], "author": "me",
                         "placed": [ { "id": 1, "kind": "npc", "number": 1, "type": "h_00000001", "team": 1, "at": [0, 0, 0], "mood": "grumpy" } ] }"#;
        let (map, problems) = MapFile::from_json(text).expect("read");
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(map.level, "sdm_e34");
        assert_eq!(map.placed.len(), 1);
        assert!(matches!(map.placed[0].thing, FileThing::Npc { number: 1, fight: true, follow: false, frozen: false, .. }));
    }

    /// An entry of a kind the demo doesn't know, or one that can't be read, is skipped and reported; the
    /// rest is read.
    #[test]
    fn unknown_kinds_are_reported_and_skipped() {
        let text = r#"{ "format": "bf_play map", "level": "flat", "placed": [
            { "id": 1, "kind": "lamp", "at": [0, 0, 0] },
            { "id": 2, "kind": "object", "object": "rocket", "type": "h_00000001", "at": [0, 0, 0] },
            { "id": 3, "kind": "object", "object": "pickup", "type": "h_0000000g", "at": [0, 0, 0] },
            { "id": 4, "kind": "object", "object": "pickup", "type": "h_00000002", "at": [0, 0] },
            { "id": 5, "kind": "object", "object": "pickup", "type": "h_00000002", "at": [1, 2, 3] },
            { "id": 5, "kind": "object", "object": "pickup", "type": "h_00000003", "at": [1, 2, 3] } ] }"#;
        let (map, problems) = MapFile::from_json(text).expect("read");
        assert_eq!(map.placed.len(), 1);
        assert_eq!(map.placed[0].id, 5);
        assert_eq!(problems.len(), 5, "{problems:?}");
        assert!(problems[0].contains("\"lamp\""));
        assert!(problems[1].contains("\"rocket\""));
        assert!(problems[2].contains("type"));
        assert!(problems[3].contains("at"));
        assert!(problems[4].contains("twice"));
    }

    /// A text that isn't a map file is refused, saying why: not JSON (with the place), another format, no
    /// level. A later version is read, with a note.
    #[test]
    fn broken_files_are_refused() {
        let e = MapFile::from_json("{ \"format\": \"bf_play map\", \"level\": \"flat\",\n  \"placed\": [ { \"id\": 1, ] }").unwrap_err();
        assert!(e.contains("line 2"), "{e}");
        assert!(MapFile::from_json("[1, 2]").unwrap_err().contains("not a JSON object"));
        assert!(MapFile::from_json("{ \"format\": \"something else\", \"level\": \"flat\" }").unwrap_err().contains("something else"));
        assert!(MapFile::from_json("{ \"level\": \"flat\" }").unwrap_err().contains("format"));
        assert!(MapFile::from_json("{ \"format\": \"bf_play map\" }").unwrap_err().contains("level"));
        assert!(MapFile::from_json("").is_err());
        assert!(MapFile::from_json("\u{0}\u{1}garbage").is_err());
        let (map, problems) = MapFile::from_json("{ \"format\": \"bf_play map\", \"version\": 7, \"level\": \"SDM_E34\" }").expect("read");
        assert_eq!(map.level, "sdm_e34");
        assert_eq!(problems.len(), 1);
        assert!(problems[0].contains("version 7"));
    }

    /// A ground the editor couldn't have made is left out, saying why (a grid of no cells, heights that
    /// don't fill it, a texture painted twice); the rest of the file is still read.
    #[test]
    fn a_bad_ground_is_left_out() {
        let mut map = sample();
        let good = map.to_json();
        for (from, to, says) in [("\"cells\": 4", "\"cells\": 0", "0 cells"), ("\"spacing\": 1", "\"spacing\": -1", "spacing")] {
            let (back, problems) = MapFile::from_json(&good.replacen(from, to, 1)).expect("read");
            assert!(back.ground.is_none());
            assert!(problems.len() == 1 && problems[0].contains(says), "{problems:?}");
            assert_eq!(back.placed.len(), map.placed.len());
        }
        let g = map.ground.as_mut().unwrap();
        g.paint.push(g.paint[0].clone());
        let (back, problems) = MapFile::from_json(&map.to_json()).expect("read");
        assert!(back.ground.is_none());
        assert!(problems[0].contains("two layers"), "{problems:?}");
        let mut map = sample();
        map.ground.as_mut().unwrap().heights[3] = 1000.0;
        assert!(MapFile::from_json(&map.to_json()).expect("read").1[0].contains("height"));
        let mut map = sample();
        map.pools[0].depth = 0.0;
        let (back, problems) = MapFile::from_json(&map.to_json()).expect("read");
        assert!(back.pools.is_empty() && problems[0].contains("deep"), "{problems:?}");
    }

    /// A name makes a file name every system holds; a device's name gets a `_`.
    #[test]
    fn names_make_file_names() {
        assert_eq!(file_name("My map 2"), "My map 2.json");
        assert_eq!(file_name("  a/b\\c:d*e?  "), "a_b_c_d_e_.json");
        assert_eq!(file_name("..."), "___.json");
        assert_eq!(file_name(""), "map.json");
        assert_eq!(file_name("con"), "con_.json");
        assert_eq!(file_name("LPT1"), "LPT1_.json");
        assert_eq!(file_name("COM0"), "COM0.json");
        assert_eq!(file_name(&"x".repeat(100)).len(), MAX_NAME + 5);
        assert_eq!(file_name("café"), "caf_.json");
    }

    /// The listing's look at the start of a file: its name and level if it's a map file.
    #[test]
    fn the_listing_peeks() {
        let text = sample().to_json();
        assert_eq!(peek(&text), Some((Some("My \"first\" map".into()), "flat".into())));
        assert_eq!(peek("{ \"format\": \"bf_play map\", \"level\": \"e05\" }"), Some((None, "e05".into())));
        assert_eq!(peek("{ \"format\": \"other\", \"level\": \"e05\" }"), None);
        assert_eq!(peek("{ \"level\": \"e05\" }"), None);
        assert_eq!(string_member("{ \"name\" : \"a\\\\\" }", "name"), Some("a\\".into()));
    }

    /// The name a save takes: the typed one, else the map's, else the level's first free number.
    #[test]
    fn save_names() {
        let mut files = MapFiles { dir: None, saved: vec![], stamp: 0, name: None, seen: 0, pending: None, want_load: None, want_save: false, notice: None };
        assert_eq!(files.save_name("", "flat"), "test map 1");
        files.saved.push(Saved { name: "Test Map 1".into(), level: "flat".into(), path: PathBuf::new() });
        assert_eq!(files.save_name("  ", "flat"), "test map 2");
        assert_eq!(files.save_name("", "sdm_e34"), "sdm_e34 1");
        files.name = Some("mine".into());
        assert_eq!(files.save_name("", "flat"), "mine");
        assert_eq!(files.save_name(" ours ", "flat"), "ours");
    }
}
