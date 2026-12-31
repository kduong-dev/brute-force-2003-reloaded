//! Meshes and materials borrowed from other levels' archives than the one played (#984).
//!
//! The game keeps a level's meshes, materials and textures in that level's own archive (`<level>.tgz`: objects-*, materials-*,
//! textures-*) and never reads another level's. What Reloaded adds to the game is furnished with the game's own props where no level
//! has them all (the vehicles' interiors, play_interior.rs). The game's files can't be shipped, so nothing is copied into the
//! program: `Props::read` takes what is wanted from the player's own data at run time, as `Game::load_sounds_from` does the sounds a
//! level lacks (#639).
//!
//! It is given a list of `Want`s: a mesh, which brings the materials its geosets name, a material by itself, or what an object stops
//! (its archetype's collision surface, for a prop that people walk round: ship_rooms/furniture.rs, #983), each with the archives
//! that have it, the first choice first. Every archive that is some want's first choice is asked for all of them at once, the archives
//! beside each other, a thread each; what an archive didn't give, because its file is missing or damaged or hasn't the thing, is asked of
//! the next one on its list. What no archive gives is in `Props::missing`, and whoever asked goes without it. Only what was asked for is
//! kept: the geosets, the surfaces, the materials' records and the bytes of the textures they name (`Game::lend_materials`).
//!
//! **An archive is unpacked once for everyone who asks at the same time, and not again for what it has given** (`ask`, #985), however
//! many interiors are furnished from it: unpacking and parsing it (`Game::load_scenery`, what the test map's scenery is built from, #185)
//! is what a read's time goes to.
//!  - What an archive gave is kept for the session (`Shelf::given`): the next interior that wants the same chair of the same archive has
//!    it at once.
//!  - Who asks something of an archive that is being unpacked gets it from that unpacking (`Shelf::asked`): a map with a hummer and a
//!    chopper unpacks the archives they share once.
//!  - No more than `UNPACK_AT_ONCE` are unpacked at the same time, whoever asks.
//!
//! What a read brings back depends on neither the threads nor who asked first: it is what each archive has, kept from before or not.
//!
//! `read` blocks until it's done, so a caller in play gives it a thread of its own (bf_play's play_interior.rs, `Reader`).

use std::collections::{BTreeMap, HashMap};
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use bevy::math::Vec3;

use super::bxml::SchemaSet;
use super::character::{Game, Geoset};
use super::weapon::mesh_geosets;

/// Something `Props::read` reads: by its name's hash.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Thing {
    /// a mesh of the objects file's mesh library (`<mesh name>`), with every material its geosets name
    Mesh(u32),
    /// a material of the materials file (`<Material name>`), with the textures it names
    Material(u32),
    /// what an object of the archetypes file stops (`<archetype name>`): its collision surface, one that has any
    Surface(u32),
}

impl std::fmt::Display for Thing {
    /// "mesh h_ea6bb2cc", "material h_fad855ca", "surface h_fbad6fba": for the logs.
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Thing::Mesh(n) => write!(f, "mesh h_{n:08x}"),
            Thing::Material(n) => write!(f, "material h_{n:08x}"),
            Thing::Surface(n) => write!(f, "surface h_{n:08x}"),
        }
    }
}

/// A thing to borrow and where it is: the archives' names ("e16"), the first choice first. Wants whose first choices are the same few
/// archives are read fastest: each archive named first by any of them is unpacked once, whole. (Best those another interior of the same
/// map is read from: they are unpacked for both together.)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Want {
    pub thing: Thing,
    pub from: &'static [&'static str],
}

/// What `Props::read` brought back.
pub struct Props {
    /// each mesh's geosets, in the archive's order
    pub meshes: HashMap<u32, Vec<Geoset>>,
    /// each surface's triangles with their world material (`Game::collision`), in the archetype's frame
    pub surfaces: HashMap<u32, Vec<([Vec3; 3], u8)>>,
    /// a Game with the materials alone (those of the meshes and those asked for by themselves) and their textures, to build them from
    /// (`level_scene::material`); it has no archive to search, so a texture that wasn't there stays missing
    pub materials: Game,
    /// what wasn't found, with why (the last archive's answer), in the order asked
    pub missing: Vec<(Thing, String)>,
    /// the archives asked, in order, and how long each took on its thread, its wait for its turn with it (`UNPACK_AT_ONCE`): no time at all
    /// (`Duration::ZERO`) for one that had given everything before
    pub archives: Vec<(String, Duration)>,
}

/// How many archives are unpacked at the same time, whoever asks. Four: what the first interior, the hummer's cab, is read from (#984),
/// which therefore comes as soon as it did without a limit.
const UNPACK_AT_ONCE: usize = 4;

