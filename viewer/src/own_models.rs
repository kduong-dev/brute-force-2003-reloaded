//! Reloaded's own models (#1022): things made for Reloaded, not the game's, built into the program and
//! put on a map by the map editor as its scenery is. The first is the Confederation's capital ship of
//! the game's movies, which the game's data has no model of. The game itself has nothing like this: how
//! a model is stored, named, drawn and met is Reloaded's own (viewer/docs/own-models.md).
//!
//!  - **The files** (`viewer/assets/own/`): a model is three .glb files, built into the exe
//!    (`include_bytes!`), so a release holds them and nothing else has to be there: the near one with its
//!    textures; the far one, of fewer triangles, which wears the near one's materials (`parts`); and the
//!    collision, positions alone (`solids`). The capital ship's are written by `capital_ship.py`, beside
//!    them, which builds the shapes and paints the textures by itself and reads no file.
//!  - **The names**: a map file names a model by `SOURCE` and `OwnModel::name`, in words, so the file says
//!    what it holds and a program without the model can say which it left out. In the program a model goes
//!    by the hash of its name, as a piece of the game's scenery goes by its type's (`OwnModel::key`), in
//!    the place of a level's zone `SOURCE`: the editor's tools take it as they take any piece.
//!  - **Frame**: metres, x forward, y up, z to starboard, as a .glb has it; a model is put on a map
//!    unscaled. Its place on a map is its lowest point's height (`OwnModel::keel`), over or under the
//!    file's origin, which for the ship is on its centre line: so it's set on the ground, lifted and read
//!    in a map file as the game's pieces are, which have their origins at their feet.
//!  - **Reading** is with the `gltf` crate, which Bevy's own .glb loader reads with too. Bevy's loader isn't
//!    used: it hands a model over some frames later (a capture has to repeat to the frame), makes no
//!    smaller levels of the textures, and takes only a mesh's first vertex colours, which the far file has
//!    all white (its real ones are its second: `mesh_of`).
//!  - **Its engines' light** isn't the files': engine_glow.rs makes it.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};

use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::render_resource::TextureFormat;

use crate::arena::Solids;
use crate::bf::character::Address;
use crate::bf::hash::h;
use crate::bf::level::LU_GEOSET;
use crate::bf::pieces::Piece;
use crate::bf::texture::{MipLevel, Mips};
use crate::engine_glow::{insides, Engine};
use crate::level_scene::{Lamps, LevelMaterial, ObjectPart};
use crate::scene::mip_image;

/// The source a map file and the hooks name Reloaded's own models by (`"source": "reloaded"`,
/// `reloaded:capital_ship`), where a piece of the game's has its level's zone. No level has the name.
pub const SOURCE: &str = "reloaded";

/// The name of the models' group in the map editor's scenery list.
pub const GROUP: &str = "Reloaded";

/// The game's world material a metal ship's collision is of: `WMAT_SOLID_METAL`, 3 in the game's table of
/// their names (0x3bf7d4, parsed by FUN_00187020). What a step on it sounds like, and what a shot into it
/// throws up.
const SOLID_METAL: u8 = 3;

/// One of Reloaded's own models (see the module's notes).
pub struct OwnModel {
    /// its name in a map file and in the hooks. Kept for good once a release has it: players' maps name it
    pub name: &'static str,
    /// what the editor calls it
    pub title: &'static str,
    /// how far across it is (m), its longest side, for the scenery list
    pub size: f32,
    /// how far (m) its lowest point is under the .glb files' origin: its origin on a map (the module's
    /// notes, "Frame"). Kept for good as its name is: it's where a map's heights are taken from
    keel: f32,
    /// how far off (m, from its box) the far model takes the near one's place (bf_play's
    /// play_placed_models.rs `far_wanted`)
    pub far_from: f32,
    /// the game's world material its collision is of
    material: u8,
    /// how far its colours are lifted for the game's light (`lifted`): how many times as bright a nearly
    /// black one is made, 1 to leave them as the files have them
    lift: f32,
    /// its rooms: what faces into one of them the sun doesn't reach, so it's flagged indoor
    /// (`ObjectPart::indoor`) as the game flags a building's rooms
    rooms: &'static [Room],
    /// its engines, whose nozzles' insides and halos are made by code (engine_glow.rs)
    engines: &'static [Engine],
    /// the near model's .glb
    near: &'static [u8],
    /// the far model's .glb
    far: &'static [u8],
    /// the collision's .glb
    collision: &'static [u8],
    /// what tells its version from another's, once it's been asked for (`stamp`)
    stamped: OnceLock<u32>,
}

/// A room of a model's (`OwnModel::rooms`), in its .glb files' frame (m).
#[derive(Debug)]
enum Room {
    /// one with straight walls, between two corners
    Box(Vec3, Vec3),
    /// a round one: its middle (x, z), its radius, and the heights it's between
    Round { middle: Vec2, radius: f32, floor: f32, top: f32 },
}

/// How far (m) past a room's walls still counts as in it (`Room::holds`): what's set against them reaches
/// into them by a few centimetres. The thinnest walls between a room and the open, a deckhouse's, are 0.4 m
/// thick (`capital_ship.py` house).
const ROOM_SLACK: f32 = 0.1;

/// How far (m) in front of a surface the place is that says whether it's a room's (`OwnModel::faces_a_room`):
/// far enough to be on the one side of a wall for sure.
const IN_FRONT: f32 = 0.05;

