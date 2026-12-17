//! The campaign's missions (common/campaign-bf.xmb, #221): its squad, the extra marines that
//! stand in for missing members, and each mission's zones and objectives: what the game's flags
//! and its squad need. bf_play's use of it is src/bin/play_flags.rs and viewer/docs/campaign.md.
//! (The same file's level list for the front end and the briefings, with each level's name, id
//! and movies, is `character::CampaignLevel`.)
//!
//!   <campaign gameflags-schema="gameflags" h_1a468238="default-gameflags" h_e9d108ea="Brute Force">
//!     <squad-char char-id="tex" h_1b561f3f=..>               x4 (FUN_001a4640)
//!     <h_1f45a087 archetype-id="h_ef8787e4" h_1f07654b=.. h_1b561f3f=..>   x3, the marine types
//!     <level h_046391fd="h_e26b9b3e">                        a mission, by its gameflag id (m00)
//!       <h_1b8535f0 ..>                                      its front-end entry
//!       <zone file-name="tutorial" h_ed54d255="brutus hawk flint">  (FUN_001a3d40) <pre-movies>
//!       <primary-objectives PATH="h_0630ae70 h_e26b9b3e h_eaf792f4" display-id=.. h_f71c3e99="5000"/>
//!       <secondary-objectives ..>                            (FUN_0018d400)
//!       <credits Title="h_1c1550e2"><group heading=.. name=".."/>   (FUN_001891b0) the mission
//!                                                            title card's text (docs/cutscenes.md)
//!
//! The root's parser is FUN_001a4560, a level's FUN_001a4000.

use super::bxml::{Element, Value};
use super::hash::h;

/// The root's h_1a468238: the default game flags' file, without its .xmb (FUN_001a4560).
const H_FLAGS_FILE: u32 = 0x1A46_8238;
/// The extra squad members' element, h_1f45a087 (FUN_001a4640: archetype-id, h_1f07654b their
/// display name, h_1b561f3f), the campaign's +0x80..+0x84 list of 12-byte records.
const H_EXTRA: u32 = 0x1F45_A087;
/// A squad member's or extra's picture, h_1b561f3f (`<squad-char h_1b561f3f>`,
/// `<h_1f45a087 h_1b561f3f>`).
const H_PICTURE: u32 = 0x1B56_1F3F;
/// An extra's display name, h_1f07654b (`<h_1f45a087 h_1f07654b>`): a string id.
const H_EXTRA_NAME: u32 = 0x1F07_654B;
/// A level's mission id, h_046391fd (h_e26b9b3e "m00": the missions' gameflag folder name).
const H_MISSION_ID: u32 = 0x0463_91FD;
/// A zone's h_ed54d255: the squad members it doesn't have (the zone's +0x40..+0x44 list, read by
/// the session's +0xec and +0xf0).
const H_UNAVAILABLE: u32 = 0xED54_D255;
/// A level's credits block, h_f3751373 ("credits", recovered by hashing; the block FUN_000b8b40
/// hands the title card widget, record + 0x4c).
const H_CREDITS: u32 = 0xF375_1373;
/// The credits block's `Title`, 0x0bb9c4af ("Title"; FUN_001891b0 puts it at the block's +4): a
/// string id, the first line of the mission's title card.
const H_TITLE: u32 = 0x0BB9_C4AF;
/// An objective's cash, h_f71c3e99 (FUN_0018d400): the end screen's per-objective award.
const H_CASH: u32 = 0xF71C_3E99;
/// A level's front-end entry, h_1b8535f0 (`<h_1b8535f0 h_07f2f670=.. h_f590f443="1" Type=..>`, the
/// first child of each `<level>`).
const H_ENTRY: u32 = 0x1B85_35F0;
/// The entry's h_f590f443: the mission's day, an int the level parser's handler stores at the level
/// record's +0x14 (0x1a3fd8). SELECT MISSION shows it as "Day: n" (todo/27-saving-progress take05: the
/// tutorial 1, Rescue Brutus 3, Cemetery Gates 9 ... The Anvil 157); the campaign's saved progress is
/// the mission's 1-based index, not this day (0x7e9b0: #741/#742, `Campaign::mark_progress`).
const H_DAY: u32 = 0xF590_F443;

/// One of a mission's zones (a level archive).
#[derive(Clone, Debug, Default)]
pub struct Zone {
    /// file-name, lower case: the level archive (data/<file>.tgz)
    pub file: String,
    /// h_ed54d255: the squad members (squad-char ids) this zone doesn't have
    pub unavailable: Vec<u32>,
}

/// A mission objective (`<primary-objectives>` / `<secondary-objectives>`, FUN_0018d400).
#[derive(Clone, Debug, Default)]
pub struct Objective {
    /// primary (else secondary)
    pub primary: bool,
    /// PATH: its folder in the game flags (missions/<mission>/<objective>), holding `enabled`
    /// (bool) and `state` (int: 0 open, 1 completed, -1 failed)
    pub path: Vec<u32>,
    /// display-id: its line's string id
    pub text: u32,
    /// h_f71c3e99: its cash on the end screen (5000 and 1000 in the tutorial)
    pub cash: i64,
}