/// One thing out of an archive, as it is kept for the session.
struct Piece {
    /// the mesh's geosets, in the archive's order; none for a material by itself
    geosets: Vec<Geoset>,
    /// what an object stops (`Props::surfaces`); none for a mesh or a material
    surface: Vec<([Vec3; 3], u8)>,
    /// its materials and their textures, as `Props::materials` has them
    materials: Game,
}

/// What an archive has to say to one ask: the thing, or why there is none.
type Answer = Result<Arc<Piece>, String>;

/// One archive in this session: what has been asked of it and what it gave.
#[derive(Default)]
struct Shelf {
    /// all it has answered
    given: HashMap<Thing, Answer>,
    /// asked of it and not yet looked for
    asked: Vec<Thing>,
    /// a thread is unpacking it, which takes out all that is `asked` once it's done
    open: bool,
}

/// The archives asked in this session, by their folder and name, and how many of them are being unpacked.
struct Shelves {
    by_archive: BTreeMap<(PathBuf, String), Shelf>,
    open: usize,
}

/// See `Shelves`: a static, since interiors are read on threads of their own, while a level is loaded on another (`ask`).
static SHELVES: Mutex<Shelves> = Mutex::new(Shelves { by_archive: BTreeMap::new(), open: 0 });
/// Told each time an archive is done with: what was asked of it is there, and another may be unpacked.
static UNPACKED: Condvar = Condvar::new();

/// `SHELVES`, held. (Nothing that is read runs while it's held, so what a panic left behind is whole.)
fn shelves() -> MutexGuard<'static, Shelves> {
    SHELVES.lock().unwrap_or_else(|e| e.into_inner())
}

/// Ask the archive `key` (its folder and name) for `things`: its answers in the same order, and whether it was unpacked for them, by this
/// thread, with `open`, or by another this one waited for.
fn ask(key: &(PathBuf, String), things: &[Thing], open: &dyn Fn() -> Result<Game, String>) -> (Vec<Answer>, bool) {
    let mut waited = false;
    let mut held = shelves();
    loop {
        let all = &mut *held;
        let shelf = all.by_archive.entry(key.clone()).or_default();
        let new: Vec<Thing> = things.iter().filter(|t| !shelf.given.contains_key(t)).copied().collect();
        if new.is_empty() {
            return (things.iter().map(|t| shelf.given[t].clone()).collect(), waited);
        }
        waited = true;
        for t in new {
            if !shelf.asked.contains(&t) {
                shelf.asked.push(t);
            }
        }
        if shelf.open || all.open >= UNPACK_AT_ONCE {
            held = UNPACKED.wait(held).unwrap_or_else(|e| e.into_inner());
            continue;
        }
        shelf.open = true;
        all.open += 1;
        drop(held);
        unpack(key, open);
        held = shelves();
    }
}

/// Unpack the archive `key`, whose shelf is marked open, with `open`, and put on its shelf all that has been asked of it, by anyone, till
/// that is done.
fn unpack(key: &(PathBuf, String), open: &dyn Fn() -> Result<Game, String>) {
    let archive = &key.1;
    // (a file that makes the reader panic is one more file that can't be read: those who wait for it are told so)
    let game = catch_unwind(AssertUnwindSafe(open)).unwrap_or_else(|_| Err(format!("{archive}: its reader panicked")));
    loop {
        let mut held = shelves();
        let all = &mut *held;
        let shelf = all.by_archive.entry(key.clone()).or_default();
        let asked = std::mem::take(&mut shelf.asked);
        if asked.is_empty() {
            shelf.open = false;
            all.open -= 1;
            UNPACKED.notify_all();
            return;
        }
        drop(held);
        let answers: Vec<(Thing, Answer)> = asked.into_iter().map(|t| {
            let found = game.as_ref().map_err(|e| e.clone()).and_then(|g| {
                catch_unwind(AssertUnwindSafe(|| Piece::out_of(g, t))).unwrap_or_else(|_| Err(format!("{t}: its reader panicked"))).map_err(|e| format!("{archive}: {e}"))
            });
            (t, found.map(Arc::new))
        }).collect();
        shelves().by_archive.entry(key.clone()).or_default().given.extend(answers);
    }
}

