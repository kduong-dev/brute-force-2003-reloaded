//! The game flags (#221): the campaign's state as a tree of typed records, read and written by
//! path. The session keeps one tree per save slot (its vtable +0x210, 0x78d60); a new campaign's
//! comes from `common/default-gameflags.xmb` (campaign-bf.xmb's root names the file,
//! h_1a468238 "default-gameflags", with its schema `gameflags`). bf_play's use of it is
//! src/bin/play_flags.rs and viewer/docs/campaign.md.
//!
//!   <gameflags-file>
//!     <campaign> <shadoon-look default="-4" value="-4"/> <save-game> <character-1> ...
//!     <tex> <h_03761692 default="false" value="false"/> </tex>   (and hawk, brutus, flint, the
//!                                                                 three Confed marine types)
//!     <h_0630ae70> <h_e26b9b3e> <h_eaf792f4> <enabled default="true" value="true"/>
//!                                            <state default="0" value="0"/>   (missions/m00/..)
//!
//! A folder is an element with children; a record is one with `value` and `default`, its type
//! the schema's (float-gameflag, int-gameflag, boolean-gameflag: the BXML values come typed). The
//! game's records are 16 bytes, {name hash, value +4, default +8, type +0xc: 1 float, 2 int,
//! 3 bool}, in a vector per folder (+0x14..+0x18), found name by name (FUN_000782c0,
//! FUN_00077da0); read as a float by FUN_00077e80, as an int by FUN_00077e00, as a bool by
//! FUN_00077e40, and written by FUN_00077eb0.

use super::bxml::{Element, Value};
use super::hash::h;

/// A record's value (or default) as its type stores it (the record's +0xc: 1 float, 2 int,
/// 3 bool).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FlagValue {
    Float(f32),
    Int(i32),
    Bool(bool),
}

/// FUN_00077eb0's test for a bool: a float under this (absolute) writes false.
const BOOL_EPSILON: f32 = 1e-6;

impl FlagValue {
    /// As a float (FUN_00077e80): an int as it is, a bool 1 or 0.
    pub fn as_f32(self) -> f32 {
        match self {
            FlagValue::Float(v) => v,
            FlagValue::Int(v) => v as f32,
            FlagValue::Bool(b) => if b { 1.0 } else { 0.0 },
        }
    }

    /// As an int (FUN_00077e00): a float truncated, a bool 1 or 0.
    pub fn as_int(self) -> i32 {
        match self {
            FlagValue::Float(v) => v as i32,
            FlagValue::Int(v) => v,
            FlagValue::Bool(b) => b as i32,
        }
    }

    /// As a bool (FUN_00077e40): a float truncated to an int, then not 0; an int not 0.
    pub fn as_bool(self) -> bool {
        match self {
            FlagValue::Float(v) => v as i32 != 0,
            FlagValue::Int(v) => v != 0,
            FlagValue::Bool(b) => b,
        }
    }

    /// `v` as this record's type stores it (FUN_00077eb0): a float as it is, an int truncated,
    /// a bool true unless |v| is under 1e-6.
    pub fn with(self, v: f32) -> FlagValue {
        match self {
            FlagValue::Float(_) => FlagValue::Float(v),
            FlagValue::Int(_) => FlagValue::Int(v as i32),
            FlagValue::Bool(_) => FlagValue::Bool(v.abs() >= BOOL_EPSILON),
        }
    }

    /// The value as Reloaded's save files write it (#738, src/bin/play_saves.rs): a bool `true` /
    /// `false`, an int as it is, a float in the fewest digits that read back as the same number,
    /// with its decimal point (`1.0`: as TOML reads a float, and as play_settings.rs writes one).
    pub fn show(self) -> String {
        match self {
            FlagValue::Bool(b) => b.to_string(),
            FlagValue::Int(v) => v.to_string(),
            FlagValue::Float(v) => {
                let text = v.to_string();
                if text.contains(['.', 'e', 'E', 'N', 'i']) { text } else { text + ".0" }
            }
        }
    }

