//! The static scenery every level places (#185): what the test map's scenery menu
//! (play_testscenery.rs) offers, read from the level archives without loading their levels
//! (`scan_all`), and a picked piece's archive loaded on its own to build it from
//! (`Game::load_scenery`).
//!
//! Which placements are static scenery: a level file's `<game-object>` whose object type
//! (h_ff8051ee) has `<base object-type>` 2, OT_STATIC_GEOMETRY by the game's OT_ name table
//! (0x3be87c, {length, name, value} entries: 0 OT_BODY, 3 OT_CHARACTER, 23 OT_COMPOUND_TYPE ...),
//! and a mesh archetype (`mesh-name`). The game fixes such an object's physics bodies in place (its
//! parts on fixed joints, h_0fb850ce, at 100 x the type's mass) and never puts it on the world's
//! list of objects that move (FUN_001590a0: object types 2, 26 OT_PLATFORM and 31
//! OT_WORLDBUTTON). Left out of those are the types that break: a non-empty debris list
//! (h_197caf14, `Game::breakable`), queued when their hitpoints run out (FUN_00157260): the object
//! menu's kind (play_scenery.rs).
//!
//! The doors and gates are listed with the rest (#1001): a placed one stands still, as scenery, shut
//! as its level places it or open (`Piece::open`). The level doors are what the door machinery moves
//! (level_scene.rs `Door`): the data flags none of them, so a piece is a door by what its parts do.
//! Its type isn't one that's used (a reticule action, h_e92285dc, of 0: only the special-use panel
//! h_effacfe2 of these has one), its archetype has a part on a sliding joint (h_fd8f670c), or on a
//! transform joint or a hinge while an anim-trigger of the level plays an object of the type once
//! (`Played`: the doors open and close; a looped prop only turns), and a clip of its animation set
//! moves a part on its root. The open pose is where that clip ends (`level_scene::open_pose`); shut
//! is the placed one. A level that places a door and never plays it takes the pose from one that
//! does (`share_poses`). The editor's browser lists these, but for three things that have a door
//! (`NOT_DOORS`), with a few pieces that stand one way only (`STILL_DOORS`), both listed sets
//! (`Piece::is_door`).
//!
//! Every other model a level places has an element of its own (characters, pickups, weapons,
//! liquids h_04366a6a, world buttons h_16f22d4b, platforms, turrets), and its other
//! game-objects are OT_BODY (object-type 0, loose bodies: 77 in all). Counted in the 53 level
//! files: 23,670 game-objects, 19,765 of them listed (3,823 break; 5 are h_00629a1b, which slides
//! and is no door), of 680 object types; 2 (mp3) to 82 (m03_b) types a level, 2,447 counted level
//! by level, 71 of those doors (205 placements).
//!
//! A level's static scenery is drawn from its own archive (each of the 53 checked): its objects,
//! materials, textures and collision surfaces, but for two of common's types (placed in m02_a,
//! m04_a, m04_c, m05_b and m05_y: common's objects, as the game looks types up in common's
//! library first, the level file's `<data-libraries>` "common <level>") and 16 references to
//! common's textures (m01_a, m05_a, m05_b).

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;

use bevy::math::Vec3;
use bevy::transform::components::Transform;

use super::archive::Archive;
use super::bxml::{self, Element, SchemaSet};
use super::character::{Game, H_PHYSICS, H_PHYSICS_NAME};
use super::hash::h;
use super::triggers;
use super::weapon::{HINGE_JOINT, TRANSFORM_JOINT};
use crate::level_scene::{open_pose, Played};

/// A placement's object type (`<game-object h_ff8051ee=..>`, level.rs's H_TYPE).
const H_TYPE: u32 = 0xFF80_51EE;
/// `<base object-type>` OT_STATIC_GEOMETRY (the OT_ name table 0x3be87c; FUN_001590a0's 2).
pub const OT_STATIC_GEOMETRY: i64 = 2;
/// A type's debris list (h_197caf14): it breaks (character.rs `ObjectType::debris`).
const H_DEBRIS_LIST: u32 = 0x197C_AF14;
/// A type's reticule action, `h_e92285dc` on its entry (RACT_: 0 none, 1 use, 2 pickup, 3 lock, 6
/// special use; triggers.rs reads the same attribute of its property triggers): a type that's used
/// (the special-use panel h_effacfe2 has 1, the doors 0) is no door.
const H_RETICULE: u32 = 0xE922_85DC;
/// An archetype's parts (`<h_e487418a><PART part-name archetype-name>`) and the joints that place
/// them (`<h_151ace78 child-part><h_002cbac5 Type><parent-point><child-point>`), as
/// weapon.rs reads them.
const H_PARTS: u32 = 0xE487_418A;
const H_JOINT: u32 = 0x151A_CE78;
/// A sliding joint's type: door and gate leaves (weapon.rs's SLIDING_JOINT).
const SLIDING_JOINT: u32 = 0xFD8F_670C;
/// An archetype's bounding radius (m), `h_1ab09530` (0 on a compound: its parts carry theirs).
const H_RADIUS: u32 = 0x1AB0_9530;
/// At most this many archives are read at once (`scan_all`): each holds its level file parsed,
/// a few MB to tens of MB, so the scan's peak stays bounded on a many-core PC.
const SCAN_THREADS: usize = 8;