impl Piece {
    /// `thing` out of an archive's Game: a mesh's geosets and their materials, a material, or a surface. A mesh whose geosets name a
    /// material the archive lacks is kept without it, as the game draws it (`level_scene::visible`).
    fn out_of(game: &Game, thing: Thing) -> Result<Piece, String> {
        let mut piece = Piece { geosets: vec![], surface: vec![], materials: Game::empty(SchemaSet::default()) };
        match thing {
            Thing::Mesh(name) => {
                piece.geosets = mesh_geosets(game, name)?;
                let ids: Vec<u32> = piece.geosets.iter().map(|g| g.material).collect();
                game.lend_materials(&ids, &mut piece.materials);
            }
            Thing::Material(id) => {
                if !game.has_material(id) {
                    return Err(format!("{thing} not found"));
                }
                game.lend_materials(&[id], &mut piece.materials);
            }
            Thing::Surface(archetype) => {
                let surface = game.archetype_physics(archetype).map(|p| game.collision(p)).filter(|s| !s.is_empty());
                piece.surface = surface.ok_or_else(|| format!("{thing} not found"))?;
            }
        }
        Ok(piece)
    }
}

/// Which archive each want is asked of in round `round` (its first choice in round 0), for those still `wanted` (indices into
/// `wants`): the archives by name, so that what is read, and whose copy of a shared material is kept, never depends on the threads.
fn round_of(wants: &[Want], wanted: &[usize], round: usize) -> BTreeMap<&'static str, Vec<usize>> {
    let mut by_archive: BTreeMap<&'static str, Vec<usize>> = BTreeMap::new();
    for &i in wanted {
        if let Some(a) = wants[i].from.get(round) {
            by_archive.entry(a).or_default().push(i);
        }
    }
    by_archive
}

impl Props {
    /// Read `wants` from the archives in `data_dir`, `base` giving the documents' schemas and common's textures (some props use them).
    /// Blocks: a first read of four archives takes about half a second, most of it unpacking them; what this session has read of the same
    /// archives before is there at once (see the module's notes).
    pub fn read(base: &Game, data_dir: &Path, wants: &[Want]) -> Props {
        let mut out = Props { meshes: HashMap::new(), surfaces: HashMap::new(), materials: Game::empty(SchemaSet::default()), missing: vec![], archives: vec![] };
        let mut wanted: Vec<usize> = (0..wants.len()).collect();
        let mut why: HashMap<usize, String> = HashMap::new();
        for round in 0..wants.iter().map(|w| w.from.len()).max().unwrap_or(0) {
            let asked = round_of(wants, &wanted, round);
            // (a thread an archive; each unpacks it into a Game of its own, so nothing is shared but common's textures)
            let answered: Vec<(Vec<Answer>, Duration)> = std::thread::scope(|s| {
                let threads: Vec<_> = asked.iter().map(|(&archive, asks)| {
                    s.spawn(move || {
                        let began = Instant::now();
                        let things: Vec<Thing> = asks.iter().map(|&i| wants[i].thing).collect();
                        let (answers, unpacked) = ask(&(data_dir.to_path_buf(), archive.to_string()), &things, &|| {
                            let mut game = base.scenery_base();
                            game.load_scenery(data_dir, archive).map(|_| game)
                        });
                        (answers, if unpacked { began.elapsed() } else { Duration::ZERO })
                    })
                }).collect();
                threads.into_iter().map(|t| t.join().unwrap_or_else(|e| resume_unwind(e))).collect()
            });
            // (in the archives' order, and each one's in the order asked, so whose copy of a shared material is kept is always the same)
            for ((archive, asks), (answers, took)) in asked.iter().zip(answered) {
                out.archives.push((archive.to_string(), took));
                for (&i, answer) in asks.iter().zip(answers) {
                    match answer {
                        Ok(piece) => {
                            out.keep(wants[i].thing, &piece);
                            wanted.retain(|&w| w != i);
                        }
                        Err(e) => {
                            why.insert(i, e);
                        }
                    }
                }
            }
        }
        out.missing = wanted.into_iter().map(|i| (wants[i].thing, why.remove(&i).unwrap_or_else(|| "no archive named".into()))).collect();
        out
    }

    /// Put `piece`, what an archive gave for `thing`, with the rest: a material that is here already, another archive's, stays as it is.
    fn keep(&mut self, thing: Thing, piece: &Piece) {
        let ids: Vec<u32> = piece.materials.materials.keys().copied().collect();
        piece.materials.lend_materials(&ids, &mut self.materials);
        match thing {
            Thing::Mesh(name) => {
                self.meshes.insert(name, piece.geosets.clone());
            }
            Thing::Surface(archetype) => {
                self.surfaces.insert(archetype, piece.surface.clone());
            }
            Thing::Material(_) => {}
        }
    }