impl Room {
    /// Whether `p` is in it, or on its walls.
    fn holds(&self, p: Vec3) -> bool {
        match *self {
            Room::Box(lo, hi) => p.cmpge(lo - ROOM_SLACK).all() && p.cmple(hi + ROOM_SLACK).all(),
            Room::Round { middle, radius, floor, top } => p.xz().distance(middle) <= radius + ROOM_SLACK && (floor - ROOM_SLACK..=top + ROOM_SLACK).contains(&p.y),
        }
    }
}

/// Reloaded's own models, in the scenery list's order. The capital ship is 800 m long, the product
/// owner's choice (`capital_ship.py` SCALE).
pub static MODELS: [OwnModel; 1] = [OwnModel {
    name: "capital_ship",
    title: "Capital ship",
    size: 800.0,
    // (the near file's lowest corner is at -84.79 m)
    keel: 84.8,
    // (on the largest made map, 1,024 m a side, it's the near one nearly everywhere: a frame costs no more
    // with it than with the far one on the machine it was measured on, and what the far one leaves out,
    // blocks of 5 m and lit windows, is still some 6 pixels across at 900 m on a screen 1,080 lines high)
    far_from: 900.0,
    material: SOLID_METAL,
    // (by eye beside the movies' frames of the ship, whose hull is black or a very dark blue-grey with its
    // plates' seams just to be seen where light falls on it: on the sky battle map a dark plate in the shade
    // comes out at (16, 20, 30) of 255, one facing the sun at (58, 61, 79), and in the movies they're from
    // (20, 18, 25) to (57, 70, 87). 6, tried first, was picked by the whole ship's middling brightness, which
    // its pale panels are part of: the hull read as grey, up to (92, 95, 122))
    lift: 2.0,
    // (the hollows `capital_ship.py` carves out of the hull for what people use, `carve` and "what people
    // use": the bay from the hull's belly to its dome, the two docks a troop ship puts its nose in, the
    // corridor, the hall, the lift's shaft and the stair up through the deck into its deckhouse, each with
    // its doorway from the hall. The yard and the trenches are open to the sky)
    rooms: &[
        Room::Round { middle: Vec2::new(-23.14, 0.0), radius: 41.32, floor: -38.84, top: 25.21 },
        Room::Box(Vec3::new(1.86, -5.0, -9.0), Vec3::new(24.36, 10.0, 9.0)),
        Room::Box(Vec3::new(-32.14, -5.0, 25.0), Vec3::new(-14.14, 10.0, 51.0)),
        Room::Box(Vec3::new(-74.0, -5.0, -2.5), Vec3::new(-62.4, -1.0, 2.5)),
        Room::Box(Vec3::new(-85.0, -5.0, -32.0), Vec3::new(-73.0, -0.5, 32.0)),
        Room::Box(Vec3::new(-82.0, -5.4, 35.0), Vec3::new(-76.0, 42.52, 41.0)),
        Room::Box(Vec3::new(-80.6, -5.0, 31.0), Vec3::new(-77.4, -1.5, 36.0)),
        Room::Box(Vec3::new(-84.9, -5.0, -40.8), Vec3::new(-73.1, 42.52, -33.2)),
        Room::Box(Vec3::new(-76.3, -5.0, -34.2), Vec3::new(-73.15, -1.5, -31.0)),
    ],
    // (`capital_ship.py` POD, twice, and TAIL, by its SCALE. All three are lit, as the model has them. No
    // movie shows that: the two pods burn in MB05, MB15 and MB19, and only the tail in MB03)
    engines: &[
        Engine { rim: Vec3::new(-308.26, 6.61, 59.50), mouth: 10.70, disc: 8.68, depth: 9.92 },
        Engine { rim: Vec3::new(-308.26, 6.61, -59.50), mouth: 10.70, disc: 8.68, depth: 9.92 },
        Engine { rim: Vec3::new(-360.33, 2.48, 0.0), mouth: 13.39, disc: 9.30, depth: 9.92 },
    ],
    near: include_bytes!("../assets/own/capital-ship.glb"),
    far: include_bytes!("../assets/own/capital-ship-far.glb"),
    collision: include_bytes!("../assets/own/capital-ship-collision.glb"),
    stamped: OnceLock::new(),
}];

/// The model a map file or a hook names (`OwnModel::name`, in any case), if the program has it.
pub fn by_name(name: &str) -> Option<&'static OwnModel> {
    MODELS.iter().find(|m| m.name.eq_ignore_ascii_case(name.trim()))
}

/// The model of `zone`'s piece of type `kind`, if it's one of Reloaded's own: `zone` is `SOURCE` and
/// `kind` the model's `key`.
pub fn of_piece(zone: &str, kind: u32) -> Option<&'static OwnModel> {
    MODELS.iter().find(|m| zone.eq_ignore_ascii_case(SOURCE) && m.key() == kind)
}

/// What the editor calls `zone`'s piece of type `kind`: one of Reloaded's own by its title, a piece of
/// the game's by its zone and its type's hash, the only name the data has for it.
pub fn piece_name(zone: &str, kind: u32) -> String {
    of_piece(zone, kind).map_or_else(|| format!("{zone} h_{kind:08x}"), |m| m.title.to_string())
}

/// A model's two levels of detail as they're drawn (`OwnModel::parts`).
pub struct Parts {
    pub near: Vec<ObjectPart>,
    pub far: Vec<ObjectPart>,
}

impl OwnModel {
    /// What it goes by in the program: its name's hash, by the function the game hashes its names with
    /// (`bf::hash::h`), where a piece of the game's scenery has its type's.
    pub fn key(&self) -> u32 {
        h(self.name)
    }

