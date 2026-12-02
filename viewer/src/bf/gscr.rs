//! A level's cutscene scripts, scripts/<name>.gscr in its archive (#222; viewer/docs/cutscenes.md).
//!
//! A script is Lua 4 source the game runs through its embedded Lua (FUN_0026c960: the globals
//! `duration`, `entities` and `events`, read into a record by FUN_0026db20 for an entity and
//! FUN_0026cb40 for an event): Digital Anvil's THN cutscene format, as Freelancer's. The files are
//! data, a few assignments of tables, so this reads them without a Lua VM:
//!
//!   duration = 26.254000;
//!   entities = { {entity_name = "camera_opening", type = CAMERA, template_name = "NULL",
//!                 spatialprops = {pos = {x, y, z}, orient = { {..}, {..}, {..} }},
//!                 cameraprops = {fovh = 36.87, hvaspect = 1.33, nearplane = 0.005, farplane = 500}}, ... };
//!   events = { {0.0, USER_EVENT, {"trigger_letterbox14"}, {user_event_data = "103, 1, 11"}},
//!              {0.0, START_PATH_ANIMATION, {"camera_show_wallgate_terrorist", "path8"},
//!               {duration = 6.144, start_percent = 0, stop_percent = 1, offset = {0, 0, 0},
//!                up = Y_AXIS, front = NEG_Z_AXIS, flags = POSITION}}, ... };
//!
//! The capitalised names are globals the game registers before it runs one (FUN_0026b7d0, from
//! the tables at 0x3bb1dc / 0x3bb24c / 0x3bb2c4 and its own constants): `constant` has them. All
//! 179 scripts of the game's levels read (bf_level's BF_SCRIPT_CHECK).

use bevy::math::{Mat3, Vec3};

use super::hash::h;

/// A value of a script's Lua: a number, a string, a global's name (CAMERA, Y_AXIS ...), a sum
/// of values (`POSITION + ORIENTATION`), or a table.
#[derive(Clone, Debug, PartialEq)]
pub enum Lua {
    Num(f64),
    Str(String),
    Name(String),
    Sum(Vec<Lua>),
    Table(Table),
}

/// A Lua table as the scripts write them: positional items and `key = value` fields, in order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Table {
    pub items: Vec<Lua>,
    pub fields: Vec<(String, Lua)>,
}

impl Table {
    /// Field `key`'s value.
    pub fn get(&self, key: &str) -> Option<&Lua> {
        self.fields.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    /// Field `key` as a number (a global's value for a name).
    pub fn num(&self, key: &str) -> Option<f64> {
        self.get(key).and_then(Lua::num)
    }

    /// Field `key` as a string.
    pub fn str(&self, key: &str) -> Option<&str> {
        self.get(key).and_then(Lua::str)
    }

    /// Field `key` as a table.
    pub fn table(&self, key: &str) -> Option<&Table> {
        self.get(key).and_then(Lua::table)
    }
}

impl Lua {
    /// As a number: a number, a global's value (`constant`), or a sum of them (the flags'
    /// `POSITION + ORIENTATION`, which Lua adds).
    pub fn num(&self) -> Option<f64> {
        match self {
            Lua::Num(n) => Some(*n),
            Lua::Name(n) => constant(n),
            Lua::Sum(v) => v.iter().map(Lua::num).sum(),
            _ => None,
        }
    }

    /// As a string.
    pub fn str(&self) -> Option<&str> {
        match self {
            Lua::Str(s) => Some(s),
            _ => None,
        }
    }

    /// As a table.
    pub fn table(&self) -> Option<&Table> {
        match self {
            Lua::Table(t) => Some(t),
            _ => None,
        }
    }

