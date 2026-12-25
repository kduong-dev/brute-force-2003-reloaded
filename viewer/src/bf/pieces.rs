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
//! OT_WORLDBUTTON). Left out of those:
//!  - the types that break: a non-empty debris list (h_197caf14, `Game::breakable`), queued when
//!    their hitpoints run out (FUN_00157260): the object menu's kind (play_scenery.rs). With
//!    `BF_SCENERY_BREAKS` set they are offered too, as pieces that don't break (`keeps_breaking`);
//!  - the doors and gates: an archetype with a part on a sliding joint (h_fd8f670c), which only
//!    the door machinery opens (level_scene.rs `Door`).
//!
//! Every other model a level places has an element of its own (characters, pickups, weapons,
//! liquids h_04366a6a, world buttons h_16f22d4b, platforms, turrets), and its other
//! game-objects are OT_BODY (object-type 0, loose bodies: 77 in all). Counted in the 53 level
//! files: 23,670 game-objects, 19,671 of them static scenery (3,823 break, 99 are doors), of 675
//! object types; 2 (mp3) to 80 (m03_b) types a level, 2,412 counted level by level.
//!
//! A level's static scenery is drawn from its own archive (each of the 53 checked): its objects,
//! materials, textures and collision surfaces, but for two of common's types (placed in m02_a,
//! m04_a, m04_c, m05_b and m05_y: common's objects, as the game looks types up in common's
//! library first, the level file's `<data-libraries>` "common <level>") and 16 references to
//! common's textures (m01_a, m05_a, m05_b).
//!
//! With its static scenery a level's **sloped liquids** are listed (#998), after it: the liquids it
//! places (`<water-lava-flow-object>`, character.rs `H_LIQUID_OBJECT`) whose drawn surface isn't
//! level, which no pool of the map editor's can be (bf/liquids.rs, a level surface on a flat outline):
//! e40's lavafall, down its volcano into a stream. Offered are those (`sloped_liquid`) whose surface
//! is of the lava's material class (level_scene.rs `LIQUID_LAYERS`; the water's draws every vertex at
//! its object's height, FUN_00093210, so no water slopes on screen, whatever its model does), spans
//! more than SLOPED_SPAN from its lowest vertex to its highest, and which have a volume to be in (a
//! collision surface). Of the 141 liquids 36 of the levels place, 7 have a model whose surface isn't
//! level, of four types:
//!  - e40's lavafall h_110dd626 (e40, sdm_e40): 141 x 51 x 97 m, a crater lake, the fall and a stream
//!    of about 100 m. Its volume is the stream's and the fall's foot's alone, so its lake and the
//!    upper fall burn nobody, in e40 either;
//!  - h_1a2da166 (m04_a), lava: 195 x 39 x 174 m, down both sides of a hill into two lakes, whose
//!    volume is the lakes' alone;
//!  - h_0124f0dc (m02_a, m02_b, m02_c), lava: 564 x 44 x 320 m, four rivers and their falls in one
//!    model, whose volume is the rivers' alone;
//!  - h_1c711b16 (m14_c), chloride: a ball 777 m across round the whole level, with no volume and no
//!    damage: a haze to look at, not a flow, so it isn't offered.
//! None is water's, sludge's or toxic waste's. Not offered either are the three with no surface of a
//! liquid class at all, the surf bands (e05's h_ece19bac, e40's and sdm_e40's h_ecb03551, of
//! BF_OceanMaterialSurf, h_06591b8a): level sheets round a shore, water, with no volume. Seven more, a
//! surf band among them, are level sheets that their level places a little tilted (0.2 to 2.6 degrees):
//! level models, so not sloped ones here.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use bevy::math::Vec3;

use super::archive::Archive;
use super::bxml::{self, Element, SchemaSet};
use super::character::{Game, LiquidType, H_LIQUID_OBJECT, H_PHYSICS, H_PHYSICS_NAME};
use super::hash::h;
use super::weapon::{WeaponModel, WeaponPart};
use crate::level_scene::LIQUID_LAYERS;