/// The door and gate pieces with no open pose, which stand one way only, that the map editor's
/// browser lists with the doors (#1001, the product owner's request). The data flags no type as a
/// door and names none, so these are a listed set: m09's blade doors (h_1a4f0280, h_084163ac,
/// h_13483216: viewer/docs/maps/doors-and-gates.md; a level loops their axes) and, picked by eye
/// from the pieces' pictures and where the levels put them (Reloaded's own choice), m01's and
/// m05's wooden door h_f0878caa and the Shrike round hatches h_16c3f73b and h_f25ad02d, which close
/// tunnel mouths. Not the metal wall panels h_1f45a80b and h_f8803ac5, which look like gates: the
/// levels line them up as fences.
pub const STILL_DOORS: [u32; 6] = [0x1A4F_0280, 0x0841_63AC, 0x1348_3216, 0xF087_8CAA, 0x16C3_F73B, 0xF25A_D02D];

/// The pieces with an open pose that the browser doesn't list with the doors (#1001's review, the
/// product owner's decision: Reloaded's own choice): things with a door rather than doors, e10's
/// 55 m dropship h_1e50b5e0, whose ramp is its door, m07_c's 55 m dome h_0942805a and the wooden hut
/// h_0d8aa8f7 (m01_a's, sdm_e10's and m05_y's). They stand open like any door (`Piece::open`) and
/// stay in their levels' categories.
pub const NOT_DOORS: [u32; 3] = [0x1E50_B5E0, 0x0942_805A, 0x0D8A_A8F7];

/// A static scenery type one level places (see the module's rule).
#[derive(Clone, Debug)]
pub struct Piece {
    /// its object type (`<base name>`)
    pub kind: u32,
    /// its mesh archetype
    pub archetype: u32,
    /// how many the level places
    pub placed: u32,
    /// its parts (1 for an archetype of one mesh)
    pub parts: u32,
    /// how far across it is (m): twice its bounding radius about its origin, each part's
    /// radius (h_1ab09530) plus how far its joint puts it out
    pub size: f32,
    /// whether a part names a collision surface (without one it's walked and shot through, as
    /// in its level: grass, hanging cables)
    pub solid: bool,
    /// its archetype is common's (two types, see the module's notes): built from common.tgz,
    /// not from the level's archive
    pub common: bool,
    /// a door's open pose (#1001, see the module's rule): where each of the parts that move stands,
    /// (part name, its place in the object's frame), from its level's animation set
    /// (`level_scene::open_pose`); None for a piece that stands one way only (`STILL_DOORS` among them)
    pub open: Option<Arc<Vec<(u32, Transform)>>>,
    /// the light-usage (h_1eb6a442 on the `<game-object>`, level.rs `Placement::light_usage`: the
    /// LU_ table 0x3bf954) the level gives it most often, which the wrapper material's draw 0x9f3c0
    /// reads to pick a pair for its parts (FUN_000dcc10): 1 indoor, 2 outdoor, 3 by its geosets, 0
    /// none (the outdoor pair). A tie goes to the higher value (`most_used`: the demo's choice). How
    /// the map editor's scenery menu lights the piece "as its level" (#705)
    pub light_usage: u8,
}

impl Piece {
    /// Whether the editor's browser lists the piece with the doors and gates (#1001): one that can
    /// stand open (`open`), but for `NOT_DOORS`, or one of `STILL_DOORS`, which can't.
    pub fn is_door(&self) -> bool {
        self.open.is_some() && !NOT_DOORS.contains(&self.kind) || STILL_DOORS.contains(&self.kind)
    }
}

/// The light-usage a type is placed with most often (`Piece::light_usage`) of the tally `counts`
/// (each light-usage value's count): a tie goes to the higher value. The tie-break is the demo's
/// choice, nothing in the game picks one (the game lights each placement by its own): 20 of the
/// levels' types tie in their level (decompiled/xml levels-*.xml, counted for #705's review), each
/// between LU_GEOSET (3) and another value, so each takes its geosets' own flags.
fn most_used(counts: &HashMap<u8, u32>) -> u8 {
    counts.iter().max_by_key(|(&lu, &n)| (n, lu)).map_or(0, |(&lu, _)| lu)
}