    /// A table of three numbers as a vector (`pos`, `offset`).
    pub fn vec3(&self) -> Option<Vec3> {
        let t = self.table()?;
        let n: Vec<f32> = t.items.iter().filter_map(|v| v.num()).map(|v| v as f32).collect();
        (n.len() >= 3).then(|| Vec3::new(n[0], n[1], n[2]))
    }
}

/// The value of a global the game registers for its scripts (FUN_0026b7d0), None for one it
/// doesn't: the entity types (names 0x3bb1dc, values 0x3bb214), the event types (names 0x3bb24c,
/// values 0x3bb288), the axes (0x3bb2c4, by place), the path and attachment flags (pushed one
/// by one: USE_SCRIPT_DURATION 1, POSITION 2, PATH_POSITION 2, ORIENTATION 4, LOOK_AT 8,
/// ENTITY_RELATIVE 32, PARENT_CHILD 64) and an attachment's `target_type` ROOT 0 (the string at
/// 0x405cdc, 0x26c1d2-0x26c221).
pub fn constant(name: &str) -> Option<f64> {
    let v = match name {
        "UNKNOWN_ENTITY" => 0, "COMPOUND" => 1, "DEFORMABLE" => 2, "CAMERA" => 3, "MONITOR" => 4, "LIGHT" => 5, "SOUND" => 6,
        "MARKER" => 7, "HARDPOINT" => 8, "SCENE" => 9, "SUB_SCENE" => 10, "MOTION_PATH" => 11, "DELETED" => 12, "PSYS" => 13,
        "UNDEFINED_EVENT" => 0, "USER_EVENT" => 1, "SET_CAMERA" => 2, "START_SOUND" => 3, "START_LIGHT_PROP_ANIM" => 4,
        "START_CAMERA_PROP_ANIM" => 5, "START_PATH_ANIMATION" => 6, "START_SPATIAL_PROP_ANIM" => 7, "ATTACH_ENTITY" => 8,
        "CONNECT_HARDPOINTS" => 9, "START_MOTION" => 10, "START_IK" => 11, "START_SUB_SCENE" => 12, "START_PSYS" => 13,
        "START_PSYS_PROP_ANIM" => 14,
        "X_AXIS" => 0, "Y_AXIS" => 1, "Z_AXIS" => 2, "NEG_X_AXIS" => 3, "NEG_Y_AXIS" => 4, "NEG_Z_AXIS" => 5,
        "USE_SCRIPT_DURATION" => 1, "POSITION" => 2, "PATH_POSITION" => 2, "ORIENTATION" => 4, "LOOK_AT" => 8,
        "ENTITY_RELATIVE" => 32, "PARENT_CHILD" => 64, "ROOT" => 0,
        _ => return None,
    };
    Some(v as f64)
}

/// The lexer's tokens.
#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Num(f64),
    Str(String),
    Name(String),
    Sym(char),
}

/// Splits a script into tokens: numbers, strings ('..' or ".." with Lua's escapes), names, the
/// symbols { } , ; = + -; `--` comments to the line's end are skipped.
fn tokens(src: &str) -> Result<Vec<Tok>, String> {
    let b = src.as_bytes();
    let mut out = vec![];
    let mut i = 0;
    while i < b.len() {
        let c = b[i] as char;
        if c.is_whitespace() {
            i += 1;
        } else if c == '-' && b.get(i + 1) == Some(&b'-') {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
        } else if c == '"' || c == '\'' {
            let mut s = String::new();
            i += 1;
            while i < b.len() && b[i] as char != c {
                if b[i] == b'\\' && i + 1 < b.len() {
                    i += 1;
                    s.push(match b[i] { b'n' => '\n', b't' => '\t', x => x as char });
                } else {
                    s.push(b[i] as char);
                }
                i += 1;
            }
            if i >= b.len() {
                return Err("a string isn't closed".into());
            }
            i += 1;
            out.push(Tok::Str(s));
        } else if c.is_ascii_digit() || (c == '.' && b.get(i + 1).is_some_and(|d| d.is_ascii_digit())) {
            let start = i;
            while i < b.len() && (b[i].is_ascii_digit() || b[i] == b'.'
                || ((b[i] == b'e' || b[i] == b'E') && i > start)
                || ((b[i] == b'-' || b[i] == b'+') && (b[i - 1] == b'e' || b[i - 1] == b'E'))) {
                i += 1;
            }
            let text = &src[start..i];
            out.push(Tok::Num(text.parse().map_err(|_| format!("bad number {text}"))?));
        } else if c.is_ascii_alphabetic() || c == '_' {
            let start = i;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            out.push(Tok::Name(src[start..i].to_string()));
        } else if "{},;=+-".contains(c) {
            out.push(Tok::Sym(c));
            i += 1;
        } else {
            return Err(format!("unexpected '{c}'"));
        }
    }
    Ok(out)
}

/// A recursive-descent reader over the tokens (see `parse_lua`).
struct Reader {
    toks: Vec<Tok>,
    at: usize,
}

impl Reader {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.at)
    }

    fn next(&mut self) -> Option<Tok> {
        let t = self.toks.get(self.at).cloned();
        self.at += 1;
        t
    }

    fn eat(&mut self, c: char) -> bool {
        if self.peek() == Some(&Tok::Sym(c)) {
            self.at += 1;
            true
        } else {
            false
        }
    }

    /// expr := term { '+' term }
    fn expr(&mut self) -> Result<Lua, String> {
        let first = self.term()?;
        if self.peek() != Some(&Tok::Sym('+')) {
            return Ok(first);
        }
        let mut sum = vec![first];
        while self.eat('+') {
            sum.push(self.term()?);
        }
        Ok(Lua::Sum(sum))
    }

    /// term := number | '-' number | string | name | table
    fn term(&mut self) -> Result<Lua, String> {
        match self.next() {
            Some(Tok::Num(n)) => Ok(Lua::Num(n)),
            Some(Tok::Sym('-')) => match self.next() {
                Some(Tok::Num(n)) => Ok(Lua::Num(-n)),
                t => Err(format!("a number after '-', found {t:?}")),
            },
            Some(Tok::Str(s)) => Ok(Lua::Str(s)),
            Some(Tok::Name(n)) => Ok(Lua::Name(n)),
            Some(Tok::Sym('{')) => self.table(),
            t => Err(format!("a value, found {t:?}")),
        }
    }

    /// table := '{' [ field { (',' | ';') field } [',' | ';'] ] '}', a field `name = expr` or an
    /// expr (the '{' already read).
    fn table(&mut self) -> Result<Lua, String> {
        let mut t = Table::default();
        loop {
            if self.eat('}') {
                return Ok(Lua::Table(t));
            }
            let keyed = matches!((self.toks.get(self.at), self.toks.get(self.at + 1)), (Some(Tok::Name(_)), Some(Tok::Sym('='))));
            if keyed {
                let Some(Tok::Name(k)) = self.next() else { unreachable!() };
                self.at += 1;
                let v = self.expr()?;
                t.fields.push((k, v));
            } else {
                let v = self.expr()?;
                t.items.push(v);
            }
            if !self.eat(',') && !self.eat(';') {
                return if self.eat('}') { Ok(Lua::Table(t)) } else { Err(format!("',' or '}}' in a table, found {:?}", self.peek())) };
            }
        }
    }
}