    /// What tells this version's of it from another's: an FNV-1a hash of all that the editor's picture of it is
    /// made from (`parts`; bf_play's play_thumbs.rs keeps pictures between runs): its far .glb, the near one,
    /// whose materials that wears, its `lift`, its `rooms` and its `engines`. Worked out once: the two files
    /// are 4.8 MB.
    pub fn stamp(&self) -> u32 {
        *self.stamped.get_or_init(|| {
            let numbers = format!("{} {:?} {:?}", self.lift, self.rooms, self.engines);
            self.far.iter().chain(self.near).chain(numbers.as_bytes()).fold(0x811c_9dc5u32, |h, &b| (h ^ b as u32).wrapping_mul(0x0100_0193))
        })
    }

    /// It as a piece of the scenery tool's (bf/pieces.rs `Piece`): its key as its type and archetype,
    /// placed in no level, and lit part by part (LU_GEOSET: the inside parts by the map's indoor light).
    pub fn piece(&self) -> Piece {
        Piece { kind: self.key(), archetype: self.key(), placed: 0, parts: 1, size: self.size, solid: true, common: false, light_usage: LU_GEOSET }
    }

    /// Its collision, as closed solids in its own frame, from its lowest point up (arena/solids.rs): every
    /// triangle of the collision .glb, its nodes' places put in.
    pub fn solids(&self) -> Result<Solids, String> {
        let file = File::open(self.collision)?;
        let mut tris = vec![];
        for (_, at, prim) in file.primitives()? {
            let (positions, indices) = file.shape(&prim)?;
            let corners: Vec<Vec3> = positions.into_iter().map(|p| at.transform_point3(Vec3::from(p)) + Vec3::Y * self.keel).collect();
            for t in indices.chunks_exact(3) {
                tris.push([0, 1, 2].map(|k| corners[t[k] as usize]));
            }
        }
        Ok(Solids::of(&tris, self.material))
    }

    /// Its near and far models made ready to draw, in its own frame, from its lowest point up, their meshes,
    /// materials and textures put in the stores: each with the level materials' lights `lamps`, what's in
    /// its rooms with `inside`'s (on the test map, whose own buffer leaves an indoor surface lit as an outdoor
    /// one until the map has an indoor light: play_placed_models.rs). The rooms' walls are the hull's, so
    /// each of the files' shapes is parted in two, its triangles that face into a room and the rest. The far
    /// model wears the near one's materials, found by their names: its file has no textures, and its vertex
    /// colours are the near one's, divided by the textures' mean brightness (`capital_ship.py` MEAN), so
    /// without them it would be too bright. Its nozzles' insides are left out of both, and `insides`' are one
    /// more part of each.
    pub fn parts(&self, meshes: &mut Assets<Mesh>, materials: &mut Assets<LevelMaterial>, images: &mut Assets<Image>, lamps: &Lamps,
                 inside: &Lamps) -> Result<Parts, String> {
        let (near, far) = (File::open(self.near)?, File::open(self.far)?);
        let looks = Looks::read(&near, images)?;
        let mut made: HashMap<(String, bool), Handle<LevelMaterial>> = HashMap::new();
        let up = Mat4::from_translation(Vec3::Y * self.keel);
        let mut parts_of = |file: &File| -> Result<Vec<ObjectPart>, String> {
            let prims = file.primitives()?;
            let look_of = |prim: &gltf::Primitive| {
                let name = prim.material().name().unwrap_or_default().to_string();
                looks.0.get(&name).cloned().map(|l| (name.clone(), l)).ok_or_else(|| format!("no material \"{name}\" in the near model"))
            };
            let halves: Vec<_> = prims.iter().flat_map(|p| [(p, false), (p, true)]).collect();
            let shapes = side_by_side(&halves, |((_, at, prim), indoor)| {
                let bumps = look_of(prim)?.1.normal_map_texture.is_some();
                file.mesh_of(prim, bumps, self.lift, |t| {
                    let t = t.map(|p| at.transform_point3(p));
                    self.faces_a_room(t) == *indoor && !self.engines.iter().any(|e| e.holds(t))
                })
            });
            let mut parts = vec![];
            for ((&(node, at, ref prim), indoor), mesh) in halves.into_iter().zip(shapes) {
                let Some(mesh) = mesh? else { continue };
                let (name, look) = look_of(prim)?;
                let material = made.entry((name, indoor)).or_insert_with(|| {
                    let lamps = if indoor { inside } else { lamps };
                    materials.add(LevelMaterial { base: look, extension: lamps.clone() })
                });
                parts.push(ObjectPart { mesh: meshes.add(mesh), material: material.clone(), at: Transform::from_matrix(up * at), slide: None, name: h(node),
                                        material_id: 0, indoor });
            }
            if !self.engines.is_empty() {
                let material = made.entry(("engines' insides".to_string(), false)).or_insert_with(|| {
                    materials.add(LevelMaterial { base: StandardMaterial { unlit: true, ..default() }, extension: lamps.clone() })
                });
                parts.push(ObjectPart { mesh: meshes.add(insides(self.engines)), material: material.clone(), at: Transform::from_matrix(up), slide: None,
                                        name: h("engines"), material_id: 0, indoor: false });
            }
            Ok(parts)
        };
        Ok(Parts { near: parts_of(&near)?, far: parts_of(&far)? })
    }

