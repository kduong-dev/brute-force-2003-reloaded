//! Saving and loading a map (#188): the demo's own map file, JSON (src/json.rs, the crate's own reader
//! and writer), in a `maps` folder of the player's, which the map editor's level tool lists and loads.
//! Not a game format: the game has no editor and no map files of its own; its levels are its archives
//! (out of scope).
//!
//!  - **What a map file holds** (`MapFile`; the format is in viewer/docs/editor.md, "Saving and
//!    loading a map"): the level it's made on; what the tools placed (play_editor.rs `Placements`:
//!    objects, an effect that stays among them (#691, play_editor_effects.rs: the object words `effect`
//!    and `ale_effect`), scenery, NPCs, each with its number, its place and turn and whether it hangs or drops
//!    (and how deep a piece or an object is set into the ground, `sunk`: #769, play_editor_select.rs);
//!    an NPC's number, type, team, behaviour, level placement and gun; a turret's team; an object's or
//!    piece's light, `"light": "indoor"` or `"outdoor"`, left out for "as its level", #705,
//!    play_editor_indoor.rs; a ship with rooms, #1016, by its source and its name in words, `"kind": "model"`:
//!    play_placed_ships.rs); the lights
//!    (#189, play_editor_lights.rs: a section of their own, `lights`, each light's number, colour,
//!    intensity and range, its place and turn and whether it hangs); the level's own objects the
//!    selection moved or deleted (play_editor_select.rs `LevelEdits`); the ground, its paint, its shade
//!    (#705, play_editor_shade.rs: the ground's `shade`, a weight a point like a paint's, left out when
//!    nothing is shaded) and its
//!    pools (#194, #195, #186, the test map's); the sky and the music picked (play_testworld.rs
//!    `World::picked`); the fog set on the map (#699, play_editor_fog.rs `MapFog::set`: none, the map's
//!    own); the map's lighting where it has its own, its indoor light too (#705), and the members of it
//!    this demo doesn't read (#704,
//!    play_editor_lighting.rs: a member of its own, `lighting`; a file without one, an older demo's,
//!    lights the map as before); the squad's slots and their guns (play_testsquad.rs `Roster`,
//!    play_gun_choice.rs `Guns::squad`: a slot's gun, and the guns a predefined squad gives it in
//!    place of its type's own, `Guns::squad_guns`); the edit camera; and whether the test map's floor is bare
//!    (#309, `bare`: a map the front end's CREATE LEVEL made, without the test map's rack, pickups,
//!    pillars and music, play.rs `bare_floor`). The editor's scripting (#532) and tunnel
//!    pieces (#652) are later tickets': each a section of its own.
//!  - **Versioned and open**: `format` says it's a map file, `version` which (VERSION). A later ticket
//!    that adds a section leaves the version; one that changes what a member means raises it, and this
//!    demo refuses a file of a later version, saying so (#188's review). A reader passes over the
//!    members, the sections and the entries it doesn't know or can't make (a kind it doesn't know, one it
//!    can't read, a type the loaded data hasn't), reporting each entry, and keeps them (`Kept`): a save
//!    of the map writes them back as they were, so an older demo doesn't drop a later one's section (a
//!    demo before #189 keeps the lights so; #189 added its section and left the version).
//!    Never a crash: a file that isn't JSON, or isn't a map file, is refused whole and says why (the line
//!    and column, json.rs).
//!  - **Held to what the editor makes** (#188's review): MAX_FILE_BYTES at most; MAX_PLACED placed
//!    things, play_editor_lights.rs MAX_LIGHTS lights and MAX_LEVEL_EDITS level objects' changes loaded
//!    (the rest kept); a light the light tool could have made (its `check`); numbers up to MAX_ID
//!    (play_editor.rs: the tools number nothing past it, so a map loaded with a thing numbered MAX_ID
//!    takes no new thing, saying so, `no_number`, and a save never writes a number a load skips); a
//!    light whose number another entry has numbered after the file's highest (#189's review: a demo
//!    before #189 can give a thing it places a light's number, `MapFile::from_json`);
//!    places within MAX_REACH of the map's middle (one past it is put at its edge); a fog the fog view
//!    could have made (play_editor_fog.rs `check`); a ground and pools
//!    the editor could have made (play_editor_ground.rs and play_editor_pools.rs `check`), whose paint
//!    and liquids are of the level list's levels (a zone names an archive to read: one that isn't a
//!    level could name a file anywhere, `load_start`); a name without control characters (`clean_name`).
//!  - **Where** (`folder`): BF_MAPS_DIR, else `maps` beside the settings file (play_settings.rs
//!    `user_folder`: %APPDATA%\BruteForceReloaded\maps on Windows). A run that leaves the player's
//!    folders alone (play_settings.rs `private_run`: a test run, a BF_EDITOR_* hook, BF_SETTINGS set)
//!    has none without BF_MAPS_DIR: it lists nothing and saves nothing, so an agent's run never writes
//!    into the player's folder, as it never touches the player's settings (#506). A map is `<name>.json`
//!    (`file_name`).
//!  - **Saving** (Ctrl+S in edit mode, the level tool's Save as button, BF_EDITOR_SAVE): the map as it's
//!    made. Ctrl+S saves under the map's own name (the one it was loaded or last saved under, or CREATE
//!    LEVEL gave it: #690, `MapFiles::name_new_map`), else
//!    `<level> <n>` (`MapFiles::save_name`); the Save as button under the name typed in the level tool's
//!    search box, else as Ctrl+S (#188's review). The map's own file (the one it was loaded from or last
//!    saved to, `MapFiles::own`) is written over without a word; any other file there is asked about
//!    first, a map of the same name too (a fresh map saved as "castle" over yesterday's, a copy over its
//!    original; two names can make one file name: case, `a/b` and `a_b`, the first MAX_STEM characters):
//!    "Replace the saved map "castle"? Y/N" on the status bar and in the level tool, a plain Y (or its
//!    first button) writes over it, N (or its second) saves nothing (`target`, `Replace`, `answer_keys`:
//!    #188's review, the product owner's call). The question stays up until it's answered (through F5,
//!    over the other messages); a new map or another save drops it, unsaved. What play did to the placed
//!    things (taken, dead) isn't the map's: each is saved where it was put.
//!  - **Loading** (a saved map picked in the level tool, BF_EDITOR_LOAD, BF_TEST_MAP_FILE at the start):
//!    the file is read whole and checked (`MapFile::from_json`), its level switched to (play_testworld.rs
//!    `Hook::Level`, the level tool's own switch; at the start the session's map is the file's level),
//!    then on its map, a frame at a time (`Stage`): its numbers kept for its things (`keep_numbers`: one a
//!    thing on the map has already, a hook's at the map's first frame, is given a new one), the ground and
//!    the pools put in place, the camera, the fog (a file without one: the map's own), and the sky, the
//!    music and the squad's slots asked of their hooks, its guns given and its loadouts asked of theirs
//!    (`Hook::SquadGuns`); the frame after, with the ground
//!    in the arena, the placed things asked of their tools as the selection's undo asks (`Asks::remake`,
//!    each under its number, an NPC under its NPC number) and the level's objects moved and deleted
//!    (play_editor_select.rs `load_edits`): with scenery among them the pieces and lights first, and the
//!    characters and objects once every piece is in (`wait_for_pieces`, #1045: they come down on the floor
//!    under them as they're made; one taken off the map while the load waits counts as made, `is_made`);
//!    then, once they're made (or a tool gave up
//!    on them), the lists are in and the sky and the music it asked for are up, what couldn't be made (a
//!    piece, a pool's liquid or a paint's texture the lists haven't) is reported, on the status bar and
//!    line by line where the run's lines go: the console, or a release build's log file, which the status
//!    bar then names (`loaded_line`, #833's review). Nothing loaded is a step of the undo: the loaded map
//!    is where it starts.
//!
//! Test hooks: BF_EDITOR_SAVE=<s>[,<name>] and BF_EDITOR_LOAD=<s>,<name or path> (play_testtools.rs
//! `Script`), BF_TEST_MAP_FILE=<path> (`start_file`) and BF_MAPS_DIR=<folder> (`folder`); a save's
//! question is answered by BF_TEST_KEYS=<s>,y (or n), as the keyboard answers it (`answer_keys`), or by
//! BF_EDITOR_OPTION=<s>,0 (or 1) with the level tool open.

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
use super::editor::{EditorMode, Placements, Thing, MAX_ID};
use super::editor_ground::{Ground, Layer, PaintKey, Shape};
use super::editor_indoor::LightUse;
use super::editor_paint::Painter;
use super::editor_shade::{is_shade, shade_key};
use super::editor_lights::Lamp;
use super::editor_pools::{LiquidKey, Pool, Pourer};
use super::editor_select::{Asks, LevelEdit, LevelEdits, Remake, Selection};
use super::gun_choice::{gun_usable, Guns, Holder};
use super::placed_doors::{half_word, read_half, DoorSet, Opens, SwitchAt};
use super::settings::Env;
use super::ship_kit::{Model, SOURCE};
use super::testtools::{object_label, Catalogue, FreeCam, Hook, Kind, Panel, Script, Session, Tools, MESSAGE_TIME};

/// What a map file's `format` member says: the demo's.
pub(super) const FORMAT: &str = "bf_play map";
/// The map file's version: 1, #188's. A later ticket that adds a section an older demo can pass over
/// (and keeps, `Kept`) leaves it; one that changes what a member means raises it, and an older demo
/// refuses that file (`MapFile::from_json`, #188's review).
pub(super) const VERSION: u32 = 1;
/// The level menu's group of the saved maps, after the levels (play_testworld.rs).
pub(super) const SAVED_GROUP: &str = "saved maps";
/// The top-level members this demo reads (`MapFile::from_json`); any other is kept (`Kept::members`).
const MEMBERS: [&str; 16] = ["format", "version", "name", "level", "bare", "camera", "sky", "music", "squad", "placed", "lights", "level_objects", "ground",
                               "pools", "fog", "lighting"];
/// The longest map name (characters): a longer one is cut where it's typed, named by a hook or read
/// (`clean_name`); a line of the status bar cuts it shorter where it must (play_editor_screen.rs
/// `fit`). The demo's.
const MAX_NAME: usize = 200;
/// How many of a name's characters its file name keeps (`file_name`): names alike that far make one file
/// name, and a save asks before one replaces the other (`target`). The demo's.
const MAX_STEM: usize = 60;
/// The most bytes a map file may have (it's read whole before it's parsed): the biggest ground, 256
/// cells a side with 8 layers of paint (play_editor_ground.rs MAX_CELLS, MAX_LAYERS), is about 6 MB of
/// text, and MAX_PLACED things and MAX_LEVEL_EDITS changes about 3 MB more. The demo's (64 MB before
/// #188's review).
pub(super) const MAX_FILE_BYTES: u64 = 16 << 20;
/// The most entries of a file's list of placed things that are read (the rest skipped and kept): the
/// tester's file of 1000 crates loads (#188's review). The demo's.
const MAX_PLACED: usize = 4096;
/// The most entries of a file's list of level objects' changes that are read (the rest skipped and
/// kept): a level has a few thousand objects (e05: 2579, viewer/docs/editor.md). The demo's.
const MAX_LEVEL_EDITS: usize = 10_000;
/// How far from the map's middle (m, along x, y and z) a file's place may be: one past it is put at its
/// edge, saying so (#188's review: places of 3e38 m were loaded). Well past the test map's floor
/// (play.rs FLOOR_SIZE, 200 m) and, a guess, any level's ground; an f32 there still holds a millimetre.
/// The demo's.
const MAX_REACH: f32 = 10_000.0;
/// The most lines of a load's problems the console gets (then how many more): a file of thousands of
/// bad entries isn't printed whole (#188's review). The demo's.
const MAX_PROBLEM_LINES: usize = 50;
/// The most characters of another map's name a save's question shows (`Replace::question`, then `...`):
/// the status bar's line holds the question's words and about this much more. The demo's.
const MAX_ASKED: usize = 40;
/// How much of a file the folder's listing reads for its name and level (bytes): the writer puts them
/// first. The demo's.
const PEEK_BYTES: u64 = 4096;
/// How long a load waits for the things it asked for (s, the hooks' clock, which runs under the map
/// editor's freeze: play_editor_freeze.rs `hooks_clock`, #192): the lists of every level's
/// pieces, textures and liquids are read on threads (some seconds), then the pieces are built one a
/// frame; the characters and objects that wait for them (#1045) wait this long past the last piece that
/// came in, then as long for themselves. Reloaded's own.
const LOAD_WAIT: f32 = 60.0;
/// The file names Windows keeps for its devices: a map named so is saved as `<name>_.json` (and
/// COM1-9, LPT1-9, `reserved`).
const RESERVED: [&str; 4] = ["CON", "PRN", "AUX", "NUL"];

// ---------------------------------------------------------------------------------------------
// The file: what it holds, written and read

/// A map file's contents (see the module's notes), as read or to be written: the version it was
/// written as, its name, the level, whether the test map's floor is bare (#309: CREATE LEVEL's empty
/// map, play.rs `bare_floor`; the test map's alone), the edit camera, the sky and music picked (their
/// hooks' words: play_testworld.rs `World::picked`; None, the map's own), the fog set (#699: None, the
/// map's own), the squad, what the tools
/// placed (the lights among them, #189: the file has them in a section of their own), the level's
/// objects changed, the ground and the pools; the map's lighting and the members of it this demo
/// doesn't read (#704, play_editor_lighting.rs `FileLighting`: None, the map's own and nothing kept);
/// and what this demo didn't load of it (`Kept`).
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct MapFile {
    pub(super) version: u32,
    pub(super) name: String,
    pub(super) level: String,
    pub(super) bare: bool,
    pub(super) camera: Option<FileCamera>,
    pub(super) sky: Option<String>,
    pub(super) music: Option<String>,
    pub(super) fog: Option<super::editor_fog::Fog>,
    pub(super) lighting: Option<super::editor_lighting::FileLighting>,
    pub(super) squad: Option<FileSquad>,
    pub(super) placed: Vec<FilePlacement>,
    pub(super) level_objects: Vec<LevelEdit>,
    pub(super) ground: Option<Shape>,
    pub(super) pools: Vec<Pool>,
    pub(super) kept: Kept,
}

/// What a map file holds that this demo didn't load, kept to be written back as it was by a save of
/// the map (#188's review: an older demo mustn't drop a later ticket's section, as one before #189 the
/// lights, nor what it couldn't make on this data): the top-level members it doesn't know, in the file's
/// order; the entries of its lists it skipped (one it couldn't read; one it couldn't make: a type the
/// loaded data hasn't, a piece whose archive couldn't be loaded, a level object that isn't there, a light
/// past the most a map takes; one past a list's cap; a pool of a liquid the list hasn't); and its ground,
/// its fog (#699) and its lighting (#704), if they were left out (each written back while
/// the map has none of its own). A skipped entry is written back from what was read of it (`Value`s
/// keep their numbers' text, json.rs); one the load read whole and couldn't make, from its reading
/// (`placement_json`): members of an entry this demo doesn't know aren't kept.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Kept {
    pub(super) members: Vec<(String, Value)>,
    pub(super) placed: Vec<Value>,
    pub(super) lights: Vec<Value>,
    pub(super) level_objects: Vec<Value>,
    pub(super) ground: Option<Value>,
    pub(super) pools: Vec<Value>,
    pub(super) fog: Option<Value>,
    pub(super) lighting: Option<Value>,
}

impl Kept {
    /// How many entries and sections it holds.
    fn len(&self) -> usize {
        self.members.len() + self.placed.len() + self.lights.len() + self.level_objects.len() + self.ground.is_some() as usize + self.pools.len()
            + self.fog.is_some() as usize + self.lighting.is_some() as usize
    }
}

/// The edit camera (play_testtools.rs `FreeCam`): where it is, its turn and its pitch (rad).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct FileCamera {
    pub(super) at: Vec3,
    pub(super) yaw: f32,
    pub(super) pitch: f32,
}

/// The squad: each slot's character type (play_testsquad.rs `Roster`; None, empty), the gun the
/// editor gave it (play_gun_choice.rs `Guns::squad`; None, its type's own) and the guns a predefined
/// squad gives it in place of its type's own (`Guns::squad_guns`, the file's `weapons`; empty: its
/// type's own), by CHARACTERS index.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct FileSquad {
    pub(super) types: [Option<u32>; SQUAD],
    pub(super) guns: [Option<u32>; SQUAD],
    /// each slot's loadout, in its inventory's order; empty for its type's own
    pub(super) weapons: [Vec<u32>; SQUAD],
}

/// A placed thing (play_editor.rs `Placement`): its number, what it is, where it was put (an object's
/// lowest point, a piece's origin, an NPC's feet, a light's middle) and its turn (rad), whether it
/// was put in the air, and how far (m) under the ground it's set (#769: the selection takes a piece or
/// an object under it with Alt held; 0 on it, in the air and for what doesn't sink, the file's `sunk`).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct FilePlacement {
    pub(super) id: u32,
    pub(super) thing: FileThing,
    pub(super) at: Vec3,
    pub(super) yaw: f32,
    pub(super) air: bool,
    pub(super) sunk: f32,
}

/// What a placed thing is (play_editor.rs `Thing`, with a grenade by its type's name, not its place in
/// the map's grenade list): an object of the object tool's (its kind, key, a turret's team, and the
/// menu's label, for a reader), a level's piece of scenery (its level, type and archetype), an NPC
/// (its number, type, team, behaviour, level placement and gun), or a light (#189: its colour,
/// intensity and range; the file's `lights`). An object or piece also has its light (#705: as its
/// level, indoor or outdoor; play_editor_indoor.rs `LightUse`), written only when it isn't "as its
/// level", so a file from before #705, which has none, reads every one as its level and saves again as
/// it was. As its level is now as the level lights the type (`Piece::light_usage`), so on a game level
/// such a file's pieces of an indoor type take the level's indoor pair where the demo before #705 lit
/// them all by the outdoor pair: the product owner kept the new look (#705's review).
/// A piece of scenery that's a door or a gate standing open (#1001) has `"pose": "open"`; shut is the
/// default and isn't written, so a file from before #1001 reads every door shut. A build from before
/// it passes the member over (one whose list has no sliding doors can't place those, `Kept`).
/// One that works (#725, play_placed_doors.rs `DoorSet`) has `"opens"` instead: `"automatic"`, or
/// `"manual"` with its switch's colour, `"switch": "green"` or `"red"`, and, only where one has been
/// moved or deleted, `"switch_front"` and `"switch_back"` (`door_json`); a door that opens by one
/// half has `"leaf": "left"` or `"right"`; and one that stays open once it has opened `"stays_open": true`. A
/// file from before #725 has none of them and reads as it did; a build from before it passes them over, and
/// the door stays shut there. (One from before `stays_open` alone passes that over, and the door shuts again.)
/// A door's or gate's origin stands over its floor (`Piece::lift`, `"lift"`, m), and its `at` is its
/// origin as every piece's is: written only when it isn't 0, so a file from before #1001 and one of
/// no door read as they did, and a build that passes it over still puts it at `at`, where it stood.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum FileThing {
    Object { what: ObjectKind, key: u32, team: Option<u8>, label: String, light: LightUse },
    Scenery { zone: String, kind: u32, archetype: u32, light: LightUse, door: DoorSet, lift: f32 },
    Npc { number: u32, kind: u32, team: u8, fight: bool, follow: bool, frozen: bool, placement: Option<u32>, gun: Option<u32> },
    Light(Lamp),
    /// a ship with rooms (#1016), an object to the tools: written as a kind of its own, `model`, by its name. A version before it
    /// passes the entry over, saying so, and keeps it (`Kept`)
    Ship(Model),
}

/// The object tool's kinds that are placed (play_testtools.rs `Kind`), as the file names them: an
/// effect only as one that stays (#691, play_editor_effects.rs; one played once, or put on a body, is
/// never a placement): an effect type (`Effect`: one with damage areas, or one the effects group puts on
/// a body, by its type's hash) or an ALE effect (`AleEffect`, by its name's hash).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ObjectKind {
    Pickup,
    Weapon,
    Grenade,
    Breakable,
    Turret,
    Stand,
    TurretOnStand,
    Effect,
    AleEffect,
    /// the hummer (#662, the object tool's "vehicles" group): `"object": "vehicle"`, its type's key. A word an older demo doesn't
    /// know: it passes over the entry and keeps it (`Kept`), so the version stays 1
    Vehicle,
}