/// A mission (`<level>`).
#[derive(Clone, Debug, Default)]
pub struct Mission {
    /// h_046391fd: its id, the name of its gameflag folder (h_e26b9b3e "m00")
    pub id: u32,
    pub zones: Vec<Zone>,
    /// the `credits` block's `Title` (a string id; 0 none): the title card's first line. The
    /// tutorial's is h_1c1550e2 "Brute Force\n\nWelcome to the 23rd!", the others' their name's id
    /// (leads for #248).
    pub title: u32,
    /// its objectives, primary and secondary, in the file's order
    pub objectives: Vec<Objective>,
    /// its day (`H_DAY`, the level record's +0x14): 1 for the tutorial, 3 for Rescue Brutus; 0 when the
    /// entry hasn't one
    pub day: i64,
}

/// The campaign file (see the module notes).
#[derive(Clone, Debug, Default)]
pub struct Campaign {
    /// `<squad-char char-id>`: the squad's four types, in the file's order (tex, brutus, flint,
    /// hawk); the campaign's +0x5c list of 8-byte records
    pub squad: Vec<u32>,
    /// `<squad-char h_1b561f3f>`: each squad member's picture, in `squad`'s order
    pub squad_pictures: Vec<u32>,
    /// `<h_1f45a087 archetype-id>`: the types that fill a zone's missing members' places (the
    /// three Confed marine types), in order
    pub extras: Vec<u32>,
    /// `<h_1f45a087 h_1f07654b>`: each extra's display name (a string id), in `extras`' order
    pub extra_names: Vec<u32>,
    /// `<h_1f45a087 h_1b561f3f>`: each extra's picture, in `extras`' order
    pub extra_pictures: Vec<u32>,
    pub missions: Vec<Mission>,
    /// h_1a468238: the default game flags' file ("default-gameflags")
    pub flags_file: String,
}

/// A day's value (`H_DAY`): an int as the schema types it, or the decoder's untyped string read as one.
fn day_of(v: &Value) -> Option<i64> {
    v.as_i64().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok()))
}

/// A list attribute's names: the attribute repeated, one value per entry (as the BXML stores a
/// list: "brutus hawk flint" is three), or a List value; strings hashed as names.
fn names(e: &Element, k: u32) -> Vec<u32> {
    e.attrs.iter().filter(|(n, _)| *n == k).flat_map(|(_, v)| match v {
        Value::List(l) => l.iter().filter_map(|x| x.as_hash()).collect::<Vec<_>>(),
        v => v.as_hash().into_iter().collect(),
    }).filter(|&x| x != 0).collect()
}

impl Campaign {
    /// The campaign of campaign-bf.xmb's root.
    pub fn from_root(root: &Element) -> Campaign {
        let id = |e: &Element, k: u32| e.attr(k).and_then(|v| v.as_hash()).unwrap_or(0);
        let squad_chars: Vec<(u32, u32)> = root.children_named(h("squad-char"))
            .map(|c| (id(c, h("char-id")), id(c, H_PICTURE))).filter(|(x, _)| *x != 0).collect();
        let extras: Vec<(u32, u32, u32)> = root.children_named(H_EXTRA)
            .map(|c| (id(c, h("archetype-id")), id(c, H_EXTRA_NAME), id(c, H_PICTURE))).filter(|(x, _, _)| *x != 0).collect();
        Campaign {
            squad: squad_chars.iter().map(|&(x, _)| x).collect(),
            squad_pictures: squad_chars.iter().map(|&(_, p)| p).collect(),
            extras: extras.iter().map(|&(x, _, _)| x).collect(),
            extra_names: extras.iter().map(|&(_, n, _)| n).collect(),
            extra_pictures: extras.iter().map(|&(_, _, p)| p).collect(),
            missions: root.children_named(h("level")).map(|l| Mission {
                id: id(l, H_MISSION_ID),
                zones: l.children_named(h("zone")).map(|z| Zone {
                    file: z.attr(h("file-name")).and_then(|v| v.as_str()).unwrap_or("").to_lowercase(),
                    unavailable: names(z, H_UNAVAILABLE),
                }).collect(),
                title: l.children_named(H_CREDITS).next().map(|c| id(c, H_TITLE)).unwrap_or(0),
                objectives: l.children.iter().filter(|c| c.name == h("primary-objectives") || c.name == h("secondary-objectives"))
                    .map(|o| Objective {
                        primary: o.name == h("primary-objectives"),
                        path: names(o, h("PATH")),
                        text: id(o, h("display-id")),
                        cash: o.attr(H_CASH).and_then(|v| v.as_i64()).unwrap_or(0),
                    }).collect(),
                day: l.children_named(H_ENTRY).next().and_then(|e| e.attr(H_DAY)).and_then(day_of).unwrap_or(0),
            }).collect(),
            flags_file: root.attr(H_FLAGS_FILE).and_then(|v| v.as_str()).map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
                .unwrap_or_else(|| "default-gameflags".into()),
        }
    }

