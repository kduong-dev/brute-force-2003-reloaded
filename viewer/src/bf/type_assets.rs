//! Character types from other archives, without their levels (#180): what a type needs to be
//! spawned (its definition, model, motion set and clips, chatter, weapons and sounds), taken
//! from a level archive whose level isn't loaded. The test map uses it to offer the types its
//! own levels don't define (play_testmap.rs `load_types`).
//!
//! Every campaign level defines the types it places in its own objecttypes; a type defined in
//! several archives is the same in each (#128, character-types.md), and the first one loaded
//! wins (FUN_00160da0). Per archive, only the types not loaded yet (and that the caller keeps)
//! are added, with:
//!  - the weapon definitions they carry that aren't loaded (and what those fire, their
//!    `projectile`), and the archive's effect and decal types (looked up by name; first wins);
//!  - from its objects file, only the archetypes and meshes their models and those weapons'
//!    models reach (PARTs, LOD meshes, hardpoints...), with their collision surfaces: not the
//!    level's own geometry. The file's vertex and collision data (.ivd, .ipn) are kept whole, as
//!    the meshes and surfaces point into them by offset;
//!  - the materials those meshes name (their textures are found on demand, as everyone's:
//!    `Game::texture_rgba`);
//!  - their motion sets, their animation and face sets with only the channels those use, and
//!    their chatter files;
//!  - the archive's sound bank (first loaded wins, as for any level: their weapons' in-memory
//!    sounds), and their chatter's lines: those are streamed files (resource-type 1) of the
//!    bank, in the level's language wave bank (data/ml-sounds/<lang>/<level>-<lang>.tgz), of
//!    which only those lines' bytes are kept (`SoundBank::subset`).
//!
//! Placements, items, object types, the level file and its geometry aren't read, so nothing
//! the test map lists (the rack, the pickups, the object menu) changes.
//!
//! The turret types are the one exception (#538, `Game::add_turret_assets`, asked for by
//! `Game::load_assets`): the four turret types are defined by the archives of the levels that
//! place them, so the map editor's object tool, which puts turrets on any map, takes them from the
//! archives this pass has unpacked already. Per archive, the turret types not loaded yet, with
//! only their own object types and their debris's (the wreck, the pieces, the blast), their
//! weapons' definitions, their models and collision cut out of the objects file, the materials
//! those name, and the sound bank; the archive's effect and decal types (first wins) as for a
//! character type. The object types of everything else in the file stay unread.
//!
//! `Game::load_weapon_assets` is the other targeted load: the weapon definitions and models of a
//! few named weapons that the loaded data lacks, from the archives that define them, with no
//! types (the guns of the squads' classes where a match's map data lacks one, `play.rs`
//! `load_match_squads`).

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;

use super::archive::Archive;
use super::bxml::{self, Element, SchemaSet, Value};
use super::character::{Game, H_PHYSICS, H_PHYSICS_FILE, H_PHYSICS_NAME};
use super::character_type::{parse_types, CharacterType};
use super::hash::h;
use super::audio::SoundBank;
use super::turret::{parse_turret_types, TurretType};
use super::weapon::{self, WeaponDef};

/// The members of a level archive a type's assets come from (by base name): its objecttypes,
/// objects (with their .ivd / .ipn), materials, animations (.chnl), sound bank (.mem), motion
/// sets and chatter. Not its textures (read on demand) nor its levels-*.xmb.
fn wanted(name: &str) -> bool {
    ["objecttypes", "objects-", "materials-", "animations-", "sounds-", "ms_"].iter().any(|p| name.starts_with(p))
        || name.ends_with("_chatter.xmb")
}

/// Every name hash an element and its descendants carry in their attributes (a hash, a string's
/// hash, the entries of a list): the references an archetype or a mesh makes to others.
fn references(e: &Element, out: &mut HashSet<u32>) {
    fn value(v: &Value, out: &mut HashSet<u32>) {
        match v {
            Value::List(l) => l.iter().for_each(|v| value(v, out)),
            v => {
                if let Some(x) = v.as_hash() {
                    out.insert(x);
                }
            }
        }
    }
    for x in e.walk() {
        x.attrs.iter().for_each(|(_, v)| value(v, out));
    }
}

/// An element's `name` attribute's hash (0 without one).
fn name_of(e: &Element) -> u32 {
    e.attr(h("name")).and_then(|v| v.as_hash()).unwrap_or(0)
}