/// A script's globals as it assigns them (`name = value;`), in order. The scripts are nothing but
/// such assignments (FUN_0026c960 reads `duration`, `entities` and `events` back from Lua's
/// globals after running one).
pub fn parse_lua(src: &str) -> Result<Vec<(String, Lua)>, String> {
    let mut r = Reader { toks: tokens(src)?, at: 0 };
    let mut out = vec![];
    while r.peek().is_some() {
        if r.eat(';') {
            continue;
        }
        let name = match r.next() {
            Some(Tok::Name(n)) => n,
            t => return Err(format!("a global's name, found {t:?} (token {})", r.at)),
        };
        if !r.eat('=') {
            return Err(format!("'=' after {name}"));
        }
        out.push((name, r.expr()?));
    }
    Ok(out)
}

/// A script entity's type (the entity record's +0, FUN_0026db20; the names and values of
/// 0x3bb1dc / 0x3bb214). The tutorial's: SCENE, MARKER (a level trigger with template "trig",
/// the script itself with "script", a world point with "wpoint"), CAMERA (a level camera-object
/// of that name), COMPOUND (a character or a spawn copy of that name) and MOTION_PATH (a level
/// path-object of that name): FUN_00175090 binds them so.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntityKind {
    Unknown,
    Compound,
    Deformable,
    Camera,
    Monitor,
    Light,
    Sound,
    Marker,
    Hardpoint,
    Scene,
    SubScene,
    MotionPath,
    Deleted,
    Psys,
}

impl EntityKind {
    /// The type of the game's value (0x3bb214's order).
    fn of(v: i64) -> EntityKind {
        use EntityKind::*;
        [Unknown, Compound, Deformable, Camera, Monitor, Light, Sound, Marker, Hardpoint, Scene, SubScene, MotionPath, Deleted, Psys]
            .get(v as usize).copied().unwrap_or(Unknown)
    }
}

/// A camera entity's `cameraprops` (FUN_0026db20). The game's cutscene cameras are the level's
/// camera-objects of the same names, whose own FOV is what shows (`level::LevelCamera`); these
/// are the script's copies (fovh 36.87 on every one of the tutorial's), a fallback.
#[derive(Clone, Copy, Debug)]
pub struct CameraProps {
    pub fovh: f32,
    pub hvaspect: f32,
    pub near: f32,
    pub far: f32,
}

/// A script entity (`entities`): its name and hash, type, template ("trig", "script", "wpoint",
/// "NULL" ...), its place (`spatialprops`: `pos`, and `orient`, whose rows are the entity's x, y
/// and z axes: the level transform's columns, as camera_show_wallgate_terrorist's shows), and
/// its camera's props.
#[derive(Clone, Debug)]
pub struct Entity {
    pub name: String,
    pub hash: u32,
    pub kind: EntityKind,
    pub template: String,
    pub pos: Vec3,
    pub orient: Mat3,
    pub camera: Option<CameraProps>,
}

/// An axis of a path animation's `up` / `front` (the axes' globals, X_AXIS 0 .. NEG_Z_AXIS 5;
/// defaults Y_AXIS up and NEG_Z_AXIS front, FUN_00275180).
pub fn axis(v: i64) -> Vec3 {
    match v {
        0 => Vec3::X,
        1 => Vec3::Y,
        2 => Vec3::Z,
        3 => Vec3::NEG_X,
        4 => Vec3::NEG_Y,
        _ => Vec3::NEG_Z,
    }
}

/// A START_PATH_ANIMATION's parameters (the event's record, FUN_0026cb40 case 6; the running
/// event's FUN_00275180): `duration` (s), `start_percent` / `stop_percent` (the path's stretch
/// it covers, 0..1), `offset` (added to the path's point in its frame), `up` / `front` (axes:
/// for LOOK_AT), `flags` (POSITION 2, ORIENTATION 4, LOOK_AT 8; USE_SCRIPT_DURATION 1: it runs
/// to the script's end) and `event_flags` (not 0: the path is followed by its keys' own times,
/// not by `start_percent`..`stop_percent`: the path controller's +0x8c, FUN_001765a0).
#[derive(Clone, Debug)]
pub struct PathAnimation {
    pub duration: f32,
    pub start: f32,
    pub stop: f32,
    pub offset: Vec3,
    pub up: i64,
    pub front: i64,
    pub flags: u32,
    pub event_flags: u32,
}