    /// Where its engines' halos go (`Engine::halo`), in its own frame, from its lowest point up.
    pub fn halos(&self) -> impl Iterator<Item = Transform> + '_ {
        self.engines.iter().map(|e| {
            let at = e.halo();
            at.with_translation(at.translation + Vec3::Y * self.keel)
        })
    }

    /// Whether `p`, in its .glb files' frame, is in one of its rooms.
    fn in_a_room(&self, p: Vec3) -> bool {
        self.rooms.iter().any(|r| r.holds(p))
    }

    /// Whether triangle `t` (its corners in its .glb files' frame, wound as the files draw it) is one of a
    /// room's: the place just in front of its middle is in one. By its corners it couldn't be told: a
    /// deckhouse's walls and roof are blocks that run on past the room they stand round, and their inner side,
    /// lit by the sun, stood out over the dark stair.
    fn faces_a_room(&self, t: [Vec3; 3]) -> bool {
        let front = (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero();
        self.in_a_room((t[0] + t[1] + t[2]) / 3.0 + front * IN_FRONT)
    }
}

/// The brightness (linear, 0 to 1) a colour has to be under to be lifted (`lifted`): the ship's pale plates'
/// (0.41, `capital_ship.py` COL, over their picture's mean of 0.70, as the vertex colours have it).
const LIFT_TOP: f32 = 0.6;

/// Colour `c` (linear red, green, blue and alpha) lifted by `lift` (`OwnModel::lift`) for the light of the
/// game's maps: a nearly black one that many times as bright, a brighter one less, one of LIFT_TOP and over
/// as it is, its hue kept. So the order of the colours stays, and among the dark ones nearly their
/// ratios: one plate stands out from the next as before. It's what a surface gives back of the light on
/// it that grows, not light of its own: in the dark it's as dark as before.
fn lifted(c: [f32; 4], lift: f32) -> [f32; 4] {
    let [r, g, b, a] = c;
    let bright = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    let k = (lift / (1.0 + (lift - 1.0) * bright / LIFT_TOP)).max(1.0);
    [r * k, g * k, b * k, a]
}

/// What `f` makes of each of `items`, in their order, worked out on as many threads as the machine runs at
/// once: a model's pictures and meshes one after the other would hold a frame up for a third of a second.
fn side_by_side<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let (next, made) = (AtomicUsize::new(0), Mutex::new(vec![]));
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get()).min(items.len()) {
            s.spawn(|| {
                while let Some((i, item)) = { let i = next.fetch_add(1, Ordering::Relaxed); items.get(i).map(|item| (i, item)) } {
                    let r = f(item);
                    made.lock().unwrap().push((i, r));
                }
            });
        }
    });
    let mut made = made.into_inner().unwrap();
    made.sort_by_key(|m| m.0);
    made.into_iter().map(|m| m.1).collect()
}

/// A .glb of a model's, read: its document and its binary chunk.
struct File {
    document: gltf::Document,
    blob: Vec<u8>,
}

impl File {
    /// Reads `bytes`, one of the files built in.
    fn open(bytes: &[u8]) -> Result<File, String> {
        let gltf::Gltf { document, blob } = gltf::Gltf::from_slice(bytes).map_err(|e| format!("not a .glb: {e}"))?;
        Ok(File { document, blob: blob.ok_or("no binary chunk")? })
    }