    /// One line for the log: how many meshes and materials, from which archives, each with its time.
    pub fn summary(&self) -> String {
        let took = |t: &Duration| if t.is_zero() { "read before".to_string() } else { format!("{:.0} ms", t.as_secs_f32() * 1e3) };
        let archives: Vec<String> = self.archives.iter().map(|(a, t)| format!("{a} {}", took(t))).collect();
        format!("{} meshes and {} materials from {}", self.meshes.len(), self.materials.materials.len(), archives.join(", "))
    }
}

#[cfg(test)]
mod tests {
    use super::super::archive::Archive;
    use super::*;
    use std::collections::HashSet;
    use std::sync::atomic::{AtomicUsize, Ordering};

    const SEAT: Want = Want { thing: Thing::Mesh(0xEA6B_B2CC), from: &["mp8", "e34"] };
    const RADIO: Want = Want { thing: Thing::Mesh(0xF44F_3BC3), from: &["e16"] };

    /// Each archive is asked once a round for everything whose choice it is then, in the names' order; a want that has run out of
    /// archives is asked of none.
    #[test]
    fn wants_are_grouped_by_archive() {
        let other = Want { thing: Thing::Material(1), from: &["e16", "mp8"] };
        let wants = [SEAT, RADIO, other];
        let first = round_of(&wants, &[0, 1, 2], 0);
        assert_eq!(first.into_iter().collect::<Vec<_>>(), vec![("e16", vec![1, 2]), ("mp8", vec![0])]);
        let second = round_of(&wants, &[0, 1, 2], 1);
        assert_eq!(second.into_iter().collect::<Vec<_>>(), vec![("e34", vec![0]), ("mp8", vec![2])]);
        assert_eq!(round_of(&wants, &[1], 1).len(), 0);
    }

    /// An archive's Game with nothing in it but the materials `ids`, for the shelf's tests, which open none of the player's files.
    fn stocked(ids: &[u32]) -> Game {
        let mut g = Game::empty(SchemaSet::default());
        g.materials.extend(ids.iter().map(|&id| (id, HashMap::new())));
        g
    }

    /// An archive of a test's own.
    fn archive(name: &str) -> (PathBuf, String) {
        (PathBuf::from("a test"), name.to_string())
    }

    /// Everyone who asks something of an archive while it is unpacked has it from that unpacking, and what it gave, or hasn't got, is kept:
    /// asked again, nothing is unpacked.
    #[test]
    fn an_archive_is_unpacked_once_for_all_who_ask() {
        const WHO: usize = 6;
        let (key, opened) = (archive("shared"), AtomicUsize::new(0));
        // (it opens once all have asked)
        let open = || {
            opened.fetch_add(1, Ordering::SeqCst);
            while shelves().by_archive.get(&key).map_or(0, |s| s.asked.len()) < WHO + 1 {
                std::thread::yield_now();
            }
            Ok(stocked(&(0..WHO as u32).collect::<Vec<_>>()))
        };
        let wanted = |k: u32| [Thing::Material(k), Thing::Material(99)];
        std::thread::scope(|s| {
            for k in 0..WHO as u32 {
                let (key, open) = (&key, &open);
                s.spawn(move || {
                    let (answers, unpacked) = ask(key, &wanted(k), open);
                    assert!(unpacked && answers[0].as_ref().is_ok_and(|p| p.materials.has_material(k)));
                    assert_eq!(answers[1].as_ref().err().map(String::as_str), Some("shared: material h_00000063 not found"));
                });
            }
        });
        assert_eq!(opened.load(Ordering::SeqCst), 1);
        let (answers, unpacked) = ask(&key, &wanted(3), &|| panic!("it has answered all of this"));
        assert!(!unpacked && answers[0].is_ok() && answers[1].is_err());
    }

    /// No more archives than `UNPACK_AT_ONCE` are unpacked at the same time, and every one gets its turn; one whose reader panics is a
    /// file that can't be read, and holds nobody up.
    #[test]
    fn archives_take_turns() {
        let (now, most) = (AtomicUsize::new(0), AtomicUsize::new(0));
        std::thread::scope(|s| {
            for k in 0..3 * UNPACK_AT_ONCE {
                let (now, most) = (&now, &most);
                s.spawn(move || {
                    let (answers, _) = ask(&archive(&format!("turn {k}")), &[Thing::Material(7)], &|| {
                        most.fetch_max(now.fetch_add(1, Ordering::SeqCst) + 1, Ordering::SeqCst);
                        std::thread::sleep(Duration::from_millis(5));
                        now.fetch_sub(1, Ordering::SeqCst);
                        if k % 3 == 0 { panic!("a damaged file (the test's own)") } else { Ok(stocked(&[7])) }
                    });
                    assert_eq!(answers[0].is_ok(), k % 3 != 0);
                    if k % 3 == 0 {
                        assert_eq!(answers[0].as_ref().err(), Some(&format!("turn {k}: its reader panicked")));
                    }
                });
            }
        });
        assert!((1..=UNPACK_AT_ONCE).contains(&most.load(Ordering::SeqCst)), "{most:?}");
        assert_eq!(now.load(Ordering::SeqCst), 0);
    }