/// The path animation and attachment flags (the globals FUN_0026b7d0 registers; the running
/// events test their +0x28 with them: the path's update 0x275290, the attachment's 0x276a40).
pub mod flags {
    /// USE_SCRIPT_DURATION: runs until the script ends (0x275250: no end time)
    pub const USE_SCRIPT_DURATION: u32 = 1;
    /// POSITION: the target goes to the path's point; an attached child to its parent's place
    pub const POSITION: u32 = 2;
    /// ORIENTATION: and turns as the path's keys do; an attached child as its parent does
    pub const ORIENTATION: u32 = 4;
    /// LOOK_AT: with ORIENTATION, it looks along the path instead (FUN_0028b000 from `up` and
    /// `front`); an attached child without ORIENTATION or PARENT_CHILD turns its `front` axis at
    /// its parent's origin (0x276d67)
    pub const LOOK_AT: u32 = 8;
    /// ENTITY_RELATIVE: an attached child's `offset` is turned by its parent's 3x3 before it's
    /// added (FUN_00066160 at 0x276c51); no script of the game's has it
    pub const ENTITY_RELATIVE: u32 = 32;
    /// PARENT_CHILD: the attachment keeps the child where it stood against its parent at the
    /// begin (0x2768d0: `inv(T_parent) x T_child`), its `offset` unread
    pub const PARENT_CHILD: u32 = 64;
}

/// An ATTACH_ENTITY's parameters (the event's record, FUN_0026cb40 case 8: `new 0xb0`,
/// FUN_00276700 -> FUN_002767e0; the running event's vtable 0x3926c8, its begin 0x2768d0 and its
/// update 0x276a40). The event's first entity is the child (the record's +0x3c), its second the
/// parent (+0x40). 47 in the game's scripts: cameras on characters (m01_a's FOV_camera_0 on Tex,
/// m09_b's camera_startup_02 on a marine), e40's eight spawn-triggers and e16's destroyer on a
/// ship or a character, point lights and effect objects on vehicles.
#[derive(Clone, Debug, PartialEq)]
pub struct Attach {
    /// `duration` (s; the record's +0x38 in ms: FUN_0026cb40 multiplies it by the double 1000.0 at
    /// 0x3a53e0, 0x26cd8a-0x26cd9a): the event ends at its start plus this (+0x1c, 0x2768e7), and
    /// nothing is put back then. 10000 on 40 of the 47, "to the script's stop"
    pub duration: f32,
    /// `offset` (+0x48..+0x50): the child's place from its parent's, in world axes (turned by the
    /// parent only with ENTITY_RELATIVE); not read with PARENT_CHILD
    pub offset: Vec3,
    /// `up` / `front` (+0x58 / +0x5c, axes: X_AXIS 0 .. NEG_Z_AXIS 5; read, as `flags`, by the
    /// optional-int reader FUN_0026b730): the frame LOOK_AT builds (FUN_0028b000); Y_AXIS and
    /// NEG_Z_AXIS on all 47
    pub up: i64,
    pub front: i64,
    /// `target_type` (+0x54, read inline in case 8 at 0x26d2c6-0x26d2ec, the key 0x405b44): 0 for
    /// ROOT (a global the game registers with the value 0.0, the string at 0x405cdc,
    /// 0x26c1d2-0x26c221), the parent's own transform; another value with a `target_part` takes a
    /// part of the parent's model (0x276b30), which no script does
    pub target_type: i64,
    /// `target_part` (+0x60: the part's name), None on all 47
    pub target_part: Option<String>,
    /// `flags` (+0x28): POSITION, ORIENTATION, LOOK_AT, ENTITY_RELATIVE, PARENT_CHILD (`flags`);
    /// USE_SCRIPT_DURATION when the table has no `duration` (the common record's rule, as the
    /// path's)
    pub flags: u32,
}

/// A USER_EVENT's `user_event_data` = "<code>, <n>, args" (FUN_001753f0: sscanf "%d, %d", then
/// the code's own fields; `n` picks how many its variant reads). The arguments are kept as the
/// strings between the commas; the code's reader is the player's (play_script.rs).
#[derive(Clone, Debug)]
pub struct UserEvent {
    pub code: i32,
    pub variant: i32,
    pub args: Vec<String>,
    pub raw: String,
}

impl UserEvent {
    /// The event's data string read (see `UserEvent`).
    pub fn parse(raw: &str) -> UserEvent {
        let mut parts = raw.split(',').map(|s| s.trim().to_string());
        let code = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
        let variant = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
        UserEvent { code, variant, args: parts.collect(), raw: raw.to_string() }
    }