    /// Every drawn primitive of its scene, with its node's name and the node's place in the model's frame
    /// (its parents' put in).
    fn primitives(&self) -> Result<Vec<(&str, Mat4, gltf::Primitive<'_>)>, String> {
        fn walk<'a>(node: gltf::Node<'a>, parent: Mat4, found: &mut Vec<(&'a str, Mat4, gltf::Primitive<'a>)>) {
            let at = parent * Mat4::from_cols_array_2d(&node.transform().matrix());
            for prim in node.mesh().iter().flat_map(|m| m.primitives()) {
                found.push((node.name().unwrap_or_default(), at, prim));
            }
            node.children().for_each(|c| walk(c, at, found));
        }
        let scene = self.document.default_scene().or_else(|| self.document.scenes().next()).ok_or("no scene")?;
        let mut found = vec![];
        scene.nodes().for_each(|n| walk(n, Mat4::IDENTITY, &mut found));
        Ok(found)
    }

    /// Primitive `prim`'s corners and the triangles' indices into them.
    fn shape(&self, prim: &gltf::Primitive) -> Result<(Vec<[f32; 3]>, Vec<u32>), String> {
        if prim.mode() != gltf::mesh::Mode::Triangles {
            return Err("a primitive that isn't triangles".into());
        }
        let reader = prim.reader(|_| Some(&self.blob));
        let positions: Vec<[f32; 3]> = reader.read_positions().ok_or("a primitive without positions")?.collect();
        let indices: Vec<u32> = reader.read_indices().ok_or("a primitive without indices")?.into_u32().collect();
        if indices.iter().any(|&i| i as usize >= positions.len()) {
            return Err("an index past the positions".into());
        }
        Ok((positions, indices))
    }

    /// The triangles of primitive `prim` that `keep` says yes to, by their corners' places in the node's
    /// frame, as a mesh, None if there are none: positions, normals, texture coordinates and vertex colours,
    /// those lifted by `lift` (`lifted`), and the tangents a normal map needs with `bumps` (the files have
    /// none). Of its sets of vertex colours the last, which is the model's: Blender's exporter puts a white
    /// one before it for a part whose colours aren't the active ones (the far file's all, and the near
    /// one's lights).
    fn mesh_of(&self, prim: &gltf::Primitive, bumps: bool, lift: f32, keep: impl Fn([Vec3; 3]) -> bool) -> Result<Option<Mesh>, String> {
        /// `all`'s entries that are used, in the order they're used in.
        fn of<T: Copy>(used: &[usize], all: impl Iterator<Item = T>) -> Vec<T> {
            let all: Vec<T> = all.collect();
            used.iter().map(|&i| all[i]).collect()
        }
        let (positions, indices) = self.shape(prim)?;
        let (mut used, mut indices_now, mut number) = (vec![], vec![], vec![u32::MAX; positions.len()]);
        for t in indices.chunks_exact(3).filter(|t| keep([0, 1, 2].map(|k| Vec3::from(positions[t[k] as usize])))) {
            for &i in t {
                let i = i as usize;
                if number[i] == u32::MAX {
                    number[i] = used.len() as u32;
                    used.push(i);
                }
                indices_now.push(number[i]);
            }
        }
        if used.is_empty() {
            return Ok(None);
        }
        let reader = prim.reader(|_| Some(&self.blob));
        let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
        if let Some(uvs) = reader.read_tex_coords(0) {
            mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, of(&used, uvs.into_f32()));
        }
        if let Some(colours) = (0..).map_while(|set| reader.read_colors(set)).last() {
            mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, of(&used, colours.into_rgba_f32().map(|c| lifted(c, lift))));
        }
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, of(&used, positions.into_iter()));
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, of(&used, reader.read_normals().ok_or("a primitive without normals")?));
        mesh.insert_indices(Indices::U32(indices_now));
        if bumps {
            mesh.generate_tangents().map_err(|e| format!("no tangents: {e}"))?;
        }
        Ok(Some(mesh))
    }

    /// Picture `picture` (a JPEG in the file) with its smaller levels (`smaller_levels`), `normals` for a
    /// normal map, as a texture that repeats, and what a colour under it has to be multiplied by to come out
    /// as the script names it: `capital_ship.py` divides a part's colours by its picture's mean brightness
    /// (MEAN), so that the picture only adds its seams, but takes the mean of the picture's own numbers.
    /// Light is worked out in linear ones, whose mean, the smallest level, is less: without this the hull
    /// comes out at two thirds of its colours (plates 0.70 for 0.45, floors 0.63 for 0.36).
    fn texture(&self, picture: &gltf::Image, normals: bool) -> Result<(Image, f32), String> {
        let name = picture.name().unwrap_or("a picture").to_string();
        let gltf::image::Source::View { view, mime_type } = picture.source() else { return Err(format!("{name} isn't in the file")) };
        let bytes = self.blob.get(view.offset()..view.offset() + view.length()).ok_or_else(|| format!("{name} is past the file's end"))?;
        let image = Image::from_buffer(bytes, ImageType::MimeType(mime_type), CompressedImageFormats::NONE, !normals, ImageSampler::Default,
                                       RenderAssetUsages::default()).map_err(|e| format!("{name}: {e}"))?;
        let (w, h) = (image.width(), image.height());
        let px = image.data.filter(|d| d.len() == (w * h * 4) as usize).ok_or_else(|| format!("{name} isn't four bytes a texel"))?;
        let format = if normals { TextureFormat::Rgba8Unorm } else { TextureFormat::Rgba8UnormSrgb };
        let written = px.chunks_exact(4).map(|t| t[0] as u64).sum::<u64>() as f32 / (w * h) as f32 / 255.0;
        let mips = smaller_levels(w, h, px, normals);
        let mean = mips.levels.last().map_or(1.0, |l| Color::srgb_u8(l.px[0], 0, 0).to_linear().red);
        Ok((mip_image(&mips, format, [Address::Wrap; 2]), if mean > 0.0 { written / mean } else { 1.0 }))
    }
}

/// A model's materials by their names, as Bevy's: what the near file says of each (`Looks::read`).
struct Looks(HashMap<String, StandardMaterial>);

impl Looks {
    /// `file`'s materials with their textures put in `images`, each picture once however many wear it.
    /// What a .glb says and Bevy takes the same way: the base colour (made up for its picture's mean,
    /// `File::texture`), its texture, metal and roughness, the normal map, the light it gives off (its
    /// factor by its strength) and whether its back is drawn.
    fn read(file: &File, images: &mut Assets<Image>) -> Result<Looks, String> {
        let mut pictures: Vec<(gltf::Image, bool)> = vec![];
        for m in file.document.materials() {
            let (colour, bumps) = (m.pbr_metallic_roughness().base_color_texture(), m.normal_texture());
            for (t, normals) in [(colour.map(|t| t.texture()), false), (bumps.map(|t| t.texture()), true)] {
                let new = t.map(|t| t.source()).filter(|p| pictures.iter().all(|(q, _)| q.index() != p.index()));
                pictures.extend(new.map(|p| (p, normals)));
            }
        }
        let mut textures: HashMap<usize, (Handle<Image>, f32)> = HashMap::new();
        for ((picture, _), made) in pictures.iter().zip(side_by_side(&pictures, |(p, normals)| file.texture(p, *normals))) {
            let (image, gain) = made?;
            textures.insert(picture.index(), (images.add(image), gain));
        }
        let texture = |t: gltf::Texture| textures.get(&t.source().index()).cloned();
        let mut looks = HashMap::new();
        for m in file.document.materials() {
            let base = m.pbr_metallic_roughness();
            let ([r, g, b, a], [er, eg, eb]) = (base.base_color_factor(), m.emissive_factor());
            let glow = m.emissive_strength().unwrap_or(1.0);
            let (picture, gain) = base.base_color_texture().and_then(|t| texture(t.texture())).unzip();
            let gain = gain.unwrap_or(1.0);
            let look = StandardMaterial {
                base_color: Color::linear_rgba(r * gain, g * gain, b * gain, a),
                base_color_texture: picture,
                metallic: base.metallic_factor(),
                perceptual_roughness: base.roughness_factor(),
                normal_map_texture: m.normal_texture().and_then(|t| texture(t.texture())).map(|(t, _)| t),
                emissive: LinearRgba::rgb(er * glow, eg * glow, eb * glow),
                double_sided: m.double_sided(),
                cull_mode: if m.double_sided() { None } else { StandardMaterial::default().cull_mode },
                ..default()
            };
            looks.insert(m.name().unwrap_or_default().to_string(), look);
        }
        Ok(Looks(looks))
    }
}