    /// A save file's text as a value of this record's type (`show`'s, or a hand edit's), or what
    /// is wrong with it: a bool `true` / `false` or `1` / `0`, any case; an int a whole number of
    /// 32 bits (one above `i32::MAX` is the same bits, as a name hash an int record keeps reads
    /// unsigned: FUN_00084230's archetypes, `write_int`) or a name hash `h_xxxxxxxx`; a float any
    /// finite number.
    pub fn parse_as(self, text: &str) -> Result<FlagValue, String> {
        let text = text.trim();
        match self {
            FlagValue::Bool(_) => match text.to_ascii_lowercase().as_str() {
                "true" | "1" => Ok(FlagValue::Bool(true)),
                "false" | "0" => Ok(FlagValue::Bool(false)),
                _ => Err("not true or false".into()),
            },
            FlagValue::Int(_) => {
                if let Some(n) = hash_text(text) {
                    return Ok(FlagValue::Int(n as i32));
                }
                match text.parse::<i64>() {
                    // (a negative number's low 32 bits are its own i32; one up to u32::MAX is a hash's bits)
                    Ok(v) if (i64::from(i32::MIN)..=i64::from(u32::MAX)).contains(&v) => Ok(FlagValue::Int(v as u32 as i32)),
                    _ => Err("not a whole number of 32 bits, or a name hash h_xxxxxxxx".into()),
                }
            }
            FlagValue::Float(_) => text.parse::<f32>().ok().filter(|v| v.is_finite()).map(FlagValue::Float).ok_or_else(|| "not a number".into()),
        }
    }

    /// The data's value as a record: a bool, an int or a float as the schema typed it (a string,
    /// as the decoder leaves an untyped one, read as a number or true / false).
    fn from_value(v: &Value) -> Option<FlagValue> {
        match v {
            Value::Bool(b) => Some(FlagValue::Bool(*b)),
            Value::Int(i) => Some(FlagValue::Int(*i as i32)),
            Value::Float(f) => Some(FlagValue::Float(*f as f32)),
            Value::Str(s) => {
                let s = s.trim();
                match s {
                    "true" => Some(FlagValue::Bool(true)),
                    "false" => Some(FlagValue::Bool(false)),
                    _ => s.parse::<i32>().map(FlagValue::Int).ok().or_else(|| s.parse::<f32>().ok().map(FlagValue::Float)),
                }
            }
            _ => None,
        }
    }
}

impl std::fmt::Display for FlagValue {
    /// For logs: a bool as true / false, an int as it is, a float with what it needs.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FlagValue::Float(v) => write!(f, "{v}"),
            FlagValue::Int(v) => write!(f, "{v}"),
            FlagValue::Bool(b) => write!(f, "{b}"),
        }
    }
}

/// A node of the tree: a folder of named nodes, in the file's order, or a record.
#[derive(Clone, Debug, PartialEq)]
pub enum FlagNode {
    Folder(Vec<(u32, FlagNode)>),
    Record { value: FlagValue, default: FlagValue },
}

/// A flag tree (see the module notes).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GameFlags {
    root: Vec<(u32, FlagNode)>,
}

/// A path's node among `nodes` (FUN_000782c0 / FUN_00077da0: name by name from the top).
fn find<'a>(nodes: &'a [(u32, FlagNode)], path: &[u32]) -> Option<&'a FlagNode> {
    let (first, rest) = path.split_first()?;
    let node = &nodes.iter().find(|(n, _)| n == first)?.1;
    match (rest.is_empty(), node) {
        (true, n) => Some(n),
        (false, FlagNode::Folder(c)) => find(c, rest),
        (false, FlagNode::Record { .. }) => None,
    }
}

/// `find`, for writing.
fn find_mut<'a>(nodes: &'a mut [(u32, FlagNode)], path: &[u32]) -> Option<&'a mut FlagNode> {
    let (first, rest) = path.split_first()?;
    let node = &mut nodes.iter_mut().find(|(n, _)| n == first)?.1;
    match (rest.is_empty(), node) {
        (true, n) => Some(n),
        (false, FlagNode::Folder(c)) => find_mut(c, rest),
        (false, FlagNode::Record { .. }) => None,
    }
}

/// An element as a node: a record when it has a `value` or a `default`, else a folder of its
/// children.
fn node(e: &Element) -> FlagNode {
    let value = e.attr(h("value")).and_then(FlagValue::from_value);
    let default = e.attr(h("default")).and_then(FlagValue::from_value);
    match (value, default) {
        (Some(v), Some(d)) => FlagNode::Record { value: v, default: d },
        (Some(v), None) | (None, Some(v)) => FlagNode::Record { value: v, default: v },
        (None, None) => FlagNode::Folder(e.children.iter().map(|c| (c.name, node(c))).collect()),
    }
}

impl GameFlags {
    /// The tree of a flags file's root (`<gameflags-file>`).
    pub fn from_root(root: &Element) -> GameFlags {
        GameFlags { root: root.children.iter().map(|c| (c.name, node(c))).collect() }
    }