    /// The game's data folder and a Game with common's schemas, None without the data (BF_DATA_DIR, else ../Brute Force/data), as the
    /// sound loader's tests have it (character.rs).
    fn data() -> Option<(PathBuf, Game)> {
        let dir = std::env::var_os("BF_DATA_DIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("../Brute Force/data"));
        let common = Archive::open(&dir.join("common.tgz"), |n| n.ends_with(".xsb")).ok()?;
        let mut schemas = SchemaSet::default();
        for n in common.find("", ".xsb") {
            schemas.add(common.get(&n)?).ok()?;
        }
        Some((dir, Game::empty(schemas)))
    }

    /// An archive that isn't there costs only what no other archive has: the seat comes from its second choice, the radio is reported
    /// missing. Skipped without the game's data.
    #[test]
    fn a_missing_archive_is_passed_over() {
        let Some((dir, base)) = data() else { return };
        let seat = Want { from: &["no_such_level", "mp8"], ..SEAT };
        let radio = Want { from: &["no_such_level"], ..RADIO };
        let nothing = Want { thing: Thing::Mesh(0x1234_5678), from: &["mp8"] };
        let p = Props::read(&base, &dir, &[seat, radio, nothing]);
        assert_eq!(p.meshes.keys().copied().collect::<Vec<_>>(), vec![0xEA6B_B2CC]);
        // (the seat's four materials came with it, with their textures)
        let ids: HashSet<u32> = p.meshes[&0xEA6B_B2CC].iter().map(|g| g.material).collect();
        assert_eq!(ids.len(), 4);
        let mut materials = p.materials;
        for id in ids {
            let t = materials.material_texture(id).unwrap_or_else(|| panic!("h_{id:08x} has no texture"));
            assert!(materials.texture_mips(t).is_some(), "h_{id:08x}'s texture h_{t:08x}");
        }
        assert_eq!(p.missing.iter().map(|m| m.0).collect::<Vec<_>>(), vec![radio.thing, nothing.thing]);
        assert!(p.missing[1].1.starts_with("mp8: "), "{:?}", p.missing);
        // (read again, it comes from what is kept, the same, and no archive takes any time)
        let again = Props::read(&base, &dir, &[seat, radio, nothing]);
        assert_eq!(again.missing, p.missing);
        assert!(again.archives.iter().map(|a| &a.0).eq(p.archives.iter().map(|a| &a.0)) && again.archives.iter().all(|a| a.1.is_zero()), "{:?}", again.archives);
        let corners = |m: &HashMap<u32, Vec<Geoset>>| m[&0xEA6B_B2CC].iter().map(|g| g.positions.clone()).collect::<Vec<_>>();
        assert_eq!(corners(&again.meshes), corners(&p.meshes));
        let mut kept = again.materials;
        for g in &p.meshes[&0xEA6B_B2CC] {
            let t = kept.material_texture(g.material).expect("its texture");
            assert_eq!(kept.texture_mips(t).map(|m| m.levels.len()), materials.texture_mips(t).map(|m| m.levels.len()));
        }
    }

    /// What the seat stops comes by its archetype's name: about as big as the seat is drawn, and one no archive has is reported missing.
    /// Skipped without the game's data.
    #[test]
    fn a_surface_is_read_by_its_archetype() {
        let Some((dir, base)) = data() else { return };
        let seat = Want { thing: Thing::Surface(0xFBAD_6FBA), ..SEAT };
        let nothing = Want { thing: Thing::Surface(0x1234_5678), ..SEAT };
        let p = Props::read(&base, &dir, &[SEAT, seat, nothing]);
        assert_eq!(p.missing.iter().map(|m| m.0).collect::<Vec<_>>(), vec![nothing.thing]);
        let size = |points: &mut dyn Iterator<Item = Vec3>| { let (lo, hi) = points.fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(p), hi.max(p))); hi - lo };
        let stops = size(&mut p.surfaces[&0xFBAD_6FBA].iter().flat_map(|(t, _)| *t));
        let drawn = size(&mut p.meshes[&0xEA6B_B2CC].iter().flat_map(|g| &g.positions).map(|p| Vec3::from(*p)));
        assert!((stops - drawn).abs().max_element() < 0.3, "it stops {stops:.2}, drawn {drawn:.2}");
    }
}