    /// Argument `i` as a whole number (0 when it isn't one).
    pub fn int(&self, i: usize) -> i64 {
        self.args.get(i).and_then(|s| s.split(':').next()).and_then(|s| s.trim().parse::<f64>().ok()).map_or(0, |v| v as i64)
    }

    /// The whole number of a `key=value` argument, None when there is none by that name or it
    /// isn't a number. Code 120's data is of this kind: `dur=1000, type=0, color=0, r=0, g=0,
    /// b=0`, which FUN_001753f0 (case 0x78) reads with the format at 0x40c6b0 ("dur=%d, type=%d,
    /// color=%d, r=%d, g=%d, b=%d", in that order, one `%d` each).
    pub fn keyed(&self, key: &str) -> Option<i64> {
        self.args.iter().find_map(|a| a.strip_prefix(key)?.trim_start().strip_prefix('=')?.trim().parse::<i64>().ok())
    }

    /// Argument `i` as a real number (0 when it isn't one).
    fn real(&self, i: usize) -> f32 {
        self.args.get(i).and_then(|s| s.trim().parse::<f32>().ok()).unwrap_or(0.0)
    }

    /// Argument `i` as the name between its angle brackets (`<Sc_w1_idle_cautious>`), None for
    /// `<null>` or an argument that isn't one: FUN_001753f0 reads them with `<%[^>]>` and hashes
    /// them (FUN_00234c90 / FUN_002383b0), leaving 0 for `<null>`.
    fn name(&self, i: usize) -> Option<String> {
        let s = self.args.get(i)?.trim().strip_prefix('<')?.strip_suffix('>')?.trim();
        (!s.is_empty() && !s.eq_ignore_ascii_case("null")).then(|| s.to_string())
    }

    /// Code 104's fields: `104, 5, k, <clip>, rate1, rate2, int5, ms, int7, blend, f9, flag`
    /// (FUN_001753f0 case 0x68, the format `%d, <%[^>]>, %f, %f, %d, %d, %d, %f, %f, %d` at
    /// 0x40c640). None for another code or a record without a clip name.
    pub fn clip(&self) -> Option<ClipPlay> {
        if self.code != 104 {
            return None;
        }
        let name = self.name(1)?;
        Some(ClipPlay {
            hash: h(&name),
            name,
            k: self.int(0),
            ease: self.real(2),
            rate: self.real(3),
            mode: self.int(4),
            ms: self.int(5),
            int7: self.int(6),
            blend: self.real(7),
            weight: self.real(8),
            flag: self.int(9) != 0,
        })
    }

    /// Codes 113 and 115's fields: `113, 2, ms, <part>, <bone>` (FUN_001753f0 cases 0x71 / 0x73,
    /// the format `%d, <%[^>]>, <%[^>]>` at 0x40c674), the two names `<null>` in all eight uses
    /// in the game's scripts. None for another code.
    pub fn look(&self) -> Option<LookAt> {
        if self.code != 113 && self.code != 115 {
            return None;
        }
        Some(LookAt { ms: self.int(0), part: self.name(1), bone: self.name(2) })
    }
}

/// A code 104's clip play (`UserEvent::clip`): the animation to play on a character and how. The
/// fields are named as the handler 0x1721ca uses them (the block FUN_000ce0e0 fills, copied to
/// the player FUN_00234190 makes; the blink's use of the same block settled which is which,
/// faces.md):
///  * `ease`, the data's first real (`rate1`, block +0x10): the transition from the pose the node
///    had to the clip's, in seconds (0x2536f0; 1.0 in all 20 uses of the game's scripts);
///  * `rate`, the second (`rate2`, block +8, the player's +0x28): the clip's play rate, the time
///    advancing by dt x it (the player's step, FUN_00233f80; 1.0, but 0.5 on m01_a's feral, 0.38
///    and 0.17 in m01_b_vengar's two);
///  * `mode`, the int before `ms` (FUN_00172400's switch: 0 and 3 pick the mode 0xf9d40e62, 1 and
///    4 0xef2532de, 2 and 5 0x0ea20ad9; 3-5 set a flag bit): 0 and 1 in the data. At the clip's
///    end (FUN_00233d40) 0xf9d40e62 holds the length and ends, 0xef2532de loops, 0x0ea20ad9 ping-
///    pongs; the flag bit plays the clip from its end backwards;
///  * `ms`, the record's duration, never an end (every USER_EVENT runs to its script's stop);
///  * `weight`, `f9` (block +0x18, the player's +0x2c): the clip's weight over the transition,
///    1.0 in the data; `blend` (block +0x14) and `int7` (a byte that calls FUN_000120d0) and
///    `k` (the script player's pause, 0 in the data) aren't used by the animation attach;
///  * `flag`: the request kind 0xf4e18a7c in place of the play's 0x1a4e765d (not read).
#[derive(Clone, Debug, PartialEq)]
pub struct ClipPlay {
    pub name: String,
    pub hash: u32,
    pub k: i64,
    pub ease: f32,
    pub rate: f32,
    pub mode: i64,
    pub ms: i64,
    pub int7: i64,
    pub blend: f32,
    pub weight: f32,
    pub flag: bool,
}