/// An objecttypes entry as the scan reads it: its `<base object-type>`, mesh archetype and
/// whether it breaks.
#[derive(Clone, Copy)]
struct TypeInfo {
    object_type: i64,
    mesh: u32,
    breaks: bool,
    usable: bool,
}

/// Object types and archetypes by name: common's, which every level falls back on.
#[derive(Default)]
struct Library {
    types: HashMap<u32, TypeInfo>,
    archetypes: HashMap<u32, Element>,
}

/// An element's `name` (0 without one).
fn name_of(e: &Element) -> u32 {
    e.attr(h("name")).and_then(|v| v.as_hash()).unwrap_or(0)
}

/// An objecttypes file's entries that carry `<base object-type>`: (type name, what the scan
/// needs). The mesh sits on the entry (`<h_e275fb80 mesh-name>`) or on its base, the reticule
/// action (`H_RETICULE`) on the entry.
fn types_of(root: &Element) -> Vec<(u32, TypeInfo)> {
    let mut out = vec![];
    for t in root.walk() {
        let Some(b) = t.child(h("base")).filter(|b| b.attr(h("object-type")).is_some()) else { continue };
        let name = name_of(b);
        if name == 0 || name == h("") {
            continue;
        }
        let mesh = [t, b].iter().find_map(|e| e.attr(h("mesh-name")).and_then(|v| v.as_hash())).filter(|&m| m != h("")).unwrap_or(0);
        out.push((name, TypeInfo {
            object_type: b.attr(h("object-type")).and_then(|v| v.as_i64()).unwrap_or(-1),
            mesh,
            breaks: t.child(H_DEBRIS_LIST).is_some_and(|d| !d.children.is_empty()),
            usable: t.attr(H_RETICULE).and_then(|v| v.as_i64()).is_some_and(|v| v != 0),
        }));
    }
    out
}

/// An objects file's archetypes by name.
fn archetypes_of(root: &Element) -> HashMap<u32, &Element> {
    root.children_named(h("archetype-library")).flat_map(|l| l.children_named(h("archetype"))).map(|a| (name_of(a), a)).collect()
}

/// What the scan says of an archetype: parts, size, collision, and whether a part slides, or turns
/// about a transform joint or a hinge (a door's: the module's rule).
struct Shape {
    parts: u32,
    size: f32,
    solid: bool,
    slides: bool,
    swings: bool,
}

/// An archetype's `Shape`, its parts looked up with `find`.
fn shape<'a>(arch: &'a Element, find: &dyn Fn(u32) -> Option<&'a Element>) -> Shape {
    let radius = |a: &Element| a.attr(H_RADIUS).and_then(|v| v.as_f32()).unwrap_or(0.0);
    let solid = |a: &Element| a.child(H_PHYSICS).and_then(|p| p.attr(H_PHYSICS_NAME)).and_then(|v| v.as_hash()).is_some_and(|s| s != 0 && s != h(""));
    let parts: Vec<(Option<u32>, u32)> = arch.child(H_PARTS).map(|p| p.children_named(h("PART"))
        .map(|e| (e.attr(h("part-name")).and_then(|v| v.as_hash()), e.attr(h("archetype-name")).and_then(|v| v.as_hash()).unwrap_or(0)))
        .collect()).unwrap_or_default();
    if parts.is_empty() {
        return Shape { parts: 1, size: 2.0 * radius(arch), solid: solid(arch), slides: false, swings: false };
    }
    let joints: Vec<&Element> = arch.walk().into_iter().filter(|e| e.name == H_JOINT).collect();
    let mut out = Shape { parts: parts.len() as u32, size: 0.0, solid: false, slides: false, swings: false };
    for (part, pa) in parts {
        let Some(a) = find(pa) else { continue };
        let joint = joints.iter().find(|j| j.attr(h("child-part")).and_then(|v| v.as_hash()) == part).and_then(|j| j.children.first());
        let point = |n: &str| joint.and_then(|d| d.child(h(n))).and_then(|e| e.text.as_ref()).map(|t| t.floats())
            .filter(|f| f.len() >= 3).map_or(Vec3::ZERO, |f| Vec3::new(f[0], f[1], f[2]));
        out.size = out.size.max(2.0 * ((point("parent-point") + point("child-point")).length() + radius(a)));
        out.solid |= solid(a);
        let kind = joint.and_then(|d| d.attr(h("Type"))).and_then(|v| v.as_hash());
        out.slides |= kind == Some(SLIDING_JOINT);
        out.swings |= kind == Some(TRANSFORM_JOINT) || kind == Some(HINGE_JOINT);
    }
    out
}