    /// Whether the tree has nothing (no flags file was read).
    pub fn is_empty(&self) -> bool {
        self.root.is_empty()
    }

    /// The record at `path`: its value and default; None when the path isn't a record.
    pub fn get(&self, path: &[u32]) -> Option<(FlagValue, FlagValue)> {
        match find(&self.root, path)? {
            FlagNode::Record { value, default } => Some((*value, *default)),
            FlagNode::Folder(_) => None,
        }
    }

    /// The value at `path`, None without such a record.
    pub fn value(&self, path: &[u32]) -> Option<FlagValue> {
        self.get(path).map(|(v, _)| v)
    }

    /// Whether `path` is a folder of the tree (not a record, and not missing): a save file's line
    /// that names one is a mistake, not a later build's flag (#738, play_saves.rs `read_flags`).
    pub fn is_folder(&self, path: &[u32]) -> bool {
        matches!(find(&self.root, path), Some(FlagNode::Folder(_)))
    }

    /// Writes `v` to the record at `path` as its type stores it (FUN_00077eb0): its value before
    /// and after, None without such a record (the game writes nothing then).
    pub fn write(&mut self, path: &[u32], v: f32) -> Option<(FlagValue, FlagValue)> {
        match find_mut(&mut self.root, path)? {
            FlagNode::Record { value, .. } => {
                let old = *value;
                *value = old.with(v);
                Some((old, *value))
            }
            FlagNode::Folder(_) => None,
        }
    }

    /// Writes the whole number `v` to the record at `path` as FUN_00081550 and FUN_00084230 store
    /// one (a name hash in an int record, the save-game slots' archetype): an int as it is, a
    /// float as the unsigned number, a bool `v` not 0. Its value before and after, None without
    /// such a record.
    pub fn write_int(&mut self, path: &[u32], v: i32) -> Option<(FlagValue, FlagValue)> {
        match find_mut(&mut self.root, path)? {
            FlagNode::Record { value, .. } => {
                let old = *value;
                *value = match old {
                    FlagValue::Int(_) => FlagValue::Int(v),
                    FlagValue::Float(_) => FlagValue::Float(v as u32 as f32),
                    FlagValue::Bool(_) => FlagValue::Bool(v != 0),
                };
                Some((old, *value))
            }
            FlagNode::Folder(_) => None,
        }
    }

    /// Puts `v` in the record at `path` as the record's own type keeps it (a bool record takes it as a
    /// bool, an int record as an int, a float record as a float: FUN_00077e40, FUN_00077e00 and
    /// FUN_00077e80's readings), exactly when `v` is of that type already (`parse_as` makes it so):
    /// how a save file's value goes back into a tree (#738, play_saves.rs). Its value before and
    /// after, None without such a record.
    pub fn set(&mut self, path: &[u32], v: FlagValue) -> Option<(FlagValue, FlagValue)> {
        match find_mut(&mut self.root, path)? {
            FlagNode::Record { value, .. } => {
                let old = *value;
                *value = match old {
                    FlagValue::Bool(_) => FlagValue::Bool(v.as_bool()),
                    FlagValue::Int(_) => FlagValue::Int(v.as_int()),
                    FlagValue::Float(_) => FlagValue::Float(v.as_f32()),
                };
                Some((old, *value))
            }
            FlagNode::Folder(_) => None,
        }
    }

    /// Makes `path` a record of `default`'s type, adding the folders on the way and the record (at
    /// the end of its folder) when the tree has none (#742: common/default-gameflags has no
    /// `campaign/mission-results`, the game adds it with the first mission's result). A path that
    /// is already a record (whatever its type) or that runs through one isn't made: false. The new
    /// record's default is its value, so a save writes it only once something sets it.
    pub fn ensure(&mut self, path: &[u32], default: FlagValue) -> bool {
        fn make(nodes: &mut Vec<(u32, FlagNode)>, path: &[u32], default: FlagValue) -> bool {
            let Some((first, rest)) = path.split_first() else { return false };
            if rest.is_empty() {
                match nodes.iter_mut().find(|(n, _)| n == first) {
                    Some((_, FlagNode::Record { .. })) => true,
                    Some((_, FlagNode::Folder(_))) => false,
                    None => {
                        nodes.push((*first, FlagNode::Record { value: default, default }));
                        true
                    }
                }
            } else {
                let at = match nodes.iter().position(|(n, _)| n == first) {
                    Some(at) => at,
                    None => {
                        nodes.push((*first, FlagNode::Folder(Vec::new())));
                        nodes.len() - 1
                    }
                };
                match &mut nodes[at].1 {
                    FlagNode::Folder(children) => make(children, rest, default),
                    FlagNode::Record { .. } => false,
                }
            }
        }
        make(&mut self.root, path, default)
    }