/// An objects file cut down to what `roots` (archetype or mesh names) reach: the archetypes and
/// meshes they name, and those name, and so on (a compound's PARTs and LOD meshes, a weapon's
/// parts), and the collision surfaces those archetypes name (`<h_f3f067ad h_051ac63e=N>`), in
/// the file's order. With every name the kept elements carry (their materials among them).
/// None when the file has none of the roots.
fn prune_objects(root: &Element, roots: &[u32]) -> Option<(Element, HashSet<u32>)> {
    let archetypes: HashMap<u32, &Element> = root.children_named(h("archetype-library"))
        .flat_map(|l| l.children_named(h("archetype"))).map(|a| (name_of(a), a)).collect();
    let meshes: HashMap<u32, &Element> = root.children_named(h("mesh-library"))
        .flat_map(|l| l.children_named(h("mesh"))).map(|m| (name_of(m), m)).collect();
    let mut kept: HashSet<u32> = HashSet::new();
    let mut refs: HashSet<u32> = HashSet::new();
    let mut queue: Vec<u32> = roots.iter().copied().filter(|r| archetypes.contains_key(r) || meshes.contains_key(r)).collect();
    if queue.is_empty() {
        return None;
    }
    while let Some(n) = queue.pop() {
        if !kept.insert(n) {
            continue;
        }
        let Some(e) = archetypes.get(&n).or(meshes.get(&n)) else { continue };
        let mut found = HashSet::new();
        references(e, &mut found);
        queue.extend(found.iter().copied().filter(|r| !kept.contains(r) && (archetypes.contains_key(r) || meshes.contains_key(r))));
        refs.extend(found);
    }
    // the collision surfaces the kept archetypes name
    let surfaces: HashSet<u32> = kept.iter().filter_map(|n| archetypes.get(n))
        .filter_map(|a| a.child(H_PHYSICS)?.attr(H_PHYSICS_NAME)?.as_hash()).collect();
    let library = |lib: &str, item: &str| -> Vec<Element> {
        root.children_named(h(lib)).map(|l| Element {
            name: l.name, attrs: l.attrs.clone(), text: None,
            children: l.children_named(h(item)).filter(|e| kept.contains(&name_of(e))).cloned().collect(),
        }).filter(|l| !l.children.is_empty()).collect()
    };
    let mut children = library("archetype-library", "archetype");
    children.extend(library("mesh-library", "mesh"));
    children.extend(root.children_named(H_PHYSICS_FILE).map(|t| Element {
        name: t.name, attrs: t.attrs.clone(), text: None,
        children: t.children_named(H_PHYSICS).filter(|s| surfaces.contains(&name_of(s))).cloned().collect(),
    }));
    Some((Element { name: root.name, attrs: root.attrs.clone(), children, text: root.text.clone() }, refs))
}

/// The kinds of document a type's assets are read from, by member name prefix: parsed on the
/// unpacking threads (the motion sets and chatter files are small and read on demand).
const DOCUMENTS: [&str; 5] = ["objecttypes", "objects-", "materials-", "animations-", "sounds-"];

/// A level archive unpacked and its documents parsed (`DOCUMENTS`, by member name), on a thread,
/// with its voice lines.
struct Unpacked {
    ar: Archive,
    docs: Vec<(String, Element)>,
    /// the sounds its chatter files name, each a copy of its data: most are streamed files
    /// (resource-type 1) of its sound bank, in its language wave bank, which isn't kept
    voices: SoundBank,
    /// the members `beside` has copied, by name: the character types' pass and the turret types'
    /// share one copy of each (the objects' vertex and collision data and the sound bank are
    /// megabytes)
    copies: RefCell<HashMap<String, Arc<Vec<u8>>>>,
}