/// common's object types and archetypes (common.tgz's objecttypes-common.xmb and
/// objects-common.xmb), for the levels to fall back on.
fn read_common(schemas: &SchemaSet, data_dir: &Path) -> Result<Library, String> {
    let keep = |n: &str| n.ends_with(".xmb") && (n.starts_with("objects-") || n.starts_with("objecttypes"));
    let ar = Archive::open_until(&data_dir.join("common.tgz"), keep, 2)?;
    let mut lib = Library::default();
    for n in ar.find("objecttypes", ".xmb") {
        let root = bxml::parse(ar.get(&n).unwrap_or(&[]), schemas).map_err(|e| format!("{n}: {e}"))?;
        for (k, t) in types_of(&root) {
            lib.types.entry(k).or_insert(t);
        }
    }
    for n in ar.find("objects-", ".xmb") {
        let root = bxml::parse(ar.get(&n).unwrap_or(&[]), schemas).map_err(|e| format!("{n}: {e}"))?;
        for (k, a) in archetypes_of(&root) {
            lib.archetypes.entry(k).or_insert_with(|| a.clone());
        }
    }
    Ok(lib)
}

/// One level archive's static scenery (see the module's rule), the largest first: its level
/// file, objects and objecttypes (read up to the objecttypes, the last of the three in every
/// level archive; its models, textures and sounds aren't kept). Common's types and archetypes
/// first, as the game looks them up (FUN_00160da0, libraries "common <level>"). An archive with
/// no level file has none.
fn scan_archive(schemas: &SchemaSet, data_dir: &Path, archive: &str, common: &Library) -> Result<Vec<Piece>, String> {
    let keep = |n: &str| n.ends_with(".xmb") && (n.starts_with("levels-") || n.starts_with("objects-") || n.starts_with("objecttypes"));
    let path = data_dir.join(format!("{archive}.tgz"));
    let ar = Archive::open_until(&path, keep, 3)?;
    let parse = |n: &str| bxml::parse(ar.get(n).unwrap_or(&[]), schemas).map_err(|e| format!("{n}: {e}"));
    let Some(level) = ar.find("levels-", ".xmb").first().map(|n| parse(n)).transpose()? else { return Ok(vec![]) };
    let objects: Vec<Element> = ar.find("objects-", ".xmb").iter().map(|n| parse(n)).collect::<Result<_, _>>()?;
    let mut types: HashMap<u32, TypeInfo> = HashMap::new();
    for n in ar.find("objecttypes", ".xmb") {
        for (k, t) in types_of(&parse(&n)?) {
            types.entry(k).or_insert(t);
        }
    }
    let archetypes: HashMap<u32, &Element> = objects.iter().flat_map(archetypes_of).collect();
    let find = |a: u32| common.archetypes.get(&a).or_else(|| archetypes.get(&a).copied());
    // how many of each type the level places, and with which light-usage
    let mut placed: HashMap<u32, u32> = HashMap::new();
    let mut usage: HashMap<u32, HashMap<u8, u32>> = HashMap::new();
    for e in level.walk().into_iter().filter(|e| e.name == h("game-object")) {
        if let Some(k) = e.attr(H_TYPE).and_then(|v| v.as_hash()) {
            *placed.entry(k).or_default() += 1;
            let lu = e.attr(h("light-usage")).and_then(|v| v.as_i64()).map_or(0, |v| v.clamp(0, 255) as u8);
            *usage.entry(k).or_default().entry(lu).or_default() += 1;
        }
    }
    let mut out = vec![];
    for (kind, count) in placed {
        let Some(t) = common.types.get(&kind).or_else(|| types.get(&kind)).copied() else { continue };
        if t.object_type != OT_STATIC_GEOMETRY || t.breaks || t.mesh == 0 {
            continue;
        }
        let Some(arch) = find(t.mesh) else { continue };
        let s = shape(arch, &find);
        out.push(Piece { kind, archetype: t.mesh, placed: count, parts: s.parts, size: s.size, solid: s.solid,
                         common: common.archetypes.contains_key(&t.mesh), light_usage: usage.get(&kind).map_or(0, most_used), open: None });
    }
    // (the doors and gates among them posed open, #1001)
    let usable = |kind: u32| common.types.get(&kind).or_else(|| types.get(&kind)).is_some_and(|t| t.usable);
    pose_doors(schemas, &path, &ar, &level, &find, &usable, &mut out)?;
    out.sort_by(|a, b| b.size.total_cmp(&a.size).then(a.kind.cmp(&b.kind)));
    Ok(out)
}

