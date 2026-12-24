//! Meshes and materials borrowed from other levels' archives than the one played (#984).
//!
//! The game keeps a level's meshes, materials and textures in that level's own archive (`<level>.tgz`: objects-*, materials-*,
//! textures-*) and never reads another level's. What Reloaded adds to the game is furnished with the game's own props where no level
//! has them all (the hummer's cab interior, play_vehicle_cab.rs). The game's files can't be shipped, so nothing is copied into the
//! program: `Props::read` takes what is wanted from the player's own data at run time, as `Game::load_sounds_from` does the sounds a
//! level lacks (#639).
//!
//! It is given a list of `Want`s: a mesh, which brings the materials its geosets name, a material by itself, or what an object stops
//! (its archetype's collision surface, for a prop that people walk round: ship_rooms/furniture.rs, #983), each with the archives
//! that have it, the first choice first. Every archive that is some want's first choice is read once, all at the same time, a thread
//! each (`Game::load_scenery`, what the test map's scenery is built from, #185); what an archive didn't give, because its file is
//! missing or damaged or hasn't the thing, is asked of the next one on its list. What no archive gives is in `Props::missing`, and
//! whoever asked goes without it. Only what was asked for is kept: the geosets, the materials' records and the bytes of the textures
//! they name (`Game::lend_materials`); the archives' memory goes when `read` returns.
//!
//! `read` blocks until it's done, so a caller in play gives it a thread of its own.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;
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
/// archives are read fastest: each archive named first by any of them is unpacked once, whole.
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
    /// the archives read and how long each took on its thread, in the order they were read
    pub archives: Vec<(String, Duration)>,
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
    /// Blocks: a first read of four archives takes about half a second, most of it unpacking them.
    pub fn read(base: &Game, data_dir: &Path, wants: &[Want]) -> Props {
        let mut out = Props { meshes: HashMap::new(), surfaces: HashMap::new(), materials: Game::empty(SchemaSet::default()), missing: vec![], archives: vec![] };
        let mut wanted: Vec<usize> = (0..wants.len()).collect();
        let mut why: HashMap<usize, String> = HashMap::new();
        for round in 0..wants.iter().map(|w| w.from.len()).max().unwrap_or(0) {
            let asked = round_of(wants, &wanted, round);
            // (a thread an archive; each has a Game of its own, so nothing is shared but common's textures)
            let read: Vec<(&str, Duration, Result<Game, String>)> = std::thread::scope(|s| {
                let threads: Vec<_> = asked.keys().map(|&archive| {
                    let mut game = base.scenery_base();
                    s.spawn(move || {
                        let began = Instant::now();
                        let r = game.load_scenery(data_dir, archive).map(|_| game);
                        (archive, began.elapsed(), r)
                    })
                }).collect();
                threads.into_iter().map(|t| t.join().unwrap_or(("?", Duration::ZERO, Err("its reader panicked".into())))).collect()
            });
            let mut got = HashSet::new();
            for ((archive, asks), (_, took, game)) in asked.iter().zip(read) {
                out.archives.push((archive.to_string(), took));
                for &i in asks {
                    let found = game.as_ref().map_err(|e| e.clone()).and_then(|g| out.take(g, wants[i].thing).map_err(|e| format!("{archive}: {e}")));
                    match found {
                        Ok(()) => {
                            got.insert(i);
                        }
                        Err(e) => {
                            why.insert(i, e);
                        }
                    }
                }
            }
            wanted.retain(|i| !got.contains(i));
        }
        out.missing = wanted.into_iter().map(|i| (wants[i].thing, why.remove(&i).unwrap_or_else(|| "no archive named".into()))).collect();
        out
    }

    /// Keep `thing` out of an archive's Game: a mesh's geosets and their materials, a material, or a surface. A mesh whose geosets
    /// name a material the archive lacks is kept without it, as the game draws it (`level_scene::visible`).
    fn take(&mut self, game: &Game, thing: Thing) -> Result<(), String> {
        match thing {
            Thing::Mesh(name) => {
                let geosets = mesh_geosets(game, name)?;
                let ids: Vec<u32> = geosets.iter().map(|g| g.material).collect();
                game.lend_materials(&ids, &mut self.materials);
                self.meshes.insert(name, geosets);
            }
            Thing::Material(id) => {
                if !game.has_material(id) {
                    return Err(format!("{thing} not found"));
                }
                game.lend_materials(&[id], &mut self.materials);
            }
            Thing::Surface(archetype) => {
                let surface = game.archetype_physics(archetype).map(|p| game.collision(p)).filter(|s| !s.is_empty());
                self.surfaces.insert(archetype, surface.ok_or_else(|| format!("{thing} not found"))?);
            }
        }
        Ok(())
    }

    /// One line for the log: how many meshes and materials, from which archives, each with its time.
    pub fn summary(&self) -> String {
        let archives: Vec<String> = self.archives.iter().map(|(a, t)| format!("{a} {:.0} ms", t.as_secs_f32() * 1e3)).collect();
        format!("{} meshes and {} materials from {}", self.meshes.len(), self.materials.materials.len(), archives.join(", "))
    }
}

#[cfg(test)]
mod tests {
    use super::super::archive::Archive;
    use super::*;
    use std::path::PathBuf;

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