/// Each object kind's word in the file (`effect` and `ale_effect` since #691, `vehicle` since #662: the
/// version stays 1, and a demo before them skips such an entry and keeps it, `Kept`).
const OBJECT_WORDS: [(ObjectKind, &str); 10] = [
    (ObjectKind::Pickup, "pickup"),
    (ObjectKind::Weapon, "weapon"),
    (ObjectKind::Grenade, "grenade"),
    (ObjectKind::Breakable, "breakable"),
    (ObjectKind::Turret, "turret"),
    (ObjectKind::Stand, "stand"),
    (ObjectKind::TurretOnStand, "turret_on_stand"),
    (ObjectKind::Effect, "effect"),
    (ObjectKind::AleEffect, "ale_effect"),
    (ObjectKind::Vehicle, "vehicle"),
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
    /// `GrenadeKit::def`; an effect's: its type's hash, an ALE effect's its name's: #691, a placed
    /// effect is one that stays), None for a grenade not in `kits` and for a ship (`FileThing::Ship`).
    fn of(kind: Kind, kits: Option<&super::grenade::GrenadeKits>) -> Option<(ObjectKind, u32)> {
        Some(match kind {
            Kind::Pickup(k) => (ObjectKind::Pickup, k),
            Kind::Weapon(k) => (ObjectKind::Weapon, k),
            Kind::Grenade(i) => (ObjectKind::Grenade, kits?.0.get(i)?.def.name),
            Kind::Breakable(k) => (ObjectKind::Breakable, k),
            Kind::Turret(k) => (ObjectKind::Turret, k),
            Kind::Stand(k) => (ObjectKind::Stand, k),
            Kind::OnStand(k) => (ObjectKind::TurretOnStand, k),
            Kind::Body(k) | Kind::Effect(k) => (ObjectKind::Effect, k),
            Kind::Ale(k) => (ObjectKind::AleEffect, k),
            Kind::Vehicle(k) => (ObjectKind::Vehicle, k),
            Kind::Ship(_) => return None,
        })
    }

    /// The object tool's kind for this kind and key, None for a grenade type not in `kits`. An effect
    /// type is the effects group's (`Kind::Body`) if that group has it, else one with damage areas
    /// (play_testtools.rs `effect_type_kind`).
    fn kind(self, key: u32, kits: &super::grenade::GrenadeKits) -> Option<Kind> {
        Some(match self {
            ObjectKind::Pickup => Kind::Pickup(key),
            ObjectKind::Weapon => Kind::Weapon(key),
            ObjectKind::Grenade => Kind::Grenade(kits.0.iter().position(|k| k.def.name == key)?),
            ObjectKind::Breakable => Kind::Breakable(key),
            ObjectKind::Turret => Kind::Turret(key),
            ObjectKind::Stand => Kind::Stand(key),
            ObjectKind::TurretOnStand => Kind::OnStand(key),
            ObjectKind::Effect => super::testtools::effect_type_kind(key),
            ObjectKind::AleEffect => Kind::Ale(key),
            ObjectKind::Vehicle => Kind::Vehicle(key),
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

/// Member `key` as a number from 1 to MAX_ID (a placed thing's `id`, an NPC's `number`: `what`), or why
/// not (#188's review: an id near u32::MAX overflowed the next placement's count).
fn id_at(v: &Value, key: &str, what: &str) -> Result<u32, String> {
    match v.get(key) {
        None => Err(format!("no {what}")),
        Some(Value::Number(t)) if t.bytes().all(|b| b.is_ascii_digit()) => match t.parse::<u32>() {
            Ok(0) => Err(format!("its {what} is 0 (they're from 1)")),
            Ok(n) if n <= MAX_ID => Ok(n),
            _ => Err(format!("its {what} {t} is over {MAX_ID}")),
        },
        Some(_) => Err(format!("its {what} isn't a whole number")),
    }
}

/// The entries of list `key` of the file (`what` in a problem's words): none if it's missing or null;
/// one that isn't a list is reported and left out.
fn list_at<'a>(top: &'a Value, key: &str, what: &str, problems: &mut Vec<String>) -> &'a [Value] {
    match top.get(key) {
        None | Some(Value::Null) => &[],
        Some(v) => v.items().unwrap_or_else(|| {
            problems.push(format!("the {what}: not a list (left out)"));
            &[]
        }),
    }
}

/// `at` brought within MAX_REACH of the map's middle along each axis, if it's past it (#188's review:
/// places of 3e38 m were loaded); None if it's within.
fn beyond_reach(at: Vec3) -> Option<Vec3> {
    let near = at.clamp(Vec3::splat(-MAX_REACH), Vec3::splat(MAX_REACH));
    (near != at).then_some(near)
}

/// What a problem says of a place brought within MAX_REACH (`beyond_reach`).
fn reach_note(it: &str) -> String {
    format!("{it}: its place is past {MAX_REACH} m from the map's middle (put at that edge)")
}

/// A map's name as it's kept: each control character (a line break, a tab ...) a space, trimmed, and
/// MAX_NAME characters at most (#188's review: a name with a line break showed on the status bar
/// without its closing quote). Where a name comes in: typed, a hook's, a file's.
pub(super) fn clean_name(name: &str) -> String {
    let spaced: String = name.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    let cut: String = spaced.trim().chars().take(MAX_NAME).collect();
    cut.trim_end().to_string()
}

impl MapFile {
    /// The file's text (the module's notes; the format in viewer/docs/editor.md, "Saving and loading a
    /// map"): `format`, `version`, `name` and `level` first (the folder's listing reads them, `peek`),
    /// `bare` where the floor is (#309; a map whose floor isn't has none, as before it), then the
    /// camera, the sky, the music, the fog (#699; the kept one where none is set), the map's lighting
    /// where it has its own or members of it kept (#704; the kept one where it has neither), the squad,
    /// the placed things, the lights (#189), the level's
    /// objects, the ground and the pools, each list's kept entries after its own (`Kept`), the kept
    /// ground where there is none, and last the members this demo doesn't know, as they were.
    pub(super) fn to_json(&self) -> String {
        let mut top: Vec<(&str, Value)> = vec![
            ("format", Value::text(FORMAT)),
            ("version", Value::uint(VERSION as u64)),
            ("name", Value::text(self.name.clone())),
            ("level", Value::text(self.level.clone())),
        ];
        if self.bare {
            top.push(("bare", Value::Bool(true)));
        }
        if let Some(c) = self.camera {
            top.push(("camera", Value::object(vec![("at", vec3(c.at)), ("yaw", Value::f32(c.yaw)), ("pitch", Value::f32(c.pitch))])));
        }
        if let Some(s) = &self.sky {
            top.push(("sky", Value::text(s.clone())));
        }
        if let Some(m) = &self.music {
            top.push(("music", Value::text(m.clone())));
        }
        if let Some(f) = self.fog.as_ref().map(super::editor_fog::to_json).or_else(|| self.kept.fog.clone()) {
            top.push(("fog", f));
        }
        if let Some(l) = self.lighting.as_ref().map(super::editor_lighting::lighting_json).or_else(|| self.kept.lighting.clone()) {
            top.push(("lighting", l));
        }
        if let Some(s) = &self.squad {
            let keys = |k: &[Option<u32>; SQUAD]| Value::Array(k.iter().map(|k| k.map_or(Value::Null, hash)).collect());
            let mut squad = vec![("types", keys(&s.types)), ("guns", keys(&s.guns))];
            // (the slots' loadouts, only where a slot has one: a map without one keeps its file as before)
            if s.weapons.iter().any(|w| !w.is_empty()) {
                let lists = s.weapons.iter().map(|w| Value::Array(w.iter().copied().map(hash).collect())).collect();
                squad.push(("weapons", Value::Array(lists)));
            }
            top.push(("squad", Value::object(squad)));
        }
        let kept = &self.kept;
        let (lights, placed): (Vec<&FilePlacement>, Vec<&FilePlacement>) = self.placed.iter().partition(|p| matches!(p.thing, FileThing::Light(_)));
        top.push(("placed", Value::Array(placed.into_iter().map(placement_json).chain(kept.placed.iter().cloned()).collect())));
        top.push(("lights", Value::Array(lights.into_iter().map(placement_json).chain(kept.lights.iter().cloned()).collect())));
        top.push(("level_objects", Value::Array(self.level_objects.iter().map(level_edit_json).chain(kept.level_objects.iter().cloned()).collect())));
        if let Some(g) = self.ground.as_ref().map(ground_json).or_else(|| kept.ground.clone()) {
            top.push(("ground", g));
        }
        top.push(("pools", Value::Array(self.pools.iter().map(pool_json).chain(kept.pools.iter().cloned()).collect())));
        let mut members: Vec<(String, Value)> = top.into_iter().map(|(k, v)| (k.to_string(), v)).collect();
        members.extend(kept.members.iter().cloned());
        json::write(&Value::Object(members))
    }

    /// A map file read from its text, and what in it was passed over and why (each entry it couldn't
    /// read, a ground, a pool or a light the editor couldn't have made: play_editor_ground.rs,
    /// play_editor_pools.rs and play_editor_lights.rs `check`; a place brought within MAX_REACH; a light
    /// whose number another entry has, numbered after the file's highest), with what it didn't load kept
    /// (`Kept`). Err: not a map file at all (not JSON, another `format`, no level), or one of a later
    /// version, and why.
    pub(super) fn from_json(text: &str) -> Result<(MapFile, Vec<String>), String> {
        // (where first: the status bar cuts a long reason short)
        let top = json::parse(text).map_err(|e| format!("it isn't JSON at line {}, column {}: {}", e.line, e.column, e.what))?;
        let Some(members) = top.members() else {
            return Err("it isn't a map file: not a JSON object".into());
        };
        match top.get("format").and_then(Value::as_str) {
            Some(FORMAT) => {}
            Some(other) => return Err(format!("it isn't a map file: its format is \"{other}\", not \"{FORMAT}\"")),
            None => return Err(format!("it isn't a map file: no \"format\": \"{FORMAT}\"")),
        }
        // (a later version means something this demo would read wrongly: refused, #188's review)
        let version = match top.get("version") {
            None | Some(Value::Null) => 0,
            Some(Value::Number(t)) if t.bytes().all(|b| b.is_ascii_digit()) => match t.parse::<u32>() {
                Ok(v) if v <= VERSION => v,
                _ => return Err(format!("it's version {t}, newer than this demo's {VERSION}")),
            },
            Some(_) => return Err("its version isn't a whole number".into()),
        };
        let level = top.get("level").and_then(Value::as_str).map(str::trim).filter(|l| !l.is_empty())
            .ok_or("it names no level")?.to_ascii_lowercase();
        let name = clean_name(top.get("name").and_then(Value::as_str).unwrap_or(""));
        let mut file = MapFile { version, name, level, ..default() };
        let mut problems = vec![];
        // (a bare floor is the test map's: a level has none of the test map's things to leave out)
        match top.get("bare") {
            None | Some(Value::Null) => {}
            Some(v) => match v.as_bool() {
                Some(b) => file.bare = b && file.level == "flat",
                None => problems.push("its bare floor: it isn't true or false (left out)".into()),
            },
        }
        // (the members it doesn't know: a later ticket's sections, kept as they are)
        file.kept.members = members.iter().filter(|(k, _)| !MEMBERS.contains(&k.as_str())).cloned().collect();
        if let Some(c) = top.get("camera").filter(|c| !c.is_null()) {
            let read = (|| Ok::<_, String>(FileCamera { at: vec3_at(c, "at")?, yaw: number_at(c, "yaw")?, pitch: number_at(c, "pitch")? }))();
            match read {
                Ok(mut cam) => {
                    if let Some(at) = beyond_reach(cam.at) {
                        problems.push(reach_note("the camera"));
                        cam.at = at;
                    }
                    file.camera = Some(cam);
                }
                Err(why) => problems.push(format!("the camera: {why} (left out)")),
            }
        }
        for (key, slot) in [("sky", &mut file.sky), ("music", &mut file.music)] {
            match top.get(key) {
                None | Some(Value::Null) => {}
                Some(v) => match v.as_str() {
                    Some(s) => *slot = Some(s.to_string()),
                    None => problems.push(format!("the {key}: it isn't a string (left out)")),
                },
            }
        }
        // the fog set on the map (#699): one the fog view couldn't have made is left out, and kept
        if let Some(v) = top.get("fog").filter(|v| !v.is_null()) {
            match super::editor_fog::from_json(v) {
                Ok(f) => file.fog = Some(f),
                Err(why) => {
                    problems.push(format!("the fog: {why} (left out)"));
                    file.kept.fog = Some(v.clone());
                }
            }
        }
        // the map's lighting (#704): one the page couldn't have set is left out (the map has its own), and
        // kept as the fog is
        if let Some(v) = top.get("lighting").filter(|v| !v.is_null()) {
            match super::editor_lighting::read_lighting(v) {
                Ok(l) => file.lighting = Some(l),
                Err(why) => {
                    problems.push(format!("the lighting: {why} (left out)"));
                    file.kept.lighting = Some(v.clone());
                }
            }
        }
        if let Some(s) = top.get("squad").filter(|s| !s.is_null()) {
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
            // (each slot's loadout: a list of hashes, or null for none; a file without `weapons`, an
            // older one's, has none in any slot)
            let weapons = |v: &Value| -> Result<[Vec<u32>; SQUAD], String> {
                let mut out: [Vec<u32>; SQUAD] = std::array::from_fn(|_| Vec::new());
                let Some(v) = v.get("weapons").filter(|v| !v.is_null()) else { return Ok(out) };
                let items = v.items().filter(|a| a.len() == SQUAD).ok_or_else(|| format!("its weapons isn't {SQUAD} slots"))?;
                for (c, v) in items.iter().enumerate() {
                    let list = match v {
                        Value::Null => continue,
                        v => v.items().ok_or_else(|| format!("its weapons' slot {c} isn't a list of hashes"))?,
                    };
                    for x in list {
                        out[c].push(hash_of(x).ok_or_else(|| format!("its weapons' slot {c} has something that isn't a hash"))?);
                    }
                }
                Ok(out)
            };
            match keys("types").and_then(|types| Ok(FileSquad { types, guns: keys("guns")?, weapons: weapons(s)? })) {
                Ok(squad) => file.squad = Some(squad),
                Err(why) => problems.push(format!("the squad: {why} (left out)")),
            }
        }
        // (an entry is named by its own number when it has one a reader can see, else by its place in
        // the list: "placed thing 20", "placed thing (entry 3)")
        let named = |v: &Value, n: usize, what: &str, key: &str| match v.get(key).and_then(Value::as_u32) {
            Some(i) => format!("{what} {i}"),
            None => format!("{what} (entry {})", n + 1),
        };
        let placed = list_at(&top, "placed", "placed things", &mut problems);
        let (mut ids, mut numbers) = (BTreeSet::new(), BTreeSet::new());
        for (n, v) in placed.iter().enumerate() {
            if n == MAX_PLACED {
                problems.push(format!("{} placed things past the first {MAX_PLACED} (skipped)", placed.len() - n));
                file.kept.placed.extend(placed[n..].iter().cloned());
                break;
            }
            let it = named(v, n, "placed thing", "id");
            let read = read_placement(v).and_then(|p| match p.thing {
                _ if ids.contains(&p.id) => Err("its number is used twice".to_string()),
                FileThing::Npc { number, .. } if numbers.contains(&number) => Err(format!("NPC number {number} is used twice")),
                _ => Ok(p),
            });
            match read {
                Ok(mut p) => {
                    ids.insert(p.id);
                    if let FileThing::Npc { number, .. } = p.thing {
                        numbers.insert(number);
                    }
                    if let Some(at) = beyond_reach(p.at) {
                        problems.push(reach_note(&it));
                        p.at = at;
                    }
                    file.placed.push(p);
                }
                Err(why) => {
                    problems.push(format!("{it}: {why} (skipped)"));
                    file.kept.placed.push(v.clone());
                }
            }
        }
        // the lights (#189): numbered as the placed things are, a number for one or the other. One whose
        // number another entry has (a placed thing's, read or kept, or a light's before it) is numbered
        // after the file's highest, its placed things' and lights' (kept ones too), with a problem that
        // says so, and kept under that number if it isn't read: a demo from before #189 keeps the lights
        // as a member it doesn't know and can give a thing it places one of their numbers, and such a
        // light, skipped and kept, went at the next save, whose things have its number (`gather`; #189's
        // review). With no number left (one of the file's is MAX_ID) it's skipped and kept as it is.
        // Those past MAX_LIGHTS are kept, said in one problem, under their numbers, new or not (#189's
        // second review: one with a taken number kept as it was went at the next save too).
        let lights = list_at(&top, "lights", "lights", &mut problems);
        let raw_id = |v: &Value| v.get("id").and_then(Value::as_u32).filter(|&i| i <= MAX_ID);
        let mut taken: BTreeSet<u32> = placed.iter().filter_map(raw_id).collect();
        let mut highest = placed.iter().chain(lights).filter_map(raw_id).max().unwrap_or(0);
        let most = super::editor_lights::MAX_LIGHTS;
        let mut past = 0;
        for (n, v) in lights.iter().enumerate() {
            let mut v = v.clone();
            if let Some(was) = raw_id(&v).filter(|i| taken.contains(i)) {
                if highest >= MAX_ID {
                    problems.push(format!("light {was}: its number is used twice, and no other is left (skipped)"));
                    file.kept.lights.push(v);
                    continue;
                }
                highest += 1;
                problems.push(format!("light {was}: its number is used twice (numbered {highest})"));
                if let Some(x) = v.get_mut("id") {
                    *x = Value::uint(highest.into());
                }
            }
            taken.extend(raw_id(&v));
            if n >= most {
                past += 1;
                file.kept.lights.push(v);
                continue;
            }
            let it = named(&v, n, "light", "id");
            match read_light(&v) {
                Ok(mut p) => {
                    if let Some(at) = beyond_reach(p.at) {
                        problems.push(reach_note(&it));
                        p.at = at;
                    }
                    file.placed.push(p);
                }
                Err(why) => {
                    problems.push(format!("{it}: {why} (skipped)"));
                    file.kept.lights.push(v);
                }
            }
        }
        if past > 0 {
            problems.push(format!("{past} lights past the first {most} (skipped)"));
        }
        let edits = list_at(&top, "level_objects", "level objects", &mut problems);
        let mut objects = BTreeSet::new();
        for (n, v) in edits.iter().enumerate() {
            if n == MAX_LEVEL_EDITS {
                problems.push(format!("{} level objects past the first {MAX_LEVEL_EDITS} (skipped)", edits.len() - n));
                file.kept.level_objects.extend(edits[n..].iter().cloned());
                break;
            }
            let it = named(v, n, "level object", "index");
            match read_level_edit(v) {
                Ok(e) if objects.contains(&e.index) => {
                    problems.push(format!("{it}: it's in the list twice (skipped)"));
                    file.kept.level_objects.push(v.clone());
                }
                Ok(mut e) => {
                    objects.insert(e.index);
                    if let Some((at, turn)) = e.pose {
                        if let Some(near) = beyond_reach(at) {
                            problems.push(reach_note(&it));
                            e.pose = Some((near, turn));
                        }
                    }
                    file.level_objects.push(e);
                }
                Err(why) => {
                    problems.push(format!("{it}: {why} (skipped)"));
                    file.kept.level_objects.push(v.clone());
                }
            }
        }
        if let Some(g) = top.get("ground").filter(|g| !g.is_null()) {
            match read_ground(g) {
                Ok(shape) => file.ground = Some(shape),
                Err(why) => {
                    problems.push(format!("the ground: {why} (left out)"));
                    file.kept.ground = Some(g.clone());
                }
            }
        }
        let pools = list_at(&top, "pools", "pools", &mut problems);
        let most = super::editor_pools::MAX_POOLS;
        for (n, v) in pools.iter().enumerate() {
            if n == most {
                problems.push(format!("{} pools past the first {most} (left out)", pools.len() - n));
                file.kept.pools.extend(pools[n..].iter().cloned());
                break;
            }
            // (each named by its own place in the list: #188's review; none over a hole in the file's ground, #692: a pool
            // needs a bottom, play_editor_pools.rs `bottomless`)
            let bottom = |p: &Pool| file.ground.as_ref().and_then(|g| super::editor_pools::bottomless(g, p)).map_or(Ok(()), Err);
            match read_pool(v).and_then(|p| super::editor_pools::check(&p).map(|_| p)).and_then(|p| bottom(&p).map(|_| p)) {
                Ok(p) => file.pools.push(p),
                Err(why) => {
                    problems.push(format!("pool {}: {why} (left out)", n + 1));
                    file.kept.pools.push(v.clone());
                }
            }
        }
        Ok((file, problems))
    }
}

/// A level object's change as the file writes it: its place in the level, type and name, then where
/// it was moved (and its turn) or that it was deleted.
fn level_edit_json(e: &LevelEdit) -> Value {
    let mut m = vec![("index", Value::uint(e.index as u64)), ("type", hash(e.kind)), ("name", hash(e.name))];
    match e.pose {
        Some((at, turn)) => {
            m.push(("at", vec3(at)));
            m.push(("rotation", Value::Array(turn.to_array().iter().map(|&x| Value::f32(x)).collect())));
        }
        None => m.push(("deleted", Value::Bool(true))),
    }
    Value::object(m)
}

/// The ground as the file writes it: its grid (origin, spacing, cells), its heights by rows, each
/// layer of paint (its texture's level and material, and its weights by rows), its shade (#705, its
/// weights by rows, only with any: play_editor_shade.rs) and its holes (#692: `hole_runs`, only with
/// any, so a ground with none is written as before).
fn ground_json(g: &Shape) -> Value {
    let side = g.grid.side();
    let mut members = vec![
        ("origin", vec2(g.grid.origin)),
        ("spacing", Value::f32(g.grid.spacing)),
        ("cells", Value::uint(g.grid.cells as u64)),
        ("heights", rows(&g.heights, side)),
        ("paint", Value::Array(g.paint.iter().filter(|l| !is_shade(&l.key)).map(|l| Value::object(vec![
            ("level", Value::text(l.key.zone.clone())),
            ("material", hash(l.key.material)),
            ("weights", rows(&l.weights, side)),
        ])).collect())),
    ];
    if let Some(shade) = g.paint.iter().find(|l| is_shade(&l.key)) {
        members.push(("shade", Value::object(vec![("weights", rows(&shade.weights, side))])));
    }
    let runs = hole_runs(g);
    if !runs.is_empty() {
        let run = |(i, j, n): (usize, usize, usize)| Value::Array([i, j, n].map(|x| Value::uint(x as u64)).to_vec());
        members.push(("holes", Value::Array(runs.into_iter().map(run).collect())));
    }
    Value::object(members)
}

/// A ground's holes (#692) as the file writes them: each row's runs of cells cut out along x, `(i, j,
/// n)` for n cells from cell (i, j), the rows in turn. A hole a few cells across is a few runs, where
/// a flag a cell would be the grid's 65,536 at MAX_CELLS.
fn hole_runs(g: &Shape) -> Vec<(usize, usize, usize)> {
    let n = g.grid.cells as usize;
    let mut out = vec![];
    for j in 0..n {
        let row = &g.holes[j * n..(j + 1) * n];
        let mut i = 0;
        while i < n {
            let run = row[i..].iter().take_while(|&&h| h).count();
            if run > 0 {
                out.push((i, j, run));
            }
            i += run.max(1);
        }
    }
    out
}

/// A ground's holes read (#692: `hole_runs`' runs, none if the member is missing or null, as a file
/// from before #692 has it) for a grid of `cells` cells a side, a flag a cell; or why not: a run that
/// isn't three whole numbers, or one off the grid.
fn read_holes(g: &Value, cells: usize) -> Result<Vec<bool>, String> {
    let mut holes = vec![false; cells * cells];
    let runs = match g.get("holes") {
        None | Some(Value::Null) => return Ok(holes),
        Some(v) => v.items().ok_or("its holes aren't a list of runs")?,
    };
    for (k, run) in runs.iter().enumerate() {
        let r: Option<Vec<u32>> = run.items().filter(|a| a.len() == 3).and_then(|a| a.iter().map(Value::as_u32).collect());
        let Some([i, j, n]) = r.map(|r| [r[0] as usize, r[1] as usize, r[2] as usize]) else {
            return Err(format!("its hole run {} isn't three whole numbers (a cell's i and j, and how many cells along x)", k + 1));
        };
        if n == 0 || j >= cells || i + n > cells {
            return Err(format!("its hole run {} ({i}, {j}, {n}) isn't on its grid of {cells} cells a side", k + 1));
        }
        holes[j * cells + i..j * cells + i + n].fill(true);
    }
    Ok(holes)
}

/// A pool as the file writes it: its liquid's level and type, its box, its shape, surface and depth.
fn pool_json(p: &Pool) -> Value {
    Value::object(vec![
        ("level", Value::text(p.key.zone.clone())),
        ("liquid", hash(p.key.name)),
        ("lo", vec2(p.lo)),
        ("hi", vec2(p.hi)),
        ("round", Value::Bool(p.round)),
        ("surface", Value::f32(p.surface)),
        ("depth", Value::f32(p.depth)),
    ])
}

/// A placed thing as the file writes it: its number and kind, what it is, then where (and how deep it's
/// set into the ground, `sunk`, only where it is: #769, so a file of nothing sunk is as before); a light
/// (#189, in the file's `lights`) its number, colour, intensity and range, then where (no kind: its
/// section says it).
fn placement_json(p: &FilePlacement) -> Value {
    let mut m: Vec<(&str, Value)> = vec![("id", Value::uint(p.id as u64))];
    match &p.thing {
        FileThing::Object { what, key, team, label, light } => {
            m.push(("kind", Value::text("object")));
            m.push(("object", Value::text(what.word())));
            m.push(("type", hash(*key)));
            if let Some(t) = team {
                m.push(("team", Value::uint(*t as u64)));
            }
            m.push(("label", Value::text(label.clone())));
            light_json(&mut m, *light);
        }
        FileThing::Scenery { zone, kind, archetype, light, door, lift } => {
            m.push(("kind", Value::text("scenery")));
            m.push(("level", Value::text(zone.clone())));
            m.push(("type", hash(*kind)));
            m.push(("archetype", hash(*archetype)));
            light_json(&mut m, *light);
            door_json(&mut m, door);
            if *lift != 0.0 {
                m.push(("lift", Value::f32(*lift)));
            }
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
        FileThing::Light(l) => {
            m.push(("colour", Value::Array(l.colour.iter().map(|&c| Value::f32(c)).collect())));
            m.push(("intensity", Value::f32(l.intensity)));
            m.push(("range", Value::f32(l.range)));
        }
        FileThing::Ship(model) => {
            m.push(("kind", Value::text("model")));
            m.push(("source", Value::text(SOURCE)));
            m.push(("name", Value::text(model.word())));
        }
    }
    m.push(("at", vec3(p.at)));
    m.push(("yaw", Value::f32(p.yaw)));
    m.push(("air", Value::Bool(p.air)));
    if p.sunk > 0.0 {
        m.push(("sunk", Value::f32(p.sunk)));
    }
    Value::object(m)
}

/// Member `sunk` (`placement_json`, #769): how far (m) a placed thing's lowest point is set into the
/// ground under it, 0 if it's missing (on the ground, in the air, a file from before #769) or the thing
/// hangs (`air`: what's in the air isn't set into the ground); else a number from 0 to MAX_REACH, or why
/// it isn't. Its `at` is where it is, under the ground already: this says where its ground is.
fn sunk_at(v: &Value, air: bool) -> Result<f32, String> {
    match v.get("sunk") {
        None | Some(Value::Null) => Ok(0.0),
        Some(s) => {
            let sunk = s.as_f32().filter(|d| d.is_finite() && (0.0..=MAX_REACH).contains(d))
                .ok_or_else(|| format!("its sunk isn't a depth from 0 to {MAX_REACH} m"))?;
            Ok(if air { 0.0 } else { sunk })
        }
    }
}

/// An object's or piece's light (#705) as the file writes it: `"light": "indoor"` or `"outdoor"`, and
/// nothing for "as its level" (the default, and what a file from before #705 means: see `FileThing`).
fn light_json(m: &mut Vec<(&str, Value)>, light: LightUse) {
    if light != LightUse::Level {
        m.push(("light", Value::text(light.word())));
    }
}

/// Member `light` (`light_json`) read: "as its level" if it's missing, or why it can't be.
fn light_at(v: &Value) -> Result<LightUse, String> {
    match v.get("light") {
        None | Some(Value::Null) => Ok(LightUse::Level),
        Some(l) => l.as_str().and_then(LightUse::of_word).ok_or_else(|| "its light isn't \"level\", \"indoor\" or \"outdoor\"".to_string()),
    }
}

/// Member `lift` (a piece of scenery's, `placement_json`, #1001): how far (m) its `at`, its origin,
/// stands over its lowest point (`Thing::lift`), 0 if it's missing (a file from before #1001, or a
/// piece that has none); else a number within MAX_REACH of 0, or why it isn't.
fn lift_at(v: &Value) -> Result<f32, String> {
    match v.get("lift") {
        None | Some(Value::Null) => Ok(0.0),
        Some(l) => l.as_f32().filter(|l| l.is_finite() && l.abs() <= MAX_REACH).ok_or_else(|| format!("its lift isn't within {MAX_REACH} m of 0")),
    }
}

/// The members of a door's two switches (`door_json`), the one before it and the one behind it.
const SWITCH_KEYS: [&str; 2] = ["switch_front", "switch_back"];

/// How a door opens (#1001, #725: `DoorSet`) as the file writes it (see `FileThing`): nothing for one
/// that stays shut, `"pose": "open"` for one that stays open, `"opens"` and its switch for one that works,
/// its half, if it opens by one alone, and `"stays_open": true`, if it's set to stay open once it has
/// opened. A switch has a member only where it isn't beside the door: `[x, y, z, yaw]` where the selection
/// put it, in the door's own frame (m, its height over the door's floor, and rad), or `"none"` if it was
/// deleted.
fn door_json(m: &mut Vec<(&str, Value)>, door: &DoorSet) {
    match door.how {
        Opens::Shut => {}
        Opens::Open => m.push(("pose", Value::text("open"))),
        Opens::Automatic => m.push(("opens", Value::text("automatic"))),
        Opens::Green | Opens::Red => {
            m.push(("opens", Value::text("manual")));
            m.push(("switch", Value::text(door.how.word())));
            for (key, at) in SWITCH_KEYS.into_iter().zip(door.switches) {
                match at {
                    SwitchAt::Beside => {}
                    SwitchAt::At { at, yaw } => m.push((key, Value::Array([at.x, at.y, at.z, yaw].map(Value::f32).into()))),
                    SwitchAt::Off => m.push((key, Value::text("none"))),
                }
            }
        }
    }
    if door.half.is_some() {
        m.push(("leaf", Value::text(half_word(door.half))));
    }
    if door.stays_open {
        m.push(("stays_open", Value::Bool(true)));
    }
}

/// Member `key`'s word in small letters: None if it's missing, or why it can't be.
fn word_at(v: &Value, key: &str, words: &str) -> Result<Option<String>, String> {
    match v.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(w) => w.as_str().map(|w| Some(w.to_ascii_lowercase())).ok_or_else(|| format!("its {key} isn't {words}")),
    }
}

/// How a door opens read (`door_json`), a door that stays shut if none of its members are there, or why
/// it can't be. `pose` says whether one stands open, and isn't read where `opens` says it works.
fn door_at(v: &Value) -> Result<DoorSet, String> {
    let bad = |key: &str, words: &str| Err(format!("its {key} isn't {words}"));
    let (poses, ways, colours) = ("\"open\" or \"shut\"", "\"automatic\" or \"manual\"", "\"green\" or \"red\"");
    let leaves = "\"left\", \"right\" or \"both\"";
    let how = match word_at(v, "opens", ways)?.as_deref() {
        None => match word_at(v, "pose", poses)?.as_deref() {
            None | Some("shut") => Opens::Shut,
            Some("open") => Opens::Open,
            Some(_) => return bad("pose", poses),
        },
        Some("automatic") => Opens::Automatic,
        Some("manual") => match word_at(v, "switch", colours)?.as_deref() {
            None | Some("green") => Opens::Green,
            Some("red") => Opens::Red,
            Some(_) => return bad("switch", colours),
        },
        Some(_) => return bad("opens", ways),
    };
    let half = match word_at(v, "leaf", leaves)? {
        None => None,
        Some(w) => match read_half(&w) {
            Some(half) => half,
            None => return bad("leaf", leaves),
        },
    };
    let mut switches = [SwitchAt::Beside; 2];
    for (key, at) in SWITCH_KEYS.into_iter().zip(&mut switches).filter(|_| how.manual()) {
        *at = match v.get(key) {
            None | Some(Value::Null) => SwitchAt::Beside,
            Some(w) if w.as_str().is_some_and(|w| w.eq_ignore_ascii_case("none")) => SwitchAt::Off,
            Some(place) => match numbers(place, 4).filter(|n| n.iter().all(|x| x.is_finite() && x.abs() <= MAX_REACH)) {
                Some(n) => SwitchAt::At { at: Vec3::new(n[0], n[1], n[2]), yaw: n[3] },
                None => return Err(format!("its {key} isn't four numbers (x, y, z within {MAX_REACH} m of the door, and its turn) or \"none\"")),
            },
        };
    }
    Ok(DoorSet { how, half, switches, stays_open: flag_at(v, "stays_open", false)? })
}

/// A placed thing read (`placement_json`), or why it can't be: its number and an NPC's number from 1 to
/// MAX_ID (`id_at`), its depth in the ground from 0 to MAX_REACH (`sunk_at`, #769).
fn read_placement(v: &Value) -> Result<FilePlacement, String> {
    let id = id_at(v, "id", "number")?;
    let kind = text_at(v, "kind")?;
    let thing = match kind.as_str() {
        "object" => {
            let word = text_at(v, "object")?;
            let what = ObjectKind::named(&word).ok_or_else(|| format!("an object of a kind this demo doesn't know (\"{word}\")"))?;
            let team = match v.get("team") {
                None | Some(Value::Null) => None,
                Some(t) => Some(t.as_u32().and_then(|t| u8::try_from(t).ok()).ok_or("its team isn't 0 to 255")?),
            };
            let label = v.get("label").and_then(Value::as_str).unwrap_or("").to_string();
            FileThing::Object { what, key: hash_at(v, "type")?, team, label, light: light_at(v)? }
        }
        "scenery" => FileThing::Scenery {
            zone: text_at(v, "level")?.to_ascii_lowercase(),
            kind: hash_at(v, "type")?,
            archetype: hash_at(v, "archetype")?,
            light: light_at(v)?,
            door: door_at(v)?,
            lift: lift_at(v)?,
        },
        "npc" => FileThing::Npc {
            number: id_at(v, "number", "NPC number")?,
            kind: hash_at(v, "type")?,
            team: count_at(v, "team").ok().and_then(|t| u8::try_from(t).ok()).ok_or("its team isn't 0 to 255")?,
            fight: flag_at(v, "fight", true)?,
            follow: flag_at(v, "follow", false)?,
            frozen: flag_at(v, "frozen", false)?,
            placement: maybe_hash(v, "placement")?,
            gun: maybe_hash(v, "gun")?,
        },
        "model" => {
            let (source, name) = (text_at(v, "source")?, text_at(v, "name")?);
            if !source.eq_ignore_ascii_case(SOURCE) {
                return Err(format!("a model of a source this version doesn't know (\"{source}\")"));
            }
            FileThing::Ship(Model::of_word(&name).ok_or_else(|| format!("a model this version doesn't have (\"{source}:{name}\")"))?)
        }
        other => return Err(format!("a thing of a kind this demo doesn't know (\"{other}\")")),
    };
    // (read in the order they were before #769, so an entry wrong in two says the same of it)
    let (at, yaw, air) = (vec3_at(v, "at")?, yaw_at(v)?, flag_at(v, "air", false)?);
    Ok(FilePlacement { id, thing, at, yaw, air, sunk: sunk_at(v, air)? })
}

/// Member `yaw` as a number, 0 if it's missing.
fn yaw_at(v: &Value) -> Result<f32, String> {
    match v.get("yaw") {
        None => Ok(0.0),
        Some(y) => y.as_f32().ok_or_else(|| "its yaw isn't a number".to_string()),
    }
}

/// A light read (#189, `placement_json`'s: its number from 1 to MAX_ID, colour, intensity (1 if it's
/// missing), range, place, turn and whether it hangs, true if that's missing: a light is put over the
/// ground), and checked as the light tool makes one (play_editor_lights.rs `check`), or why it can't be.
fn read_light(v: &Value) -> Result<FilePlacement, String> {
    let id = id_at(v, "id", "number")?;
    let c = numbers(want(v, "colour")?, 3).ok_or("its colour isn't three numbers")?;
    let intensity = match v.get("intensity") {
        None => 1.0,
        Some(x) => x.as_f32().ok_or("its intensity isn't a number")?,
    };
    let lamp = Lamp { colour: [c[0], c[1], c[2]], intensity, range: number_at(v, "range")? };
    super::editor_lights::check(&lamp)?;
    // (a light isn't set into the ground, #769: the selection keeps it over it)
    Ok(FilePlacement { id, thing: FileThing::Light(lamp), at: vec3_at(v, "at")?, yaw: yaw_at(v)?, air: flag_at(v, "air", true)?, sunk: 0.0 })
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
    // (the grid's size first, as `check` holds it: rows of a grid of 0 or 100,000 cells aren't read)
    let most = super::editor_ground::MAX_CELLS;
    if cells == 0 || cells > most {
        return Err(format!("its grid has {cells} cells a side (1 to {most})"));
    }
    let side = grid.side();
    let heights = rows_at(g, "heights", side)?;
    let mut paint = vec![];
    for (k, l) in g.get("paint").and_then(Value::items).unwrap_or(&[]).iter().enumerate() {
        let key = PaintKey { zone: text_at(l, "level").map_err(|w| format!("paint layer {}: {w}", k + 1))?.to_ascii_lowercase(),
                             material: hash_at(l, "material").map_err(|w| format!("paint layer {}: {w}", k + 1))? };
        // (the shade is the ground's `shade`, not a texture of a level of its name)
        if is_shade(&key) {
            return Err(format!("paint layer {}: \"{}\" isn't a level", k + 1, key.zone));
        }
        paint.push(Layer { key, weights: rows_at(l, "weights", side).map_err(|w| format!("paint layer {}: {w}", k + 1))? });
    }
    // (#705: the shade's layer, after the textures')
    if let Some(shade) = g.get("shade").filter(|v| !v.is_null()) {
        paint.push(Layer { key: shade_key(), weights: rows_at(shade, "weights", side).map_err(|w| format!("the ground's shade: {w}"))? });
    }
    // (no volume ground's rock: the file has none yet, #714, #653's part 6)
    let shape = Shape { grid, heights, paint, holes: read_holes(g, cells as usize)?, volume: default() };
    super::editor_ground::check(&shape)?;
    Ok(shape)
}

/// A pool read (its liquid by its level and type, its box, its shape, surface and depth), or why it
/// can't be: a box past MAX_REACH of the map's middle is refused (it can't be brought in whole).
fn read_pool(v: &Value) -> Result<Pool, String> {
    let pool = Pool {
        key: LiquidKey { zone: text_at(v, "level")?.to_ascii_lowercase(), name: hash_at(v, "liquid")? },
        lo: vec2_at(v, "lo")?,
        hi: vec2_at(v, "hi")?,
        round: flag_at(v, "round", false)?,
        surface: number_at(v, "surface")?,
        depth: number_at(v, "depth")?,
    };
    if pool.lo.abs().max_element() > MAX_REACH || pool.hi.abs().max_element() > MAX_REACH {
        return Err(format!("it's past {MAX_REACH} m from the map's middle"));
    }
    Ok(pool)
}

/// A map file read from `path`: its contents and what in it was passed over (`MapFile::from_json`), or
/// why it can't be (not there, too big, not a map file), in words that don't name it (the caller does:
/// its full path on the console, `shown` on the status bar). A file with no name is named by its file,
/// as the listing names it (#188's review).
pub(super) fn read_file(path: &Path) -> Result<(MapFile, Vec<String>), String> {
    let size = std::fs::metadata(path).map_err(|e| format!("it can't be read: {e}"))?.len();
    if size > MAX_FILE_BYTES {
        return Err(format!("it's {} MB: a map file is {} MB at most", size >> 20, MAX_FILE_BYTES >> 20));
    }
    // (no more than that read, should it have grown since)
    let mut text = String::new();
    std::fs::File::open(path).and_then(|f| f.take(MAX_FILE_BYTES).read_to_string(&mut text)).map_err(|e| format!("it can't be read: {e}"))?;
    let (mut file, problems) = MapFile::from_json(&text)?;
    if file.name.is_empty() {
        file.name = stem_of(path);
    }
    Ok((file, problems))
}

/// A map file as the status bar names it: its file name (the console has its full path), cleaned as names
/// are (`clean_name`: a control character is a space, so the bar's line holds).
fn shown(path: &Path) -> String {
    clean_name(&path.file_name().map_or_else(|| path.display().to_string(), |n| n.to_string_lossy().into_owned()))
}

/// A file's stem as a map's name (`clean_name`): what a map file with no name is called (the front
/// end's rename of one goes by it too, play_editor_menu.rs `rename_map`).
pub(super) fn stem_of(path: &Path) -> String {
    path.file_stem().map_or(String::new(), |s| clean_name(&s.to_string_lossy()))
}

// ---------------------------------------------------------------------------------------------
// The folder

/// The maps' folder: BF_MAPS_DIR (any run), else `maps` in the player's settings folder
/// (play_settings.rs `user_folder`), but not in a run that leaves the player's folders alone
/// (play_settings.rs `private_run`: a test run, a BF_EDITOR_* hook, BF_SETTINGS set, as the thumbnails'
/// cache has it; BF_SETTINGS since #188's review, so an agent's input check with BF_SETTINGS=none
/// doesn't list or write the player's maps): None there, so nothing is listed and nothing saved.
///
/// Test hook: BF_MAPS_DIR=<folder> (made when the first map is saved). BF_TOOLS_LOG says which folder,
/// or why none.
pub(super) fn folder() -> Option<PathBuf> {
    let env = Env::current();
    let dir = folder_of(std::env::var_os("BF_MAPS_DIR"), &env);
    if std::env::var("BF_TOOLS_LOG").is_ok() {
        match (&dir, super::settings::private_run(&env)) {
            (Some(d), _) => println!("map files: the maps folder is {}", d.display()),
            (None, Some(why)) => println!("map files: no maps folder: {why} is set, so the player's is left alone (BF_MAPS_DIR names one)"),
            (None, None) => println!("map files: no maps folder: the system names no settings folder"),
        }
    }
    dir
}

/// `folder`'s rule on a BF_MAPS_DIR (None or empty: not set) and a run's environment (a test builds
/// them).
fn folder_of(maps_dir: Option<std::ffi::OsString>, env: &Env) -> Option<PathBuf> {
    if let Some(d) = maps_dir.filter(|d| !d.is_empty()) {
        return Some(PathBuf::from(d));
    }
    if super::settings::private_run(env).is_some() {
        return None;
    }
    env.folder().map(|d| d.join("maps"))
}

/// The file name a map named `name` is saved in (`target`): its name with every character but letters,
/// digits, spaces, `_` and `-` made `_` (a file name holds them on every system), MAX_STEM of them, `map`
/// for none, and `_` after a name Windows keeps for a device (RESERVED, COM1-9, LPT1-9); `.json`. Names
/// can meet in one (`café` and `caf?`; `Mine` and `mine` on Windows): `target` tells them apart, and the
/// save asks before one replaces the other.
pub(super) fn file_name(name: &str) -> String {
    let clean: String = name.trim().chars().take(MAX_STEM).map(|c| if c.is_ascii_alphanumeric() || matches!(c, ' ' | '_' | '-') { c } else { '_' }).collect();
    let mut stem = clean.trim().to_string();
    if stem.is_empty() {
        stem = "map".into();
    }
    if reserved(&stem) {
        stem.push('_');
    }
    format!("{stem}.json")
}

/// Whether Windows keeps `stem` for a device (RESERVED, COM1-9, LPT1-9, any case). The saves' file
/// names follow the same rule (#738, play_saves.rs `file_stem`).
pub(super) fn reserved(stem: &str) -> bool {
    let up = stem.to_ascii_uppercase();
    RESERVED.contains(&up.as_str()) || (up.len() == 4 && (up.starts_with("COM") || up.starts_with("LPT")) && up.as_bytes()[3].is_ascii_digit() && up.as_bytes()[3] != b'0')
}

/// What a save's file holds now (`target`).
#[derive(Clone, Debug, PartialEq)]
pub(super) enum There {
    /// nothing, or the map's own file (the one it was loaded from or last saved to, `MapFiles::own`),
    /// which Ctrl+S on a loaded or saved map writes over
    Free,
    /// another map, by its name (its file's stem if it has none): any map file but the map's own, one of
    /// the same name too
    Map(String),
    /// a file that isn't a map file, or can't be read
    Other,
}

/// The file a map named `name` is saved to in `dir` (`file_name`'s), and what's there (`There`): free if
/// nothing is, or it's the map's own file (`own`, a canonical path); any other map there is another map,
/// whatever its name, and the save asks before it replaces it or another file (#188's review, the product
/// owner's call: a fresh map saved as "castle" replaced yesterday's castle.json without a word, as two
/// names that make one file name had, `café` and `caf?`, `Mine` and `mine` on Windows). A file of no name
/// is named by its stem as the folder has it (`canonicalize`'s: on Windows `Plain.json` opens
/// `plain.json`).
pub(super) fn target(dir: &Path, name: &str, own: Option<&Path>) -> (PathBuf, There) {
    let path = dir.join(file_name(name));
    // (a path that can't be looked at isn't there to `exists`: the write says why)
    if !path.exists() {
        return (path, There::Free);
    }
    let real = std::fs::canonicalize(&path).ok();
    if real.is_some() && real.as_deref() == own {
        return (path, There::Free);
    }
    let there = match head_of(real.as_deref().unwrap_or(&path)) {
        Some((n, _)) => There::Map(n),
        None => There::Other,
    };
    (path, there)
}

/// A save waiting for the player's yes or no, as its file holds another map or another file (`target`;
/// #188's review, the product owner's call: ask before replacing it): the name it saves under, the file,
/// and what's there.
#[derive(Clone, Debug, PartialEq)]
struct Replace {
    name: String,
    path: PathBuf,
    there: There,
}

impl Replace {
    /// The question, as the status bar and the level menu ask it: `Replace the saved map "castle"? Y/N`
    /// (the name cut to MAX_ASKED characters), or `Replace notes.json (not a map file)? Y/N`.
    fn question(&self) -> String {
        match &self.there {
            There::Map(n) => format!("Replace the saved map \"{}\"? Y/N", cut(n, MAX_ASKED)),
            _ => format!("Replace {} (not a map file)? Y/N", shown(&self.path)),
        }
    }

    /// What's there, in words for the console and the status bar: `the saved map "castle"` (its name cut
    /// to `most` characters), or `notes.json (not a map file)`.
    fn what(&self, most: usize) -> String {
        match &self.there {
            There::Map(n) => format!("the saved map \"{}\"", cut(n, most)),
            _ => format!("{} (not a map file)", shown(&self.path)),
        }
    }
}

/// `text` cut to `n` characters, with `...` if it was longer.
fn cut(text: &str, n: usize) -> String {
    let c: String = text.chars().take(n).collect();
    if c.len() < text.len() { format!("{c}...") } else { c }
}

/// A saved map of the folder's: its name, its level and its file.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Saved {
    pub(super) name: String,
    pub(super) level: String,
    pub(super) path: PathBuf,
}

/// Where the top-level object's first member `key` is in `text`: its value's place (its quotes
/// included), if that's a string. The members of the objects and lists inside it are passed over, as
/// strings are (their `"` and `\` escapes); a key written with escapes is read as JSON reads it. On a
/// file's start too (`peek`, PEEK_BYTES): what's past its end isn't looked at. The folder's listing
/// reads a map's format, name and level by it (#309's review: a name inside a section had named a
/// file with none of its own), and the front end's rename puts a new name there (play_editor_menu.rs
/// `with_name`).
pub(super) fn top_string_span(text: &str, key: &str) -> Option<std::ops::Range<usize>> {
    let b = text.as_bytes();
    let (mut i, mut depth) = (0, 0usize);
    // (at the top level: whether the next string is a key, and whether the last key was `key`)
    let (mut key_next, mut found) = (false, false);
    while i < b.len() {
        match b[i] {
            b'"' => {
                let start = i;
                i += 1;
                while i < b.len() && b[i] != b'"' {
                    i += if b[i] == b'\\' { 2 } else { 1 };
                }
                let end = (i + 1).min(b.len());
                if depth == 1 {
                    if found {
                        return Some(start..end);
                    }
                    if key_next {
                        key_next = false;
                        found = json::parse(&text[start..end]).ok().is_some_and(|k| k.as_str() == Some(key));
                    }
                }
                i = end;
                continue;
            }
            // (the member's value isn't a string)
            c if found && depth == 1 && c != b':' && !c.is_ascii_whitespace() => return None,
            b'{' => {
                depth += 1;
                key_next = depth == 1;
            }
            b'[' => depth += 1,
            b'}' | b']' => depth = depth.saturating_sub(1),
            b',' if depth == 1 => key_next = true,
            _ => {}
        }
        i += 1;
    }
    None
}

/// The top-level member `key`'s value in `text` (the start of a file, `peek`), if it's a string that
/// reads (`top_string_span`; JSON's escapes).
fn string_member(text: &str, key: &str) -> Option<String> {
    let span = top_string_span(text, key)?;
    json::parse(&text[span]).ok()?.as_str().map(str::to_string)
}

/// A map file's name (`clean_name`'s; none if it has none) and level (cleaned too: the level tool's row
/// shows it; a load reads the file's own) from the start of its text (`PEEK_BYTES`, which the writer puts
/// them in), if it's a map file: what the folder's listing shows without reading the whole file.
fn peek(text: &str) -> Option<(Option<String>, String)> {
    (string_member(text, "format")? == FORMAT).then_some(())?;
    Some((string_member(text, "name").map(|n| clean_name(&n)).filter(|n| !n.is_empty()), clean_name(&string_member(text, "level")?)))
}

/// The map file at `path`'s name (its file's stem if it has none, `stem_of`) and level, from its start
/// (`peek`); None if it can't be read or isn't a map file.
fn head_of(path: &Path) -> Option<(String, String)> {
    let mut head = vec![];
    std::fs::File::open(path).ok()?.take(PEEK_BYTES).read_to_end(&mut head).ok()?;
    let (name, level) = peek(&String::from_utf8_lossy(&head))?;
    Some((name.unwrap_or_else(|| stem_of(path)), level))
}

/// The folder's maps (`.json` files that are map files, `head_of`), by name (any case); none without a
/// folder or with none there yet.
pub(super) fn list(dir: Option<&Path>) -> Vec<Saved> {
    let Some(entries) = dir.and_then(|d| std::fs::read_dir(d).ok()) else { return vec![] };
    let mut out: Vec<Saved> = entries.filter_map(|e| e.ok()).map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().is_some_and(|x| x.eq_ignore_ascii_case("json")))
        .filter_map(|path| {
            let (name, level) = head_of(&path)?;
            Some(Saved { name, level, path })
        }).collect();
    out.sort_by(|a, b| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()).then(a.path.cmp(&b.path)));
    out
}