/// Gives each door and gate of `out`, a level's static scenery (#1001, the module's rule), where it
/// stands open, and leaves out what slides and is no door. `path` is the level's archive and `ar`
/// its objects files, `level` its level file, `find` its archetypes (as `shape` takes them) and
/// `usable` whether a type is used.
fn pose_doors<'a>(schemas: &SchemaSet, path: &Path, ar: &Archive, level: &Element, find: &dyn Fn(u32) -> Option<&'a Element>,
                  usable: &dyn Fn(u32) -> bool, out: &mut Vec<Piece>) -> Result<(), String> {
    // (the types with a part that slides, listed only as doors; those that may be doors: these and
    // the ones with a part that turns, which the level must play once too)
    let (mut sliders, mut doors, mut swing) = (HashSet::new(), HashSet::new(), HashSet::new());
    for p in out.iter() {
        let Some(arch) = find(p.archetype) else { continue };
        let s = shape(arch, find);
        if s.slides {
            sliders.insert(p.kind);
        }
        // (common has one archetype with a moving joint, h_1ca3fd4f, named by no static type)
        if !p.common && !usable(p.kind) {
            if s.slides {
                doors.insert(p.kind);
            } else if s.swings {
                swing.insert(p.kind);
            }
        }
    }
    if !swing.is_empty() {
        let once = played_once(level);
        doors.extend(swing.into_iter().filter(|k| once.contains(k)));
    }
    if !doors.is_empty() {
        // (their clips: the animation files, the archive's first two; a multiplayer map's are empty.
        // A Game of the level's objects and those sets reads the pose)
        let anims = Archive::open_until(path, |n| n.starts_with("animations-") && (n.ends_with(".xmb") || n.ends_with(".chnl")), 2)?;
        let mut game = Game::empty(schemas.clone());
        let sets: HashSet<u32> = out.iter().filter(|p| doors.contains(&p.kind)).map(|p| p.archetype).collect();
        for n in anims.find("animations-", ".xmb").into_iter().filter(|n| anims.get(n).is_some_and(|d| !d.is_empty())) {
            let root = bxml::parse(anims.get(&n).unwrap_or(&[]), schemas).map_err(|e| format!("{n}: {e}"))?;
            game.add_animations(&root, Arc::new(anims.get(&n.replace(".xmb", ".chnl")).unwrap_or(&[]).to_vec()), Some(&sets));
        }
        for n in ar.find("objects-", ".xmb") {
            let root = bxml::parse(ar.get(&n).unwrap_or(&[]), schemas).map_err(|e| format!("{n}: {e}"))?;
            game.add_objects(root, Arc::new(vec![]), Arc::new(vec![]));
        }
        for p in out.iter_mut().filter(|p| doors.contains(&p.kind)) {
            let pose = open_pose(&game, p.archetype);
            p.open = (!pose.is_empty()).then(|| Arc::new(pose));
        }
    }
    // (what slides and is no door stays left out, as before #1001: h_00629a1b, 417 m across, in
    // m01_a, m01_b and m05_y)
    out.retain(|p| p.open.is_some() || !sliders.contains(&p.kind));
    Ok(())
}

/// The object types of which `level` (a level file) has an object that one of its anim-triggers
/// plays once (`Played`: a door opens and closes; a prop only loops), for the module's door rule.
fn played_once(level: &Element) -> HashSet<u32> {
    let all = level.walk();
    let played = Played::of_triggers(&triggers::read(&all));
    all.iter().filter(|e| e.name == h("game-object") && played.is_played_once(name_of(e)))
        .filter_map(|e| e.attr(H_TYPE).and_then(|v| v.as_hash())).collect()
}

/// Give each door that a level places without posing it (#1001: no anim-trigger of the level
/// plays its type once, m01_a's h_0d8aa8f7, sdm_e10's h_1e50b5e0, m14_c's h_e509629f, m05_y's
/// h_fda9208e and sdm_m07's copy of m07_c's dome, counted over the levels) the pose of the same
/// type and archetype in a level that does: a door is one wherever it's placed, and the levels
/// that have its clip end it at the same pose.
fn share_poses(found: &mut [Option<Result<Vec<Piece>, String>>]) {
    let mut poses: HashMap<(u32, u32), Arc<Vec<(u32, Transform)>>> = HashMap::new();
    for p in found.iter().flatten().flatten().flatten() {
        if let Some(pose) = &p.open {
            poses.entry((p.kind, p.archetype)).or_insert_with(|| pose.clone());
        }
    }
    for p in found.iter_mut().flatten().flatten().flatten() {
        if p.open.is_none() {
            p.open = poses.get(&(p.kind, p.archetype)).cloned();
        }
    }
}