impl Unpacked {
    /// Unpack `archive` of `data_dir` (its `wanted` members), parse its documents with `schemas`,
    /// and take its chatter's sounds out of its sound bank and its language wave bank
    /// (data/ml-sounds/<lang>/<archive>-<lang>.tgz, as `Game::load_bank_streams` attaches
    /// mp_common's: a voice line's file is streamed from there). None of a wave bank that isn't
    /// there.
    fn read(data_dir: &Path, archive: &str, lang: &str, schemas: &SchemaSet) -> Result<Self, String> {
        let ar = Archive::open(&data_dir.join(format!("{archive}.tgz")), wanted)?;
        let mut docs = vec![];
        for n in DOCUMENTS.iter().flat_map(|p| ar.find(p, ".xmb")) {
            if let Some(d) = ar.get(&n) {
                docs.push((n.clone(), bxml::parse(d, schemas).map_err(|e| format!("{n}: {e}"))?));
            }
        }
        // every sound_id of its chatter files (the blocks' alternatives, `Game::load_chatter`)
        let mut ids = HashSet::new();
        for n in ar.find("", "_chatter.xmb") {
            let Some(root) = ar.get(&n).and_then(|d| bxml::parse(d, schemas).ok()) else { continue };
            ids.extend(root.walk().into_iter().filter_map(|e| e.attr(h("sound_id")).and_then(|v| v.as_hash())));
        }
        let mut voices = SoundBank::default();
        if !ids.is_empty() {
            let path = data_dir.join("ml-sounds").join(lang).join(format!("{archive}-{lang}.tgz"));
            let waves = Archive::open(&path, |n| n.ends_with(".xwb")).ok();
            let mut bank = SoundBank::default();
            for (n, root) in docs.iter().filter(|(n, _)| n.starts_with("sounds-")) {
                bank.add(super::audio::library_of(n), root, Arc::new(ar.get(&n.replace(".xmb", ".mem")).unwrap_or(&[]).to_vec()));
                for w in waves.iter().flat_map(|w| w.find("", ".xwb").into_iter().filter_map(|x| w.get(&x))) {
                    bank.add_stream(Arc::new(w.to_vec()));
                }
            }
            voices = bank.subset(&ids);
        }
        Ok(Self { ar, docs, voices, copies: RefCell::default() })
    }

    /// The parsed documents whose name starts with `prefix`, with their names.
    fn docs<'a>(&'a self, prefix: &'a str) -> impl Iterator<Item = &'a (String, Element)> {
        self.docs.iter().filter(move |(n, _)| n.starts_with(prefix))
    }

    /// The member beside document `name` with extension `ext` (an objects file's ".ivd"), whole.
    /// Copied once: a second ask for it shares the first's copy.
    fn beside(&self, name: &str, ext: &str) -> Arc<Vec<u8>> {
        let member = name.replace(".xmb", ext);
        self.copies.borrow_mut().entry(member.clone()).or_insert_with(|| Arc::new(self.ar.get(&member).unwrap_or(&[]).to_vec())).clone()
    }
}

impl Game {
    /// Add the character types that `archives` (level archive names, e.g. "m03_c") define and
    /// the loaded data doesn't, those `keep` passes, with what they need to be spawned (see the
    /// module's comment). The archives are unpacked and parsed on threads, one per core, each
    /// taking the next archive of the list but staying within a core count of the last one added
    /// (so at most that many unpacked archives are held at once), and added in the order given:
    /// where two define a type, the first in `archives` wins. Their voice lines are language
    /// `lang`'s ("en"). Per archive: how many types it added, or why it couldn't be read.
    pub fn load_type_assets(&mut self, data_dir: &Path, archives: &[&str], lang: &str, keep: impl Fn(&CharacterType) -> bool)
        -> Vec<(String, Result<usize, String>)> {
        self.load_assets(data_dir, archives, lang, false, keep)
    }