    /// Sets the record at `path` back to its default (the record's +4 = its +8, as FUN_00082040
    /// and FUN_00083fb0 do): its value before and after.
    pub fn reset(&mut self, path: &[u32]) -> Option<(FlagValue, FlagValue)> {
        match find_mut(&mut self.root, path)? {
            FlagNode::Record { value, default } => {
                let old = *value;
                *value = *default;
                Some((old, *value))
            }
            FlagNode::Folder(_) => None,
        }
    }

    /// Every record under `path` (the whole tree for an empty one) with its full path, in the
    /// file's order.
    pub fn records(&self, path: &[u32]) -> Vec<(Vec<u32>, FlagValue, FlagValue)> {
        fn walk(nodes: &[(u32, FlagNode)], at: &mut Vec<u32>, out: &mut Vec<(Vec<u32>, FlagValue, FlagValue)>) {
            for (n, node) in nodes {
                at.push(*n);
                match node {
                    FlagNode::Record { value, default } => out.push((at.clone(), *value, *default)),
                    FlagNode::Folder(c) => walk(c, at, out),
                }
                at.pop();
            }
        }
        let mut out = vec![];
        let mut at = path.to_vec();
        match path.is_empty() {
            true => walk(&self.root, &mut at, &mut out),
            false => match find(&self.root, path) {
                Some(FlagNode::Folder(c)) => walk(c, &mut at, &mut out),
                Some(FlagNode::Record { value, default }) => out.push((at, *value, *default)),
                None => {}
            },
        }
        out
    }
}

/// A name hash written as text, `h_xxxxxxxx` (eight hex digits, any case), as the decoder and the
/// logs write a name nobody has recovered: the hash, else None.
pub fn hash_text(text: &str) -> Option<u32> {
    let digits = text.strip_prefix("h_").or_else(|| text.strip_prefix("H_"))?;
    if digits.len() != 8 || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(digits, 16).ok()
}

/// The flag trees' names that are known, for Reloaded's save files (#738, src/bin/play_saves.rs:
/// a record's path is written with them) and anything else that shows a path. Each is hashed to
/// the name hash it stands for (`name_of`), so a name written for a hash reads back as that hash.
/// Most are the decoder's (tools/xmb_names.txt) for the element names of common's
/// default-gameflags.xmb and default-global-gameflags.xmb, `missions`, `max-score` and most of the
/// missions' folders among them (the folders are the missions' own names, campaign-bf's `<level
/// h_046391fd>`: `e01`, `m02` ... `m14` for The Anvil h_e0636e66), less its three collisions there:
/// h_1a98de0a decodes as `shadoon-look` and is `difficulty-setting` (0x401f60, the path
/// FUN_000f13c0 writes), cash's h_088e0ce7 decodes as `control-terrorist` and is `entry-4`
/// (FUN_000846b0's "entry-%d", 0x40dbd4), and medals' h_1efff050 decodes as `arguments-drop`,
/// its own name not recovered (todo/27-saving-progress/leads.md §1.3). The names file hasn't the
/// rest: `unlocked`, `cash`, `mission-results`, `best-score`, `medals` and the cut type
/// `mp_mutant2`, recovered by hashing for #27 (leads §1.1, §1.3, §4.1); the folders `m00` (the
/// tutorial, h_e26b9b3e) and `m01`, recovered by hashing for #738; and the cut roster's
/// `mp_edward_kingman` and `mp_subversive_marine` (bf/character_class.rs). The numbered ones are
/// `NUMBERED`'s.
const NAMES: &[&str] = &[
    // the campaign's folder and its records
    "campaign", "difficulty-setting", "save-game", "archetype", "weapon-one", "weapon-two", "current-weapon", "hit-points", "squad",
    "inventory", "item-count", "amount", "key", "cash", "dna-archetype", "mission-results", "best-score", "max-score", "medals",
    // the member flags' folders
    "tex", "hawk", "brutus", "flint",
    // the missions, their objectives, and what each objective keeps
    "missions", "m00", "m01", "e01", "m02", "e05", "m03", "e06", "m04", "m05", "e16", "e23", "m07", "e13", "m08", "m09", "e34", "e40",
    "m14", "num-brief", "support-marines", "save-shaman", "save-marines", "save-colonist", "open-main", "kill-supermutant",
    "kill-shaman", "kill-shadoon", "kill-priest", "kill-kingman", "investigate-spire", "identification-move", "get-data", "state",
    "enabled",
    // default-global-gameflags: unlocked/characters/<type>
    "unlocked", "characters", "mp_tex", "mp_brutus", "mp_flint", "mp_hawk", "mp_mutant", "mp_mutant2", "mp_supermutant", "mp_terrorist",
    "mp_edward_kingman", "mp_subversive_marine",
];