/// A picture (`w` x `h`, RGBA8) with its smaller levels, each half the last down to one texel, each texel
/// the mean of the four it covers: a colour's in linear light, a normal's as the directions they are (x, y
/// and z from -1 to 1), the mean made a unit long again. The game's textures ship theirs in their
/// archives, a .glb has none, and without them the ship's plates would shimmer from a few tens of metres.
/// The pictures are a power of two across, so every level halves evenly.
fn smaller_levels(w: u32, h: u32, px: Vec<u8>, normals: bool) -> Mips {
    let linear: Vec<f32> = (0..=255u8).map(|b| Color::srgb_u8(b, 0, 0).to_linear().red).collect();
    let mut mips = Mips::single(w, h, px);
    while mips.levels.last().is_some_and(|l| l.w > 1 || l.h > 1) {
        let last = &mips.levels[mips.levels.len() - 1];
        let (w, h) = ((last.w / 2).max(1), (last.h / 2).max(1));
        let mut px = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h {
            for x in 0..w {
                let at = |dx: u32, dy: u32| {
                    let (sx, sy) = ((2 * x + dx).min(last.w - 1), (2 * y + dy).min(last.h - 1));
                    let i = ((sy * last.w + sx) * 4) as usize;
                    [last.px[i], last.px[i + 1], last.px[i + 2], last.px[i + 3]]
                };
                let four = [at(0, 0), at(1, 0), at(0, 1), at(1, 1)];
                if normals {
                    let sum: Vec3 = four.iter().map(|t| Vec3::new(t[0] as f32, t[1] as f32, t[2] as f32) / 127.5 - Vec3::ONE).sum();
                    let n = (sum.normalize_or(Vec3::Z) + Vec3::ONE) * 127.5;
                    px.extend([n.x.round() as u8, n.y.round() as u8, n.z.round() as u8, 255]);
                } else {
                    let mean = |c: usize| four.iter().map(|t| linear[t[c] as usize]).sum::<f32>() / 4.0;
                    let [r, g, b, _] = Color::linear_rgb(mean(0), mean(1), mean(2)).to_srgba().to_u8_array();
                    let alpha = four.iter().map(|t| t[3] as u32).sum::<u32>() / 4;
                    px.extend([r, g, b, alpha as u8]);
                }
            }
        }
        mips.levels.push(MipLevel { w, h, px });
    }
    mips
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::render::mesh::VertexAttributeValues;

    /// How many triangles `file` draws.
    fn triangles(file: &File) -> usize {
        file.primitives().unwrap().iter().map(|(_, _, p)| p.indices().map_or(0, |i| i.count()) / 3).sum()
    }

    /// The .glb files hold what may be published and nothing else (#1022): the pictures are the four the
    /// model's script paints, by the names it gives them, all in the near file, and no file points to
    /// anything outside itself. The triangle counts are the ones the model was made with.
    #[test]
    fn the_files_hold_only_the_scripts_textures() {
        let m = by_name("capital_ship").unwrap();
        let (near, far, collision) = (File::open(m.near).unwrap(), File::open(m.far).unwrap(), File::open(m.collision).unwrap());
        let names = |f: &File| {
            let mut v: Vec<String> = f.document.images().map(|i| i.name().unwrap_or_default().to_string()).collect();
            v.sort();
            v
        };
        assert_eq!(names(&near), ["floor_bumps", "floor_colour", "plates_bumps", "plates_colour"]);
        assert!(names(&far).is_empty() && names(&collision).is_empty());
        for f in [&near, &far, &collision] {
            assert!(f.document.images().all(|i| matches!(i.source(), gltf::image::Source::View { mime_type: "image/jpeg", .. })));
            assert!(f.document.buffers().all(|b| matches!(b.source(), gltf::buffer::Source::Bin)));
        }
        assert_eq!([&near, &far, &collision].map(triangles), [40514, 11196, 34254]);
    }

    /// Every model is found by its name (in any case) and by its key under `SOURCE` alone, no two share a
    /// name or a key, and a piece of the game's keeps its own words.
    #[test]
    fn a_model_is_found_by_its_name() {
        for (i, m) in MODELS.iter().enumerate() {
            assert!(std::ptr::eq(by_name(&m.name.to_uppercase()).unwrap(), m));
            assert!(std::ptr::eq(of_piece(SOURCE, m.key()).unwrap(), m));
            assert!(of_piece("sdm_e34", m.key()).is_none());
            assert_eq!(piece_name(SOURCE, m.key()), m.title);
            assert!(MODELS[..i].iter().all(|o| o.name != m.name && o.key() != m.key()));
        }
        assert!(by_name("troop_ship").is_none());
        assert_eq!(piece_name("sdm_e34", 0x0baf_091a), "sdm_e34 h_0baf091a");
    }

    /// Another version of a model has another stamp (`OwnModel::stamp`), whichever of what its picture is made
    /// from is another's: the far file, the near one, the lift, the rooms or the engines. The same one has the
    /// same, and the collision, which no picture shows, changes nothing.
    #[test]
    fn a_models_stamp_covers_what_its_picture_shows() {
        let m = by_name("capital_ship").unwrap();
        let with = |change: fn(&mut OwnModel)| {
            let mut o = OwnModel { stamped: OnceLock::new(), ..*m };
            change(&mut o);
            o.stamp()
        };
        assert_eq!(with(|_| ()), m.stamp());
        assert_eq!(with(|o| o.collision = &[]), m.stamp());
        let others = [with(|o| o.far = &o.far[1..]), with(|o| o.near = &o.near[1..]), with(|o| o.lift = 2.5), with(|o| o.rooms = &o.rooms[1..]),
                      with(|o| o.engines = &o.engines[1..])];
        assert!(others.iter().enumerate().all(|(i, s)| *s != m.stamp() && !others[..i].contains(s)), "{others:08x?}");
    }

    /// A model is as far across as its listing says, to the metre, and its keel is its lowest point, to
    /// 5 cm; its far model and its collision lie where its near one does: within 1.5 m of its box each way
    /// (the far model leaves out the smallest pieces that stick out).
    #[test]
    fn the_three_files_are_one_size() {
        for m in &MODELS {
            let extent = |bytes: &[u8]| {
                let file = File::open(bytes).unwrap();
                let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
                for (_, at, p) in file.primitives().unwrap() {
                    for v in file.shape(&p).unwrap().0 {
                        let v = at.transform_point3(Vec3::from(v));
                        (lo, hi) = (lo.min(v), hi.max(v));
                    }
                }
                (lo, hi)
            };
            let (lo, hi) = extent(m.near);
            assert!(((hi - lo).max_element() - m.size).abs() < 1.0, "{} is {:.1} m across", m.name, (hi - lo).max_element());
            assert!((lo.y + m.keel).abs() < 0.05, "{}'s lowest point is at {:.2} m", m.name, lo.y);
            for (what, other) in [("far", extent(m.far)), ("collision", extent(m.collision))] {
                let off = (other.0 - lo).abs().max((other.1 - hi).abs()).max_element();
                assert!(off < 1.5, "{}'s {what} file's box is {off:.2} m off the near one's", m.name);
            }
        }
    }

    /// Both levels of detail are made ready to draw: every part with a normal and a colour a corner, a
    /// tangent where its material has a normal map, no triangle lost to the parting into rooms and the rest,
    /// but for the nozzles' insides, each file's disc and bowl (of 16 sides near by and 10 far off), which are
    /// drawn once more, by one part that no light changes;
    /// what faces into a room flagged indoor and lit by its own lights, the rest not; the far parts coloured (its
    /// file's first colours are all white) and wearing the near ones' textures.
    #[test]
    fn both_levels_are_made_ready_to_draw() {
        let (mut meshes, mut materials, mut images) = (Assets::<Mesh>::default(), Assets::<LevelMaterial>::default(), Assets::<Image>::default());
        let mut buffers = Assets::default();
        let [out, inside] = [(); 2].map(|_| Lamps { lamps: buffers.add(crate::level_scene::no_lights()), ..default() });
        for m in &MODELS {
            let began = std::time::Instant::now();
            let parts = m.parts(&mut meshes, &mut materials, &mut images, &out, &inside).unwrap();
            println!("{}: {} near parts, {} far, made in {:.0} ms", m.name, parts.near.len(), parts.far.len(), began.elapsed().as_secs_f32() * 1000.0);
            for p in parts.near.iter().chain(&parts.far) {
                let (mesh, material) = (meshes.get(&p.mesh).unwrap(), materials.get(&p.material).unwrap());
                let n = mesh.count_vertices();
                assert_eq!(mesh.attribute(Mesh::ATTRIBUTE_NORMAL).unwrap().len(), n);
                assert_eq!(mesh.attribute(Mesh::ATTRIBUTE_COLOR).unwrap().len(), n);
                assert_eq!(mesh.attribute(Mesh::ATTRIBUTE_TANGENT).is_some(), material.base.normal_map_texture.is_some());
                assert_eq!(material.extension.lamps, if p.indoor { inside.lamps.clone() } else { out.lamps.clone() });
            }
            for (model, file, sides) in [(&parts.near, m.near, 16), (&parts.far, m.far, 10)] {
                let count = |mesh: &Mesh| mesh.indices().unwrap().len() / 3;
                let drawn: usize = model.iter().map(|p| count(meshes.get(&p.mesh).unwrap())).sum();
                assert_eq!(drawn, triangles(&File::open(file).unwrap()) - m.engines.len() * sides * 3 + count(&insides(m.engines)));
                assert_eq!(model.iter().filter(|p| materials.get(&p.material).unwrap().base.unlit).count(), 1);
                for p in model {
                    let mesh = meshes.get(&p.mesh).unwrap();
                    let Some(VertexAttributeValues::Float32x3(places)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else { panic!("no places") };
                    let corners: Vec<Vec3> = mesh.indices().unwrap().iter().map(|i| p.at.transform_point(Vec3::from(places[i])) - Vec3::Y * m.keel).collect();
                    assert!(corners.chunks_exact(3).all(|t| m.faces_a_room([t[0], t[1], t[2]]) == p.indoor), "a part is on the wrong side of the rooms' walls");
                }
            }
            let plain = parts.far.iter().filter(|p| {
                let Some(VertexAttributeValues::Float32x4(c)) = meshes.get(&p.mesh).unwrap().attribute(Mesh::ATTRIBUTE_COLOR) else { return true };
                c.iter().all(|c| c[..3] == [1.0; 3]) && materials.get(&p.material).unwrap().base.emissive == LinearRgba::BLACK
            }).count();
            assert_eq!(plain, 0, "far parts with no colours");
            assert!(parts.far.iter().any(|p| materials.get(&p.material).unwrap().base.base_color_texture.is_some()));
        }
        assert_eq!(images.len(), 4, "each picture once");
    }

    /// The ship's rooms are where a body walks in them (the walkway, the corridor, the hall, the stair, a dock)
    /// and not the deck over them, the yard, the pad or the ring under the bay.
    #[test]
    fn the_ships_rooms() {
        let ship = by_name("capital_ship").unwrap();
        for p in [[-61.8, -4.0, 0.0], [-23.1, -4.0, -38.6], [-23.1, 20.0, 0.0], [-70.0, -4.0, 0.0], [-79.0, -4.0, 30.0], [-79.0, 30.0, 38.0], [-74.7, 15.0, -35.0],
                  [-74.7, 39.0, -38.2], [22.0, 0.0, 0.0]] {
            assert!(ship.in_a_room(Vec3::from(p)), "{p:?} is in a room");
        }
        for p in [[-79.0, 39.0, 0.0], [-68.0, 39.0, -38.2], [-90.9, 50.0, 0.0], [200.0, 7.0, 0.0], [-23.1, -70.0, 0.0], [-23.1, 45.0, 0.0], [-85.4, 41.0, -37.0]] {
            assert!(!ship.in_a_room(Vec3::from(p)), "{p:?} isn't in a room");
        }
        // (the stair's deckhouse: its back wall, longer than the stair is wide, 0.4 m thick. Its inner side
        // is a room's, its outer one is the open's)
        let [a, b, c] = [[-84.9, 37.6, -32.8], [-84.9, 42.4, -41.2], [-84.9, 42.4, -32.8]].map(Vec3::from);
        assert!((b - a).cross(c - a).x > 0.0 && ship.faces_a_room([a, b, c]));
        let out = Vec3::X * -0.4;
        assert!(!ship.faces_a_room([a + out, c + out, b + out]));
    }

    /// A dark colour gains the most and keeps its hue, two colours keep their order, two plates of the dark
    /// hull most of their ratio, and a pale one, a white one and black stay as they are; a lift of 1 changes
    /// nothing.
    #[test]
    fn dark_colours_are_lifted() {
        // (the ship's: `capital_ship.py` COL's hull, dark and panel over MEAN, two tints of a hull plate's)
        let over_mean = |c: [f32; 3], tint: f32| { let [r, g, b] = c.map(|v| v * tint / 0.7); [r, g, b, 1.0] };
        let (hull, dark, panel) = (over_mean([0.040, 0.049, 0.063], 1.0), over_mean([0.013, 0.015, 0.021], 1.0), over_mean([0.34, 0.41, 0.47], 1.0));
        let ship = by_name("capital_ship").unwrap().lift;
        let gain = |c: [f32; 4]| {
            let l = lifted(c, ship);
            assert!((l[0] / c[0] - l[2] / c[2]).abs() < 1e-4 && l[3] == c[3], "{c:?} changed its hue: {l:?}");
            l[1] / c[1]
        };
        let gains = [dark, hull, panel].map(gain);
        assert!(gains[0] > gains[1] && gains[1] > 1.5 && gains[2] >= 1.0 && gains[2] < 1.1, "{gains:?}");
        assert!(lifted(dark, ship)[1] < lifted(hull, ship)[1] && lifted(hull, ship)[1] < lifted(panel, ship)[1]);
        let [low, high] = [1.05, 1.35].map(|tint| lifted(over_mean([0.040, 0.049, 0.063], tint), ship)[1]);
        assert!(high / low > 1.2, "{:.3}", high / low);
        for c in [[1.0; 4], [0.0, 0.0, 0.0, 1.0], [0.6, 0.6, 0.6, 0.3]] {
            assert_eq!(lifted(c, ship), c);
        }
        assert_eq!(lifted(hull, 1.0), hull);
    }

    /// Each smaller level halves the last down to one texel; a colour's mean is taken in linear light (a
    /// black and white check goes to 188, not 128) and a normal's stays a unit long.
    #[test]
    fn a_pictures_smaller_levels() {
        let check: Vec<u8> = (0..16).flat_map(|i| [if (i / 4 + i) % 2 == 0 { 255 } else { 0 }; 3].into_iter().chain([255])).collect();
        let mips = smaller_levels(4, 4, check, false);
        assert_eq!(mips.levels.iter().map(|l| (l.w, l.h, l.px.len())).collect::<Vec<_>>(), [(4, 4, 64), (2, 2, 16), (1, 1, 4)]);
        assert_eq!(mips.levels[2].px, [188, 188, 188, 255]);
        // (two normals leaning 45 degrees either way along x: straight up)
        let lean = |x: f32| [((x * std::f32::consts::FRAC_1_SQRT_2 + 1.0) * 127.5) as u8, 128, 218, 255];
        let bumps = smaller_levels(2, 2, [lean(1.0), lean(-1.0), lean(1.0), lean(-1.0)].concat(), true);
        let n = Vec3::new(bumps.levels[1].px[0] as f32, bumps.levels[1].px[1] as f32, bumps.levels[1].px[2] as f32) / 127.5 - Vec3::ONE;
        assert!((n - Vec3::Z).length() < 0.02, "{n}");
    }
}