/// A code 113 or 115's fields (`UserEvent::look`): the record's duration in ms (never an end) and
/// the two optional names (a hardpoint on the target's model and a bone), `<null>` in the data.
#[derive(Clone, Debug, PartialEq)]
pub struct LookAt {
    pub ms: i64,
    pub part: Option<String>,
    pub bone: Option<String>,
}

/// What an event does (its type, the event record's +0, FUN_0026cb40).
#[derive(Clone, Debug)]
pub enum EventKind {
    /// USER_EVENT (1): the game's own codes, see `UserEvent`
    User(UserEvent),
    /// START_PATH_ANIMATION (6): its first entity follows its second, a path
    Path(PathAnimation),
    /// ATTACH_ENTITY (8): its first entity rides its second (#392)
    Attach(Attach),
    /// any other type, by its global's value, with its table (none in the game's scripts)
    Other(i64, Table),
}

/// A script event (`events`): its time (s from the script's start), the entities it names, and
/// what it does.
#[derive(Clone, Debug)]
pub struct Event {
    pub time: f32,
    pub entities: Vec<String>,
    pub kind: EventKind,
}

/// A cutscene script: its name (the file's, which the script-triggers' `script-name` hashes:
/// FUN_00174180 registers each by it), `duration` (s), entities and events (in time order, the
/// file's order kept for equal times).
#[derive(Clone, Debug)]
pub struct Script {
    pub name: String,
    /// The level whose archive it came from (`Game::load_level` / `load_level_data` set it; empty
    /// from `parse`): the demo plays only the current map's (bf_play loads e01's archive too, for
    /// its audio, after the map's: a script both have is the map's, #338).
    pub level: String,
    pub duration: f32,
    pub entities: Vec<Entity>,
    pub events: Vec<Event>,
}

impl Script {
    /// Reads a script (`name` is the file's name without .gscr).
    pub fn parse(name: &str, src: &str) -> Result<Script, String> {
        let globals = parse_lua(src)?;
        let get = |k: &str| globals.iter().rev().find(|(n, _)| n == k).map(|(_, v)| v);
        let duration = get("duration").and_then(Lua::num).ok_or("no duration")? as f32;
        let entities = get("entities").and_then(Lua::table).ok_or("no entities")?.items.iter()
            .filter_map(Lua::table).map(entity).collect::<Result<Vec<_>, _>>()?;
        let mut events = get("events").and_then(Lua::table).ok_or("no events")?.items.iter()
            .filter_map(Lua::table).map(event).collect::<Result<Vec<_>, _>>()?;
        events.sort_by(|a, b| a.time.total_cmp(&b.time));
        Ok(Script { name: name.to_string(), level: String::new(), duration, entities, events })
    }

    /// The entity named `name` (as events name them; case is the file's).
    pub fn entity(&self, name: &str) -> Option<&Entity> {
        self.entities.iter().find(|e| e.name == name)
    }
}

/// One `entities` table (FUN_0026db20's fields).
fn entity(t: &Table) -> Result<Entity, String> {
    let name = t.str("entity_name").ok_or("an entity without entity_name")?.to_string();
    let spatial = t.table("spatialprops");
    let pos = spatial.and_then(|s| s.get("pos")).and_then(Lua::vec3).unwrap_or(Vec3::ZERO);
    let rows: Vec<Vec3> = spatial.and_then(|s| s.table("orient")).map(|o| o.items.iter().filter_map(Lua::vec3).collect()).unwrap_or_default();
    let orient = if rows.len() >= 3 { Mat3::from_cols(rows[0], rows[1], rows[2]) } else { Mat3::IDENTITY };
    let camera = t.table("cameraprops").map(|c| CameraProps {
        fovh: c.num("fovh").unwrap_or(36.87) as f32,
        hvaspect: c.num("hvaspect").unwrap_or(4.0 / 3.0) as f32,
        near: c.num("nearplane").unwrap_or(0.005) as f32,
        far: c.num("farplane").unwrap_or(500.0) as f32,
    });
    Ok(Entity {
        hash: h(&name),
        name,
        kind: EntityKind::of(t.num("type").unwrap_or(0.0) as i64),
        template: t.str("template_name").unwrap_or("NULL").to_string(),
        pos,
        orient,
        camera,
    })
}