/// The numbered names of the trees, as the game makes them with a format: the save-game slots
/// `character-%d` 1-4 (0x40dbe8), the squad's items `item-%d` 1-30 (default-gameflags'
/// thirty) and the cash entries `entry-%d` 1-12 (0x40dbd4).
const NUMBERED: [(&str, u32); 3] = [("character-", 4), ("item-", 30), ("entry-", 12)];

/// The known name of a flag tree's name hash (`NAMES`, `NUMBERED`), None for one nobody has
/// recovered (written `h_xxxxxxxx`).
pub fn name_of(n: u32) -> Option<&'static str> {
    static TABLE: std::sync::OnceLock<std::collections::HashMap<u32, String>> = std::sync::OnceLock::new();
    let table = TABLE.get_or_init(|| {
        let mut t: std::collections::HashMap<u32, String> = NAMES.iter().map(|s| (h(s), s.to_string())).collect();
        for (prefix, count) in NUMBERED {
            for k in 1..=count {
                let s = format!("{prefix}{k}");
                t.insert(h(&s), s);
            }
        }
        t
    });
    table.get(&n).map(String::as_str)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A bool record's value, for `parse_as`.
    const BOOL: FlagValue = FlagValue::Bool(false);
    /// An int record's.
    const INT: FlagValue = FlagValue::Int(0);
    /// A float record's.
    const FLOAT: FlagValue = FlagValue::Float(0.0);

    /// What `show` writes `parse_as` reads back as the same value, of every type and at the ends
    /// of an int's range; a hand edit's other spellings read as the type stores them, and what isn't
    /// one is said.
    #[test]
    fn a_value_shown_reads_back_as_itself() {
        for v in [FlagValue::Bool(true), FlagValue::Bool(false), FlagValue::Int(0), FlagValue::Int(-4), FlagValue::Int(i32::MAX), FlagValue::Int(i32::MIN),
                  FlagValue::Int(0xE0D7_811Bu32 as i32), FlagValue::Float(0.5), FlagValue::Float(-3.0), FlagValue::Float(1e-7), FlagValue::Float(123456.79)] {
            let text = v.show();
            assert_eq!(v.parse_as(&text), Ok(v), "{text}");
        }
        assert_eq!((FlagValue::Float(2.0).show(), FlagValue::Int(2).show(), FlagValue::Bool(true).show()), ("2.0".into(), "2".into(), "true".into()));
        // the other spellings: 1 / 0 and any case for a bool, a hash or its unsigned number for an int, a whole number for a float
        assert_eq!((BOOL.parse_as(" 1 "), BOOL.parse_as("FALSE")), (Ok(FlagValue::Bool(true)), Ok(FlagValue::Bool(false))));
        assert_eq!(INT.parse_as("h_e0d7811b"), Ok(FlagValue::Int(0xE0D7_811Bu32 as i32)));
        assert_eq!(INT.parse_as("3772219675"), Ok(FlagValue::Int(0xE0D7_811Bu32 as i32)), "a hash's bits read unsigned");
        assert_eq!(FLOAT.parse_as("4"), Ok(FlagValue::Float(4.0)));
        for (record, bad) in [(BOOL, "yes"), (BOOL, "2"), (INT, "1.5"), (INT, "4294967296"), (INT, "-2147483649"), (INT, "h_123"), (INT, "x"), (FLOAT, "nan"),
                              (FLOAT, "inf"), (FLOAT, "1e99"), (FLOAT, "")] {
            assert!(record.parse_as(bad).is_err(), "{record:?} {bad}");
        }
    }

    /// `set` keeps the record's type (a bool record given an int is a bool), says what it was, and
    /// writes nothing without a record there.
    #[test]
    fn set_keeps_the_records_type() {
        let record = |name: &str, v: Value| Element { name: h(name), attrs: vec![(h("default"), v.clone()), (h("value"), v)], ..Default::default() };
        let root = Element {
            name: h("gameflags-file"),
            children: vec![Element { name: h("campaign"), children: vec![record("difficulty-setting", Value::Int(-4)), record("brave", Value::Bool(false))], ..Default::default() }],
            ..Default::default()
        };
        let mut flags = GameFlags::from_root(&root);
        let at = |n: &str| [h("campaign"), h(n)];
        assert_eq!(flags.set(&at("difficulty-setting"), FlagValue::Int(4)), Some((FlagValue::Int(-4), FlagValue::Int(4))));
        assert_eq!(flags.set(&at("brave"), FlagValue::Int(7)), Some((FlagValue::Bool(false), FlagValue::Bool(true))));
        assert_eq!(flags.set(&[h("campaign")], FlagValue::Int(1)), None, "a folder isn't a record");
        assert!(flags.is_folder(&[h("campaign")]) && !flags.is_folder(&at("brave")) && !flags.is_folder(&at("nothing")));
        assert_eq!(flags.set(&at("nothing"), FlagValue::Int(1)), None);
        assert_eq!(flags.get(&at("difficulty-setting")), Some((FlagValue::Int(4), FlagValue::Int(-4))), "the default stays");
    }

    /// `ensure` adds a record the defaults haven't (a campaign's mission results), at the end of its
    /// folder, with its default its value; a second call keeps it, a folder or a path through a
    /// record isn't made, and the record is a normal one for `set` after.
    #[test]
    fn ensure_adds_a_record_the_tree_lacks() {
        let record = |name: &str, v: Value| Element { name: h(name), attrs: vec![(h("default"), v.clone()), (h("value"), v)], ..Default::default() };
        let root = Element { name: h("gameflags-file"), children: vec![Element {
            name: h("campaign"), children: vec![record("progress", Value::Int(0))], ..Default::default()
        }], ..Default::default() };
        let mut flags = GameFlags::from_root(&root);
        let path = [h("campaign"), h("mission-results"), h("m02"), h("medals"), h("bit")];
        assert!(flags.ensure(&path, FlagValue::Bool(false)));
        assert_eq!(flags.get(&path), Some((FlagValue::Bool(false), FlagValue::Bool(false))));
        assert!(flags.ensure(&path, FlagValue::Bool(true)), "a record already there is kept");
        assert_eq!(flags.get(&path), Some((FlagValue::Bool(false), FlagValue::Bool(false))));
        assert_eq!(flags.set(&path, FlagValue::Bool(true)), Some((FlagValue::Bool(false), FlagValue::Bool(true))));
        assert!(!flags.ensure(&[h("campaign"), h("progress"), h("below")], FlagValue::Int(1)), "a path through a record");
        assert!(!flags.ensure(&[h("campaign"), h("mission-results")], FlagValue::Int(1)), "a folder isn't replaced");
    }

    /// Every known name hashes to the hash it is known for (so a path written with names reads
    /// back), is one word a save file's key can hold, and none is there twice; the collisions the
    /// decoder makes in these trees aren't among them; `hash_text` reads only eight hex digits.
    #[test]
    fn the_known_names_read_back() {
        let mut seen = std::collections::HashSet::new();
        for name in NAMES.iter().map(|s| s.to_string()).chain(NUMBERED.iter().flat_map(|(p, n)| (1..=*n).map(move |k| format!("{p}{k}")))) {
            assert_eq!(name_of(h(&name)), Some(name.as_str()), "{name}");
            assert!(seen.insert(h(&name)), "{name} twice (or a collision)");
            assert!(!name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') && hash_text(&name).is_none(), "{name}");
        }
        assert_eq!(name_of(0x1A98_DE0A), Some("difficulty-setting"), "not the decoder's shadoon-look");
        assert_eq!(name_of(0x088E_0CE7), Some("entry-4"), "not the decoder's control-terrorist");
        assert_eq!(name_of(0x1EFF_F050), None, "medals' bit 5: not recovered (the decoder's arguments-drop is a collision)");
        assert_eq!((name_of(0x0630_AE70), name_of(0xE26B_9B3E), name_of(0x15A3_0A10)), (Some("missions"), Some("m00"), Some("e01")));
        assert_eq!(hash_text("h_0A6dE845"), Some(0x0A6D_E845));
        for bad in ["h_0a6de84", "h_0a6de8456", "h_0a6de84g", "x_0a6de845", "0a6de845", "h_"] {
            assert_eq!(hash_text(bad), None, "{bad}");
        }
    }
}