// ---------------------------------------------------------------------------------------------
// The state and its system

/// The maps' state (the session's): the folder (`folder`) and its maps, a number new with each change
/// of the listing (the level menu makes its rows anew by it, play_testworld.rs), the map's name and its
/// own file (the one it was loaded from or last saved to, canonical: a save writes over it without
/// asking, `target`; None: neither) and what its file had that wasn't loaded (`Kept`, written back by a
/// save), the map count the listing was made on, a map file being loaded, the level menu's asks (a saved
/// map to load, a save), a save waiting for the player's answer and the answer given this frame
/// (`Replace`: yes replaces, no saves nothing), and a message for when the first map is up
/// (BF_TEST_MAP_FILE's problem, `start_file`).
#[derive(Resource)]
pub(super) struct MapFiles {
    dir: Option<PathBuf>,
    saved: Vec<Saved>,
    stamp: u64,
    name: Option<String>,
    own: Option<PathBuf>,
    kept: Kept,
    seen: usize,
    pending: Option<Pending>,
    want_load: Option<PathBuf>,
    want_save: bool,
    asking: Option<Replace>,
    answer: Option<bool>,
    notice: Option<String>,
}

impl Default for MapFiles {
    fn default() -> Self {
        MapFiles { dir: folder(), saved: vec![], stamp: 0, name: None, own: None, kept: Kept::default(), seen: 0, pending: None, want_load: None,
                   want_save: false, asking: None, answer: None, notice: None }
    }
}

impl MapFiles {
    /// A conquest boarding pad keyed by the hovering ship's placement id. The map keeps the optional table on save.
    pub(super) fn ship_pad(&self, id: u32) -> Option<Vec3> {
        // Vehicles can be ready before the final scenery archive. Use the incoming map until it is handed over.
        let kept = self.pending.as_ref().map_or(&self.kept, |p| &p.file.kept);
        let (_, pads) = kept.members.iter().find(|(key, _)| key == "ship_pads")?;
        let row = pads.items()?.iter().find(|p| id_at(p, "id", "ship").ok() == Some(id))?;
        vec3_at(row, "at").ok().filter(|p| p.is_finite())
    }

    /// The folder's maps, by name.
    pub(super) fn saved(&self) -> &[Saved] {
        &self.saved
    }

    /// A number new with each change of the folder's listing.
    pub(super) fn stamp(&self) -> u64 {
        self.stamp
    }

    /// The map's name: its file's (the one it was loaded from or last saved to), or the one CREATE LEVEL
    /// gave it (#690).
    pub(super) fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// The level menu's Load on saved map `k` (play_testworld.rs): loaded in this frame's `maps`.
    pub(super) fn ask_load(&mut self, k: usize) {
        self.want_load = self.saved.get(k).map(|m| m.path.clone());
    }

    /// The level menu's Save as (play_testworld.rs): done in this frame's `maps`, under the name typed
    /// in its search box (`save_name`).
    pub(super) fn ask_save(&mut self) {
        self.want_save = true;
    }

    /// The front end's LOAD LEVEL (#309, play_editor_menu.rs): `file`, read from `path` with `problems`,
    /// loaded on the session's first map, its level, as BF_TEST_MAP_FILE's is (`start_file`).
    pub(super) fn load_on_first_map(&mut self, file: MapFile, path: PathBuf, problems: Vec<String>) {
        self.pending = Some(Pending::new(file, path, problems, 0));
    }

    /// The front end's CREATE LEVEL with a name given (#690, play_editor_menu.rs `apply`, on the new map's
    /// first frame): `name` (`clean_name`'s, one the menu checked no save would ask about) is the map's
    /// own, as a load or a save names it: Ctrl+S saves under it (`save_name`), the level tool shows it.
    /// It has no file of its own yet (`own`), so a file there by then is asked about as any is.
    pub(super) fn name_new_map(&mut self, name: String) {
        self.name = Some(name);
        self.own = None;
    }

    /// The map file a load puts on the next map to start, if one waits for it (the level tool's Load: not
    /// on a map yet): whether that map's floor is bare goes by it (#309, play.rs `bare_floor`, set as the
    /// level switch begins: play_testworld.rs `start_switch`).
    pub(super) fn coming(&self) -> Option<&MapFile> {
        self.pending.as_ref().filter(|p| p.on.is_none()).map(|p| &p.file)
    }

    /// The question a save waiting for an answer asks (`Replace::question`), if one is: the level menu
    /// shows it, and its two buttons answer it (play_testworld.rs).
    pub(super) fn asking(&self) -> Option<String> {
        self.asking.as_ref().map(Replace::question)
    }