/// A placement's object type (`<game-object h_ff8051ee=..>`, level.rs's H_TYPE).
const H_TYPE: u32 = 0xFF80_51EE;
/// `<base object-type>` OT_STATIC_GEOMETRY (the OT_ name table 0x3be87c; FUN_001590a0's 2).
pub const OT_STATIC_GEOMETRY: i64 = 2;
/// A type's debris list (h_197caf14): it breaks (character.rs `ObjectType::debris`).
const H_DEBRIS_LIST: u32 = 0x197C_AF14;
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
/// How many of a level archive's files the scan keeps (`scan_archive`): its level file, materials,
/// objects and their vertices (.ivd), and object types. Every one of the 54 level archives has one of
/// each, in that order and before its textures, so the read ends at the object types.
const SCAN_FILES: usize = 5;
/// How far (m) a liquid's surface spans from its lowest vertex to its highest to be a sloped one
/// (`sloped_liquid`). Reloaded's own: the levels' level surfaces of the class span nothing at all, the
/// sloped ones 39 m and more.
const SLOPED_SPAN: f32 = 0.5;

/// A static scenery type one level places, or a sloped liquid (see the module's rules).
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
    /// in its level: grass, hanging cables); false for a liquid, whose surface is its volume
    pub solid: bool,
    /// its archetype is common's (two types, see the module's notes): built from common.tgz,
    /// not from the level's archive
    pub common: bool,
    /// the light-usage (h_1eb6a442 on the `<game-object>`, level.rs `Placement::light_usage`: the
    /// LU_ table 0x3bf954) the level gives it most often, which the wrapper material's draw 0x9f3c0
    /// reads to pick a pair for its parts (FUN_000dcc10): 1 indoor, 2 outdoor, 3 by its geosets, 0
    /// none (the outdoor pair). A tie goes to the higher value (`most_used`: the demo's choice). How
    /// the map editor's scenery menu lights the piece "as its level" (#705)
    pub light_usage: u8,
    /// what a sloped liquid is and does (#998, `sloped_liquid`: its objecttypes entry's settings, which
    /// `Game::load_scenery` doesn't read); None for static scenery
    pub liquid: Option<LiquidType>,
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
/// needs). The mesh sits on the entry (`<h_e275fb80 mesh-name>`) or on its base.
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
        }));
    }
    out
}

/// An objects file's archetypes by name.
fn archetypes_of(root: &Element) -> HashMap<u32, &Element> {
    root.children_named(h("archetype-library")).flat_map(|l| l.children_named(h("archetype"))).map(|a| (name_of(a), a)).collect()
}

/// What the scan says of an archetype: parts, size, collision, and whether a part slides (a door).
struct Shape {
    parts: u32,
    size: f32,
    solid: bool,
    sliding: bool,
}

/// An archetype's `Shape`, its parts looked up with `find`.
fn shape<'a>(arch: &'a Element, find: &dyn Fn(u32) -> Option<&'a Element>) -> Shape {
    let radius = |a: &Element| a.attr(H_RADIUS).and_then(|v| v.as_f32()).unwrap_or(0.0);
    let solid = |a: &Element| a.child(H_PHYSICS).and_then(|p| p.attr(H_PHYSICS_NAME)).and_then(|v| v.as_hash()).is_some_and(|s| s != 0 && s != h(""));
    let parts: Vec<(Option<u32>, u32)> = arch.child(H_PARTS).map(|p| p.children_named(h("PART"))
        .map(|e| (e.attr(h("part-name")).and_then(|v| v.as_hash()), e.attr(h("archetype-name")).and_then(|v| v.as_hash()).unwrap_or(0)))
        .collect()).unwrap_or_default();
    if parts.is_empty() {
        return Shape { parts: 1, size: 2.0 * radius(arch), solid: solid(arch), sliding: false };
    }
    let joints: Vec<&Element> = arch.walk().into_iter().filter(|e| e.name == H_JOINT).collect();
    let mut out = Shape { parts: parts.len() as u32, size: 0.0, solid: false, sliding: false };
    for (part, pa) in parts {
        let Some(a) = find(pa) else { continue };
        let joint = joints.iter().find(|j| j.attr(h("child-part")).and_then(|v| v.as_hash()) == part).and_then(|j| j.children.first());
        let point = |n: &str| joint.and_then(|d| d.child(h(n))).and_then(|e| e.text.as_ref()).map(|t| t.floats())
            .filter(|f| f.len() >= 3).map_or(Vec3::ZERO, |f| Vec3::new(f[0], f[1], f[2]));
        out.size = out.size.max(2.0 * ((point("parent-point") + point("child-point")).length() + radius(a)));
        out.solid |= solid(a);
        out.sliding |= joint.and_then(|d| d.attr(h("Type"))).and_then(|v| v.as_hash()) == Some(SLIDING_JOINT);
    }
    out
}