/// One `events` table: {time, type, {entities}, {params}} (FUN_0026cb40).
fn event(t: &Table) -> Result<Event, String> {
    let time = t.items.first().and_then(Lua::num).ok_or("an event without a time")? as f32;
    let kind = t.items.get(1).and_then(Lua::num).ok_or("an event without a type")? as i64;
    let entities: Vec<String> = t.items.get(2).and_then(Lua::table).map(|e| e.items.iter().filter_map(|v| v.str().map(str::to_string)).collect())
        .unwrap_or_default();
    let params = t.items.get(3).and_then(Lua::table).cloned().unwrap_or_default();
    let kind = match kind {
        1 => EventKind::User(UserEvent::parse(params.str("user_event_data").unwrap_or(""))),
        6 => EventKind::Path(PathAnimation {
            duration: params.num("duration").unwrap_or(0.0) as f32,
            // (`percent1` / `percent2`: the same fields' other names, FUN_0026cb40)
            start: params.num("start_percent").or(params.num("percent1")).unwrap_or(0.0) as f32,
            stop: params.num("stop_percent").or(params.num("percent2")).unwrap_or(1.0) as f32,
            offset: params.get("offset").and_then(Lua::vec3).unwrap_or(Vec3::ZERO),
            up: params.num("up").unwrap_or(1.0) as i64,
            front: params.num("front").unwrap_or(5.0) as i64,
            // (no `duration`: USE_SCRIPT_DURATION, which a `flags` field then replaces: the
            // record's flags are set to 1 first and overwritten by the field, FUN_0026cb40)
            flags: params.num("flags").map(|f| f as u32)
                .unwrap_or(if params.get("duration").is_none() { flags::USE_SCRIPT_DURATION } else { 0 }),
            event_flags: params.num("event_flags").unwrap_or(0.0) as u32,
        }),
        // (FUN_002767e0's fields from the table FUN_0026cb40 read; the defaults its other branch
        // sets, Y_AXIS up and NEG_Z_AXIS front)
        8 => EventKind::Attach(Attach {
            duration: params.num("duration").unwrap_or(0.0) as f32,
            offset: params.get("offset").and_then(Lua::vec3).unwrap_or(Vec3::ZERO),
            up: params.num("up").unwrap_or(1.0) as i64,
            front: params.num("front").unwrap_or(5.0) as i64,
            target_type: params.num("target_type").unwrap_or(0.0) as i64,
            target_part: params.str("target_part").filter(|s| !s.is_empty()).map(str::to_string),
            flags: params.num("flags").map(|f| f as u32)
                .unwrap_or(if params.get("duration").is_none() { flags::USE_SCRIPT_DURATION } else { 0 }),
        }),
        k => EventKind::Other(k, params),
    };
    Ok(Event { time, entities, kind })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The opening's shape: the reader keeps the duration, the entity types and the events'
    /// codes and flags.
    #[test]
    fn reads_a_script() {
        let src = r#"duration = 26.254000;
entities =
{
	{
		entity_name = "camera_opening",
		type = CAMERA,
		template_name = "NULL",
		template_id = 0,
		spatialprops =
		{
			pos = {3.527845, 19.826359, 72.073914},
			orient = { {0.149536, -0.000003, 0.988757},{-0.000017, 1.000000, 0.000005},{-0.988757, -0.000017, 0.149536} }
		},
		cameraprops =
		{
			fovh = 36.869896,
			hvaspect = 1.333333,
			nearplane = 0.005000,
			farplane = 500.000000
		}
	},
	{
		entity_name = "path0",
		type = MOTION_PATH,
		template_name = "NULL",
		template_id = 0,
		pathprops =
		{

			path_type = "",
			path_data = ""
		}
	}
};

events =
{
	{0.000000, USER_EVENT, {"trigger_letterbox14"},  {user_event_data = "103, 1, 11"}},
	{10.679000, START_PATH_ANIMATION, {"camera_opening", "path0"}, {duration = 9.069000, start_percent = 0.000000, stop_percent = 1.000000, offset = {0.000000,0.000000,0.000000}, up = Y_AXIS, front = NEG_Z_AXIS, flags = POSITION + ORIENTATION}},
	{0.000000, USER_EVENT, {"x"},  {user_event_data = "105, 4, 0, 1, 1, 0, 1:wpoint1380 "}}
};"#;
        let s = Script::parse("tutorial_start_long", src).unwrap();
        assert_eq!(s.duration, 26.254);
        assert_eq!(s.entities.len(), 2);
        assert_eq!(s.entities[0].kind, EntityKind::Camera);
        assert_eq!(s.entities[1].kind, EntityKind::MotionPath);
        assert!((s.entities[0].camera.unwrap().fovh - 36.87).abs() < 0.01);
        assert_eq!(s.events.len(), 3);
        let EventKind::User(u) = &s.events[0].kind else { panic!() };
        assert_eq!((u.code, u.variant, u.int(0)), (103, 1, 11));
        let EventKind::User(u) = &s.events[1].kind else { panic!() };
        assert_eq!((u.code, u.int(3), u.args[4].as_str()), (105, 0, "1:wpoint1380"));
        let EventKind::Path(p) = &s.events[2].kind else { panic!() };
        assert_eq!(p.flags, flags::POSITION | flags::ORIENTATION);
        assert_eq!(s.events[2].entities, vec!["camera_opening".to_string(), "path0".to_string()]);
    }

    /// Code 120's `key=value` data (m09_b_startup's red fade, M09_B_Whiteout's white): each value
    /// by its name, whatever order they come in, and None for a name that isn't there or isn't a
    /// number.
    #[test]
    fn reads_keyed_arguments() {
        let u = UserEvent::parse("120, 1, dur=1000, type=1, color=1, r=191, g=0, b=0");
        assert_eq!((u.code, u.variant), (120, 1));
        let got: Vec<_> = ["dur", "type", "color", "r", "g", "b"].iter().map(|k| u.keyed(k)).collect();
        assert_eq!(got, vec![Some(1000), Some(1), Some(1), Some(191), Some(0), Some(0)]);
        assert_eq!(u.keyed("x"), None);
        assert_eq!(u.keyed("du"), None, "a name is not a prefix match");
        let u = UserEvent::parse("120, 1, b=7, dur = 250 ,r=x");
        assert_eq!((u.keyed("b"), u.keyed("dur"), u.keyed("r")), (Some(7), Some(250), None));
    }

    /// Code 104's data as FUN_001753f0 reads it, for the game's own uses: e34_startup's Brutus
    /// (a plain once clip), m01_a's feral (rate2 0.5) and e13_intro's looping one (int5 1, flag 1).
    #[test]
    fn reads_a_clip_play() {
        let u = UserEvent::parse("104, 5, 0, <Sc_w1_idle_cautious>, 1.000000, 1.000000, 0, 11633, 0, 0.000000, 1.000000, 0");
        let c = u.clip().unwrap();
        assert_eq!((c.name.as_str(), c.hash), ("Sc_w1_idle_cautious", 0xe72f_d1a8), "the hash the tap's record holds at +0xc");
        assert_eq!((c.ease, c.rate, c.mode, c.ms, c.weight, c.flag), (1.0, 1.0, 0, 11633, 1.0, false));
        let c = UserEvent::parse("104, 5, 0, <Sc_w1_idle_general>, 1.000000, 0.500000, 0, 9966, 0, 0.000000, 1.000000, 0").clip().unwrap();
        assert_eq!((c.ease, c.rate, c.ms), (1.0, 0.5, 9966));
        let c = UserEvent::parse("104, 5, 0, <Sc_w1_idle_cautious>, 1.000000, 1.000000, 1, 14692, 0, 1.000000, 1.000000, 1").clip().unwrap();
        assert_eq!((c.mode, c.blend, c.flag), (1, 1.0, true));
        assert!(UserEvent::parse("105, 4, 0, 2, 1, 0, 1:wpoint1380").clip().is_none());
        assert!(UserEvent::parse("104, 5, 0, <null>, 1, 1, 0, 1, 0, 0, 1, 0").clip().is_none(), "a clip with no name");
    }

    /// ATTACH_ENTITY's record (FUN_002767e0): e40's spawn-trigger on its dropship and m09_b's camera
    /// on its marine, as the files write them (`ROOT` is the global 0).
    #[test]
    fn reads_an_attach() {
        let src = r#"duration = 55.715;
entities = { };
events =
{
	{0.100000, ATTACH_ENTITY, {"trigger_spawn_enemyone", "shrikedrop"}, {duration = 10000.000000, offset = {11.936554,-24.599991,-1.613811}, up = Y_AXIS, front = NEG_Z_AXIS, target_type = ROOT, flags = POSITION + ORIENTATION + PARENT_CHILD}},
	{0.032000, ATTACH_ENTITY, {"camera_startup_02", "m09_npc_confed_marine_3"}, {duration = 6.500000, offset = {-2.128784,0.580786,1.597473}, up = Y_AXIS, front = NEG_Z_AXIS, target_type = ROOT, flags = POSITION + LOOK_AT}}
};"#;
        let s = Script::parse("e40_shrike_dropship", src).unwrap();
        // (sorted by time: m09_b's first)
        let EventKind::Attach(a) = &s.events[0].kind else { panic!() };
        assert_eq!((a.duration, a.flags, a.up, a.front, a.target_type), (6.5, flags::POSITION | flags::LOOK_AT, 1, 5, 0));
        assert!((a.offset - Vec3::new(-2.128784, 0.580786, 1.597473)).length() < 1e-6);
        assert_eq!(s.events[0].entities, vec!["camera_startup_02".to_string(), "m09_npc_confed_marine_3".to_string()]);
        let EventKind::Attach(a) = &s.events[1].kind else { panic!() };
        assert_eq!((a.duration, a.flags, a.target_part.as_deref()), (10000.0, flags::POSITION | flags::ORIENTATION | flags::PARENT_CHILD, None));
    }

    /// Codes 113 and 115 (`113, 2, ms, <part>, <bone>`): the duration and two names, `<null>` for
    /// none, as in all eight uses.
    #[test]
    fn reads_a_look_at() {
        let l = UserEvent::parse("113, 2, 3000, <null>, <null>").look().unwrap();
        assert_eq!(l, LookAt { ms: 3000, part: None, bone: None });
        let l = UserEvent::parse("115, 2, 13190, <null>, <Bip01 Head>").look().unwrap();
        assert_eq!((l.ms, l.part, l.bone.as_deref()), (13190, None, Some("Bip01 Head")));
        assert!(UserEvent::parse("111, 4, 1, 15000").look().is_none());
    }
}