    /// The mission one of whose zones is the level archive `map` (any case), and that zone.
    pub fn mission_of(&self, map: &str) -> Option<(&Mission, &Zone)> {
        let map = map.to_lowercase();
        self.missions.iter().find_map(|m| m.zones.iter().find(|z| z.file == map).map(|z| (m, z)))
    }

    /// The mission one of whose zones has the name hash `zone` (the zone's file-name hashed as a name,
    /// any case: FUN_002383b0), and that zone: the session's +0xd4 (0x80b70) finds a mission so, and its
    /// +0xe8 (0x80e10) a zone. The campaign's zone to resume at is kept as such a hash (#741,
    /// src/bin/play_flags.rs `RESUME_ZONE`). None for 0 or a hash no zone has.
    pub fn zone_by_hash(&self, zone: u32) -> Option<(&Mission, &Zone)> {
        if zone == 0 {
            return None;
        }
        self.missions.iter().find_map(|m| m.zones.iter().find(|z| h(&z.file) == zone).map(|z| (m, z)))
    }

    /// The mission after `after` in the campaign: the session's +0x70 (0x84b60) takes the mission
    /// whose day is the least of those greater than its day (the file's next, as the days rise through
    /// it). None after the last (The Anvil).
    pub fn next_mission(&self, after: &Mission) -> Option<&Mission> {
        self.missions.iter().filter(|m| m.day > after.day).min_by_key(|m| m.day)
    }
}

impl Mission {
    /// The title card's second line for the zone whose level archive is `file`: its 1-based
    /// index among the mission's zones when it has more than one, else none (FUN_000b8b40: the
    /// zone vector's count, and a case-insensitive name match; 0 for a one-zone mission or no
    /// match).
    pub fn chapter_of(&self, file: &str) -> Option<usize> {
        let file = file.to_lowercase();
        if self.zones.len() < 2 {
            return None;
        }
        self.zones.iter().position(|z| z.file == file).map(|i| i + 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The names recovered by hashing match the constants.
    #[test]
    fn credits_names() {
        assert_eq!(h("credits"), H_CREDITS);
        assert_eq!(h("Title"), H_TITLE);
    }

    /// A mission with two or more zones numbers them from 1; a one-zone mission has no chapter.
    #[test]
    fn chapters() {
        let z = |f: &str| Zone { file: f.into(), unavailable: vec![] };
        let m = Mission { zones: vec![z("m01_a"), z("m01_b")], ..Mission::default() };
        assert_eq!(m.chapter_of("M01_B"), Some(2));
        assert_eq!(m.chapter_of("e34"), None);
        let one = Mission { zones: vec![z("e34")], ..Mission::default() };
        assert_eq!(one.chapter_of("e34"), None);
    }

    /// The days (#741): each `<level>`'s entry gives its mission's day, the next mission is the one of the
    /// least greater day (0x84b60), never a multiplayer level (day -1), none after the last; a zone is
    /// found by its file-name's hash in any case (0x80b70), and 0 finds none.
    #[test]
    fn days_and_zones() {
        let entry = |day: Value| Element { name: H_ENTRY, attrs: vec![(H_DAY, day)], ..Default::default() };
        let zone = |file: &str| Element { name: h("zone"), attrs: vec![(h("file-name"), Value::Str(file.into()))], ..Default::default() };
        let level = |id: u32, day: Value, zones: &[&str]| Element {
            name: h("level"), attrs: vec![(H_MISSION_ID, Value::Hash(id))],
            children: std::iter::once(entry(day)).chain(zones.iter().map(|f| zone(f))).collect(), ..Default::default()
        };
        let root = Element { name: h("campaign"), children: vec![
            level(h("m01"), Value::Int(3), &["M01_a", "M01_b"]),
            level(h("m00"), Value::Str("1".into()), &["tutorial"]),
            level(0, Value::Int(-1), &["mp1"]),
            level(h("e01"), Value::Int(9), &["E01"]),
        ], ..Default::default() };
        let c = Campaign::from_root(&root);
        assert_eq!(c.missions.iter().map(|m| m.day).collect::<Vec<_>>(), [3, 1, -1, 9]);
        let tutorial = &c.missions[1];
        assert_eq!(c.next_mission(tutorial).map(|m| m.id), Some(h("m01")));
        assert_eq!(c.next_mission(&c.missions[0]).map(|m| m.id), Some(h("e01")));
        assert!(c.next_mission(&c.missions[3]).is_none(), "the last has none after it");
        let (m, z) = c.zone_by_hash(0x1B65_A547).expect("m01_a's hash, take07b's resume zone");
        assert_eq!((m.id, z.file.as_str()), (h("m01"), "m01_a"));
        assert_eq!(c.zone_by_hash(h("M01_B")).map(|(_, z)| z.file.as_str()), Some("m01_b"));
        assert!(c.zone_by_hash(0).is_none() && c.zone_by_hash(h("m02_b")).is_none());
    }
}