/// Every archive of `archives`' static scenery (`scan_archive`), in the list's order: common
/// read first, then the archives on up to SCAN_THREADS threads, each taking the next. Per
/// archive its pieces or why it couldn't be read.
pub fn scan_all(schemas: &SchemaSet, data_dir: &Path, archives: &[String]) -> Vec<(String, Result<Vec<Piece>, String>)> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let common = match read_common(schemas, data_dir) {
        Ok(c) => c,
        Err(e) => return archives.iter().map(|a| (a.clone(), Err(format!("common: {e}")))).collect(),
    };
    let next = AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(1, SCAN_THREADS.min(archives.len().max(1)));
    let mut found: Vec<Option<Result<Vec<Piece>, String>>> = (0..archives.len()).map(|_| None).collect();
    std::thread::scope(|s| {
        let workers: Vec<_> = (0..threads).map(|_| s.spawn(|| {
            let mut mine = vec![];
            loop {
                let i = next.fetch_add(1, Ordering::SeqCst);
                let Some(a) = archives.get(i) else { break };
                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scan_archive(schemas, data_dir, a, &common)))
                    .unwrap_or_else(|_| Err("its reader stopped".into()));
                mine.push((i, r));
            }
            mine
        })).collect();
        for w in workers {
            for (i, r) in w.join().unwrap_or_default() {
                found[i] = Some(r);
            }
        }
    });
    share_poses(&mut found);
    archives.iter().zip(found).map(|(a, r)| (a.clone(), r.unwrap_or_else(|| Err("not read".into())))).collect()
}

impl Game {
    /// A Game to build one archive's scenery from (`load_scenery`): this one's schemas and the
    /// textures it has found (common's among them), shared, and nothing else; no archives to
    /// search for a texture it lacks (that search unpacks archive after archive).
    pub fn scenery_base(&self) -> Game {
        let mut g = Game::empty(self.schemas.clone());
        g.share_textures(self);
        g
    }

    /// Load `archive`'s objects (each objects file whole, with its .ivd and .ipn: its meshes
    /// and collision surfaces point into them), materials and textures (textures-*.xmb and the
    /// .tex, kept whole), what its static scenery is drawn and collided from (see the module's
    /// notes). Entries already loaded win, but for textures: the archive's library replaces any
    /// shared from the played game that aren't common's, as a level's own does in the game
    /// (`Game::load_level`, #284), so a piece wears its own level's copy. How many bytes of
    /// vertex, collision and texture data it keeps.
    pub fn load_scenery(&mut self, data_dir: &Path, archive: &str) -> Result<usize, String> {
        let keep = |n: &str| n.starts_with("objects-") || n.starts_with("materials-") || n.starts_with("textures-");
        let ar = Archive::open(&data_dir.join(format!("{archive}.tgz")), keep)?;
        let mut kept = 0;
        for n in ar.find("objects-", ".xmb") {
            let root = bxml::parse(ar.get(&n).unwrap_or(&[]), &self.schemas).map_err(|e| format!("{n}: {e}"))?;
            let blob = |ext: &str| Arc::new(ar.get(&n.replace(".xmb", ext)).unwrap_or(&[]).to_vec());
            let (ivd, ipn) = (blob(".ivd"), blob(".ipn"));
            kept += ivd.len() + ipn.len();
            self.add_objects(root, ivd, ipn);
        }
        for n in ar.find("materials-", ".xmb") {
            let root = bxml::parse(ar.get(&n).unwrap_or(&[]), &self.schemas).map_err(|e| format!("{n}: {e}"))?;
            self.add_materials(&root, |_| true);
        }
        self.load_textures(&ar, archive, true)?;
        kept += ar.find("textures-", ".tex").iter().filter_map(|n| ar.get(n)).map(|d| d.len()).sum::<usize>();
        Ok(kept)
    }
}