/// The settings of liquid type `kind` if it's a sloped liquid to offer as a piece (#998, the module's
/// rule), by `game`'s types, models and materials: its surface of the lava's class spans more than
/// SLOPED_SPAN in its model, and its model names a collision surface, its volume.
pub fn sloped_liquid(game: &Game, kind: u32) -> Option<LiquidType> {
    let liquid = game.liquids.get(&kind).copied()?;
    let arch = *game.object_meshes.get(&kind)?;
    let find = |a: u32| game.archetype(a).map(|x| x.0);
    if !shape(find(arch)?, &find).solid {
        return None;
    }
    let model = WeaponModel::load(game, arch).ok()?;
    (surface_span(&model.parts, |m| game.material_type(m)) > SLOPED_SPAN).then_some(liquid)
}

/// How far (m) the surfaces of the lava's class (LIQUID_LAYERS, by `class` of their material) of a
/// model of `parts` span from their lowest vertex to their highest in the model's frame, each part in
/// its place; 0 without one.
fn surface_span(parts: &[WeaponPart], class: impl Fn(u32) -> u32) -> f32 {
    let surfaces = parts.iter().flat_map(|p| p.geosets.iter().map(move |g| (p, g))).filter(|(_, g)| class(g.material) == LIQUID_LAYERS);
    let heights = surfaces.flat_map(|(p, g)| g.positions.iter().map(move |&v| (p.offset + p.rotation * Vec3::from(v)).y));
    let (lo, hi) = heights.fold((f32::MAX, f32::MIN), |(lo, hi), y| (lo.min(y), hi.max(y)));
    (hi - lo).max(0.0)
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

/// Whether the types that break are offered as well (`BF_SCENERY_BREAKS` set to anything): each as a
/// static piece that never breaks, since only the object menu's breakables have hit points. Reloaded's
/// own switch, for maps drawn with such pieces (pump jacks, tanks, racks) until the editor can place
/// them all as breakables (#724). A map saved with them on leaves them out when it is loaded without.
/// The scenery tool asks it too, for what it takes for a piece before its list is in (bf_play's
/// play_testscenery.rs `is_piece`).
pub fn keeps_breaking() -> bool {
    std::env::var_os("BF_SCENERY_BREAKS").is_some()
}

/// The types a level's `tag` elements place (its game-objects or its liquids): how many of each, and
/// how many with each light-usage.
fn placed_by(level: &Element, tag: u32) -> HashMap<u32, (u32, HashMap<u8, u32>)> {
    let mut placed: HashMap<u32, (u32, HashMap<u8, u32>)> = HashMap::new();
    for e in level.walk().into_iter().filter(|e| e.name == tag) {
        if let Some(k) = e.attr(H_TYPE).and_then(|v| v.as_hash()) {
            let (count, usage) = placed.entry(k).or_default();
            *count += 1;
            let lu = e.attr(h("light-usage")).and_then(|v| v.as_i64()).map_or(0, |v| v.clamp(0, 255) as u8);
            *usage.entry(lu).or_default() += 1;
        }
    }
    placed
}

/// The sloped liquids (`sloped_liquid`) of those a level places (`placed`, `placed_by`'s), the largest
/// first, by its archive `ar`'s own object types (`types`), objects (`objects`: each file's name and
/// root) with their vertices, and materials. No liquid a level places has its type or its model in
/// common's libraries.
fn liquid_pieces(schemas: &SchemaSet, ar: &Archive, types: &[Element], objects: Vec<(String, Element)>,
                 placed: HashMap<u32, (u32, HashMap<u8, u32>)>) -> Result<Vec<Piece>, String> {
    if placed.is_empty() {
        return Ok(vec![]);
    }
    let mut game = Game::empty(schemas.clone());
    for root in types {
        game.add_liquid_types(root);
        game.add_object_meshes(root, None);
    }
    for (n, root) in objects {
        let ivd = Arc::new(ar.get(&n.replace(".xmb", ".ivd")).unwrap_or(&[]).to_vec());
        game.add_objects(root, ivd, Arc::new(vec![]));
    }
    for n in ar.find("materials-", ".xmb") {
        let root = bxml::parse(ar.get(&n).unwrap_or(&[]), schemas).map_err(|e| format!("{n}: {e}"))?;
        game.add_materials(&root, |_| true);
    }
    let find = |a: u32| game.archetype(a).map(|x| x.0);
    let mut out = vec![];
    for (kind, (count, usage)) in placed {
        let (Some(liquid), Some(&mesh)) = (sloped_liquid(&game, kind), game.object_meshes.get(&kind)) else { continue };
        let Some(arch) = find(mesh) else { continue };
        let s = shape(arch, &find);
        out.push(Piece { kind, archetype: mesh, placed: count, parts: s.parts, size: s.size, solid: false, common: false, light_usage: most_used(&usage),
                         liquid: Some(liquid) });
    }
    out.sort_by(|a, b| b.size.total_cmp(&a.size).then(a.kind.cmp(&b.kind)));
    Ok(out)
}

/// One level archive's static scenery (see the module's rule), the largest first, then its sloped
/// liquids (`liquid_pieces`, so that each piece of scenery has the place in the list it had without
/// them): its level file, materials, objects with their vertices, and objecttypes (SCAN_FILES, read up
/// to the objecttypes; its textures and sounds aren't kept). Common's types and archetypes
/// first, as the game looks them up (FUN_00160da0, libraries "common <level>"). An archive with
/// no level file has none.
fn scan_archive(schemas: &SchemaSet, data_dir: &Path, archive: &str, common: &Library) -> Result<Vec<Piece>, String> {
    let keep = |n: &str| (n.ends_with(".xmb") && ["levels-", "materials-", "objects-", "objecttypes"].iter().any(|p| n.starts_with(p)))
        || (n.starts_with("objects-") && n.ends_with(".ivd"));
    let ar = Archive::open_until(&data_dir.join(format!("{archive}.tgz")), keep, SCAN_FILES)?;
    let parse = |n: &str| bxml::parse(ar.get(n).unwrap_or(&[]), schemas).map_err(|e| format!("{n}: {e}"));
    let Some(level) = ar.find("levels-", ".xmb").first().map(|n| parse(n)).transpose()? else { return Ok(vec![]) };
    let objects: Vec<(String, Element)> = ar.find("objects-", ".xmb").into_iter().map(|n| parse(&n).map(|e| (n, e))).collect::<Result<_, _>>()?;
    let object_types: Vec<Element> = ar.find("objecttypes", ".xmb").iter().map(|n| parse(n)).collect::<Result<_, _>>()?;
    let mut types: HashMap<u32, TypeInfo> = HashMap::new();
    for (k, t) in object_types.iter().flat_map(types_of) {
        types.entry(k).or_insert(t);
    }
    let archetypes: HashMap<u32, &Element> = objects.iter().flat_map(|(_, root)| archetypes_of(root)).collect();
    let find = |a: u32| common.archetypes.get(&a).or_else(|| archetypes.get(&a).copied());
    let keeps_breaking = keeps_breaking();
    let mut out = vec![];
    for (kind, (count, usage)) in placed_by(&level, h("game-object")) {
        let Some(t) = common.types.get(&kind).or_else(|| types.get(&kind)).copied() else { continue };
        if t.object_type != OT_STATIC_GEOMETRY || (t.breaks && !keeps_breaking) || t.mesh == 0 {
            continue;
        }
        let Some(arch) = find(t.mesh) else { continue };
        let s = shape(arch, &find);
        if s.sliding {
            continue;
        }
        out.push(Piece { kind, archetype: t.mesh, placed: count, parts: s.parts, size: s.size, solid: s.solid,
                         common: common.archetypes.contains_key(&t.mesh), light_usage: most_used(&usage), liquid: None });
    }
    out.sort_by(|a, b| b.size.total_cmp(&a.size).then(a.kind.cmp(&b.kind)));
    // (a level whose liquids can't be read keeps its scenery)
    match liquid_pieces(schemas, &ar, &object_types, objects, placed_by(&level, H_LIQUID_OBJECT)) {
        Ok(liquids) => out.extend(liquids),
        Err(e) => eprintln!("scenery: no sloped liquids from {archive}: {e}"),
    }
    Ok(out)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bf::character::Geoset;
    use crate::level_scene::LIQUID_WATER;
    use bevy::math::Quat;

    /// A part of a 4 m square sheet of `material` rising `rise` m along x, at `offset`, turned `rotation`.
    fn sheet(material: u32, rise: f32, offset: Vec3, rotation: Quat) -> WeaponPart {
        let positions = [(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)].map(|(x, z)| [x, x / 4.0 * rise, z]).to_vec();
        let g = Geoset { positions, normals: vec![], uvs: vec![], joints: vec![], weights: vec![], indices: vec![0, 1, 2, 0, 2, 3], material, indoor: false,
                         frames: vec![] };
        WeaponPart { name: 0, physics: None, geosets: vec![g], offset, rotation, spin_axis: None, slide_axis: None, joint: None, sphere: None }
    }

    /// #998: what tells a sloped liquid from a level one is how far its surface of the lava's class spans
    /// up and down, its parts in their places: nothing for a level sheet however high it lies, its rise
    /// for one that rises, its side for one stood on end by its part; a water's doesn't count (it's drawn
    /// level), nor what isn't a liquid's.
    #[test]
    fn a_surface_spans_what_its_lava_rises() {
        let class = |m: u32| match m {
            1 => LIQUID_LAYERS,
            2 => LIQUID_WATER,
            _ => 0,
        };
        let span = |parts: &[WeaponPart]| surface_span(parts, class);
        let level = |material, y: f32| sheet(material, 0.0, Vec3::Y * y, Quat::IDENTITY);
        assert_eq!((span(&[]), span(&[level(1, 30.0)])), (0.0, 0.0));
        assert!((span(&[sheet(1, 3.0, Vec3::Y * 30.0, Quat::IDENTITY)]) - 3.0).abs() < 1e-5);
        assert!((span(&[sheet(1, 0.0, Vec3::ZERO, Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))]) - 4.0).abs() < 1e-5);
        assert!((span(&[level(1, 0.0), level(1, 7.0)]) - 7.0).abs() < 1e-5);
        assert_eq!(span(&[sheet(2, 3.0, Vec3::ZERO, Quat::IDENTITY), sheet(3, 5.0, Vec3::ZERO, Quat::IDENTITY), level(1, 1.0)]), 0.0);
    }

    /// The data folder and common's schemas, if the data is there.
    fn data() -> Option<(std::path::PathBuf, SchemaSet)> {
        let dir = std::env::var_os("BF_DATA_DIR").map(std::path::PathBuf::from).unwrap_or_else(|| "../Brute Force/data".into());
        let common = Archive::open(&dir.join("common.tgz"), |n| n.ends_with(".xsb")).ok()?;
        let mut schemas = SchemaSet::default();
        for n in common.find("", ".xsb") {
            schemas.add(common.get(&n)?).ok()?;
        }
        Some((dir, schemas))
    }

    /// #998: the levels' sloped liquids are pieces after their level's scenery, each with its type's
    /// settings: e40's lavafall in both its levels and m04_a's lava, 50 a hit and 30 a second; not
    /// m14_c's ball of chloride (it has no volume) nor sdm_e13's lava, which is level. Skipped without the
    /// game's data (BF_DATA_DIR, else ../Brute Force/data).
    #[test]
    fn the_levels_sloped_liquids_are_pieces() {
        let Some((dir, schemas)) = data() else { return };
        let names = ["e40", "sdm_e40", "m04_a", "m14_c", "sdm_e13"].map(String::from);
        for (zone, found) in scan_all(&schemas, &dir, &names) {
            let pieces = found.unwrap_or_else(|e| panic!("{zone}: {e}"));
            let first = pieces.iter().position(|p| p.liquid.is_some()).unwrap_or(pieces.len());
            assert!(first > 0 && pieces[..first].windows(2).all(|w| w[0].size >= w[1].size), "{zone}: its scenery first, the largest first");
            let liquids: Vec<(u32, u32, u32, bool)> = pieces[first..].iter().map(|p| (p.kind, p.archetype, p.placed, p.solid)).collect();
            let want: &[u32] = match zone.as_str() {
                "e40" | "sdm_e40" => &[0x110D_D626],
                "m04_a" => &[0x1A2D_A166],
                _ => &[],
            };
            assert_eq!(liquids, want.iter().map(|&k| (k, k, 1, false)).collect::<Vec<_>>(), "{zone}");
            assert!(pieces[first..].iter().all(|p| p.liquid.is_some_and(|l| l.kind == 2 && l.damage == [50.0, 50.0, 30.0] && l.effects.iter().all(|&e| e != 0))),
                    "{zone}");
        }
    }
}