    /// The answer to a save's question (Y or N, `answer_keys`; the level menu's buttons): yes replaces the
    /// file, no leaves it and saves nothing. Taken in this frame's `maps`.
    pub(super) fn answer(&mut self, yes: bool) {
        if self.asking.is_some() {
            self.answer = Some(yes);
        }
    }

    /// The name a save takes: `typed` (the level tool's search box, for its Save as button; Ctrl+S
    /// gives none, #188's review), else the map's own, else `<level> <n>` with the first n no saved map
    /// has (`test map <n>` on the test map); as names are kept (`clean_name`).
    pub(super) fn save_name(&self, typed: &str, level: &str) -> String {
        let typed = clean_name(typed);
        if !typed.is_empty() {
            return typed;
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

    /// The file a load names: a saved map by its name (as it is, else in any case: `Mine` and `mine`
    /// can both be there), else a file at that path, else a file of that name in the folder.
    fn resolve(&self, what: &str) -> Result<PathBuf, String> {
        let w = what.trim();
        let by_name = self.saved.iter().find(|m| m.name == w).or_else(|| self.saved.iter().find(|m| m.name.eq_ignore_ascii_case(w)));
        if let Some(m) = by_name {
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
/// the hooks), its things asked for (`Things`, the frame after, with the ground in the arena; with scenery
/// among them that alone and the lights), waiting for the scenery to be in before the rest is asked for
/// (`Pieces`, #1045, `wait_for_pieces`), waiting for them all and the lists (`Wait`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Start,
    Things,
    Pieces,
    Wait,
}

/// A map file being loaded: the file (what it didn't load gathered in its `kept` as the load goes) and
/// where it was read from, the map count it waits to be over (its level's map is the next:
/// `Session::maps`) and the map it's put on, how far it's come, when it started there and whether it
/// asked the hooks for a sky and for music (it waits for them: #188's review), the placed things asked
/// for (by number, with what each is, a piece's level and type) and those a tool gave up on (by number,
/// and why: `Asks::unmade`), what waits for the pieces and how many of those were in when last looked and
/// since when (#1045), which of the things asked for have been on the map, whether the level's objects were
/// asked to change, when the things were asked for, and what went wrong so far. Its times are the hooks'
/// clock (play_editor_freeze.rs `hooks_clock`, #192: the sim time and the time the map editor's freeze held
/// it).
struct Pending {
    file: MapFile,
    path: PathBuf,
    after: usize,
    on: Option<usize>,
    stage: Stage,
    started: f32,
    wait_sky: bool,
    wait_music: bool,
    asked: Vec<(u32, String, Option<(String, u32)>)>,
    unmade: Vec<(u32, String)>,
    /// the people, the objects and whatever else isn't a piece or a light, asked for once the pieces are in
    held: Vec<Remake>,
    /// how many of the pieces asked for were in, or given up on, at the last look, and when that last rose
    in_count: usize,
    in_at: f32,
    /// the things asked for that have been on the map: one taken off since (the selection's Delete, the NPC
    /// tool's) still counts as made (`is_made`, #1045)
    seen: BTreeSet<u32>,
    edits: bool,
    asked_at: f32,
    problems: Vec<String>,
}

impl Pending {
    /// `file`, read from `path` with `problems`, to be loaded on the first map after map count `after`.
    fn new(file: MapFile, path: PathBuf, problems: Vec<String>, after: usize) -> Pending {
        Pending { file, path, after, on: None, stage: Stage::Start, started: 0.0, wait_sky: false, wait_music: false, asked: vec![], unmade: vec![],
                  held: vec![], in_count: 0, in_at: 0.0, seen: BTreeSet::new(), edits: false, asked_at: 0.0, problems }
    }

    /// Notes which of the things asked for are on the map now (`on_map`), for `is_made`.
    fn note_made(&mut self, on_map: impl Fn(u32) -> bool) {
        self.seen.extend(self.asked.iter().map(|a| a.0).filter(|&id| on_map(id)));
    }

    /// Whether thing `id` counts as made: it's on the map (`on_map`), or it has been and was taken off since,
    /// unless the selection is making it again (`awaited`, an undo of the delete: `Selection::awaits`). A
    /// piece deleted while the load waited never counted as in, so the people and pickups were held 60 s past
    /// the last piece and the load 60 s more, refusing saves, and the next save wrote the piece back (#1045).
    fn is_made(&self, id: u32, on_map: bool, awaited: bool) -> bool {
        on_map || (self.seen.contains(&id) && !awaited)
    }

    /// Of the pieces asked for, how many are on the map or never will be (`there` says which of them, by
    /// number and by level and type), and how many there are.
    fn pieces_in(&self, there: impl Fn(u32, &(String, u32)) -> bool) -> (usize, usize) {
        self.asked.iter().filter_map(|(id, _, piece)| piece.as_ref().map(|p| there(*id, p)))
            .fold((0, 0), |(n, all), is| (n + usize::from(is), all + 1))
    }

    /// What has waited for the pieces (#1045), to be asked for now that `pieces` (`pieces_in`'s) are all in,
    /// or none more has come for LOAD_WAIT s, so a piece that never comes doesn't hold the map up for good;
    /// with it, whether it's given up waiting. None while it waits on.
    fn held_due(&mut self, pieces: (usize, usize), now: f32) -> Option<(Vec<Remake>, bool)> {
        let (n, all) = pieces;
        if n > self.in_count {
            (self.in_count, self.in_at) = (n, now);
        }
        (n == all || now - self.in_at > LOAD_WAIT).then(|| (std::mem::take(&mut self.held), n < all))
    }
}

/// Of what a map file's load asks the tools for, what's asked at once and what waits for the file's scenery
/// (#1045). A character or an object comes down on the floor under it as it's made (play_testtools.rs
/// `npc_tool`, play_pickups.rs `late_pickups`), and the scenery tool makes a piece only once the list of every
/// level's pieces is read and the piece's archive loaded, on threads, frames later: one saved on a rock came
/// down on the ground under it, and past the edge of the ground it was brought onto the ground or fell, and a
/// save wrote it there. With scenery among them, the pieces and the lights (which stay where they're put) are
/// asked at once and the rest once every piece is in (`Stage::Pieces`); with none, all at once, as before.
/// A ship with rooms (#1016) is of the rest: what the file has in or by it then waits for it in turn
/// (play_placed_ships.rs `Dock`).
/// Reloaded's own models (#1022, on their own branch) are pieces to the tools too. Joined with them, this wait
/// takes the place of their `OwnModels::hold`, and `Stage::Pieces` has to count a model in only once it's dressed
/// (its collision in the arena then): that test has to be written, neither branch has it, with a give-up for one
/// that is never dressed. Don't put `hold`'s filter in front of this one: it keeps back everything but the
/// scenery and the lights, so this would find nothing to hold and its wait would be off on any map with an own
/// model.
fn wait_for_pieces(remakes: Vec<Remake>) -> (Vec<Remake>, Vec<Remake>) {
    if !remakes.iter().any(|r| matches!(r.thing, Thing::Scenery { .. })) {
        return (remakes, vec![]);
    }
    remakes.into_iter().partition(|r| matches!(r.thing, Thing::Scenery { .. } | Thing::Light(_)))
}

/// Whether the scenery list is in and hasn't the piece `piece` (a level and a type): its tool passes it over, so
/// a load doesn't wait for it.
fn unmakeable(lists: &super::testscenery::Lists, piece: &(String, u32)) -> bool {
    lists.scanned() && !lists.has(&piece.0, piece.1)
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
/// The first map's floor is bare if the file says so (#309, play.rs `bare_floor`).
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
            super::set_bare_floor(file.bare);
            files.pending = Some(Pending::new(file, path, problems, 0));
        }
        Ok((file, _)) => {
            // (the level as names are kept, `clean_name`: a line break in it had broken the bar's line, #188's review)
            let level = clean_name(&file.level);
            eprintln!("map file {} not loaded: its level {level} isn't one the level list has", path.display());
            files.notice = Some(format!("Map file {} not loaded: no level {level}", shown(&path)));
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

/// `maps`'s place in `MapsUpdate`: the front end's CREATE LEVEL names its new map after it
/// (play_editor_menu.rs `apply`, #690), as its new map's reset makes the map nameless.
#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub(super) struct MapsSet;

/// The maps' state and systems, in `MapsUpdate` each frame of a test session: `maps`, then the level
/// objects' changes a load asked for; a save's answer keys early in `Update` (`answer_keys`); `forget` as
/// the front end opens. Added after play_editor_ground.rs's (its schedule is put after that one's).
pub fn plugin(app: &mut App) {
    app.init_schedule(MapsUpdate);
    app.world_mut().resource_mut::<MainScheduleOrder>().insert_after(super::editor_ground::GroundUpdate, MapsUpdate);
    app.init_resource::<MapFiles>()
        .add_systems(MapsUpdate, (maps.run_if(super::testtools::active).in_set(MapsSet),
                                  super::editor_select::load_edits_system().run_if(super::testtools::active)).chain())
        .add_systems(Update, answer_keys.after(super::testtools::press_keys).before(super::testtools::before_input).run_if(super::testtools::active))
        .add_systems(OnEnter(AppState::Menu), forget);
}

/// The front end opened (play_editor.rs `leave_for_menu`): the session's maps are over. The next
/// session (the main menu's EDITOR) counts its maps from 1 again (play_editor.rs `open_from_menu`: a
/// new `Session`), which `seen` may hold already, so the maps' state starts anew here: its first map
/// lists the folder again and is nameless, and a load or a save asked for and not made goes (a save's
/// question too).
fn forget(mut files: ResMut<MapFiles>) {
    files.seen = 0;
    files.name = None;
    files.own = None;
    files.kept = Kept::default();
    files.pending = None;
    files.want_load = None;
    files.want_save = false;
    files.asking = None;
    files.answer = None;
}

/// While a save waits for its answer (`MapFiles::asking`), a plain Y answers yes and N no, taken off the
/// input before anything else of the frame reads them: Y and N open the sky and NPC tools (play_editor.rs
/// `open_tools`), in play too. With Ctrl held they're the selection's (Ctrl+Y redoes). After BF_TEST_KEYS
/// has pressed its keys (`press_keys`), so `BF_TEST_KEYS=<s>,y` answers as the keyboard does. (Not Esc: in
/// play it opens the pause menu before this runs.)
fn answer_keys(mut files: ResMut<MapFiles>, mut keys: ResMut<ButtonInput<KeyCode>>) {
    if files.asking.is_none() || keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]) {
        return;
    }
    if keys.clear_just_pressed(KeyCode::KeyY) {
        files.answer(true);
    } else if keys.clear_just_pressed(KeyCode::KeyN) {
        files.answer(false);
    }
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
/// sky, the music, the squad's slots and a level switch are theirs), the status bar, the search
/// box's hold on the keyboard (a save's question takes it back, for its Y and N), and the map's fog
/// (#699).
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
    typing: ResMut<'w, super::editor_screen::Typing>,
    fog: ResMut<'w, super::editor_fog::MapFog>,
    /// the map's lighting (#704): what a save writes, and what a load sets
    lighting: ResMut<'w, super::editor_lighting::MapLight>,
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
/// problem shown); a save asked for (Ctrl+S in edit mode, the level menu's Save as, BF_EDITOR_SAVE)
/// made; a load asked for (the level menu's saved map, BF_EDITOR_LOAD) read and its level switched to;
/// and a load under way taken a stage on (see the module's notes). The front end's CREATE LEVEL names its
/// map after it (`MapsSet`, #690), so the new map's reset here doesn't undo the name.
fn maps(mut files: ResMut<MapFiles>, input: Input, mut making: Making, reading: Reading) {
    let files = &mut *files;
    let log = std::env::var("BF_TOOLS_LOG").is_ok();
    // (the hooks' clock: the sim time and the time the map editor's freeze held it, #192, so a load's waits
    // and the hooks it inserts keep to the clock the hooks and MAKE_WAIT run on, frozen or not)
    let now = super::editor_freeze::hooks_clock(&input.player);
    // a new map: the folder listed again, the map nameless (with no file of its own and nothing kept) until
    // a load names it
    if input.session.maps != files.seen {
        files.seen = input.session.maps;
        files.refresh();
        files.name = None;
        files.own = None;
        files.kept = Kept::default();
        // (a save's question goes with the map it would have saved)
        if let Some(r) = files.asking.take() {
            println!("map file: \"{}\" not saved: the map changed before the question was answered", r.name);
        }
        files.answer = None;
        if let Some(n) = files.notice.take() {
            making.status.message = Some((n, MESSAGE_TIME * 2.0));
        }
    }
    // (the things a tool gave up on, taken each frame: a load waiting counts them done)
    let unmade = std::mem::take(&mut making.asks.unmade);
    let edit = *input.mode.get() == EditorMode::Edit;
    // the asks: the hooks, Ctrl+S (the map's own name), the level menu's Save as (the name typed in its
    // search box: #188's review) and Load
    let level = &input.current.0;
    let mut save: Option<String> = None;
    let mut load: Option<Result<PathBuf, String>> = None;
    for h in &making.script.now {
        match h {
            Hook::MapSave(n) => save = Some(n.as_deref().map(clean_name).filter(|n| !n.is_empty()).unwrap_or_else(|| files.save_name("", level))),
            Hook::MapLoad(w) => load = Some(files.resolve(w)),
            _ => {}
        }
    }
    let ctrl = input.keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);
    if edit && ctrl && input.keys.just_pressed(KeyCode::KeyS) {
        save = Some(files.save_name("", level));
    }
    if std::mem::take(&mut files.want_save) {
        let typed = if making.tools.panel == Panel::Levels { input.screen.search(Panel::Levels, "levels") } else { "" };
        save = Some(files.save_name(typed, level));
    }
    if let Some(p) = files.want_load.take() {
        load = Some(Ok(p));
    }
    // a save's question answered (Y or N, `answer_keys`; the level menu's buttons): yes writes it, no
    // leaves the file as it is
    let not_saved = |files: &MapFiles, name: &str, why: &str| {
        let into = files.dir.as_ref().map_or_else(String::new, |d| format!(" in {}", d.display()));
        println!("map file: \"{name}\" not saved{into}: {why}");
        format!("Map not saved: {}", short(why))
    };
    // (the saves to write this frame, in order: one answered yes, then one asked for now, a hook's beside
    // a key's answer)
    let mut writes: Vec<(String, PathBuf, Option<Replace>)> = vec![];
    if let Some(yes) = files.answer.take() {
        if let Some(r) = files.asking.take() {
            if yes {
                writes.push((r.name.clone(), r.path.clone(), Some(r)));
            } else {
                println!("map file: \"{}\" not saved: the answer was no, {} is as it was", r.name, r.what(usize::MAX));
                making.status.message = Some((format!("Map not saved: {} kept", r.what(MAX_ASKED)), MESSAGE_TIME));
            }
        }
    }
    // a save asked for: written, unless its file holds another map or another file, which is asked about
    // first (#188's review, the product owner's call); a question before goes, unsaved, as with a new map
    if let Some(name) = save {
        if let Some(r) = files.asking.take() {
            println!("map file: \"{}\" not saved: another save was asked for before the question was answered", r.name);
        }
        match save_target(files, &name) {
            Err(why) => making.status.message = Some((not_saved(files, &name, &why), MESSAGE_TIME)),
            Ok((path, There::Free)) => writes.push((name, path, None)),
            Ok((path, there)) => {
                let r = Replace { name, path, there };
                println!("map file: \"{}\" would replace {} ({}): asked, Y or N", r.name, r.what(usize::MAX), r.path.display());
                // (the search box gives the keyboard back: Y and N are the question's)
                making.typing.0 = false;
                files.asking = Some(r);
            }
        }
    }
    for (name, path, replaced) in writes {
        let message = match save_map(files, &name, &path, &input, &making, &reading) {
            Ok(n) => {
                let over = replaced.as_ref().map_or(String::new(), |r| format!(", in place of {}", r.what(usize::MAX)));
                println!("map file: saved \"{name}\" ({n}) to {}{over}", path.display());
                files.name = Some(name.clone());
                files.own = std::fs::canonicalize(&path).ok();
                files.refresh();
                // (#714: the file has the heights, not the volume ground's rock yet, #653's part 6: said
                // on the status bar, so a cave isn't lost unseen)
                let caves = if making.ground.shape().is_some_and(|s| !s.volume.is_empty()) {
                    println!("map file: \"{name}\" saved without its caves: the file has no rock yet (#653's part 6)");
                    " (its caves aren't saved yet)"
                } else {
                    ""
                };
                match &replaced {
                    Some(r) => format!("Saved map \"{name}\" in place of {}{caves}", r.what(MAX_ASKED)),
                    None => format!("Saved map \"{name}\"{caves}"),
                }
            }
            Err(why) => not_saved(files, &name, &why),
        };
        making.status.message = Some((message, MESSAGE_TIME));
    }
    // the question kept up on the status bar until it's answered
    if let Some(r) = &files.asking {
        making.status.message = Some((r.question(), MESSAGE_TIME));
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
            files.own = std::fs::canonicalize(&p.path).ok();
            files.kept = Kept::default();
            load_start(p, edit, &input, &mut making, &reading);
            p.stage = Stage::Things;
            if log {
                println!("t {now:.2}: map file: \"{}\": its ground, camera, fog, lighting, sky, music and squad", p.file.name);
            }
        }
        Stage::Things => {
            // (the object tool's list, built in its first frame on the map with the grenade types in)
            let Some(kits) = reading.kits.as_deref().filter(|_| reading.catalogue.ready()) else { return };
            load_things(p, kits, &input, &mut making, &reading);
            p.stage = if p.held.is_empty() { Stage::Wait } else { Stage::Pieces };
            if log {
                let after = match p.held.len() {
                    0 => String::new(),
                    n => format!(" ({n} of them once the scenery is in)"),
                };
                println!("t {now:.2}: map file: \"{}\": {} placed things asked for{after}, {} level objects", p.file.name, p.asked.len(), p.file.level_objects.len());
            }
        }
        Stage::Pieces => {
            p.unmade.extend(unmade);
            p.note_made(|id| making.placements.get(id).is_some());
            let pieces = p.pieces_in(|id, piece| {
                p.is_made(id, making.placements.get(id).is_some(), making.selection.awaits(id))
                    || unmakeable(&reading.pieces, piece) || p.unmade.iter().any(|u| u.0 == id)
            });
            if let Some((held, gave_up)) = p.held_due(pieces, now) {
                let (n, all) = pieces;
                if gave_up {
                    println!("map file: \"{}\": {n} of its {all} pieces are in, and no more for {LOAD_WAIT:.0} s: the rest goes down without them", p.file.name);
                } else if log {
                    println!("t {now:.2}: map file: \"{}\": its {all} pieces are in (or given up on): {} things asked for", p.file.name, held.len());
                }
                // (the selection drops what's still asked MAKE_WAIT after the load's start, play_editor_select.rs: these
                // get that long from now, as a slow disk's pieces may have used it up)
                making.selection.loading(held.iter().map(|r| r.id), now);
                making.asks.remake.extend(held);
                p.asked_at = now;
                p.stage = Stage::Wait;
            }
        }
        Stage::Wait => {
            p.unmade.extend(unmade);
            p.note_made(|id| making.placements.get(id).is_some());
            if load_done(p, &input, &mut making, &reading) {
                // (what it didn't load stays with the map, for a save to write back)
                files.kept = std::mem::take(&mut p.file.kept);
                files.pending = None;
            }
        }
    }
}

/// Where a save of the map named `name` goes in the folder, and what's there (`target`, the map's own file
/// free): not while a map file is loading (its things are still coming), nor with no folder.
fn save_target(files: &MapFiles, name: &str) -> Result<(PathBuf, There), String> {
    if let Some(p) = &files.pending {
        return Err(format!("still loading map \"{}\"", p.file.name));
    }
    let dir = files.dir.as_ref().ok_or("no maps folder: this run saves only into BF_MAPS_DIR")?;
    Ok(target(dir, name, files.own.as_deref()))
}

/// A save: the map gathered (`gather`) and written to `path` (play_settings.rs `write_atomically`: a crash
/// mid-write leaves the last one); what it holds in words. Not while a map file is loading (one asked for
/// while a save's question waited).
fn save_map(files: &MapFiles, name: &str, path: &Path, input: &Input, making: &Making, reading: &Reading) -> Result<String, String> {
    if let Some(p) = &files.pending {
        return Err(format!("still loading map \"{}\"", p.file.name));
    }
    let file = gather(name, &files.kept, input, making, reading);
    super::settings::write_atomically(path, &file.to_json()).map_err(|e| format!("{} can't be written: {e}", shown(path)))?;
    Ok(summary(&file))
}

/// The map as it's made now (see `MapFile`): its things where they were put, whatever play did to them;
/// the level's objects moved (each root's pose now) and deleted; the camera in edit mode; the fog set on
/// it (#699); and what its
/// file had that wasn't loaded (`kept`), but a skipped entry whose number a placed thing (or NPC) has
/// now, or whose level object the map has changed: that one is the map's now.
fn gather(name: &str, kept: &Kept, input: &Input, making: &Making, reading: &Reading) -> MapFile {
    let kits = reading.kits.as_deref();
    let mut placed = vec![];
    for p in &making.placements.list {
        let thing = match &p.thing {
            Thing::Object { kind: Kind::Ship(model), .. } => FileThing::Ship(*model),
            Thing::Object { label, kind, team, light } => match ObjectKind::of(*kind, kits) {
                Some((what, key)) => FileThing::Object { what, key, team: *team, label: label.trim().to_string(), light: *light },
                // (a grenade whose type the map's grenade list hasn't: every other kind has its word, an
                // effect since #691)
                None => {
                    println!("map file: placed thing {} ({label}) isn't saved: its kind {kind:?} has no word in the file", p.id);
                    continue;
                }
            },
            Thing::Scenery { zone, kind, archetype, light, door, .. } => {
                FileThing::Scenery { zone: zone.clone(), kind: *kind, archetype: *archetype, light: *light, door: *door, lift: p.thing.lift() }
            }
            &Thing::Npc { id, kind, team, fight, follow, frozen, placement, weapon } => {
                FileThing::Npc { number: id, kind, team, fight, follow, frozen, placement, gun: weapon }
            }
            Thing::Light(l) => FileThing::Light(*l),
        };
        placed.push(FilePlacement { id: p.id, thing, at: p.at, yaw: p.yaw, air: p.air, sunk: p.sunk });
    }
    // the level's objects: those deleted, and those moved (and not deleted) at their roots' poses now
    let deleted: BTreeSet<u32> = making.edits.deleted().collect();
    let mut level_objects = vec![];
    for index in making.edits.moved().chain(deleted.iter().copied()).collect::<BTreeSet<u32>>() {
        let Some((_, placed, root)) = reading.levels.iter().find(|(o, ..)| o.0 == index) else { continue };
        let pose = (!deleted.contains(&index)).then_some((root.translation, root.rotation));
        level_objects.push(LevelEdit { index, kind: placed.kind, name: placed.name, pose });
    }
    let ids: BTreeSet<u32> = placed.iter().map(|p| p.id).collect();
    let npcs: BTreeSet<u32> = placed.iter().filter_map(|p| match p.thing { FileThing::Npc { number, .. } => Some(number), _ => None }).collect();
    let changed: BTreeSet<u32> = level_objects.iter().map(|e| e.index).collect();
    let number = |v: &Value, key: &str| v.get(key).and_then(Value::as_u32);
    let mut kept = kept.clone();
    kept.placed.retain(|v| {
        let npc = v.get("kind").and_then(Value::as_str) == Some("npc");
        !number(v, "id").is_some_and(|i| ids.contains(&i)) && !(npc && number(v, "number").is_some_and(|n| npcs.contains(&n)))
    });
    kept.lights.retain(|v| !number(v, "id").is_some_and(|i| ids.contains(&i)));
    kept.level_objects.retain(|v| !number(v, "index").is_some_and(|i| changed.contains(&i)));
    let (sky, music) = reading.world.picked();
    let edit = *input.mode.get() == EditorMode::Edit;
    MapFile {
        version: VERSION,
        name: name.to_string(),
        level: input.current.0.clone(),
        bare: input.current.0 == "flat" && super::bare_floor(),
        camera: making.tools.freecam.filter(|_| edit).map(|c| FileCamera { at: c.pos, yaw: c.yaw, pitch: c.pitch }),
        sky: sky.map(str::to_string),
        music: music.map(str::to_string),
        fog: making.fog.set(),
        lighting: making.lighting.file(input.session.maps),
        squad: Some(FileSquad { types: reading.roster.0, guns: making.guns.squad, weapons: making.guns.squad_guns.clone() }),
        placed,
        level_objects,
        ground: making.ground.shape().cloned(),
        pools: making.ground.pools().to_vec(),
        kept,
    }
}

/// What a map file holds, in words: "8 placed, 2 of them lights, 2 level objects changed, a ground of 64
/// cells a side with 1 texture, 1 pool". Its placed things are counted with its lights among them, as the
/// editor's toolbar (play_editor.rs `Placements::summary`) and a load ("8 of 8 placed things made") count
/// them (#189's review: "3 placed, 5 lights" here was "8 placed: ..., 5 lights" there).
fn summary(f: &MapFile) -> String {
    let count = |n: usize, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
    let lights = f.placed.iter().filter(|p| matches!(p.thing, FileThing::Light(_))).count();
    let mut s = format!("{} placed", f.placed.len());
    if lights > 0 {
        s += &format!(", {lights} of them {}", if lights == 1 { "a light" } else { "lights" });
    }
    if !f.level_objects.is_empty() {
        s += &format!(", {} changed", count(f.level_objects.len(), "level object", "level objects"));
    }
    if let Some(g) = &f.ground {
        s += &format!(", a ground of {} cells a side with {}", g.grid.cells, count(g.paint.iter().filter(|l| !is_shade(&l.key)).count(), "texture", "textures"));
        if g.paint.iter().any(|l| is_shade(&l.key)) {
            s += " and shade";
        }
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
        return Err(format!("its level {} isn't one the level list has", clean_name(&file.level)));
    }
    println!("map file: loading {} (\"{}\", {}): {}", path.display(), file.name, file.level, summary(&file));
    let out = (file.name.clone(), file.level.clone());
    files.pending = Some(Pending::new(file, path.to_path_buf(), problems, input.session.maps));
    Ok(out)
}

/// A load's first frame on its map: the file's numbers kept for its things, those a thing on the map has
/// already given new ones (`keep_numbers`); the ground and its pools put in (`Ground::load`; the test map's alone: a level's arena has no editor ground), each paint
/// layer and pool of a level of the list (a zone names the archive its textures or liquid are read from,
/// play_editor_paint.rs: one that isn't a level could name a file anywhere, a UNC path among them; #188's
/// review); the edit camera put where it was; the fog set (#699); the sky, the music and each squad slot that differs asked
/// of their hooks (due next frame), each checked first as its hook checks it (play_testworld.rs
/// `pick_problem`, a type with its model) so one that can't be is counted among the load's problems, and
/// each slot's gun given; the map's lighting set (#704). What's left out is kept (`Kept`).
fn load_start(p: &mut Pending, edit: bool, input: &Input, making: &mut Making, reading: &Reading) {
    let game = &input.game.0;
    p.started = super::editor_freeze::hooks_clock(&input.player);
    let f = &mut p.file;
    p.problems.extend(keep_numbers(f, &mut making.placements, &mut making.tools));
    // the ground and its pools
    if f.ground.is_some() || !f.pools.is_empty() {
        if input.current.0 == "flat" {
            let levels: Vec<String> = super::testworld::level_list(game).into_iter().map(|e| e.zone).collect();
            let mut ground = f.ground.clone();
            if let Some(g) = ground.as_mut() {
                g.paint.retain(|l| {
                    // (#705: the shade's layer is no level's)
                    let known = is_shade(&l.key) || levels.contains(&l.key.zone);
                    if !known {
                        p.problems.push(format!("the ground's paint of {} h_{:08x}: {} isn't a level of the list (left out)", l.key.zone, l.key.material, l.key.zone));
                    }
                    known
                });
            }
            let mut pools = vec![];
            for pool in &f.pools {
                if levels.contains(&pool.key.zone) {
                    pools.push(pool.clone());
                } else {
                    p.problems.push(format!("a pool of {} h_{:08x}: {} isn't a level of the list (left out)", pool.key.zone, pool.key.name, pool.key.zone));
                    f.kept.pools.push(pool_json(pool));
                }
            }
            making.ground.load(ground, pools);
        } else {
            p.problems.push(format!("its ground and pools are the test map's: left out on {}", f.level));
            if let Some(g) = &f.ground {
                f.kept.ground = Some(ground_json(g));
            }
            f.kept.pools.extend(f.pools.iter().map(pool_json));
        }
    }
    if let Some(c) = f.camera.filter(|_| edit) {
        making.tools.freecam = Some(FreeCam { pos: c.at, yaw: c.yaw, pitch: c.pitch });
    }
    // the fog set on the map (#699: on the camera the next frame, play_editor_fog.rs); a file without one,
    // an older one among them, leaves the map's own (the new map has nothing set)
    if let Some(fog) = f.fog {
        making.fog.load(fog);
    }
    let mut hooks = vec![];
    for (word, music) in [(&f.sky, false), (&f.music, true)] {
        let Some(w) = word else { continue };
        match super::testworld::pick_problem(game, w, music) {
            Some(why) => p.problems.push(format!("{why} (left out)")),
            None if music => {
                hooks.push(Hook::Music(w.clone()));
                p.wait_music = true;
            }
            None => {
                hooks.push(Hook::Sky(w.clone()));
                p.wait_sky = true;
            }
        }
    }
    if let Some(s) = &f.squad {
        let mut loadouts = vec![];
        for c in 0..SQUAD {
            let mut kind_ok = true;
            if s.types[c] != reading.roster.0[c] {
                match s.types[c] {
                    // (as the squad menu's hook takes a type: play_testsquad.rs `named_type`)
                    Some(k) if !game.character_type(k).is_some_and(|t| game.has_model(t)) => {
                        p.problems.push(format!("squad slot {}: no character type h_{k:08x} with its model in the loaded data (left as it was)", c + 1));
                        kind_ok = false;
                    }
                    kind => hooks.push(Hook::SquadSlot { slot: c.to_string(), kind: kind.map(|k| format!("h_{k:08x}")) }),
                }
            }
            if let Some(g) = s.guns[c] {
                match gun_usable(game, g) {
                    Ok(()) => making.guns.give(Holder::Slot(c), Some(g)),
                    Err(why) => p.problems.push(format!("slot {}'s gun h_{g:08x}: {why} (left out)", c + 1)),
                }
            }
            // (the slot's loadout: a predefined squad's guns for its member, play_testsquad.rs
            // `Preset::guns`, asked after the slots' types for the frame after: `Hook::SquadGuns`)
            if kind_ok && s.types[c].is_some() && !s.weapons[c].is_empty() {
                match s.weapons[c].iter().find_map(|&g| gun_usable(game, g).err().map(|why| (g, why))) {
                    Some((g, why)) => p.problems.push(format!("slot {}'s weapons h_{g:08x}: {why} (left out)", c + 1)),
                    None => loadouts.push(Hook::SquadGuns { slot: c.to_string(), weapons: s.weapons[c].clone() }),
                }
            }
        }
        hooks.extend(loadouts);
    }
    if !hooks.is_empty() {
        making.script.insert(super::editor_freeze::hooks_clock(&input.player), hooks);
    }
    // the map's lighting (#704): the file's, made this frame (play_editor_lighting.rs runs after the
    // maps); a file without one, an older one's, leaves the map's own
    making.lighting.load(f.lighting.clone(), input.session.maps);
    making.status.message = Some((format!("Loading map \"{}\"", f.name), MESSAGE_TIME));
}

/// A file's numbers kept for its things and for the entries it keeps (`Kept`), its NPCs' NPC numbers too
/// (`Placements::reserve_up_to`, `Tools::reserve_npcs_up_to`): a thing placed while they're made takes a
/// number after them (#188's review: a medkit placed while a load's piece was built took its number 2, and
/// the piece then replaced it). Then its things whose number a thing on the map has, and its NPCs whose
/// NPC number an NPC on the map has, kept entries too, are given new ones after the highest
/// (`Placements::reserve`, `Tools::reserve_npc`), each with a console line. Only a thing placed before
/// this can have one: a hook's, due on the map's first frame (the hooks run before the maps' schedule).
/// #188's review: a medkit and an NPC placed by hooks at 0 s were things 1 and 2 and NPC 1, and the
/// file's things 1 and 2 were then listed in their places (`Placements::add_as`), the hooks' left on the
/// map unlisted and two NPCs numbered 1. With no new number left (MAX_ID given: a file's thing numbered
/// MAX_ID), such a thing isn't made: it's kept (`Kept`), and the problems returned say so; such a kept
/// entry keeps the number it has, with a console line. Its number is then a placed thing's, so a save
/// leaves it out while that thing is on the map (`gather`: the map's thing has the number). Only a test
/// hook's thing, placed on the loaded map's first frame, gets there (a load switches to its level, which
/// starts empty), and only with a file written by hand.
fn keep_numbers(file: &mut MapFile, placements: &mut Placements, tools: &mut Tools) -> Vec<String> {
    let (mut top_id, mut top_npc) = (0, 0);
    for e in &file.placed {
        top_id = top_id.max(e.id);
        if let FileThing::Npc { number, .. } = e.thing {
            top_npc = top_npc.max(number);
        }
    }
    for v in file.kept.placed.iter().chain(&file.kept.lights) {
        // (a kept entry's number past MAX_ID isn't kept for it: the count would pass it)
        let number = |key: &str| v.get(key).and_then(Value::as_u32).filter(|&n| n <= MAX_ID).unwrap_or(0);
        top_id = top_id.max(number("id"));
        if v.get("kind").and_then(Value::as_str) == Some("npc") {
            top_npc = top_npc.max(number("number"));
        }
    }
    placements.reserve_up_to(top_id);
    tools.reserve_npcs_up_to(top_npc);
    let ids: BTreeSet<u32> = placements.list.iter().map(|q| q.id).collect();
    let npcs: BTreeSet<u32> = placements.list.iter().filter_map(|q| match q.thing { Thing::Npc { id, .. } => Some(id), _ => None }).collect();
    let (mut problems, mut unmade) = (vec![], vec![]);
    file.placed.retain_mut(|e| {
        let was = e.id;
        if ids.contains(&e.id) {
            let Some(id) = placements.reserve() else {
                problems.push(format!("placed thing {was}: a thing on the map has its number, and no other is left (skipped)"));
                unmade.push(e.clone());
                return false;
            };
            println!("map file: placed thing {was} is made as {id}: a thing on the map has its number");
            e.id = id;
        }
        if let FileThing::Npc { number, .. } = &mut e.thing {
            if npcs.contains(number) {
                let Some(n) = tools.reserve_npc() else {
                    problems.push(format!("placed thing {was}: an NPC on the map has its NPC number {number}, and no other is left (skipped)"));
                    unmade.push(e.clone());
                    return false;
                };
                println!("map file: placed thing {was}'s NPC {number} is spawned as NPC {n}: an NPC on the map has its number");
                *number = n;
            }
        }
        true
    });
    for v in file.kept.placed.iter_mut().chain(file.kept.lights.iter_mut()) {
        let npc = v.get("kind").and_then(Value::as_str) == Some("npc");
        if let Some(x) = v.get_mut("id").filter(|x| x.as_u32().is_some_and(|i| ids.contains(&i))) {
            match placements.reserve() {
                Some(id) => {
                    println!("map file: the kept entry of placed thing {} is numbered {id}: a thing on the map has its number", x.as_u32().unwrap_or(0));
                    *x = Value::uint(id.into());
                }
                None => println!("map file: the kept entry of placed thing {} keeps its number, which a thing on the map has: no other is left", x.as_u32().unwrap_or(0)),
            }
        }
        if let Some(x) = v.get_mut("number").filter(|x| npc && x.as_u32().is_some_and(|n| npcs.contains(&n))) {
            match tools.reserve_npc() {
                Some(n) => {
                    println!("map file: a kept entry's NPC {} is numbered NPC {n}: an NPC on the map has its number", x.as_u32().unwrap_or(0));
                    *x = Value::uint(n.into());
                }
                None => println!("map file: a kept entry's NPC {} keeps its NPC number, which an NPC on the map has: no other is left", x.as_u32().unwrap_or(0)),
            }
        }
    }
    for e in &unmade {
        keep_entry(&mut file.kept, e);
    }
    problems
}

/// A file's thing the load didn't make, kept (`Kept`) to be written back in its own list: a light with
/// the lights (#189), the rest with the placed things.
fn keep_entry(kept: &mut Kept, e: &FilePlacement) {
    let v = placement_json(e);
    match e.thing {
        FileThing::Light(_) => kept.lights.push(v),
        _ => kept.placed.push(v),
    }
}

/// A load's things asked for, the frame after its start (the ground in the arena by then): each placed
/// thing of the file that the loaded data can make, of its tool (`Asks::remake`, under its own number:
/// the NPC tool, the object tool, the scenery tool once its list and piece are in), not steps of the
/// selection's history (`Selection::loading`); with scenery among them the characters and the objects kept
/// back for it (`Pending::held`, `wait_for_pieces`, #1045); the level's objects' changes, made right after
/// (play_editor_select.rs `load_edits`). One that can't be made is reported and kept (`Kept`): an object
/// or NPC type the data hasn't, a piece the scenery list hasn't (once it's in), a grenade type the map's
/// list hasn't; an NPC's level placement or gun that isn't there is left off it.
fn load_things(p: &mut Pending, kits: &super::grenade::GrenadeKits, input: &Input, making: &mut Making, reading: &Reading) {
    let game = &input.game.0;
    let mut remakes = vec![];
    for e in &p.file.placed {
        let made = match &e.thing {
            FileThing::Object { what, key, team, light, .. } => match what.kind(*key, kits) {
                Some(kind) => match object_label(&reading.catalogue, kind) {
                    Some(label) => Ok((Thing::Object { label: label.clone(), kind, team: *team, light: *light }, label, None)),
                    None => Err(format!("no {} h_{key:08x} in the object tool's list", what.word())),
                },
                None => Err(format!("no grenade type h_{key:08x} in the loaded data")),
            },
            FileThing::Scenery { zone, kind, archetype, light, door, lift } => {
                if reading.pieces.scanned() && !reading.pieces.has(zone, *kind) {
                    Err(format!("no piece {zone}:h_{kind:08x} in the scenery list"))
                } else {
                    let thing = Thing::Scenery { zone: zone.clone(), kind: *kind, archetype: *archetype, light: *light, door: *door, lift: Some(*lift) };
                    Ok((thing, format!("{zone}:h_{kind:08x}"), Some((zone.clone(), *kind))))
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
            // (made by the light tool: play_editor_lights.rs, #189)
            FileThing::Light(l) => Ok((Thing::Light(*l), format!("light {}", l.words()), None)),
            // (made by play_placed_ships.rs, #1016, which has what is in and by a ship wait for it)
            FileThing::Ship(model) => Ok((super::placed_ships::listed(*model), model.name().to_string(), None)),
        };
        match made {
            Ok((thing, what, piece)) => {
                p.asked.push((e.id, what, piece));
                // (set as deep into the ground as it was saved, #769: what sinks, as the selection's undo
                // makes one again, `Things::remake`; an NPC's, a loose object's or a light's depth is none)
                let sunk = if super::editor_select::sinks(&thing) { e.sunk } else { 0.0 };
                making.placements.sink_next(e.id, sunk);
                remakes.push(Remake { id: e.id, thing, at: e.at, yaw: e.yaw, air: e.air, same: true });
            }
            Err(why) => {
                p.problems.push(format!("placed thing {}: {why} (skipped)", e.id));
                keep_entry(&mut p.file.kept, e);
            }
        }
    }
    let now = super::editor_freeze::hooks_clock(&input.player);
    making.selection.loading(remakes.iter().map(|r| r.id), now);
    let (at_once, held) = wait_for_pieces(remakes);
    making.asks.remake.extend(at_once);
    (p.held, p.in_at) = (held, now);
    if !p.file.level_objects.is_empty() {
        making.edits.ask(p.file.level_objects.clone());
        p.edits = true;
    }
    p.asked_at = now;
}

/// A load waiting: done once every thing asked for is made (or its piece isn't in the scenery list, or
/// its tool gave up on it: `Asks::unmade`, a piece whose archive couldn't be loaded, #188's review), the
/// lists its ground and pools are checked by are in, and the sky and the music it asked for are taken
/// by their hooks and in (their messages came after "Loaded" and took its place: #188's review), or
/// LOAD_WAIT s after the things were asked for. Then what came of it: the level objects' changes made, a
/// paint's texture the list hasn't (kept and not drawn, play_editor_paint.rs `Painter::unknown`), a pool
/// whose liquid the list hasn't (taken off: `Ground::drop_pools`, else no pool would be put in the
/// arena), each thing not made; on the status bar (`loaded_line`), and line by line where the run's lines go
/// (MAX_PROBLEM_LINES: the console, or a release build's log file). What wasn't made or changed is kept
/// (`Kept`). Whether it's done.
fn load_done(p: &mut Pending, input: &Input, making: &mut Making, reading: &Reading) -> bool {
    if p.edits {
        if let Some((_, failed)) = making.edits.outcome() {
            for (index, why) in failed {
                p.problems.push(why);
                if let Some(e) = p.file.level_objects.iter().find(|e| e.index == index) {
                    p.file.kept.level_objects.push(level_edit_json(e));
                }
            }
            p.edits = false;
        }
    }
    let passed_over = |piece: &Option<(String, u32)>| piece.as_ref().is_some_and(|p| unmakeable(&reading.pieces, p));
    let things = p.asked.iter().all(|(id, _, piece)| {
        p.is_made(*id, making.placements.get(*id).is_some(), making.selection.awaits(*id)) || passed_over(piece) || p.unmade.iter().any(|u| u.0 == *id)
    });
    // (#705: the shade's layer waits for no list)
    let painted = making.ground.shape().is_some_and(|s| s.paint.iter().any(|l| !is_shade(&l.key)));
    let lists = (!painted || reading.painter.scanned()) && (making.ground.pools().is_empty() || reading.pourer.scanned());
    let (sky, music) = reading.world.loading();
    let hooks = !making.script.due_by(p.started) && !(p.wait_sky && sky) && !(p.wait_music && music);
    let late = super::editor_freeze::hooks_clock(&input.player) - p.asked_at > LOAD_WAIT;
    if !(things && lists && hooks && !p.edits) && !late {
        return false;
    }
    if reading.painter.scanned() {
        for l in making.ground.shape().map_or(&[][..], |s| &s.paint[..]) {
            if !is_shade(&l.key) && reading.painter.entry_of(&l.key).is_none() {
                p.problems.push(format!("the ground's paint of {} h_{:08x}: no such texture in the list (kept, not drawn)", l.key.zone, l.key.material));
            }
        }
    }
    if reading.pourer.scanned() {
        for pool in making.ground.drop_pools(|pool| reading.pourer.entry_of(&pool.key).is_some()) {
            p.problems.push(format!("a pool of {} h_{:08x}: no such liquid in the list (left out)", pool.key.zone, pool.key.name));
            p.file.kept.pools.push(pool_json(&pool));
        }
    }
    let mut made = 0;
    for (id, what, piece) in &p.asked {
        // (one taken off since it was made counts too, and isn't kept: a save would put it back)
        if p.is_made(*id, making.placements.get(*id).is_some(), false) {
            made += 1;
            continue;
        }
        if passed_over(piece) {
            // (the scenery list came in after the things were asked for: its tool passes the piece over)
            p.problems.push(format!("placed thing {id}: no piece {what} in the scenery list (skipped)"));
        } else if let Some((_, why)) = p.unmade.iter().find(|u| u.0 == *id) {
            p.problems.push(format!("placed thing {id} ({what}): {why} (skipped)"));
        } else {
            p.problems.push(format!("placed thing {id} ({what}) wasn't made"));
        }
        if let Some(e) = p.file.placed.iter().find(|e| e.id == *id) {
            keep_entry(&mut p.file.kept, e);
        }
    }
    making.selection.loaded();
    let name = &p.file.name;
    println!("map file {}: \"{name}\" loaded on {}: {made} of {} placed things made{}", p.path.display(), p.file.level, p.file.placed.len(),
             if late { format!(" (gave up waiting after {LOAD_WAIT:.0} s)") } else { String::new() });
    for why in p.problems.iter().take(MAX_PROBLEM_LINES) {
        println!("map file: {why}");
    }
    if p.problems.len() > MAX_PROBLEM_LINES {
        println!("map file: ... and {} more problems", p.problems.len() - MAX_PROBLEM_LINES);
    }
    let kept = p.file.kept.len() - p.file.kept.members.iter().filter(|(k, _)| k == "ship_pads").count();
    if kept > 0 {
        println!("map file: {kept} of its entries and sections this demo didn't load are kept with the map: a save writes them back");
    }
    // (1280 wide, the window the editor opens at: the bar's room for the line, #841)
    let message = loaded_line(name, p.problems.len(), super::release::said_short(), super::editor_screen::status_room(1280.0));
    making.status.message = Some((message, MESSAGE_TIME * 2.0));
    true
}

/// The status bar's line for a map loaded (`load_done`) with its number of `problems`, and where their lines
/// are (`said`, play_release.rs `said_short`): "(on the console)" in a debug build, as before; a release
/// build's log file by its name, "(see logs\latest.log)" or "(see latest.log in AppData)", as it has no
/// console (#833's review); nothing more when a release build has no log. A name too long for the bar's `room`
/// (px, in BODY12) is cut with "..." so the rest stays whole (#841: the whole line was cut at its end, which
/// is where the log's name is). Reloaded's own words.
fn loaded_line(name: &str, problems: usize, said: Option<String>, room: f32) -> String {
    let said = said.map_or_else(String::new, |w| format!(" ({w})"));
    let rest = match problems {
        0 => String::new(),
        1 => format!(": 1 problem{said}"),
        n => format!(": {n} problems{said}"),
    };
    let around = fonts::BODY12.measure(&format!("Loaded map \"\"{rest}"));
    let name = super::editor_screen::fit(name, &fonts::BODY12, room - around);
    format!("Loaded map \"{name}\"{rest}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_viewer::door_rig::Side;

    /// The status bar's line for a loaded map: a debug build's as before, a release build's naming its log,
    /// nothing of where without one, and none at all without a problem (#833's review); a long name cut so the
    /// line fits the bar at 1280 wide with the log's name whole (#841).
    #[test]
    fn the_loaded_line() {
        let room = super::super::editor_screen::status_room(1280.0);
        let line = |name: &str, problems: usize, said: Option<&str>| loaded_line(name, problems, said.map(str::to_string), room);
        let console = Some("on the console");
        assert_eq!(line("flat test", 0, console), "Loaded map \"flat test\"");
        assert_eq!(line("renumber", 1, console), "Loaded map \"renumber\": 1 problem (on the console)");
        assert_eq!(line("unknown things", 28, console), "Loaded map \"unknown things\": 28 problems (on the console)");
        assert_eq!(line("unknown things", 28, Some(r"see logs\latest.log")), r#"Loaded map "unknown things": 28 problems (see logs\latest.log)"#);
        assert_eq!(line("renumber", 1, None), "Loaded map \"renumber\": 1 problem");
        let long = "a very long map name that goes on and on, past what the status bar holds".repeat(2);
        for said in [r"see logs\latest.log", "see latest.log in AppData", "on the console"] {
            // (a name of the usual length isn't cut at all)
            assert_eq!(line("unknown things", 28, Some(said)), format!("Loaded map \"unknown things\": 28 problems ({said})"));
            let cut = line(&long, 28, Some(said));
            assert!(fonts::BODY12.measure(&cut) <= room, "{cut}: {} > {room}", fonts::BODY12.measure(&cut));
            assert!(cut.starts_with("Loaded map \"a very long") && cut.ends_with(&format!("...\": 28 problems ({said})")), "{cut}");
        }
    }

    /// A fresh folder for a test's files under the system's temporary one (the test's tag and the
    /// process's number in its name, so two test runs don't meet), gone when the test ends.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(tag: &str) -> Scratch {
            let dir = std::env::temp_dir().join(format!("bf_play_maps_{tag}_{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).expect("a scratch folder");
            Scratch(dir)
        }
    }

    impl std::ops::Deref for Scratch {
        type Target = PathBuf;

        fn deref(&self) -> &PathBuf {
            &self.0
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// A map file with something in every section, and numbers that don't round-trip through f64 text
    /// written short (0.1, 1/3, -0, a denormal's neighbourhood).
    fn sample() -> MapFile {
        let grid = GroundGrid { origin: Vec2::new(-2.0, -2.0), spacing: 1.0, cells: 4 };
        let side = grid.side();
        let heights: Vec<f32> = (0..side * side).map(|i| GROUND + (i as f32 * 0.1).sin() / 3.0).collect();
        let weights: Vec<f32> = (0..side * side).map(|i| (i % 3) as f32 / 3.0).collect();
        // (#705's shade, a layer of its own after the textures: the file's `shade`)
        let shade: Vec<f32> = (0..side * side).map(|i| (i * 7 % 5) as f32 / 4.0).collect();
        MapFile {
            version: VERSION,
            name: "My \"first\" map".into(),
            level: "flat".into(),
            bare: false,
            camera: Some(FileCamera { at: Vec3::new(0.1, 12.345_679, -7.0), yaw: -0.0, pitch: -0.785_398_2 }),
            sky: Some("sdm_e34".into()),
            music: Some("track:sdm_e34:2".into()),
            fog: Some(super::super::editor_fog::Fog { on: true, colour: [0.1, 1.0 / 3.0, 4.0 / 255.0], start: 25.0, end: 700.0 }),
            lighting: Some(super::super::editor_lighting::tests::sample()),
            squad: Some(FileSquad { types: [Some(0x1234_abcd), None, Some(7), Some(0xffff_ffff)], guns: [None, Some(0xfa9e_169d), None, None],
                                    weapons: [vec![0x0c3d_b625, 0x1545_a4e4], vec![], vec![], vec![]] }),
            placed: vec![
                FilePlacement { id: 1, thing: FileThing::Object { what: ObjectKind::Turret, key: 0x13e0_90b2, team: Some(1), label: "Human turret (e05)".into(),
                                                                light: LightUse::Outdoor },
                                at: Vec3::new(3.0, -1.05, 4.5), yaw: 1.0 / 3.0, air: false, sunk: 0.0 },
                FilePlacement { id: 2, thing: FileThing::Object { what: ObjectKind::Grenade, key: 0x0000_0001, team: None, label: String::new(), light: LightUse::Level },
                                at: Vec3::new(1e-7, 2.5, -3.25), yaw: 0.0, air: true, sunk: 0.0 },
                FilePlacement { id: 4, thing: FileThing::Scenery { zone: "sdm_e34".into(), kind: 0xdead_beef, archetype: 0x0bad_f00d, light: LightUse::Indoor,
                                                                 door: DoorSet::default().opened(Opens::Open), lift: -0.89 },
                                at: Vec3::new(-10.0, -1.05, 10.0), yaw: std::f32::consts::PI, air: false, sunk: 0.0 },
                FilePlacement { id: 5, thing: FileThing::Npc { number: 3, kind: 0x5555_aaaa, team: 1, fight: false, follow: true, frozen: true,
                                                               placement: Some(0x0102_0304), gun: Some(0x0a0b_0c0d) },
                                at: Vec3::new(6.0, -1.05, -6.0), yaw: -2.0, air: false, sunk: 0.0 },
                FilePlacement { id: 6, thing: FileThing::Light(Lamp { colour: [0.941_177, 0.321_569, 0.047_059], intensity: 1.5, range: 9.0 }),
                                at: Vec3::new(2.0, 1.45, -2.0), yaw: 0.0, air: true, sunk: 0.0 },
            ],
            level_objects: vec![
                LevelEdit { index: 3, kind: 0xe04e_5a0e, name: 0x0000_0042, pose: Some((Vec3::new(1.5, 0.25, -9.0), Quat::from_rotation_y(0.7))) },
                LevelEdit { index: 9, kind: 0xfbdc_d828, name: 0x0000_0043, pose: None },
            ],
            ground: Some(Shape { grid, heights, paint: vec![Layer { key: PaintKey { zone: "sdm_e34".into(), material: 0x0c0f_fee0 }, weights },
                                                           Layer { key: shade_key(), weights: shade }],
                                 holes: vec![false; 16], volume: default() }),
            pools: vec![Pool { key: LiquidKey { zone: "sdm_e13".into(), name: 0x0001_0203 }, lo: Vec2::new(-1.5, -1.0), hi: Vec2::new(1.25, 2.0),
                               round: true, surface: GROUND - 0.25, depth: 1.5 }],
            kept: Kept::default(),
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

    /// A squad's loadouts (play_gun_choice.rs `Guns::squad_guns`, a predefined squad's guns in place
    /// of its members' types' own) are written as `weapons`: a list of gun hashes a slot, null or an
    /// empty list for its type's own, only where a slot has one, so a map without one keeps its
    /// `squad` as before and an older file without `weapons` reads with none; a `weapons` that isn't
    /// 4 slots, or a slot that isn't a list of hashes, leaves the squad out, saying so.
    #[test]
    fn the_squads_loadouts_are_saved_and_read_back() {
        let map = sample();
        let text = map.to_json();
        assert!(text.contains("\"weapons\"") && text.contains("h_0c3db625") && text.contains("h_1545a4e4"), "{text}");
        let (back, problems) = MapFile::from_json(&text).expect("read back");
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(back.squad.as_ref().map(|s| s.weapons.clone()), map.squad.as_ref().map(|s| s.weapons.clone()));
        let some = |weapons: [Vec<u32>; SQUAD]| MapFile { squad: map.squad.clone().map(|s| FileSquad { weapons, ..s }), ..sample() };
        // (null and empty lists read as none too)
        let nulls = text.replacen("[\n          \"h_0c3db625\",\n          \"h_1545a4e4\"\n        ]", "null", 1);
        if nulls != text {
            assert_eq!(MapFile::from_json(&nulls).expect("read").0.squad.map(|s| s.weapons), Some(Default::default()), "{nulls}");
        }
        // (no loadout in any slot: no `weapons` in the file, and an older file without one reads none)
        let none = some(Default::default());
        let bare = none.to_json();
        assert!(bare.contains("\"squad\"") && !bare.contains("\"weapons\""), "{bare}");
        let (read, problems) = MapFile::from_json(&bare).expect("read");
        assert!(problems.is_empty() && read.squad.is_some_and(|s| s.weapons.iter().all(Vec::is_empty)), "{problems:?}");
        // (one gun a slot: written, read back)
        let one = some([vec![0xfa9e_169d], vec![], vec![], vec![]]);
        let (read, problems) = MapFile::from_json(&one.to_json()).expect("read");
        assert!(problems.is_empty() && read.squad.unwrap().weapons == one.squad.unwrap().weapons, "{problems:?}");
        // (something that isn't a hash, and not 4 slots: the squad is left out, saying so)
        let bad = text.replacen("\"h_1545a4e4\"", "\"nope\"", 1);
        assert_ne!(bad, text);
        let (read, problems) = MapFile::from_json(&bad).expect("read");
        assert!(read.squad.is_none() && problems.len() == 1 && problems[0].starts_with("the squad: its weapons' slot 0 has something that isn't a hash"), "{problems:?}");
        let short = text.replacen("\"weapons\": [", "\"weapons\": 7, \"old\": [", 1);
        assert_ne!(short, text);
        let (read, problems) = MapFile::from_json(&short).expect("read");
        assert!(read.squad.is_none() && problems.len() == 1 && problems[0].starts_with("the squad: its weapons isn't 4 slots"), "{problems:?}");
    }

    /// An effect that stays (#691) is saved by its word and its key and read back as the object tool's
    /// kind it was: an effect type with damage areas, one the effects group puts on a body (its own kind
    /// again, though the two share the word), an ALE effect; in the air or on the ground, turned.
    #[test]
    fn effects_that_stay_round_trip() {
        let kits = super::super::grenade::GrenadeKits::default();
        let molotov = 0x1a25_6542;
        let kinds = [Kind::Effect(molotov), Kind::Body(super::super::effects::PSHIELD_TYPE), Kind::Ale(0x0f8e_2c11)];
        let placed: Vec<FilePlacement> = kinds.iter().enumerate().map(|(i, &kind)| {
            let (what, key) = ObjectKind::of(kind, Some(&kits)).expect("an effect has its word");
            FilePlacement { id: i as u32 + 1, thing: FileThing::Object { what, key, team: None, label: format!("effect {i}"), light: LightUse::Level },
                            at: Vec3::new(i as f32, 2.25, -1.0 / 3.0), yaw: 0.5 * i as f32, air: i == 1, sunk: 0.0 }
        }).collect();
        let map = MapFile { placed, ..sample() };
        let text = map.to_json();
        assert!(text.contains("\"object\": \"effect\"") && text.contains("\"object\": \"ale_effect\""), "{text}");
        let (back, problems) = MapFile::from_json(&text).expect("read back");
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(back, map);
        for (p, &kind) in back.placed.iter().zip(&kinds) {
            let FileThing::Object { what, key, .. } = p.thing else { panic!("{p:?}") };
            assert_eq!(what.kind(key, &kits), Some(kind));
        }
    }

    /// #662, #824: a vehicle the object tool put down (the hummer, the attack chopper, the transport chopper) is written
    /// `"object": "vehicle"` with its type's key, and read back the same, in or out
    /// of the air (it falls from there); the object tool's kind goes to the word and back. An older demo, which doesn't know the word,
    /// passes over the entry and keeps it (`unknown_kinds_are_reported_and_skipped`), so the version stays 1.
    #[test]
    fn a_hummer_round_trips_as_a_vehicle() {
        let hummer = super::super::vehicles::HUMMER;
        let placed = |id, air| FilePlacement { id, thing: FileThing::Object { what: ObjectKind::Vehicle, key: hummer, team: None, label: "Hummer".into(),
                                                                                    light: LightUse::Level },
                                               at: Vec3::new(0.0, -1.05 + if air { 6.0 } else { 0.0 }, -8.0), yaw: 0.25, air, sunk: 0.0 };
        let map = MapFile { version: VERSION, level: "flat".into(), placed: vec![placed(1, false), placed(2, true)], ..default() };
        let text = map.to_json();
        assert!(text.contains("\"object\": \"vehicle\"") && text.contains("\"type\": \"h_f624d98a\""), "{text}");
        let (back, problems) = MapFile::from_json(&text).expect("read back");
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(back, map);
        assert_eq!(back.to_json(), text);
        assert_eq!(ObjectKind::of(Kind::Vehicle(hummer), None), Some((ObjectKind::Vehicle, hummer)));
        assert_eq!(ObjectKind::Vehicle.kind(hummer, &super::super::grenade::GrenadeKits::default()), Some(Kind::Vehicle(hummer)));
        assert_eq!((ObjectKind::named("vehicle"), ObjectKind::Vehicle.word()), (Some(ObjectKind::Vehicle), "vehicle"));
        assert_eq!(VERSION, 1);
        // (#824: the attack chopper and the transport chopper are `vehicle` entries too, by their own types)
        use super::super::placed_vehicles::{DROPSHIP, SHIP_X};
        for (key, label) in [(super::super::chopper::CHOPPER, "Attack chopper"), (super::super::chopper::TRANSPORT, "Transport chopper"),
                             (DROPSHIP, "Shrike Dropship"), (SHIP_X, "Shrike Ship-X")] {
            let entry = FilePlacement { id: 3, thing: FileThing::Object { what: ObjectKind::Vehicle, key, team: None, label: label.into(),
                                                                                         light: LightUse::Level },
                                         at: Vec3::new(32.25, -4.0, -197.75), yaw: 3.1416, air: matches!(key, DROPSHIP | SHIP_X), sunk: 0.0 };
            let map = MapFile { version: VERSION, level: "flat".into(), placed: vec![entry], ..default() };
            let text = map.to_json();
            assert!(text.contains("\"object\": \"vehicle\"") && text.contains(&format!("\"type\": \"h_{key:08x}\"")), "{text}");
            let (back, problems) = MapFile::from_json(&text).expect("read back");
            assert!(problems.is_empty(), "{problems:?}");
            assert_eq!(back, map);
            assert_eq!(back.to_json(), text);
            assert_eq!(ObjectKind::of(Kind::Vehicle(key), None), Some((ObjectKind::Vehicle, key)));
            assert_eq!(ObjectKind::Vehicle.kind(key, &super::super::grenade::GrenadeKits::default()), Some(Kind::Vehicle(key)));
        }
    }

    /// #769: a piece set into the ground is written with its depth (`sunk`, only where it has one: a file
    /// of nothing sunk is as before) and read back the same, to the bit; one in the air reads none, and a
    /// depth that isn't one (under 0, past MAX_REACH, not a number) skips its entry, saying why, and keeps
    /// it. The version stays 1: an older build passes the member over and has the piece where its `at`
    /// is, under the ground.
    #[test]
    fn a_sunk_piece_round_trips() {
        let piece = |id, sunk: f32| FilePlacement { id, thing: FileThing::Scenery { zone: "sdm_e34".into(), kind: 0xdead_beef, archetype: 0x0bad_f00d,
                                                                                    light: LightUse::Level, door: default(), lift: 0.0 },
                                                    at: Vec3::new(1.0, -1.05 - sunk, 2.0), yaw: 0.5, air: false, sunk };
        let map = MapFile { version: VERSION, level: "flat".into(), placed: vec![piece(1, 0.4), piece(2, 1.0 / 3.0), piece(3, 0.0)], ..default() };
        let text = map.to_json();
        assert_eq!(text.matches("\"sunk\"").count(), 2, "{text}");
        let (back, problems) = MapFile::from_json(&text).expect("read back");
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(back, map);
        assert_eq!(back.to_json(), text);
        let entry = |extra: &str| {
            format!(r#"{{ "format": "bf_play map", "level": "flat", "placed": [
                {{ "id": 1, "kind": "scenery", "level": "sdm_e34", "type": "h_deadbeef", "archetype": "h_0badf00d", "at": [0, 0, 0]{extra} }} ] }}"#)
        };
        let (aloft, problems) = MapFile::from_json(&entry(r#", "air": true, "sunk": 0.5"#)).expect("read");
        assert!(problems.is_empty() && aloft.placed[0].air && aloft.placed[0].sunk == 0.0, "{problems:?}");
        for bad in [r#", "sunk": -0.5"#, r#", "sunk": 20000"#, r#", "sunk": "deep""#] {
            let (m, problems) = MapFile::from_json(&entry(bad)).expect("read");
            assert!(m.placed.is_empty() && problems.len() == 1 && problems[0].contains("sunk"), "{bad}: {problems:?}");
            assert_eq!(m.kept.placed.len(), 1);
        }
        assert_eq!(VERSION, 1);
    }

    /// #1001: a door standing open is written `"pose": "open"` (a shut one with no member, as a file
    /// from before it), and read back the same; `"shut"` reads shut, anything else skips its entry,
    /// saying why, and keeps it.
    #[test]
    fn an_open_door_round_trips() {
        let door = |id, how| FilePlacement { id, thing: FileThing::Scenery { zone: "e16".into(), kind: 0x0792_d16a, archetype: 0x0792_d16a,
                                                                              light: LightUse::Level, door: DoorSet::default().opened(how), lift: 0.0 },
                                             at: Vec3::new(1.0, -1.05, 2.0), yaw: 0.5, air: false, sunk: 0.0 };
        let map = MapFile { version: VERSION, level: "flat".into(), placed: vec![door(1, Opens::Open), door(2, Opens::Shut)], ..default() };
        let text = map.to_json();
        assert_eq!((text.matches("\"pose\"").count(), text.matches("\"pose\": \"open\"").count()), (1, 1), "{text}");
        let (back, problems) = MapFile::from_json(&text).expect("read back");
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(back, map);
        assert_eq!(back.to_json(), text);
        let entry = |extra: &str| {
            format!(r#"{{ "format": "bf_play map", "level": "flat", "placed": [
                {{ "id": 1, "kind": "scenery", "level": "e16", "type": "h_0792d16a", "archetype": "h_0792d16a", "at": [0, 0, 0]{extra} }} ] }}"#)
        };
        for (extra, how) in [("", Opens::Shut), (r#", "pose": "shut""#, Opens::Shut), (r#", "pose": "Open""#, Opens::Open)] {
            let (m, problems) = MapFile::from_json(&entry(extra)).expect("read");
            assert!(problems.is_empty(), "{extra}: {problems:?}");
            assert!(matches!(m.placed[0].thing, FileThing::Scenery { door, .. } if door == DoorSet::default().opened(how)), "{extra}: {:?}", m.placed);
        }
        for bad in [r#", "pose": "ajar""#, r#", "pose": 1"#] {
            let (m, problems) = MapFile::from_json(&entry(bad)).expect("read");
            assert!(m.placed.is_empty() && problems.len() == 1 && problems[0].contains("pose"), "{bad}: {problems:?}");
            assert_eq!(m.kept.placed.len(), 1);
        }
        assert_eq!(VERSION, 1);
    }

    /// #725: how a door works is written and read back the same, to the bit: opening for whoever walks up, by its green
    /// or red switch, one half alone, a switch moved or deleted, staying open once it has opened; each door only the
    /// members it needs, and `pose` only one that stands open. The version stays 1: an older build passes the members over
    /// and leaves the door shut.
    #[test]
    fn a_working_door_round_trips() {
        let door = |id, door| FilePlacement { id, thing: FileThing::Scenery { zone: "sdm_e34".into(), kind: 0x0792_d16a, archetype: 0x0792_d16a,
                                                                             light: LightUse::Level, door, lift: -0.26 },
                                              at: Vec3::new(1.0, -1.31, 2.0), yaw: 0.5, air: false, sunk: 0.0 };
        let moved = SwitchAt::At { at: Vec3::new(-6.47, 0.1, 1.0 / 3.0), yaw: -1.5708 };
        let set = |how, half, switches| DoorSet { how, half, switches, stays_open: false };
        let beside = [SwitchAt::Beside; 2];
        let once = |set: DoorSet| DoorSet { stays_open: true, ..set };
        let placed = [set(Opens::Automatic, None, beside), once(set(Opens::Automatic, Some(Side::Left), beside)), set(Opens::Green, None, beside),
                      once(set(Opens::Red, Some(Side::Right), [moved, SwitchAt::Off])), set(Opens::Open, Some(Side::Left), beside),
                      // (kept on a door that only stands shut, for when it works again)
                      once(set(Opens::Shut, None, beside)), set(Opens::Shut, None, beside)];
        let map = MapFile { version: VERSION, level: "flat".into(), placed: (1..).zip(placed).map(|(id, d)| door(id, d)).collect(), ..default() };
        let text = map.to_json();
        let count = |key: &str| text.matches(&format!("\"{key}\"")).count();
        assert_eq!((count("opens"), count("switch"), count("leaf"), count("pose"), count("switch_front"), count("switch_back")), (4, 2, 3, 1, 1, 1), "{text}");
        assert_eq!((count("stays_open"), text.matches(r#""stays_open": true"#).count()), (3, 3), "{text}");
        assert!(text.contains(r#""opens": "automatic""#) && text.contains(r#""opens": "manual""#) && text.contains(r#""switch_back": "none""#), "{text}");
        let (back, problems) = MapFile::from_json(&text).expect("read back");
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(back, map);
        assert_eq!((back.to_json(), VERSION), (text, 1));
    }

    /// #725: a door's members as somebody writes them by hand: a manual door's switch is green unless it says red, `pose` isn't
    /// read beside `opens`, a leaf may be "both"; and a word or a place that isn't one skips the entry, saying which member, and
    /// keeps it.
    #[test]
    fn a_working_door_is_read_as_written() {
        let read = |extra: &str| {
            MapFile::from_json(&format!(r#"{{ "format": "bf_play map", "level": "flat", "placed": [
                {{ "id": 1, "kind": "scenery", "level": "e16", "type": "h_0792d16a", "archetype": "h_0792d16a", "at": [0, 0, 0], {extra} }} ] }}"#)).expect("read")
        };
        let set = |how, half| DoorSet { how, half, ..default() };
        for (extra, want) in [(r#""opens": "manual""#, set(Opens::Green, None)), (r#""opens": "Manual", "switch": "RED""#, set(Opens::Red, None)),
                              (r#""opens": "automatic", "pose": "ajar", "leaf": "both""#, set(Opens::Automatic, None)),
                              (r#""opens": null, "pose": "open", "leaf": "right""#, set(Opens::Open, Some(Side::Right))),
                              // (an automatic door has no switch to hang)
                              (r#""opens": "automatic", "switch_front": "here""#, set(Opens::Automatic, None)),
                              (r#""opens": "manual", "switch_front": "None", "switch_back": [2, 0, -1, 3.14]"#,
                               DoorSet { switches: [SwitchAt::Off, SwitchAt::At { at: Vec3::new(2.0, 0.0, -1.0), yaw: 3.14 }], ..set(Opens::Green, None) }),
                              (r#""opens": "automatic", "stays_open": true"#, DoorSet { stays_open: true, ..set(Opens::Automatic, None) }),
                              (r#""opens": "manual", "switch": "red", "leaf": "left", "stays_open": true"#,
                               DoorSet { stays_open: true, ..set(Opens::Red, Some(Side::Left)) }),
                              (r#""opens": "automatic", "stays_open": false"#, set(Opens::Automatic, None))] {
            let (m, problems) = read(extra);
            assert!(problems.is_empty(), "{extra}: {problems:?}");
            assert!(matches!(m.placed[0].thing, FileThing::Scenery { door, .. } if door == want), "{extra}: {:?}", m.placed);
        }
        for (bad, says) in [(r#""opens": "sometimes""#, "opens"), (r#""opens": true"#, "opens"), (r#""opens": "manual", "switch": "blue""#, "switch"),
                            (r#""opens": "automatic", "leaf": "middle""#, "leaf"), (r#""opens": "manual", "switch_front": [1, 2, 3]"#, "switch_front"),
                            (r#""opens": "manual", "switch_back": [1, 2, 20000, 0]"#, "switch_back"), (r#""opens": "manual", "switch_back": "gone""#, "switch_back"),
                            (r#""opens": "automatic", "stays_open": "yes""#, "stays_open"), (r#""opens": "automatic", "stays_open": 1"#, "stays_open")] {
            let (m, problems) = read(bad);
            assert!(m.placed.is_empty() && problems.len() == 1 && problems[0].contains(says), "{bad}: {problems:?}");
            assert_eq!(m.kept.placed.len(), 1);
        }
    }

    /// #1001: a door's lift is written only when it isn't 0 (under 0 too, a gate sunk into the
    /// ground) and read back exactly, with its `at` as it was; a file without it (a map from before
    /// #1001) reads 0 and puts the piece where its `at` says, and a lift that isn't a number within
    /// MAX_REACH of 0 skips its entry, saying why, and keeps it.
    #[test]
    fn a_door_s_lift_round_trips() {
        let door = |id, lift: f32| FilePlacement { id, thing: FileThing::Scenery { zone: "m09_b".into(), kind: 0xe509_629f, archetype: 0xe509_629f,
                                                                                    light: LightUse::Level, door: default(), lift },
                                                   at: Vec3::new(1.0, -1.05 + lift, 2.0), yaw: 0.5, air: false, sunk: 0.0 };
        let map = MapFile { version: VERSION, level: "flat".into(), placed: vec![door(1, 4.2), door(2, -0.89), door(3, 0.0)], ..default() };
        let text = map.to_json();
        assert_eq!(text.matches("\"lift\"").count(), 2, "{text}");
        let (back, problems) = MapFile::from_json(&text).expect("read back");
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(back, map);
        assert_eq!(back.to_json(), text);
        let entry = |extra: &str| {
            format!(r#"{{ "format": "bf_play map", "level": "flat", "placed": [
                {{ "id": 1, "kind": "scenery", "level": "m09_b", "type": "h_e509629f", "archetype": "h_e509629f", "at": [1, 2, 3]{extra} }} ] }}"#)
        };
        let (old, problems) = MapFile::from_json(&entry("")).expect("read");
        assert!(problems.is_empty() && old.placed[0].at == Vec3::new(1.0, 2.0, 3.0), "{problems:?}");
        assert!(matches!(old.placed[0].thing, FileThing::Scenery { lift, .. } if lift == 0.0), "{:?}", old.placed);
        for bad in [r#", "lift": 20000"#, r#", "lift": "high""#] {
            let (m, problems) = MapFile::from_json(&entry(bad)).expect("read");
            assert!(m.placed.is_empty() && problems.len() == 1 && problems[0].contains("lift"), "{bad}: {problems:?}");
            assert_eq!(m.kept.placed.len(), 1);
        }
    }

    /// What a reader doesn't know is passed over without a problem, and kept: a member, a section (a
    /// member of an entry it reads isn't kept).
    #[test]
    fn what_it_doesnt_know_is_passed_over() {
        let text = r#"{ "format": "bf_play map", "version": 1, "level": "sdm_e34", "scripts": [ { "at": [1, 2, 3] } ], "author": "me",
                         "placed": [ { "id": 1, "kind": "npc", "number": 1, "type": "h_00000001", "team": 1, "at": [0, 0, 0], "mood": "grumpy" } ] }"#;
        let (map, problems) = MapFile::from_json(text).expect("read");
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(map.level, "sdm_e34");
        assert_eq!(map.placed.len(), 1);
        assert!(matches!(map.placed[0].thing, FileThing::Npc { number: 1, fight: true, follow: false, frozen: false, .. }));
        assert_eq!(map.kept.members.iter().map(|m| m.0.as_str()).collect::<Vec<_>>(), ["scripts", "author"]);
    }

    /// An entry of a kind the demo doesn't know, or one that can't be read, is skipped, reported and
    /// kept; the rest is read.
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
        assert_eq!(map.kept.placed.len(), 5);
    }

    /// A text that isn't a map file is refused, saying why: not JSON (with the place), another format, no
    /// level; and a later version (#188's review: what it means may have changed), or one that isn't a
    /// whole number.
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
        let e = MapFile::from_json("{ \"format\": \"bf_play map\", \"version\": 7, \"level\": \"SDM_E34\" }").unwrap_err();
        assert!(e.contains("version 7, newer than this demo's 1"), "{e}");
        assert!(MapFile::from_json("{ \"format\": \"bf_play map\", \"version\": 99999999999, \"level\": \"flat\" }").unwrap_err().contains("newer"));
        assert!(MapFile::from_json("{ \"format\": \"bf_play map\", \"version\": \"1\", \"level\": \"flat\" }").unwrap_err().contains("whole number"));
        assert!(MapFile::from_json("{ \"format\": \"bf_play map\", \"version\": 1.5, \"level\": \"flat\" }").unwrap_err().contains("whole number"));
        let (map, problems) = MapFile::from_json("{ \"format\": \"bf_play map\", \"version\": 1, \"level\": \"SDM_E34\" }").expect("read");
        assert_eq!(map.level, "sdm_e34");
        assert!(problems.is_empty(), "{problems:?}");
    }

    /// A ground the editor couldn't have made is left out (and kept), saying why: a grid of no cells, or
    /// more than the tool's MAX_CELLS, a spacing the Spacing button hasn't (#188's review), heights that
    /// don't fill it, a texture painted twice; the rest of the file is still read.
    #[test]
    fn a_bad_ground_is_left_out() {
        let mut map = sample();
        let good = map.to_json();
        for (from, to, says) in [("\"cells\": 4", "\"cells\": 0", "0 cells"), ("\"cells\": 4", "\"cells\": 257", "257 cells"),
                                 ("\"spacing\": 1", "\"spacing\": -1", "spacing"), ("\"spacing\": 1", "\"spacing\": 0.3", "spacing of 0.3 m")] {
            let (back, problems) = MapFile::from_json(&good.replacen(from, to, 1)).expect("read");
            assert!(back.ground.is_none());
            assert!(back.kept.ground.is_some());
            assert!(problems.len() == 1 && problems[0].contains(says), "{to}: {problems:?}");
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

    /// #692: a ground's holes are written as runs along x and read back to the bit; a ground with none
    /// is written as before (no member) and a file with none read with none; a run off the grid, or
    /// not three whole numbers, leaves the ground out (kept); a pool over a hole is left out (kept),
    /// saying a pool needs a bottom.
    #[test]
    fn a_grounds_holes_round_trip() {
        assert!(!sample().to_json().contains("\"holes\""));
        let mut map = sample();
        // (cells (0, 0), (2, 0) and (3, 0) cut out, the row the sample's round pool keeps off)
        for k in [0, 2, 3] {
            map.ground.as_mut().unwrap().holes[k] = true;
        }
        let text = map.to_json();
        assert!(text.contains("\"holes\": [\n      [0, 0, 1],\n      [2, 0, 2]\n    ]"), "{text}");
        let (back, problems) = MapFile::from_json(&text).expect("read back");
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(back, map);
        assert_eq!(back.to_json(), text);
        for (from, to) in [("[2, 0, 2]", "[2, 0, 3]"), ("[2, 0, 2]", "[2, 4, 1]"), ("[2, 0, 2]", "[2, 0, 0]"), ("[2, 0, 2]", "[2, 0]"), ("[2, 0, 2]", "[2, -1, 1]")] {
            let (back, problems) = MapFile::from_json(&text.replace(from, to)).expect("read");
            assert!(back.ground.is_none() && back.kept.ground.is_some(), "{to}");
            assert!(problems.len() == 1 && problems[0].contains("hole run 2"), "{to}: {problems:?}");
        }
        // (a pool over cell (3, 0): left out, the rest read)
        let mut over = map.clone();
        over.pools.push(Pool { lo: Vec2::new(1.2, -1.8), hi: Vec2::new(1.8, -1.2), round: false, ..map.pools[0].clone() });
        let (back, problems) = MapFile::from_json(&over.to_json()).expect("read");
        assert_eq!(back.pools, map.pools);
        assert!(problems.len() == 1 && problems[0].contains("pool 2") && problems[0].contains("needs a bottom"), "{problems:?}");
        assert_eq!(back.kept.pools.len(), 1);
    }

    /// Each pool is named by its own place in the file's list (#188's review: the third was called
    /// "pool 3: pool 1 is ...").
    #[test]
    fn pools_are_named_by_their_place() {
        let mut map = sample();
        let mut bad = map.pools[0].clone();
        bad.hi = bad.lo - Vec2::ONE;
        map.pools = vec![map.pools[0].clone(), map.pools[0].clone(), bad];
        let (back, problems) = MapFile::from_json(&map.to_json()).expect("read");
        assert_eq!(back.pools.len(), 2);
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].starts_with("pool 3: it's -1.00 x -1.00 m"), "{problems:?}");
        assert_eq!(back.kept.pools.len(), 1);
    }

    /// Numbers past MAX_ID are refused, saying so, and kept (#188's review: the tester's file, whose
    /// thing numbered u32::MAX loaded, and the next thing placed overflowed the count); MAX_ID itself is
    /// a number, 0 isn't, nor is one too big for 32 bits.
    #[test]
    fn numbers_past_the_cap_are_refused() {
        let text = r#"{"format": "bf_play map", "version": 1, "name": "max ids", "level": "flat", "camera": {"at": [0, 8, 16], "yaw": 0, "pitch": -0.5}, "placed": [{"id": 4294967295, "kind": "object", "object": "breakable", "type": "h_09a6856d", "at": [0, -1.05, 4], "yaw": 0}, {"id": 4294967294, "kind": "npc", "number": 4294967295, "type": "h_023e2095", "team": 1, "fight": false, "at": [3, -1.05, 4], "yaw": 0}]}"#;
        let (map, problems) = MapFile::from_json(text).expect("read");
        assert!(map.placed.is_empty());
        assert_eq!(problems.len(), 2, "{problems:?}");
        assert!(problems[0].contains("4294967295 is over 1000000"), "{problems:?}");
        assert!(problems[1].contains("4294967294 is over 1000000"), "{problems:?}");
        assert_eq!(map.kept.placed.len(), 2);
        let one = |id: &str, number: &str| {
            format!(r#"{{"format": "bf_play map", "level": "flat", "placed": [{{"id": {id}, "kind": "npc", "number": {number}, "type": "h_00000001", "team": 1, "at": [0, 0, 0]}}]}}"#)
        };
        let (map, problems) = MapFile::from_json(&one("1000000", "1000000")).expect("read");
        assert!(problems.is_empty() && map.placed[0].id == MAX_ID, "{problems:?}");
        let (map, problems) = MapFile::from_json(&one("7", "4294967295")).expect("read");
        assert!(map.placed.is_empty() && problems[0].contains("NPC number 4294967295 is over"), "{problems:?}");
        assert!(MapFile::from_json(&one("99999999999", "1")).expect("read").1[0].contains("99999999999 is over"));
        assert!(MapFile::from_json(&one("0", "1")).expect("read").1[0].contains("is 0"));
    }

    /// Nothing new is numbered past MAX_ID (#188's review: a file's thing numbered MAX_ID loaded, and the
    /// things placed after it were numbered past it, saved, and skipped as over it on the next load): the
    /// counts give MAX_ID, then none, and the tool places nothing, saying so (play_editor.rs `no_number`).
    /// A load's thing whose number (or NPC number) a thing on the map has, with no other left, isn't made
    /// but kept, saying so; the rest are made under their own.
    #[test]
    fn nothing_is_numbered_past_the_cap() {
        let (mut placements, mut tools) = (Placements::default(), Tools::default());
        placements.reserve_up_to(MAX_ID - 1);
        tools.reserve_npcs_up_to(MAX_ID - 1);
        assert!(!tools.npcs_full());
        assert_eq!((placements.reserve(), tools.reserve_npc()), (Some(MAX_ID), Some(MAX_ID)));
        assert!(tools.npcs_full());
        assert_eq!((placements.reserve(), tools.reserve_npc()), (None, None));
        assert!(super::super::editor::no_number("place", "Medkit").contains("1000000"));
        // the tester's case: a file's thing numbered MAX_ID, and an NPC numbered MAX_ID
        let text = r#"{ "format": "bf_play map", "level": "flat", "placed": [
            { "id": 1000000, "kind": "object", "object": "breakable", "type": "h_09a6856d", "at": [0, -1.05, 4] },
            { "id": 2, "kind": "npc", "number": 1000000, "type": "h_00000001", "team": 1, "at": [1, -1.05, 4] },
            { "id": 4, "kind": "npc", "number": 1, "type": "h_00000001", "team": 1, "at": [2, -1.05, 4] },
            { "id": 5, "kind": "object", "object": "breakable", "type": "h_09a6856d", "at": [3, -1.05, 4] } ] }"#;
        let (mut map, problems) = MapFile::from_json(text).expect("read");
        assert!(problems.is_empty() && map.placed.len() == 4, "{problems:?}");
        // the map before the load: a medkit (thing 2) and an NPC (thing 3, NPC 1) placed by hooks
        let (mut placements, mut tools) = (Placements::default(), Tools::default());
        placements.add_as(2, Thing::Object { label: "Medkit".into(), kind: Kind::Pickup(0xf512_3ace), team: None, light: LightUse::Level }, Vec3::ZERO, 0.0, false, None);
        tools.reserve_npcs_up_to(1);
        let npc = Thing::Npc { id: 1, kind: 1, team: 1, fight: false, follow: false, frozen: false, placement: None, weapon: None };
        placements.add_as(3, npc, Vec3::ONE, 0.0, false, None);
        let problems = keep_numbers(&mut map, &mut placements, &mut tools);
        assert_eq!(map.placed.iter().map(|e| e.id).collect::<Vec<_>>(), vec![MAX_ID, 5]);
        assert_eq!(problems.len(), 2, "{problems:?}");
        assert!(problems[0].starts_with("placed thing 2: a thing on the map has its number, and no other is left"), "{problems:?}");
        assert!(problems[1].starts_with("placed thing 4: an NPC on the map has its NPC number 1, and no other is left"), "{problems:?}");
        let raw = |k: usize, key: &str| map.kept.placed[k].get(key).and_then(Value::as_u32);
        assert_eq!((raw(0, "id"), raw(0, "number"), raw(1, "id"), raw(1, "number")), (Some(2), Some(MAX_ID), Some(4), Some(1)));
        // (and nothing placed next is numbered past it)
        assert_eq!((placements.reserve(), tools.reserve_npc()), (None, None));
    }

    /// A load keeps its file's numbers for its things (an NPC's too) and gives those a thing on the map
    /// has already new ones after the highest, its kept entries' too; the rest keep theirs (#188's
    /// review: a medkit and an NPC placed by hooks at 0 s took numbers 1 and 2 and NPC 1, and the file's
    /// things were listed in their places).
    #[test]
    fn taken_numbers_are_given_new_ones() {
        let text = r#"{ "format": "bf_play map", "level": "flat", "placed": [
            { "id": 1, "kind": "object", "object": "breakable", "type": "h_09a6856d", "at": [0, -1.05, 4] },
            { "id": 2, "kind": "npc", "number": 1, "type": "h_00000001", "team": 1, "at": [1, -1.05, 4] },
            { "id": 3, "kind": "npc", "number": 2, "type": "h_00000001", "team": 1, "at": [2, -1.05, 4] },
            { "id": 4, "kind": "lamp", "at": [3, -1.05, 4] },
            { "id": 5, "kind": "npc", "number": 1, "type": "h_0000000g", "team": 1, "at": [4, -1.05, 4] } ] }"#;
        let (mut map, problems) = MapFile::from_json(text).expect("read");
        assert_eq!((map.placed.len(), map.kept.placed.len(), problems.len()), (3, 2, 2), "{problems:?}");
        // the map before the load: a medkit (1) and an NPC (2, NPC 1) placed by hooks
        let mut placements = Placements::default();
        let mut tools = Tools::default();
        placements.add_as(1, Thing::Object { label: "Medkit".into(), kind: Kind::Pickup(0xf512_3ace), team: None, light: LightUse::Level }, Vec3::ZERO, 0.0, false, None);
        tools.reserve_npcs_up_to(1);
        let npc = Thing::Npc { id: 1, kind: 1, team: 1, fight: false, follow: false, frozen: false, placement: None, weapon: None };
        placements.add_as(2, npc, Vec3::ONE, 0.0, false, None);
        assert!(keep_numbers(&mut map, &mut placements, &mut tools).is_empty());
        assert_eq!(map.placed.iter().map(|e| e.id).collect::<Vec<_>>(), vec![6, 7, 3]);
        assert!(matches!(map.placed[1].thing, FileThing::Npc { number: 3, .. }));
        assert!(matches!(map.placed[2].thing, FileThing::Npc { number: 2, .. }));
        let raw = |k: usize, key: &str| map.kept.placed[k].get(key).and_then(Value::as_u32);
        assert_eq!((raw(0, "id"), raw(1, "id"), raw(1, "number")), (Some(4), Some(5), Some(4)));
        // (and what's placed next comes after all of them)
        assert_eq!((placements.reserve(), tools.reserve_npc()), (Some(8), Some(5)));
    }

    /// Places past MAX_REACH are brought to its edge, saying so; a pool past it is left out (#188's
    /// review: places of 3e38 m were loaded).
    #[test]
    fn far_places_are_brought_in() {
        let text = r#"{ "format": "bf_play map", "level": "flat", "camera": { "at": [0, 1e30, 0], "yaw": 0, "pitch": 0 },
            "placed": [ { "id": 1, "kind": "object", "object": "breakable", "type": "h_09a6856d", "at": [3e+38, -1.05, 4], "yaw": 3e+38 },
                        { "id": 2, "kind": "object", "object": "breakable", "type": "h_09a6856d", "at": [-9999, -1.05, 4] } ],
            "level_objects": [ { "index": 1, "type": "h_00000001", "name": "h_00000002", "at": [0, -2e4, 0], "rotation": [0, 0, 0, 1] } ],
            "pools": [ { "level": "sdm_e13", "liquid": "h_00000001", "lo": [20000, 0], "hi": [20002, 2], "surface": -1.05, "depth": 1 } ] }"#;
        let (map, problems) = MapFile::from_json(text).expect("read");
        assert_eq!(map.camera.unwrap().at, Vec3::new(0.0, MAX_REACH, 0.0));
        assert_eq!(map.placed[0].at, Vec3::new(MAX_REACH, -1.05, 4.0));
        assert_eq!(map.placed[1].at, Vec3::new(-9999.0, -1.05, 4.0));
        assert_eq!(map.level_objects[0].pose.unwrap().0, Vec3::new(0.0, -MAX_REACH, 0.0));
        assert!(map.pools.is_empty());
        assert_eq!(problems.len(), 4, "{problems:?}");
        assert!(problems.iter().all(|p| p.contains("past 10000 m")), "{problems:?}");
    }

    /// A list longer than its cap is read to the cap; the rest is skipped in one problem and kept
    /// (#188's review).
    #[test]
    fn long_lists_are_cut() {
        let entry = |i: usize| format!(r#"{{ "id": {}, "kind": "object", "object": "pickup", "type": "h_00000001", "at": [0, 0, 0] }}"#, i + 1);
        let placed: Vec<String> = (0..MAX_PLACED + 3).map(entry).collect();
        let text = format!(r#"{{ "format": "bf_play map", "level": "flat", "placed": [{}] }}"#, placed.join(", "));
        let (map, problems) = MapFile::from_json(&text).expect("read");
        assert_eq!(map.placed.len(), MAX_PLACED);
        assert_eq!(map.kept.placed.len(), 3);
        assert_eq!(problems, vec![format!("3 placed things past the first {MAX_PLACED} (skipped)")]);
    }

    /// What this demo doesn't load is written back by a save as it was (#188's review): a member it
    /// doesn't know (a later ticket's scripts), an entry of a kind it doesn't know, a level object it
    /// can't read, a ground it can't take; read again, the same is kept and said. A map with a ground of
    /// its own writes its own.
    #[test]
    fn what_isnt_loaded_is_kept() {
        let text = r#"{ "format": "bf_play map", "version": 1, "name": "kept", "level": "flat",
            "scripts": [ { "at": [1, 2, 3], "colour": [1.0, 0.5, 0.25] } ],
            "placed": [ { "id": 1, "kind": "npc", "number": 1, "type": "h_00000001", "team": 1, "at": [0, 0, 0] },
                        { "id": 30, "kind": "lamp", "at": [1, 2, 3], "glow": 0.30000001 } ],
            "level_objects": [ { "index": 4, "type": "h_00000001", "name": "h_00000002", "at": [0, 0, 0], "rotation": [0, 0, 0, 2] } ],
            "ground": { "origin": [-2, -2], "spacing": 0.3, "cells": 4, "heights": [] },
            "pools": [],
            "author": "me" }"#;
        let (map, problems) = MapFile::from_json(text).expect("read");
        assert_eq!(problems.len(), 3, "{problems:?}");
        assert_eq!(map.placed.len(), 1);
        assert_eq!(map.kept.members.iter().map(|m| m.0.as_str()).collect::<Vec<_>>(), ["scripts", "author"]);
        assert_eq!((map.kept.placed.len(), map.kept.level_objects.len(), map.kept.ground.is_some()), (1, 1, true));
        let again = map.to_json();
        for part in ["\"glow\": 0.30000001", "\"colour\": [1.0, 0.5, 0.25]", "\"spacing\": 0.3", "\"rotation\": [0, 0, 0, 2]", "\"author\": \"me\""] {
            assert!(again.contains(part), "{part}: {again}");
        }
        let (back, problems_again) = MapFile::from_json(&again).expect("read back");
        assert_eq!(back.kept, map.kept);
        assert_eq!(problems_again, problems);
        let mut own = back.clone();
        own.ground = sample().ground;
        assert_eq!(MapFile::from_json(&own.to_json()).expect("read").1.len(), 2);
    }

    /// The lights (#189): a light the tool could have made is read into the placed things, numbered as
    /// they are (one whose number a placed thing has after the file's highest: #189's review,
    /// `a_light_whose_number_is_taken_is_numbered_anew`); one it couldn't (a colour past 1, a range or an
    /// intensity past the tool's, no colour) and those past MAX_LIGHTS are skipped, reported by their
    /// numbers and kept, and a save writes them back in the lights' own list; a load keeps their numbers
    /// too.
    #[test]
    fn lights_are_read_checked_and_kept() {
        let light = |id: u32, colour: &str, intensity: &str, range: &str, extra: &str| {
            format!(r#"{{ "id": {id}, "colour": {colour}, "intensity": {intensity}, "range": {range}, "at": [{id}, 2, 0]{extra} }}"#)
        };
        let lights = [light(2, "[1, 0.5, 0.25]", "1", "10", ""), light(3, "[1.5, 0, 0]", "1", "10", ""), light(4, "[1, 1, 1]", "1", "500", ""),
                      light(1, "[1, 1, 1]", "1", "10", ""), r#"{ "id": 5, "range": 10, "at": [0, 0, 0] }"#.to_string(),
                      light(6, "[1, 1, 1]", "9", "10", ""), light(7, "[0, 0.25, 1]", "1", "10", r#", "air": false, "yaw": 1.5"#)];
        let text = format!(r#"{{ "format": "bf_play map", "level": "flat", "placed": [
            {{ "id": 1, "kind": "object", "object": "breakable", "type": "h_09a6856d", "at": [0, -1.05, 4] }} ], "lights": [{}] }}"#, lights.join(", "));
        let (map, problems) = MapFile::from_json(&text).expect("read");
        // (light 1, a number the crate has, made as 8: after the file's highest, 7)
        assert_eq!(map.placed.iter().map(|p| p.id).collect::<Vec<_>>(), vec![1, 2, 8, 7]);
        assert_eq!(map.placed[1].thing, FileThing::Light(Lamp { colour: [1.0, 0.5, 0.25], intensity: 1.0, range: 10.0 }));
        assert!(map.placed[1].air && !map.placed[3].air && map.placed[3].yaw == 1.5);
        assert_eq!(problems.len(), 5, "{problems:?}");
        for (p, says) in problems.iter().zip(["light 3: its colour", "light 4: its range 500", "light 1: its number is used twice", "light 5: no colour",
                                              "light 6: its intensity 9"]) {
            assert!(p.starts_with(says) && p.ends_with(if says.contains("twice") { "(numbered 8)" } else { "(skipped)" }), "{says}: {problems:?}");
        }
        assert_eq!((map.kept.lights.len(), map.kept.placed.len()), (4, 0));
        assert_eq!(summary(&map), "4 placed, 3 of them lights");
        // (written back in the lights' list, after the map's own; read again, the same, light 8 under its
        // new number with nothing to say)
        let again = map.to_json();
        assert!(again.contains(r#""range": 500"#) && again.contains(r#""intensity": 9"#), "{again}");
        let (back, problems_again) = MapFile::from_json(&again).expect("read back");
        assert_eq!((back.placed, back.kept), (map.placed.clone(), map.kept.clone()));
        assert_eq!(problems_again, problems.iter().filter(|p| !p.contains("twice")).cloned().collect::<Vec<_>>());
        // (a load keeps the kept lights' numbers: what's placed next comes after them)
        let (mut placements, mut tools) = (Placements::default(), Tools::default());
        let mut loading = map.clone();
        assert!(keep_numbers(&mut loading, &mut placements, &mut tools).is_empty());
        assert_eq!(placements.reserve(), Some(9));
        // (past the cap: the rest skipped in one problem and kept)
        let most = super::super::editor_lights::MAX_LIGHTS;
        let many: Vec<String> = (1..=most as u32 + 2).map(|i| light(i, "[1, 1, 1]", "1", "10", "")).collect();
        let (map, problems) = MapFile::from_json(&format!(r#"{{ "format": "bf_play map", "level": "flat", "lights": [{}] }}"#, many.join(", "))).expect("read");
        assert_eq!((map.placed.len(), map.kept.lights.len()), (most, 2));
        assert_eq!(problems, vec![format!("2 lights past the first {most} (skipped)")]);
        // (#189's second review: one past the cap whose number a placed thing has is kept under a new
        // one, so a save doesn't drop it, `gather`; the next thing placed comes after it)
        let crate_ = r#"{ "id": 129, "kind": "object", "object": "breakable", "type": "h_09a6856d", "at": [0, -1.05, 4] }"#;
        let (map, problems) = MapFile::from_json(&format!(r#"{{ "format": "bf_play map", "level": "flat", "placed": [{crate_}], "lights": [{}] }}"#,
                                                          many.join(", "))).expect("read");
        assert_eq!(problems, vec![format!("light 129: its number is used twice (numbered {})", most + 3), format!("2 lights past the first {most} (skipped)")]);
        let kept: Vec<u32> = map.kept.lights.iter().filter_map(|v| v.get("id").and_then(Value::as_u32)).collect();
        assert_eq!(kept, vec![most as u32 + 3, most as u32 + 2]);
        let (mut placements, mut tools) = (Placements::default(), Tools::default());
        assert!(keep_numbers(&mut map.clone(), &mut placements, &mut tools).is_empty());
        assert_eq!(placements.reserve(), Some(most as u32 + 4));
        let (back, again) = MapFile::from_json(&map.to_json()).expect("read back");
        assert_eq!((back.kept, again), (map.kept.clone(), vec![format!("2 lights past the first {most} (skipped)")]));
    }

    /// A light whose number another entry of the file has (#189's review: a demo from before #189 keeps
    /// the lights as a member it doesn't know and can give a thing it places one of their numbers) is
    /// made under the next number after the file's highest, a kept entry's too, and saved under it, where
    /// skipped and kept it went at the next save (`gather`: the map's thing has its number); one that
    /// isn't read is kept under its new number; with no number left (a thing numbered MAX_ID) it's
    /// skipped and kept as it is.
    #[test]
    fn a_light_whose_number_is_taken_is_numbered_anew() {
        let thing = |id: u32| format!(r#"{{ "id": {id}, "kind": "object", "object": "breakable", "type": "h_09a6856d", "at": [0, -1.05, 4] }}"#);
        let light = |id: u32, colour: &str| format!(r#"{{ "id": {id}, "colour": {colour}, "range": 10, "at": [{id}, 2, 0] }}"#);
        let file = |placed: &[String], lights: &[String]| {
            format!(r#"{{ "format": "bf_play map", "level": "flat", "placed": [{}], "lights": [{}] }}"#, placed.join(", "), lights.join(", "))
        };
        let ids = |map: &MapFile| map.placed.iter().map(|p| (p.id, matches!(p.thing, FileThing::Light(_)))).collect::<Vec<_>>();
        let kept_ids = |map: &MapFile| map.kept.lights.iter().filter_map(|v| v.get("id").and_then(Value::as_u32)).collect::<Vec<_>>();
        // a placed thing and a light both numbered 2: the light made as 3, saved as 3, read back as it is
        let (map, problems) = MapFile::from_json(&file(&[thing(2)], &[light(2, "[1, 0.5, 0.25]")])).expect("read");
        assert_eq!(problems, ["light 2: its number is used twice (numbered 3)"]);
        assert_eq!(ids(&map), [(2, false), (3, true)]);
        let saved = map.to_json();
        let top = json::parse(&saved).expect("JSON");
        let saved_ids = top.get("lights").and_then(Value::items).map(|l| l.iter().filter_map(|v| v.get("id").and_then(Value::as_u32)).collect::<Vec<_>>());
        assert_eq!(saved_ids, Some(vec![3]), "{saved}");
        let (back, again) = MapFile::from_json(&saved).expect("read back");
        assert!(again.is_empty(), "{again:?}");
        assert_eq!(back.placed, map.placed);
        let (mut placements, mut tools) = (Placements::default(), Tools::default());
        assert!(keep_numbers(&mut back.clone(), &mut placements, &mut tools).is_empty());
        assert_eq!(placements.reserve(), Some(4));
        // after the file's highest (a kept light's 9, its colour past 1), one by one: a second light 2 too;
        // a light that isn't read whose number a placed thing has is kept under its new number
        let (map, problems) = MapFile::from_json(&file(&[thing(2), thing(5)], &[light(9, "[2, 0, 0]"), light(2, "[1, 1, 1]"), light(2, "[0, 0, 1]"),
                                                                                  light(5, "[3, 0, 0]")])).expect("read");
        assert_eq!(ids(&map), [(2, false), (5, false), (10, true), (11, true)]);
        assert_eq!(kept_ids(&map), [9, 12]);
        assert_eq!(problems.len(), 5, "{problems:?}");
        for (p, says) in problems.iter().zip(["light 9: its colour", "light 2: its number is used twice (numbered 10)",
                                              "light 2: its number is used twice (numbered 11)", "light 5: its number is used twice (numbered 12)",
                                              "light 12: its colour"]) {
            assert!(p.starts_with(says), "{says}: {problems:?}");
        }
        let (back, again) = MapFile::from_json(&map.to_json()).expect("read back");
        assert_eq!((ids(&back), kept_ids(&back), again.len()), (ids(&map), vec![9, 12], 2));
        // no number left: skipped and kept as it is
        let (map, problems) = MapFile::from_json(&file(&[thing(MAX_ID)], &[light(MAX_ID, "[1, 1, 1]")])).expect("read");
        assert_eq!(problems, [format!("light {MAX_ID}: its number is used twice, and no other is left (skipped)")]);
        assert_eq!((ids(&map), kept_ids(&map)), (vec![(MAX_ID, false)], vec![MAX_ID]));
    }

    /// #1016: a ship with rooms is written by its source and its name in words, no type with it, and read back the same, whatever its name's case is.
    /// The version stays 1: one before it passes the entry over and keeps it (`unknown_kinds_are_reported_and_skipped`).
    #[test]
    fn a_ship_round_trips_by_its_name() {
        let placed = |id, model| FilePlacement { id, thing: FileThing::Ship(model), at: Vec3::new(1.0 / 3.0, -1.05, -200.0), yaw: 0.6, air: false, sunk: 0.0 };
        let map = MapFile { version: VERSION, level: "flat".into(), placed: vec![placed(1, Model::Atlas), placed(2, Model::Phoenix), placed(3, Model::Phoenix)], ..default() };
        let text = map.to_json();
        for (part, times) in [("\"kind\": \"model\"", 3), ("\"source\": \"reloaded\"", 3), ("\"name\": \"atlas\"", 1), ("\"name\": \"phoenix\"", 2), ("h_", 0)] {
            assert_eq!(text.matches(part).count(), times, "{part} in {text}");
        }
        for text in [&text, &text.replace("\"phoenix\"", "\"Phoenix\"").replace("\"reloaded\"", "\"Reloaded\"")] {
            let (back, problems) = MapFile::from_json(text).expect("read back");
            assert!(problems.is_empty(), "{problems:?}");
            assert_eq!(back, map);
        }
        assert_eq!((ObjectKind::of(Kind::Ship(Model::Atlas), None), VERSION), (None, 1));
    }

    /// A model that this version doesn't have (a later one's), and one of a source it doesn't know, are skipped, said by their names, and kept as they
    /// were; so is one without a name.
    #[test]
    fn a_ship_it_hasnt_is_reported_and_kept() {
        let text = r#"{ "format": "bf_play map", "level": "flat", "placed": [
            { "id": 1, "kind": "model", "source": "elsewhere", "name": "atlas", "at": [0, 0, 0] },
            { "id": 2, "kind": "model", "source": "reloaded", "name": "space_whale", "at": [0, 0, 0], "yaw": 1 },
            { "id": 3, "kind": "model", "source": "reloaded", "at": [0, 0, 0] },
            { "id": 4, "kind": "model", "source": "reloaded", "name": "atlas", "at": [1, 2, 3] } ] }"#;
        let (map, problems) = MapFile::from_json(text).expect("read");
        assert_eq!(map.placed.iter().map(|p| (p.id, p.thing.clone())).collect::<Vec<_>>(), [(4, FileThing::Ship(Model::Atlas))]);
        assert_eq!(problems.len(), 3, "{problems:?}");
        for (said, what) in problems.iter().zip(["a source this version doesn't know (\"elsewhere\")", "doesn't have (\"reloaded:space_whale\")", "name"]) {
            assert!(said.contains(what), "{said}");
        }
        let again = map.to_json();
        assert!(again.contains("space_whale") && again.contains("elsewhere"), "{again}");
        assert_eq!((map.kept.placed.len(), MapFile::from_json(&again).expect("read").0.kept.placed), (3, map.kept.placed));
    }

    /// A name is kept without control characters, MAX_NAME characters at most (#188's review: one with
    /// a line break showed on the status bar without its closing quote); a file with no name is named
    /// by its file.
    #[test]
    fn names_are_cleaned() {
        assert_eq!(clean_name("line one\nline two\t \u{2603}"), "line one line two  \u{2603}");
        assert_eq!(clean_name("  \u{7}  "), "");
        assert_eq!(clean_name(&"y".repeat(MAX_NAME + 50)).chars().count(), MAX_NAME);
        let text = "{ \"format\": \"bf_play map\", \"name\": \"one\\ntwo\\r\\n\", \"level\": \"flat\" }";
        assert_eq!(MapFile::from_json(text).expect("read").0.name, "one two");
        assert_eq!(peek(text), Some((Some("one two".into()), "flat".into())));
        let dir = Scratch::new("names");
        let path = dir.join("my map.json");
        std::fs::write(&path, "{ \"format\": \"bf_play map\", \"level\": \"flat\" }").expect("written");
        assert_eq!(read_file(&path).expect("read").0.name, "my map");
    }

    /// The maps' folder (#188's review): BF_MAPS_DIR in any run; else the player's, but not in a run
    /// that leaves their folders alone (play_settings.rs `private_run`), BF_SETTINGS=none among them,
    /// as an agent's input check sets it; none where the system names no settings folder.
    #[test]
    fn the_folder_rule() {
        let user = "C:/Users/player/AppData/Roaming/BruteForceReloaded";
        let env = |vars: &[(&str, &str)]| Env::of(vars, Some(user));
        assert_eq!(folder_of(None, &env(&[("BF_MAP", "flat")])), Some(Path::new(user).join("maps")));
        for private in [("BF_SETTINGS", "none"), ("bf_settings", "C:/tests/settings.toml"), ("BF_EDITOR_SAVE", "1"), ("BF_CAPTURE", "c:/caps"),
                        ("BF_TEST_MAP_FILE", "c:/a.json")] {
            assert_eq!(folder_of(None, &env(&[private])), None, "{private:?}");
        }
        assert_eq!(folder_of(Some("D:/maps".into()), &env(&[("BF_SETTINGS", "none")])), Some(PathBuf::from("D:/maps")));
        assert_eq!(folder_of(Some("".into()), &env(&[("BF_SETTINGS", "none")])), None);
        assert_eq!(folder_of(None, &Env::of(&[], None)), None);
    }

    /// The folder's listing reads each file's start and passes over what isn't a map file, whatever it
    /// holds (#188's review: a name with an escape of a character that isn't ASCII, `"\é"`, panicked in
    /// json.rs, and the listing runs at every map's start): a map whose name can't be read is listed by
    /// its file.
    #[test]
    fn the_listing_takes_any_file() {
        let dir = Scratch::new("listing");
        std::fs::write(dir.join("broken.json"), "{ \"format\": \"bf_play map\", \"name\": \"\\é\", \"level\": \"flat\" }").expect("written");
        std::fs::write(dir.join("good.json"), sample().to_json()).expect("written");
        std::fs::write(dir.join("bytes.json"), [0xff, 0xfe, b'{', 0xc3]).expect("written");
        let mut seed = 7u64;
        let mut next = move || {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            (seed >> 33) as u8
        };
        for k in 0..50 {
            let mut text = b"{ \"format\": \"bf_play map\", \"level\": \"flat\", \"name\": \"".to_vec();
            text.extend((0..300).map(|_| next()));
            std::fs::write(dir.join(format!("random {k}.json")), text).expect("written");
        }
        let saved = list(Some(dir.as_path()));
        let names: Vec<&str> = saved.iter().map(|m| m.name.as_str()).collect();
        assert!(names.contains(&"broken") && names.contains(&"My \"first\" map"), "{names:?}");
        assert_eq!(string_member("{ \"name\": \"\\é\" }", "name"), None);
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
        assert_eq!(file_name(&"x".repeat(100)).len(), MAX_STEM + 5);
        assert_eq!(file_name("café"), "caf_.json");
    }

    /// What a save finds in its file (#188's review, the product owner's call: it asks before replacing
    /// another map or another file): nothing there, or the map's own file (the one it was loaded from or
    /// last saved to, by its canonical path), is free, whatever name the save takes; any other map file is
    /// another map, one of the same name too (a fresh map saved as "castle" over yesterday's; a copy
    /// loaded and saved over its original), as are those of the names that make one file name (`café` and
    /// `caf?`; `/`, `\` and `_`; `.` and `_`; names alike in their first MAX_STEM characters; `Mine` and
    /// `mine`, one file on Windows); a map file of no name is its stem's as the folder has it; a file that
    /// isn't a map file is another file. The question names what it would replace, a long name cut.
    #[test]
    fn saves_ask_before_replacing() {
        let dir = Scratch::new("save_targets");
        // (a map saved: its file written, and its canonical path, the map's own file from then on)
        let save = |name: &str| -> PathBuf {
            let mut map = sample();
            map.name = clean_name(name);
            let path = target(&dir, name, None).0;
            std::fs::write(&path, map.to_json()).expect("written");
            std::fs::canonicalize(&path).expect("there")
        };
        let there = |name: &str, own: Option<&PathBuf>| target(&dir, name, own.map(PathBuf::as_path)).1;
        let map = |name: &str| There::Map(name.into());
        assert_eq!(there("castle", None), There::Free);
        let castle = save("castle");
        assert_eq!([there("castle", Some(&castle)), there("castle", None)], [There::Free, map("castle")]);
        std::fs::copy(&castle, dir.join("castle - Copy.json")).expect("copied");
        let copy = std::fs::canonicalize(dir.join("castle - Copy.json")).expect("there");
        assert_eq!(there("castle", Some(&copy)), map("castle"));
        let cafe = save("café");
        assert_eq!(target(&dir, "café", None).0, dir.join("caf_.json"));
        assert_eq!([there("caf?", None), there("caf?", Some(&cafe)), there("caf?", Some(&castle))], [map("café"), There::Free, map("café")]);
        save("a/b");
        assert_eq!([there("a\\b", None), there("a_b", None)], [map("a/b"), map("a/b")]);
        save(".");
        assert_eq!(there("_", None), map("."));
        let long = "x".repeat(MAX_STEM);
        let (one, two) = (format!("{long} one"), format!("{long} two"));
        let first = save(&one);
        assert_eq!([there(&two, None), there(&two, Some(&first))], [map(&one), There::Free]);
        // (one file on a system whose names are any case, Windows's; two elsewhere)
        let mine = save("Mine");
        let any_case = dir.join("mine.json").exists();
        assert_eq!([there("mine", None), there("mine", Some(&mine))], [if any_case { map("Mine") } else { There::Free }, There::Free]);
        std::fs::write(dir.join("plain.json"), r#"{"format": "bf_play map", "level": "flat"}"#).expect("written");
        let plain = std::fs::canonicalize(dir.join("plain.json")).expect("there");
        assert_eq!([there("plain", None), there("plain", Some(&plain)), there("Plain", Some(&plain))], [map("plain"), There::Free, There::Free]);
        assert_eq!(there("Plain", None), if any_case { map("plain") } else { There::Free });
        std::fs::write(dir.join("notes.json"), "my notes").expect("written");
        assert_eq!(there("notes", None), There::Other);
        let ask = |name: &str| {
            let (path, there) = target(&dir, name, None);
            Replace { name: name.into(), path, there }.question()
        };
        assert_eq!(ask("castle"), "Replace the saved map \"castle\"? Y/N");
        assert_eq!(ask("caf?"), "Replace the saved map \"café\"? Y/N");
        assert_eq!(ask("notes"), "Replace notes.json (not a map file)? Y/N");
        assert_eq!(ask(&two), format!("Replace the saved map \"{}...\"? Y/N", "x".repeat(MAX_ASKED)));
    }

    /// The listing's look at the start of a file: its name and level if it's a map file, each cleaned for
    /// the level tool's row (a line break a space); a file's name on the status bar is cleaned too.
    #[test]
    fn the_listing_peeks() {
        let text = sample().to_json();
        assert_eq!(peek(&text), Some((Some("My \"first\" map".into()), "flat".into())));
        assert_eq!(peek("{ \"format\": \"bf_play map\", \"level\": \"e05\" }"), Some((None, "e05".into())));
        assert_eq!(peek("{ \"format\": \"bf_play map\", \"name\": \"a\\nb\", \"level\": \"e0\\n5\" }"), Some((Some("a b".into()), "e0 5".into())));
        assert_eq!(shown(Path::new("maps/a\nb.json")), "a b.json");
        assert_eq!(peek("{ \"format\": \"other\", \"level\": \"e05\" }"), None);
        assert_eq!(peek("{ \"level\": \"e05\" }"), None);
        assert_eq!(string_member("{ \"name\" : \"a\\\\\" }", "name"), Some("a\\".into()));
    }

    /// The listing reads the top level's members alone (#309's review: a file with no name of its own
    /// but a placed thing's was listed by that one, and the front end's rename of it changed nothing
    /// to see): a member inside a section is passed over, as is a value that isn't a string; a key
    /// written with escapes is read as JSON reads it; a file's start cut in a string reads nothing.
    #[test]
    fn the_listing_reads_the_top_level() {
        let nested = "{ \"format\": \"bf_play map\", \"placed\": [{ \"name\": \"inner\" }], \"x\": { \"name\": \"deeper\" }, \"level\": \"flat\" }";
        assert_eq!(peek(nested), Some((None, "flat".into())), "no name of its own: named by its file");
        assert_eq!(peek("{ \"x\": { \"format\": \"bf_play map\" }, \"level\": \"flat\" }"), None, "a format inside a section");
        let text = "{ \"format\": \"bf_play map\", \"placed\": [{ \"name\": \"inner\" }],\n  \"name\" : \"Cas\\\"tle\", \"level\": \"flat\" }";
        let span = top_string_span(text, "name").expect("a name");
        assert_eq!(&text[span], "\"Cas\\\"tle\"");
        assert_eq!(top_string_span("{ \"name\": null, \"level\": \"name\" }", "name"), None, "a name that isn't a string; a value \"name\" isn't a key");
        assert_eq!(top_string_span("{ \"name\": { \"name\": \"x\" } }", "name"), None, "an object isn't a string");
        let escaped = "{ \"na\\u006de\": \"x\" }";
        assert_eq!(top_string_span(escaped, "name").map(|s| &escaped[s]), Some("\"x\""));
        assert_eq!(string_member("{ \"format\": \"bf_play map\", \"name\": \"cut he", "name"), None, "cut in its string");
        assert_eq!(top_string_span("\"name\": \"x\"", "name"), None, "no object");
    }

    /// A bare floor (#309: CREATE LEVEL's empty map) is written as `"bare": true` after the level and read
    /// back; a map whose floor isn't has no such member (its text as before #309). Only the test map's
    /// floor is bare, and a value that isn't true or false is passed over, saying so.
    #[test]
    fn a_bare_floor_is_kept_in_the_file() {
        assert!(!sample().to_json().contains("\"bare\""));
        let text = MapFile { bare: true, ..sample() }.to_json();
        assert!(text.contains("\"level\": \"flat\",\n  \"bare\": true,"), "{text}");
        let (read, problems) = MapFile::from_json(&text).expect("read");
        assert!(read.bare && problems.is_empty() && read.kept.members.is_empty(), "{problems:?}");
        assert_eq!(read, MapFile { bare: true, ..MapFile::from_json(&sample().to_json()).expect("read").0 });
        let level = text.replace("\"level\": \"flat\"", "\"level\": \"e05\"");
        assert!(!MapFile::from_json(&level).expect("read").0.bare, "a level's floor isn't the test map's");
        let (odd, problems) = MapFile::from_json(&text.replace("\"bare\": true", "\"bare\": \"yes\"")).expect("read");
        assert!(!odd.bare && problems.iter().any(|p| p.contains("bare")), "{problems:?}");
    }

    /// The fog set on the map (#699) is written after the music and read back (`a_map_round_trips` has
    /// one); a map with none set (its own) has no `fog`, nor has an older file, which reads with none
    /// set; a fog the fog view couldn't have made is left out, saying so, and kept: written back while
    /// the map has none set, and not once it has one.
    #[test]
    fn the_fog_is_saved_and_an_older_file_has_none() {
        use super::super::editor_fog::Fog;
        let text = sample().to_json();
        assert!(text.contains("\"music\": \"track:sdm_e34:2\",\n  \"fog\": {"), "{text}");
        let none = MapFile { fog: None, ..sample() };
        assert!(!none.to_json().contains("\"fog\""));
        let older = r#"{ "format": "bf_play map", "version": 1, "name": "older", "level": "flat", "placed": [] }"#;
        let (read, problems) = MapFile::from_json(older).expect("read");
        assert!(read.fog.is_none() && read.kept.fog.is_none() && problems.is_empty(), "{problems:?}");
        let off = MapFile { fog: Some(Fog { on: false, colour: [0.47, 0.55, 0.66], start: 0.0, end: 2000.0 }), ..sample() };
        assert_eq!(MapFile::from_json(&off.to_json()).expect("read").0.fog, off.fog);
        let far = text.replacen("\"end\": 700", "\"end\": 9000", 1);
        assert_ne!(far, text);
        let (read, problems) = MapFile::from_json(&far).expect("read");
        assert!(read.fog.is_none() && problems.len() == 1 && problems[0].starts_with("the fog: "), "{problems:?}");
        assert!(read.kept.fog.is_some() && read.kept.members.is_empty());
        assert!(read.to_json().contains("\"end\": 9000"), "kept, written back");
        let set = MapFile { fog: Some(super::super::editor_fog::TEST_FOG), ..read };
        let again = set.to_json();
        assert!(!again.contains("9000") && again.matches("\"fog\"").count() == 1, "{again}");
    }

    /// The map's lighting (#704) is written after the fog and read back (`a_map_round_trips` has one, a
    /// member of it this demo doesn't read among it); a map with its own and nothing kept has no
    /// `lighting`; one the page couldn't have set (a brightness past 1) is left out, saying so, and kept as
    /// the fog is: written back while the map has none of its own, and not once it has one.
    #[test]
    fn the_lighting_is_saved_and_one_not_read_is_kept() {
        let text = sample().to_json();
        let at = |key: &str| text.find(&format!("\n  \"{key}\": ")).unwrap_or_else(|| panic!("no {key}: {text}"));
        assert!(at("fog") < at("lighting") && at("lighting") < at("squad"), "{text}");
        assert!(!MapFile { lighting: None, ..sample() }.to_json().contains("\"lighting\""));
        let bright = text.replacen("\"brightness\": 0.3", "\"brightness\": 1.5", 1);
        assert_ne!(bright, text);
        let (read, problems) = MapFile::from_json(&bright).expect("read");
        assert!(read.lighting.is_none() && problems.len() == 1 && problems[0].starts_with("the lighting: "), "{problems:?}");
        assert!(read.kept.lighting.is_some() && read.kept.members.is_empty());
        assert!(read.to_json().contains("\"brightness\": 1.5"), "kept, written back");
        let set = MapFile { lighting: sample().lighting, ..read };
        let again = set.to_json();
        assert!(!again.contains("\"brightness\": 1.5") && again.matches("\"lighting\"").count() == 1, "{again}");
    }

    /// The maps' state with no folder, no maps and nothing asked: what a test starts from.
    fn bare() -> MapFiles {
        MapFiles { dir: None, saved: vec![], stamp: 0, name: None, own: None, kept: Kept::default(), seen: 0, pending: None, want_load: None,
                   want_save: false, asking: None, answer: None, notice: None }
    }

    /// While a save asks, a plain Y answers yes and N no, each taken off the input (the tools never see
    /// it: Y and N open the sky and NPC tools); with no question, or with Ctrl held (Ctrl+Y redoes), the
    /// keys are left alone (#188's review).
    #[test]
    fn the_answer_keys() {
        let mut app = App::new();
        app.insert_resource(ButtonInput::<KeyCode>::default()).insert_resource(bare()).add_systems(Update, answer_keys);
        let press = |app: &mut App, keys: &[KeyCode]| {
            let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            input.reset_all();
            for &k in keys {
                input.press(k);
            }
            app.update();
        };
        let seen = |app: &App, k: KeyCode| app.world().resource::<ButtonInput<KeyCode>>().just_pressed(k);
        let answer = |app: &App| app.world().resource::<MapFiles>().answer;
        press(&mut app, &[KeyCode::KeyY]);
        assert!(seen(&app, KeyCode::KeyY) && answer(&app).is_none());
        app.world_mut().resource_mut::<MapFiles>().asking = Some(Replace { name: "a".into(), path: PathBuf::from("a.json"), there: There::Other });
        press(&mut app, &[KeyCode::KeyN]);
        assert!(!seen(&app, KeyCode::KeyN) && answer(&app) == Some(false));
        app.world_mut().resource_mut::<MapFiles>().answer = None;
        press(&mut app, &[KeyCode::ControlLeft, KeyCode::KeyY]);
        assert!(seen(&app, KeyCode::KeyY) && answer(&app).is_none());
        press(&mut app, &[KeyCode::KeyY]);
        assert!(!seen(&app, KeyCode::KeyY) && answer(&app) == Some(true));
    }

    /// The name a save takes: the typed one (cleaned), else the map's, else the level's first free
    /// number.
    #[test]
    fn save_names() {
        let mut files = bare();
        assert_eq!(files.save_name("", "flat"), "test map 1");
        files.saved.push(Saved { name: "Test Map 1".into(), level: "flat".into(), path: PathBuf::new() });
        assert_eq!(files.save_name("  ", "flat"), "test map 2");
        assert_eq!(files.save_name("", "sdm_e34"), "sdm_e34 1");
        files.name = Some("mine".into());
        assert_eq!(files.save_name("", "flat"), "mine");
        assert_eq!(files.save_name(" ours ", "flat"), "ours");
        assert_eq!(files.save_name(" a\nb ", "flat"), "a b");
    }

    /// A thing asked of its tool under number `id`, at the origin: what a load sorts for the wait for a
    /// map's scenery (#1045).
    fn remake(id: u32, thing: Thing) -> Remake {
        Remake { id, thing, at: Vec3::ZERO, yaw: 0.0, air: false, same: true }
    }

    /// With scenery among what a load asks for, the pieces and the lights are asked at once and the rest
    /// is kept back, each in the file's order, whatever the file lists first; without, everything is asked at
    /// once, as before (#1045).
    #[test]
    fn people_and_objects_wait_for_the_scenery() {
        let piece = || Thing::Scenery { zone: "sdm_e34".into(), kind: 1, archetype: 2, light: LightUse::Level, door: DoorSet::default(), lift: Some(0.0) };
        let pickup = || Thing::Object { label: "Medkit".into(), kind: Kind::Pickup(3), team: None, light: LightUse::Level };
        let npc = || Thing::Npc { id: 4, kind: 5, team: 1, fight: false, follow: false, frozen: true, placement: None, weapon: None };
        let lamp = || Thing::Light(Lamp { colour: [1.0; 3], intensity: 1.0, range: 5.0 });
        let ids = |r: &[Remake]| r.iter().map(|r| r.id).collect::<Vec<_>>();
        // (the person and the pickup before the piece they're on)
        let (at_once, held) = wait_for_pieces(vec![remake(1, npc()), remake(2, pickup()), remake(3, piece()), remake(4, lamp())]);
        assert_eq!((ids(&at_once), ids(&held)), (vec![3, 4], vec![1, 2]));
        let (at_once, held) = wait_for_pieces(vec![remake(1, npc()), remake(2, pickup()), remake(4, lamp())]);
        assert_eq!((ids(&at_once), ids(&held)), (vec![1, 2, 4], vec![]));
    }

    /// A thing taken off the map while the load still waits counts as made, so what waits for it isn't held and
    /// it isn't kept; one the selection is making again (an undo of the delete) doesn't till it's back, and one
    /// that never came doesn't at all (#1045).
    #[test]
    fn a_thing_taken_off_during_the_wait_still_counts() {
        let rock = || Some(("sdm_e34".to_string(), 1_u32));
        let mut p = Pending::new(sample(), PathBuf::new(), vec![], 0);
        p.asked = vec![(1, "a rock".into(), rock()), (2, "a rock".into(), rock()), (3, "a rock".into(), rock())];
        p.note_made(|id| id == 1);
        // (the first taken off, the second in)
        p.note_made(|id| id == 2);
        let on_map = |id: u32| id == 2;
        assert_eq!(p.pieces_in(|id, _| p.is_made(id, on_map(id), false)), (2, 3), "the third never came");
        assert_eq!(p.pieces_in(|id, _| p.is_made(id, on_map(id), id == 1)), (1, 3), "the first being made again");
    }

    /// What waits for the scenery is asked for once every piece asked for is in, or LOAD_WAIT s after the
    /// last one came in, so a piece that never comes doesn't hold the map up for good; only pieces count, and
    /// none is passed over before the scenery list is in (#1045).
    #[test]
    fn the_wait_for_the_scenery_ends() {
        let rock = || Some(("sdm_e34".to_string(), 1_u32));
        let waiting = |held: Vec<Remake>| {
            let mut p = Pending::new(sample(), PathBuf::new(), vec![], 0);
            p.asked = vec![(1, "a rock".into(), rock()), (2, "a rock".into(), rock()), (3, "an NPC".into(), None)];
            (p.held, p.in_at) = (held, 100.0);
            p
        };
        let npc = || remake(3, Thing::Npc { id: 1, kind: 5, team: 1, fight: false, follow: false, frozen: true, placement: None, weapon: None });
        let mut p = waiting(vec![npc()]);
        assert_eq!(p.pieces_in(|id, _| id == 2), (1, 2), "the NPC isn't a piece");
        assert!(p.held_due((0, 2), 100.0 + LOAD_WAIT - 1.0).is_none());
        // (one comes in late: the wait starts over from it)
        assert!(p.held_due((1, 2), 100.0 + LOAD_WAIT - 1.0).is_none());
        assert!(p.held_due((1, 2), 100.0 + 2.0 * LOAD_WAIT - 2.0).is_none());
        // (none more for LOAD_WAIT: the rest is asked for without the other)
        let (held, gave_up) = p.held_due((1, 2), 100.0 + 2.0 * LOAD_WAIT).expect("given up");
        assert!(gave_up && held.len() == 1 && held[0].id == 3 && p.held.is_empty());
        // (all in: at once)
        let (held, gave_up) = waiting(vec![npc()]).held_due((2, 2), 100.1).expect("all in");
        assert!(!gave_up && held.len() == 1);
        assert!(!unmakeable(&super::super::testscenery::Lists::default(), &("sdm_e34".into(), 1)), "no list yet");
    }
}