/// The doors and gates the scan finds in the real levels (#1001), and what it mustn't take for one.
/// Skipped without the game's data (BF_DATA_DIR, else ../Brute Force/data).
#[cfg(test)]
mod door_tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::OnceLock;

    /// The data folder and common's schemas, if the data is there.
    fn data() -> Option<(PathBuf, SchemaSet)> {
        let dir = std::env::var_os("BF_DATA_DIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("../Brute Force/data"));
        let common = Archive::open(&dir.join("common.tgz"), |n| n.ends_with(".xsb")).ok()?;
        let mut schemas = SchemaSet::default();
        for n in common.find("", ".xsb") {
            schemas.add(common.get(&n)?).ok()?;
        }
        Some((dir, schemas))
    }

    /// Every level archive's pieces (a level's name, its `scan_all` result), scanned once for the
    /// tests; None without the data.
    fn levels() -> Option<&'static [(String, Vec<Piece>)]> {
        static LEVELS: OnceLock<Option<Vec<(String, Vec<Piece>)>>> = OnceLock::new();
        LEVELS.get_or_init(|| {
            let (dir, schemas) = data()?;
            let mut zones: Vec<String> = std::fs::read_dir(&dir).ok()?.filter_map(|e| e.ok())
                .filter_map(|e| e.file_name().to_str().and_then(|n| n.strip_suffix(".tgz")).map(String::from))
                .filter(|n| !["common", "mp_common", "splash_screen"].contains(&n.as_str())).collect();
            zones.sort();
            Some(scan_all(&schemas, &dir, &zones).into_iter().map(|(z, r)| (z, r.expect("every level is read"))).collect())
        }).as_deref()
    }

    /// The pieces of type `kind` in level `zone`'s list.
    fn piece(levels: &'static [(String, Vec<Piece>)], zone: &str, kind: u32) -> &'static Piece {
        levels.iter().find(|l| l.0 == zone).and_then(|l| l.1.iter().find(|p| p.kind == kind))
            .unwrap_or_else(|| panic!("{zone} has no piece h_{kind:08x}"))
    }

    /// Where `p`'s moving parts stand open, by part name; panics if it has no open pose.
    fn open(p: &Piece) -> Vec<(u32, Vec3, f32)> {
        let pose = p.open.as_ref().unwrap_or_else(|| panic!("h_{:08x} is no door", p.kind));
        let mut out: Vec<(u32, Vec3, f32)> = pose.iter().map(|(n, t)| (*n, t.translation, t.rotation.to_axis_angle().1.to_degrees())).collect();
        out.sort_by_key(|o| o.0);
        out
    }

    /// `at` within 1 cm of `want`.
    fn near(at: Vec3, want: [f32; 3]) -> bool {
        at.distance(Vec3::from(want)) < 0.01
    }

    /// A door's open pose is the end of its clip: e16's two gates that slide (h_0792d16a's leaves
    /// 3.918 m up from their parent points, h_f3e9087e's 2.741 m down), m09_b's Shrike gates (h_0fb9cdec's
    /// one leaf 6 m up, the iris h_e509629f's eight segments out, turned 61 degrees), m05_x's
    /// h_f3e957e1 (5.86 m up) and e10's hinge h_1e50b5e0 (16 degrees about its joint).
    #[test]
    fn the_doors_open_to_the_end_of_their_clips() {
        let Some(levels) = levels() else { return };
        let gate = open(piece(levels, "e16", 0x0792_D16A));
        assert_eq!(gate.iter().map(|g| g.0).collect::<Vec<_>>(), [0x059F_1162, 0xF99E_8BBA]);
        assert!(near(gate[0].1, [-3.0, 5.918, 0.0]) && near(gate[1].1, [3.0, 5.918, 0.0]), "{gate:?}");
        let low = open(piece(levels, "e16", 0xF3E9_087E));
        assert!(low.len() == 1 && near(low[0].1, [0.0, -2.741, 0.0]), "{low:?}");
        let up = open(piece(levels, "m09_b", 0x0FB9_CDEC));
        assert!(up.len() == 1 && near(up[0].1, [0.0, 6.0, 0.0]), "{up:?}");
        let iris = open(piece(levels, "m09_b", 0xE509_629F));
        assert_eq!(iris.len(), 8);
        for (n, at, turned) in &iris {
            let out = at.y.hypot(at.z);
            assert!((5.8..6.4).contains(&out) && (*turned - 61.0).abs() < 1.0, "h_{n:08x} {at:?} {turned}");
        }
        let door = open(piece(levels, "m05_x", 0xF3E9_57E1));
        assert!(door.len() == 1 && near(door[0].1, [0.0, 5.86, 0.0]), "{door:?}");
        let hinge = open(piece(levels, "e10", 0x1E50_B5E0));
        assert!(hinge.len() == 1 && (hinge[0].2 - 16.0).abs() < 0.5, "{hinge:?}");
    }

    /// What opens: the levels' thirteen door types and m07_c's dome, each in every level that places
    /// it (the levels that never play theirs too: m14_c's iris, m01_a's h_0d8aa8f7, sdm_e10's hinge).
    /// Not what else moves: m08_b's special-use panel is used, e16's h_166c721a and m03_a's
    /// h_ead1c899 only loop, and h_00629a1b, which slides and is no door, is left out as before (the
    /// list's counts rest on it: 2,412 entries and 19,671 placements before #1001, the sliding doors'
    /// 35 and 94 more).
    #[test]
    fn only_doors_open_and_they_open_wherever_they_stand() {
        let Some(levels) = levels() else { return };
        let doors: std::collections::BTreeSet<u32> = levels.iter().flat_map(|l| &l.1).filter(|p| p.open.is_some()).map(|p| p.kind).collect();
        assert_eq!(doors.into_iter().collect::<Vec<_>>(), [0x01EA_42AA, 0x0792_D16A, 0x0942_805A, 0x09F4_2AD8, 0x0D8A_A8F7, 0x0FB9_CDEC, 0x1E50_B5E0,
                                                           0xE445_003A, 0xE509_629F, 0xE7FB_17BB, 0xF3E9_087E, 0xF3E9_57E1, 0xF8F6_6FA8, 0xFDA9_208E]);
        for (zone, p) in levels.iter().flat_map(|l| l.1.iter().map(move |p| (&l.0, p))) {
            let elsewhere = levels.iter().flat_map(|l| &l.1).find(|q| q.kind == p.kind && q.open.is_some());
            if let Some(q) = elsewhere {
                assert_eq!(p.open.as_deref(), q.open.as_deref(), "{zone}'s h_{:08x}", p.kind);
            }
        }
        for (zone, kind) in [("m08_b", 0xEFFA_CFE2), ("e16", 0x166C_721A), ("m03_a", 0xEAD1_C899)] {
            assert!(piece(levels, zone, kind).open.is_none(), "{zone}'s h_{kind:08x}");
        }
        assert!(!levels.iter().flat_map(|l| &l.1).any(|p| p.kind == 0x0062_9A1B));
        let (entries, placed) = levels.iter().flat_map(|l| &l.1).fold((0, 0), |(n, k), p| (n + 1, k + p.placed));
        assert_eq!((entries, placed), (2447, 19765));
        let (doors, their) = levels.iter().flat_map(|l| &l.1).filter(|p| p.open.is_some()).fold((0, 0), |(n, k), p| (n + 1, k + p.placed));
        assert_eq!((doors, their), (71, 205));
    }

    /// The browser's doors and gates (#1001): 86 entries, the 71 that stand open but for the 7 of the
    /// three things with a door (`NOT_DOORS`, each of which still stands open), and the 22 of
    /// `STILL_DOORS`.
    #[test]
    fn the_browser_s_doors_leave_out_the_things_with_a_door() {
        let Some(levels) = levels() else { return };
        let all = || levels.iter().flat_map(|l| &l.1);
        for kind in NOT_DOORS {
            let of: Vec<&Piece> = all().filter(|p| p.kind == kind).collect();
            assert!(!of.is_empty(), "h_{kind:08x} is in no level's list");
            assert!(of.iter().all(|p| p.open.is_some() && !p.is_door()), "h_{kind:08x}");
        }
        let count = |f: &dyn Fn(&Piece) -> bool| all().filter(|p| f(p)).count();
        assert_eq!((count(&|p| NOT_DOORS.contains(&p.kind)), count(&|p| STILL_DOORS.contains(&p.kind)), count(&|p| p.is_door())), (7, 22, 86));
    }

    /// The still doors (#1001) are pieces the levels' lists offer, none with an open pose.
    #[test]
    fn the_still_doors_are_listed_and_stand_one_way() {
        let Some(levels) = levels() else { return };
        for kind in STILL_DOORS {
            let of: Vec<&Piece> = levels.iter().flat_map(|l| &l.1).filter(|p| p.kind == kind).collect();
            assert!(!of.is_empty(), "h_{kind:08x} is in no level's list");
            assert!(of.iter().all(|p| p.open.is_none() && p.is_door()), "h_{kind:08x}");
        }
    }

    /// An open door's collision is where its parts are drawn: e16's gate (its two leaves 24 triangles
    /// each) has its leaves' triangles 3.918 m higher than shut and every other one where it was.
    #[test]
    fn an_open_door_s_collision_moves_with_its_leaves() {
        let (Some(levels), Some((dir, schemas))) = (levels(), data()) else { return };
        let gate = piece(levels, "e16", 0x0792_D16A);
        let mut game = Game::empty(schemas.clone());
        let ar = Archive::open(&dir.join("e16.tgz"), |n| n.starts_with("objects-")).unwrap();
        for n in ar.find("objects-", ".xmb") {
            let blob = |ext: &str| Arc::new(ar.get(&n.replace(".xmb", ext)).unwrap_or(&[]).to_vec());
            game.add_objects(bxml::parse(ar.get(&n).unwrap(), &schemas).unwrap(), blob(".ivd"), blob(".ipn"));
        }
        let shut = crate::arena::posed_physics_tris(&game, gate.archetype, &[]);
        let open = crate::arena::posed_physics_tris(&game, gate.archetype, gate.open.as_deref().unwrap());
        assert_eq!(shut.len(), open.len());
        let mut moved = 0;
        for (a, b) in shut.iter().zip(&open) {
            if a.0 == b.0 {
                continue;
            }
            moved += 1;
            assert!((0..3).all(|k| (b.0[k] - a.0[k] - Vec3::new(0.0, 3.918, 0.0)).length() < 0.01), "{a:?} {b:?}");
        }
        assert_eq!(moved, 48);
    }
}