    /// `load_type_assets`, and with `turrets` each archive's turret types too (`add_turret_assets`,
    /// #538): the map editor's object tool places them on any map. The turret types are added
    /// whatever `keep` says (it chooses character types), and an archive whose characters can't be
    /// added (`Err`) still adds its turrets.
    pub fn load_assets(&mut self, data_dir: &Path, archives: &[&str], lang: &str, turrets: bool, keep: impl Fn(&CharacterType) -> bool)
        -> Vec<(String, Result<usize, String>)> {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let workers = std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(1, archives.len().max(1));
        // (the threads read with a copy of the schemas, as `self` is written meanwhile)
        let schemas = self.schemas.clone();
        let (next, added) = (AtomicUsize::new(0), AtomicUsize::new(0));
        let (send, receive) = std::sync::mpsc::channel::<(usize, Result<Unpacked, String>)>();
        std::thread::scope(|s| {
            for _ in 0..workers {
                let (schemas, next, added, send) = (&schemas, &next, &added, send.clone());
                s.spawn(move || loop {
                    let i = next.fetch_add(1, Ordering::SeqCst);
                    let Some(archive) = archives.get(i) else { break };
                    // wait while `workers` archives before it are read and not yet added
                    while i >= added.load(Ordering::SeqCst) + workers {
                        std::thread::sleep(std::time::Duration::from_millis(2));
                    }
                    let read = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| Unpacked::read(data_dir, archive, lang, schemas)))
                        .unwrap_or_else(|_| Err("its reader stopped".into()));
                    if send.send((i, read)).is_err() {
                        break;
                    }
                });
            }
            drop(send);
            // added in list order, whichever thread finishes first
            let mut waiting: HashMap<usize, Result<Unpacked, String>> = HashMap::new();
            let mut out = vec![];
            while out.len() < archives.len() {
                let Some(u) = waiting.remove(&out.len()) else {
                    match receive.recv() {
                        Ok((i, u)) => { waiting.insert(i, u); }
                        Err(_) => break,
                    }
                    continue;
                };
                let archive = archives[out.len()];
                out.push((archive.to_string(), u.and_then(|u| {
                    let types = self.add_type_assets(&u, archive, &keep);
                    if turrets {
                        self.add_turret_assets(&u);
                    }
                    types
                })));
                added.store(out.len(), Ordering::SeqCst);
            }
            out
        })
    }

    /// Loads the definition and model of each weapon of `weapons` (`CharacterType::weapons`'s
    /// archetype name hashes) that the loaded data lacks, from the archives in `archives` (the
    /// first that defines one wins), and nothing else of the archives: no character types, motion
    /// sets, chatter or placements. For the guns the deathmatch classes carry, where a match's
    /// data lacks one (`play.rs` `load_match_squads`: the L-Shot-75 is not in sdm_e01's data, the
    /// Jax-iP in no sdm map's). Per archive that adds a weapon: the weapons' definitions and what
    /// those fire, the archive's effect and decal types (first wins), the models and collision
    /// those need cut out of the objects file (`prune_objects`), the materials they name (their
    /// textures are found on demand, as everyone's: `Game::texture_rgba`) and the sound bank (first
    /// loaded wins). Returns the weapons still not loaded.
    pub fn load_weapon_assets(&mut self, data_dir: &Path, archives: &[&str], weapons: &[u32]) -> Vec<u32> {
        let mut missing: Vec<u32> = weapons.iter().copied().filter(|w| !self.weapons.contains_key(w)).collect();
        if missing.is_empty() {
            return vec![];
        }
        let schemas = self.schemas.clone();
        for archive in archives {
            let u = match Unpacked::read(data_dir, archive, "en", &schemas) {
                Ok(u) => u,
                Err(e) => {
                    eprintln!("weapons: no {archive}: {e}");
                    continue;
                }
            };
            let files: Vec<&Element> = u.docs("objecttypes").map(|(_, r)| r).collect();
            let mut defs: HashMap<u32, WeaponDef> = HashMap::new();
            for root in &files {
                for w in weapon::parse_weapons(root, &self.strings) {
                    defs.entry(w.name).or_insert(w);
                }
            }
            let mut added: Vec<u32> = vec![];
            let mut want = missing.clone();
            while let Some(w) = want.pop() {
                let Some(d) = defs.get(&w).filter(|_| !self.weapons.contains_key(&w)) else { continue };
                if d.projectile != 0 {
                    want.push(d.projectile);
                }
                self.weapons.insert(w, d.clone());
                added.push(w);
            }
            if added.is_empty() {
                continue;
            }
            missing.retain(|w| !self.weapons.contains_key(w));
            for root in &files {
                self.add_effect_types(root);
                self.add_decals(root);
            }
            // their models and what they fire, cut out of the archive's objects, and the materials those name
            let mut roots: Vec<u32> = vec![];
            let mut arms = added;
            let mut seen = HashSet::new();
            while let Some(w) = arms.pop() {
                let Some(d) = self.weapons.get(&w).filter(|_| seen.insert(w)) else { continue };
                roots.push(d.archetype);
                if d.projectile != 0 {
                    arms.push(d.projectile);
                }
            }
            roots.retain(|&a| a != 0 && self.archetype(a).is_none());
            if !roots.is_empty() {
                let mut referenced: HashSet<u32> = HashSet::new();
                for (n, root) in u.docs("objects-") {
                    let Some((kept, refs)) = prune_objects(root, &roots) else { continue };
                    referenced.extend(refs);
                    self.add_objects(kept, u.beside(n, ".ivd"), u.beside(n, ".ipn"));
                }
                for (_, root) in u.docs("materials-") {
                    self.add_materials(root, |m| referenced.contains(&m));
                }
            }
            for (n, root) in u.docs("sounds-") {
                self.sounds.add(super::audio::library_of(n), root, u.beside(n, ".mem"));
            }
            if missing.is_empty() {
                break;
            }
        }
        missing
    }

    /// One archive's part of `load_type_assets`: how many types it added.
    fn add_type_assets(&mut self, u: &Unpacked, archive: &str, keep: &impl Fn(&CharacterType) -> bool) -> Result<usize, String> {
        let types: Vec<&Element> = u.docs("objecttypes").map(|(_, r)| r).collect();
        let mut new: Vec<CharacterType> = vec![];
        for (n, root) in u.docs("objecttypes") {
            let library = n.trim_start_matches("objecttypes-").trim_end_matches(".xmb");
            for t in parse_types(root, archive, library) {
                if !self.character_types.contains_key(&t.key) && !new.iter().any(|n| n.key == t.key) && keep(&t) {
                    new.push(t);
                }
            }
        }
        if new.is_empty() {
            return Ok(0);
        }
        // their chatter first (the one part that can fail, before anything else is added), by
        // the hashed name, as the game looks names up
        let libraries: HashSet<u32> = new.iter().map(|t| h(t.chatter.trim_end_matches("_chatter"))).collect();
        self.load_chatter(&u.ar, |who| libraries.contains(&h(who)))?;
        // the weapons they carry that aren't loaded, and what those fire
        let mut defs: HashMap<u32, WeaponDef> = HashMap::new();
        for root in &types {
            for w in weapon::parse_weapons(root, &self.strings) {
                defs.entry(w.name).or_insert(w);
            }
        }
        let mut want: Vec<u32> = new.iter().flat_map(|t| t.weapons.iter().copied()).collect();
        while let Some(w) = want.pop() {
            let Some(d) = defs.get(&w).filter(|_| !self.weapons.contains_key(&w)) else { continue };
            if d.projectile != 0 {
                want.push(d.projectile);
            }
            self.weapons.insert(w, d.clone());
        }
        for root in &types {
            self.add_effect_types(root);
            self.add_decals(root);
        }
        // their models and their weapons' and what those fire, whichever archive defined the
        // weapon (the models no loaded objects file has), cut out of the archive's objects, and
        // the materials those name
        let mut arms: Vec<u32> = new.iter().flat_map(|t| t.weapons.iter().copied()).collect();
        let mut seen = HashSet::new();
        let mut roots: Vec<u32> = new.iter().map(|t| t.mesh).collect();
        while let Some(w) = arms.pop() {
            let Some(d) = self.weapons.get(&w).filter(|_| seen.insert(w)) else { continue };
            roots.push(d.archetype);
            if d.projectile != 0 {
                arms.push(d.projectile);
            }
        }
        roots.retain(|&a| a != 0 && self.archetype(a).is_none());
        if !roots.is_empty() {
            let mut names: HashSet<u32> = HashSet::new();
            for (n, root) in u.docs("objects-") {
                let Some((kept, refs)) = prune_objects(root, &roots) else { continue };
                names.extend(refs);
                self.add_objects(kept, u.beside(n, ".ivd"), u.beside(n, ".ipn"));
            }
            for (_, root) in u.docs("materials-") {
                self.add_materials(root, |m| names.contains(&m));
            }
        }
        // their motion sets (by the hashed name, as `CharacterType::motion_set`), then the
        // animation sets those name and their face sets
        let stems: HashSet<u32> = new.iter().map(|t| t.motion_set).collect();
        self.load_motion_sets(&u.ar, |s| stems.contains(&h(s)));
        let sets: HashSet<u32> = new.iter().flat_map(|t| [self.motion_sets.get(&t.motion_set).map_or(0, |m| m.anim_set), t.face_set])
            .filter(|&s| s != 0 && !self.anim_sets.contains_key(&s)).collect();
        if !sets.is_empty() {
            for (n, root) in u.docs("animations-") {
                self.add_animations(root, u.beside(n, ".chnl"), Some(&sets));
            }
        }
        // the sound bank (as `Game::load_sounds` reads one)
        for (n, root) in u.docs("sounds-") {
            self.sounds.add(super::audio::library_of(n), root, u.beside(n, ".mem"));
        }
        // and their chatter's lines, which the bank streams from the language wave bank
        let lines: HashSet<u32> = self.chatter.iter().filter(|(who, _)| libraries.contains(&h(who)))
            .flat_map(|(_, c)| c.values().flatten().copied()).collect();
        self.sounds.merge(&u.voices, &lines);
        let count = new.len();
        for t in new {
            self.add_character_type(t);
        }
        Ok(count)
    }

    /// One archive's turret types (#538): the types its objecttypes' `<turret>` lists define that
    /// aren't loaded (`Game::turret_types`; the first archive to define one wins, as for any
    /// type), with what a placed one needs, as a level that places it has it (`play_turrets.rs`,
    /// `play_scenery.rs`):
    ///  - the turret's object type and the object types its debris list names (the wreck, the
    ///    pieces, the blast: `ObjectType::debris`), looked for in the file until a type brings no
    ///    more; their models (`Game::object_meshes`); and the human turrets' static base
    ///    (`turret::HUMAN_TURRET_STAND`, #614), if the archive defines it;
    ///  - the weapon definition the type's entry holds (`Game::weapons`, keyed by the type's name:
    ///    a clip of -1, so no hand weapon of the rack's) and what it fires;
    ///  - the archive's effect and decal types (first wins): the muzzle and hit effects, the blast;
    ///  - the models and collision those need, cut out of the objects file (`prune_objects`), and
    ///    the materials they name;
    ///  - the sound bank (first loaded wins): the gun's shots and the blast's sounds.
    /// How many turret types it added. Nothing else of the archive's objecttypes is read.
    fn add_turret_assets(&mut self, u: &Unpacked) -> usize {
        let mut new: Vec<TurretType> = vec![];
        for (_, root) in u.docs("objecttypes") {
            for t in parse_turret_types(root) {
                if !self.turret_types.contains_key(&t.name) && !new.iter().any(|n| n.name == t.name) {
                    new.push(t);
                }
            }
        }
        if new.is_empty() {
            return 0;
        }
        // the object types of the turrets and of what they break into, and their models
        let mut names: HashSet<u32> = new.iter().map(|t| t.name).collect();
        // (and the base the levels stand the human turret on, #614, when the archive has it: the
        // map editor's "Human turret on its stand". An archive without it adds nothing)
        names.insert(super::turret::HUMAN_TURRET_STAND);
        loop {
            for (_, root) in u.docs("objecttypes") {
                self.add_object_types(root, Some(&names));
            }
            let more: Vec<u32> = names.iter().filter_map(|n| self.object_types.get(n)).flat_map(|t| t.debris.iter().map(|d| d.kind))
                .filter(|k| !names.contains(k)).collect();
            if more.is_empty() {
                break;
            }
            names.extend(more);
        }
        for (_, root) in u.docs("objecttypes") {
            self.add_object_meshes(root, Some(&names));
            self.add_effect_types(root);
            self.add_decals(root);
        }
        // the weapons the turrets carry, and what those fire
        let mut defs: HashMap<u32, WeaponDef> = HashMap::new();
        for (_, root) in u.docs("objecttypes") {
            for w in weapon::parse_weapons(root, &self.strings) {
                defs.entry(w.name).or_insert(w);
            }
        }
        let mut want: Vec<u32> = new.iter().map(|t| t.name).collect();
        while let Some(w) = want.pop() {
            let Some(d) = defs.get(&w).filter(|_| !self.weapons.contains_key(&w)) else { continue };
            if d.projectile != 0 {
                want.push(d.projectile);
            }
            self.weapons.insert(w, d.clone());
        }
        // their models: the turrets', their debris's and their weapons' and what those fire, cut
        // out of the archive's objects, and the materials those name
        let mut roots: Vec<u32> = names.iter().filter_map(|n| self.object_meshes.get(n).copied()).collect();
        let mut arms: Vec<u32> = new.iter().map(|t| t.name).collect();
        let mut seen = HashSet::new();
        while let Some(w) = arms.pop() {
            let Some(d) = self.weapons.get(&w).filter(|_| seen.insert(w)) else { continue };
            roots.push(d.archetype);
            if d.projectile != 0 {
                arms.push(d.projectile);
            }
        }
        roots.retain(|&a| a != 0 && self.archetype(a).is_none());
        if !roots.is_empty() {
            let mut referenced: HashSet<u32> = HashSet::new();
            for (n, root) in u.docs("objects-") {
                let Some((kept, refs)) = prune_objects(root, &roots) else { continue };
                referenced.extend(refs);
                self.add_objects(kept, u.beside(n, ".ivd"), u.beside(n, ".ipn"));
            }
            for (_, root) in u.docs("materials-") {
                self.add_materials(root, |m| referenced.contains(&m));
            }
        }
        for (n, root) in u.docs("sounds-") {
            self.sounds.add(super::audio::library_of(n), root, u.beside(n, ".mem"));
        }
        let count = new.len();
        for t in new {
            self.turret_types.insert(t.name, t);
        }
        count
    }
}
