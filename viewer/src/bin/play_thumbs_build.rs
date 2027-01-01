//! The editor thumbnails' models, built off the main thread (#522, the follow-up of #521): what a
//! picture needs that doesn't have to happen in the app's world is made on a worker thread and
//! handed over finished, so a first browse of a big scenery piece or of a character costs a frame
//! only the handing over. Demo tooling, not the game.
//!
//!  - **What's built there**: a piece's meshes and materials (`SceneryBaker::bake`, which runs
//!    level_scene.rs `object_parts` as the level draws it), an object's or a character's
//!    (`bake_model`, scene.rs `static_meshes`: a skin's texture decoded, its mip chain made into an
//!    image, its roughness map), and the camera's frame of the model (`frame`). The textures are the
//!    bulk of it: 1 ms a material (a 256 px DXT texture: 0.25 ms to decode, 0.25 to make into an
//!    image, 0.65 for the roughness map), a character 3 to 8 of them, a big piece 9 to 12 ms.
//!  - **How**: the code is the app's own, unchanged, run on stand-ins for its asset stores (`Stores`:
//!    `Assets<A>` can be made anywhere, and a handle from one is only good in it). What comes out is
//!    moved to the main thread as values (`Shipment`: the images, the materials, the meshes) and
//!    added to the app's stores there (`import`), each handle a material holds replaced by its
//!    counterpart (`Remap`). The main thread's part is the adding: a few microseconds an asset.
//!    The images and the meshes are added for the render world alone (`RenderAssetUsages::
//!    RENDER_WORLD`): the app's copy would be cloned whole on the main thread when the frame is
//!    extracted (a character's textures are 10 MB), and nothing reads it.
//!  - **Who builds**: a scenery archive's pieces by the thread that reads the archive, which holds
//!    its `Game` and its stores for good (`spawn_archive`; the materials its pieces share are made
//!    once and shipped once); an object or a character by any of a few threads (`Pool`), from a
//!    request that holds what it reads of the app's game (`ModelRequest`: the geosets and the tables
//!    of its materials, `Game::material_subset`). A repeating run (play_determinism.rs: BF_CAPTURE)
//!    builds on the main thread, in the frame, as before (`Baker::Here`, `bake_model`): what its
//!    frame shows doesn't depend on a thread.
//!  - **Costs on the main thread**: a character's pose (play_npc_ghost.rs `standing`, 0.3 to 2.7 ms,
//!    1.1 ms on average, nine tenths of it loading the model: its parts' collision, its geosets, the
//!    rigid ones attached to a bone; it was 5 to 17 ms on the 90 and 94 bone skeletons until
//!    bf/character.rs `attach_rigid` stopped scanning every skinned vertex for each rigid one), the
//!    request, and the import (0.03 to 0.2 ms).

use std::collections::{HashMap, HashSet};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::{mpsc, Arc, Mutex};
use std::time::Instant;

use bevy::asset::{AssetId, RenderAssetUsages};
use bevy::prelude::*;
use bevy::reflect::{PartialReflect, ReflectMut, Struct};
use bevy::render::mesh::skinning::SkinnedMeshInverseBindposes;
use bevy::render::mesh::VertexAttributeValues;

use bf_viewer::bf::character::{Game, Geoset};
use bf_viewer::level_scene::{self, Lamps, LevelMaterial};
use bf_viewer::scene::{self, ModelAssets};

use super::{frame, Makers, Mat, Thumb};
use crate::ship_kit::{self, Light};

// ---------------------------------------------------------------------------------------------
// What a worker's stores hold, and how it's handed over

/// A worker's own asset stores, which `scene::static_meshes` and `level_scene::object_parts` fill
/// as they do the app's. What they make is moved out as values (`Shipment`); a handle they give is
/// only good here.
#[derive(Default)]
struct Stores {
    meshes: Assets<Mesh>,
    materials: Assets<StandardMaterial>,
    level_materials: Assets<LevelMaterial>,
    images: Assets<Image>,
    bindposes: Assets<SkinnedMeshInverseBindposes>,
}

impl Stores {
    /// Every image made since the last call, moved out in the order they were made (the order the
    /// app's store makes them in, which a repeating run's frames follow).
    fn take_images(&mut self) -> Vec<(AssetId<Image>, Image)> {
        let ids: Vec<_> = self.images.ids().collect();
        ids.into_iter().filter_map(|id| self.images.remove_untracked(id).map(|i| (id, i))).collect()
    }

    /// Every standard material made since the last call, moved out in the order made.
    fn take_materials(&mut self) -> Vec<(AssetId<StandardMaterial>, StandardMaterial)> {
        let ids: Vec<_> = self.materials.ids().collect();
        ids.into_iter().filter_map(|id| self.materials.remove_untracked(id).map(|m| (id, m))).collect()
    }
}

/// A part's material in a worker's stores: a model's (`StandardMaterial`) or a level's.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Which {
    Plain(AssetId<StandardMaterial>),
    Level(AssetId<LevelMaterial>),
}

/// A part of a model on its way to the main thread: its mesh as a value, the material it takes (by
/// the worker's id) and where it sits under the model's root.
struct Piece {
    mesh: Mesh,
    material: Which,
    at: Transform,
}

/// What a build made, moved out of the worker's stores: the images, the materials not shipped
/// before (their images' handles are the worker's), and the parts. `import` puts it in the app's.
pub(super) struct Shipment {
    images: Vec<(AssetId<Image>, Image)>,
    plain: Vec<(AssetId<StandardMaterial>, StandardMaterial)>,
    level: Vec<(AssetId<LevelMaterial>, LevelMaterial)>,
    pieces: Vec<Piece>,
}

/// A model built: what to add (`Shipment`), the camera's frame of it (`frame`), how many points it
/// has (none: nothing to draw), and how long the worker took (ms).
pub(super) struct Baked {
    pub(super) shipment: Shipment,
    pub(super) view: Transform,
    pub(super) near: f32,
    pub(super) points: usize,
    pub(super) ms: f32,
}

impl Baked {
    /// How many parts (meshes) it has.
    pub(super) fn meshes(&self) -> usize {
        self.shipment.pieces.len()
    }
}

/// The app's handles for what a worker shipped: by the worker's ids. A scenery archive's lives as
/// long as the archive is held (its pieces share their materials and so their images); a model's
/// serves its one shipment.
#[derive(Default)]
pub(super) struct Remap {
    images: HashMap<AssetId<Image>, Handle<Image>>,
    plain: HashMap<AssetId<StandardMaterial>, Handle<StandardMaterial>>,
    level: HashMap<AssetId<LevelMaterial>, Handle<LevelMaterial>>,
}

/// Calls `f` on every image handle `m` holds (a standard material's texture slots, a `Lamps`'s
/// terrain textures), found by reflection: bevy's `StandardMaterial` has 15 of them, some behind
/// features, and one a later version adds is found too. In field order.
fn for_each_image(m: &mut dyn Struct, f: &mut impl FnMut(&mut Handle<Image>)) {
    for i in 0..m.field_len() {
        if let Some(Some(h)) = m.field_at_mut(i).and_then(|v: &mut dyn PartialReflect| v.try_downcast_mut::<Option<Handle<Image>>>()) {
            f(h);
        }
    }
}

/// The reflection of a value that is a struct (`for_each_image`'s argument).
fn as_struct(r: &mut dyn Reflect) -> Option<&mut dyn Struct> {
    match r.reflect_mut() {
        ReflectMut::Struct(s) => Some(s),
        _ => None,
    }
}

/// `m`'s image handles replaced by the app's (`Remap::images`); one the worker never shipped is
/// left as it is, which is a bug (counted in `missed`): its id is the worker's, and in the app's
/// store it names another image or none, so the material would wear a wrong texture or none.
fn remap_images(m: &mut StandardMaterial, remap: &Remap, missed: &mut usize) {
    if let Some(s) = as_struct(m) {
        for_each_image(s, &mut |h| match remap.images.get(&h.id()) {
            Some(mine) => *h = mine.clone(),
            None => *missed += 1,
        });
    }
}

/// Puts a worker's shipment in the app's stores (the main thread's part of a build): the images and
/// the meshes for the render world alone, the materials with their image handles replaced; `remap`
/// keeps the handles for the next shipment of the same worker. Returns the parts as `start` spawns
/// them (mesh, material, place), and how many handles it couldn't replace, a material's texture or a
/// part's material (none, unless the shipment is wrong; a part without its material is left out).
pub(super) fn import(ship: Shipment, remap: &mut Remap, make: &mut Makers) -> (Vec<(Handle<Mesh>, Mat, Transform)>, usize) {
    let mut missed = 0;
    for (id, mut image) in ship.images {
        image.asset_usage = RenderAssetUsages::RENDER_WORLD;
        remap.images.insert(id, make.images.add(image));
    }
    for (id, mut m) in ship.plain {
        remap_images(&mut m, remap, &mut missed);
        remap.plain.insert(id, make.materials.add(m));
    }
    for (id, mut m) in ship.level {
        remap_images(&mut m.base, remap, &mut missed);
        if let Some(s) = as_struct(&mut m.extension) {
            for_each_image(s, &mut |h| match remap.images.get(&h.id()) {
                Some(mine) => *h = mine.clone(),
                None => missed += 1,
            });
        }
        remap.level.insert(id, make.level_materials.add(m));
    }
    let mut parts = Vec::with_capacity(ship.pieces.len());
    for p in ship.pieces {
        let material = match p.material {
            Which::Plain(id) => remap.plain.get(&id).cloned().map(Mat::Plain),
            Which::Level(id) => remap.level.get(&id).cloned().map(Mat::Level),
        };
        let Some(material) = material else {
            missed += 1;
            continue;
        };
        let mut mesh = p.mesh;
        mesh.asset_usage = RenderAssetUsages::RENDER_WORLD;
        parts.push((make.meshes.add(mesh), material, p.at));
    }
    (parts, missed)
}

/// Runs a build, a panic in it an error (a worker that stopped would leave its job waiting for a
/// picture for good).
fn guarded<T>(build: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    catch_unwind(AssertUnwindSafe(build)).unwrap_or_else(|_| Err("its build stopped".to_string()))
}

// ---------------------------------------------------------------------------------------------
// Objects and characters

/// One part of an object or a character: where it sits under the model's root (None: at the root, and
/// its points taken as they are) and its geosets.
pub(super) struct ModelPart {
    pub(super) at: Option<Transform>,
    pub(super) geosets: Vec<Geoset>,
}

/// What building an object's or a character's model reads: its parts, and the tables of its
/// materials (`Game::material_subset`, made on the main thread, where the app's game is).
pub(super) struct ModelRequest {
    pub(super) parts: Vec<ModelPart>,
    pub(super) game: Game,
}

/// Builds an object's or a character's model as the main thread did before (#521): each part's
/// geosets through `scene::static_meshes`, which makes a material (and its images) for each.
pub(super) fn bake_model(req: ModelRequest) -> Result<(Baked, Remap), String> {
    guarded(|| {
        let began = Instant::now();
        let ModelRequest { parts, mut game } = req;
        let mut stores = Stores::default();
        let mut made: Vec<(Handle<Mesh>, Handle<StandardMaterial>, Transform)> = vec![];
        let mut points: Vec<Vec3> = vec![];
        for part in &parts {
            for g in &part.geosets {
                points.extend(g.positions.iter().map(|v| match &part.at {
                    Some(at) => at.transform_point(Vec3::from(*v)),
                    None => Vec3::from(*v),
                }));
            }
            let mut assets = ModelAssets { meshes: &mut stores.meshes, materials: &mut stores.materials, images: &mut stores.images,
                                           bindposes: &mut stores.bindposes };
            for (mesh, mat) in scene::static_meshes(&mut game, &part.geosets, &mut assets, true) {
                made.push((mesh, mat, part.at.unwrap_or(Transform::IDENTITY)));
            }
        }
        let mut pieces = vec![];
        for (mesh, mat, at) in made {
            let mesh = stores.meshes.remove_untracked(&mesh).ok_or("a mesh went missing")?;
            pieces.push(Piece { mesh, material: Which::Plain(mat.id()), at });
        }
        let ship = Shipment { images: stores.take_images(), plain: stores.take_materials(), level: vec![], pieces };
        Ok((finish(ship, points, began), Remap::default()))
    })
}

/// Builds a ship with rooms (#1016) as a map's is built (play_ship_kit.rs), from the archives in the data folder: what is seen of it from
/// outside, its ramp let down to level ground. Some tenths of a second, most of it reading.
pub(super) fn bake_ship(model: ship_kit::Model, base: Game) -> Result<(Baked, Remap), String> {
    guarded(|| {
        let began = Instant::now();
        let built = model.build(base, &crate::data_dir(), false)?;
        let down = built.body.stand(Vec3::ZERO, 0.0, |_| Some(0.0)).down;
        let hull = built.parts.into_iter().filter(|p| matches!(p.look.light, Light::Map { .. })).map(|p| (p.mesh, p.look, Transform::IDENTITY));
        let ramp = built.ramp.into_iter().zip(built.body.ramp.poses(down)).map(|(part, at)| (part.mesh, part.look, at));
        let (mut stores, mut points, mut pieces, mut used) = (Stores::default(), vec![], vec![], HashSet::new());
        let own = built.pieces.into_iter().flat_map(|piece| piece.parts.into_iter().map(move |p| (p.mesh, p.look, piece.at)));
        for (mesh, mut look, at) in hull.chain(ramp).chain(own) {
            if let Some(VertexAttributeValues::Float32x3(v)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
                points.extend(v.iter().map(|q| at.transform_point(Vec3::from(*q))));
            }
            used.extend(ship_kit::pictures(&mut look.base).map(|h| h.id()));
            pieces.push(Piece { mesh, material: Which::Plain(stores.materials.add(look.base).id()), at });
        }
        let images = built.images.into_iter().filter(|(id, _)| used.contains(id)).collect();
        let ship = Shipment { images, plain: stores.take_materials(), level: vec![], pieces };
        Ok((finish(ship, points, began), Remap::default()))
    })
}

/// A shipment with its model's frame (`frame`: none to compute for a model without points).
fn finish(shipment: Shipment, points: Vec<Vec3>, began: Instant) -> Baked {
    let (view, near) = if points.is_empty() { (Transform::IDENTITY, 0.1) } else { frame(&points) };
    Baked { shipment, view, near, points: points.len(), ms: began.elapsed().as_secs_f32() * 1000.0 }
}

// ---------------------------------------------------------------------------------------------
// Scenery

/// A scenery archive's pieces built from its `Game`, held with its stores and the materials its
/// pieces share (`cache`, level_scene.rs `object_parts`'s: a material is made once for all of them,
/// so it's shipped once, `shipped`: those of the pieces built whole, as a piece that fails
/// part way ships nothing).
pub(super) struct SceneryBaker {
    game: Game,
    stores: Stores,
    cache: HashMap<u32, Handle<LevelMaterial>>,
    shipped: HashSet<AssetId<LevelMaterial>>,
}

impl SceneryBaker {
    /// A baker of `game`'s pieces (`Game::load_scenery`'s).
    pub(super) fn new(game: Game) -> Self {
        SceneryBaker { game, stores: Stores::default(), cache: HashMap::new(), shipped: HashSet::new() }
    }

    /// Piece `archetype` as its level draws it (`object_parts`, with `lamps`), shipped: its meshes, the
    /// materials it's the first to use and every image made since the last piece (the materials'
    /// textures, and those of materials only a variant of which a part wears). A piece that can't be
    /// built whole is an error and marks nothing shipped: its materials go with the next piece that
    /// wears them, as do the images, which stay in the store till one is taken.
    pub(super) fn bake(&mut self, archetype: u32, lamps: &Lamps) -> Result<Baked, String> {
        guarded(|| {
            let began = Instant::now();
            let made = level_scene::object_parts(&mut self.game, archetype, &mut self.stores.meshes, &mut self.stores.level_materials,
                                                 &mut self.stores.images, lamps, &mut self.cache);
            let mut points: Vec<Vec3> = vec![];
            let mut pieces = vec![];
            // (the materials this piece ships, kept apart from `shipped` till it's built)
            let fresh = unshipped(&self.shipped, made.iter().map(|p| p.material.id()));
            let mut level = vec![];
            for id in &fresh {
                level.push((*id, self.stores.level_materials.get(*id).cloned().ok_or("a material went missing")?));
            }
            for p in made {
                if let Some(VertexAttributeValues::Float32x3(v)) = self.stores.meshes.get(&p.mesh).and_then(|m| m.attribute(Mesh::ATTRIBUTE_POSITION)) {
                    points.extend(v.iter().map(|q| p.at.transform_point(Vec3::from(*q))));
                }
                let mesh = self.stores.meshes.remove_untracked(&p.mesh).ok_or("a mesh went missing")?;
                pieces.push(Piece { mesh, material: Which::Level(p.material.id()), at: p.at });
            }
            let ship = Shipment { images: self.stores.take_images(), plain: vec![], level, pieces };
            self.shipped.extend(fresh);
            Ok(finish(ship, points, began))
        })
    }
}

/// The materials of `used` (those a piece's parts wear, in order) that aren't in `shipped` yet, each
/// once, in the order they are first worn.
fn unshipped<A: Asset>(shipped: &HashSet<AssetId<A>>, used: impl IntoIterator<Item = AssetId<A>>) -> Vec<AssetId<A>> {
    let mut fresh: Vec<AssetId<A>> = vec![];
    for id in used {
        if !shipped.contains(&id) && !fresh.contains(&id) {
            fresh.push(id);
        }
    }
    fresh
}

// ---------------------------------------------------------------------------------------------
// The threads

/// What a worker sends the main thread (`Thumbs::workers`): an archive read, a model built, or a
/// picture read from the disk cache.
pub(super) enum Done {
    /// a scenery archive's read, by the `Held` it makes (its id), and how long it took (ms)
    Archive { id: u64, name: String, result: Result<(), String>, ms: f32 },
    /// a model built for the job of `ticket`, by the archive's id for a piece (its shipment is
    /// imported into the archive's `Remap` even if the job is gone, so the next piece's isn't short
    /// of materials), by a model's own `Remap`
    Built { ticket: u64, held: Option<u64>, result: Result<(Baked, Remap), String> },
    /// a picture of the disk cache read and decoded (`Loaded`)
    Loaded { thumb: Thumb, file: PathBuf, picture: Loaded },
}

/// A disk cache read: the picture at both sizes, its mark of nothing to draw, or no file.
pub(super) enum Loaded {
    Picture(Image, Image),
    Marked,
    Absent,
}

/// A piece to build, for an archive's thread: its archetype, the lamps it draws with (the app's
/// buffer's handle) and the job it's for.
pub(super) struct PieceRequest {
    pub(super) ticket: u64,
    pub(super) archetype: u32,
    pub(super) lamps: Lamps,
}

/// The threads' ends of things: the pool for models and pictures, the archives' reads send their
/// results through `tx` too, and the main thread takes them from `rx` (`Thumbs::workers`).
pub(super) struct Workers {
    pool: Pool,
    pub(super) tx: mpsc::Sender<Done>,
    pub(super) rx: Mutex<mpsc::Receiver<Done>>,
}

/// A job for a pool thread.
type Job = Box<dyn FnOnce() + Send>;

/// A few threads that run the jobs given them, in the order given, each by the first to be free.
struct Pool {
    tx: mpsc::Sender<Job>,
}

impl Pool {
    /// The threads: a quarter of the machine's, 1 to 3 (builds run beside the app's own threads, which
    /// the frame needs). One that can't be started is said and left out; with none started, the jobs
    /// have nowhere to go (`run`).
    fn new() -> Pool {
        let threads = std::thread::available_parallelism().map_or(2, |n| n.get() / 4).clamp(1, 3);
        let (tx, rx) = mpsc::channel::<Job>();
        let rx = Arc::new(Mutex::new(rx));
        for k in 0..threads {
            let rx = rx.clone();
            let started = std::thread::Builder::new().name(format!("thumbnail worker {k}")).spawn(move || loop {
                // (the lock is held while waiting: the others wait for it, and the next job goes to
                // whichever has it)
                let job = match rx.lock() {
                    Ok(r) => r.recv(),
                    Err(_) => break,
                };
                match job {
                    Ok(job) => job(),
                    Err(_) => break,
                }
            });
            if let Err(e) = started {
                println!("thumbs: couldn't start worker thread {k}: {e}");
            }
        }
        // (the queue's receiver is held by the threads alone: with none started it's dropped here)
        Pool { tx }
    }

    /// Queues a job; false if there is no thread to run it (none could be started, or they have all
    /// stopped), the job dropped.
    fn run(&self, job: impl FnOnce() + Send + 'static) -> bool {
        self.tx.send(Box::new(job)).is_ok()
    }
}

impl Workers {
    /// The threads, made when the first job needs one.
    pub(super) fn new() -> Workers {
        let (tx, rx) = mpsc::channel();
        Workers { pool: Pool::new(), tx, rx: Mutex::new(rx) }
    }

    /// Builds an object's or a character's model on a pool thread, the result the job of `ticket`'s. With
    /// no thread to build on the result is an error, which gives the job the missing icon (a job
    /// waiting for a result that never comes would keep its slot for good).
    pub(super) fn build_model(&self, ticket: u64, req: ModelRequest) {
        self.build(ticket, move || bake_model(req));
    }

    /// `build_model` of a ship with rooms (`bake_ship`, #1016).
    pub(super) fn build_ship(&self, ticket: u64, model: ship_kit::Model, base: Game) {
        self.build(ticket, move || bake_ship(model, base));
    }

    /// `build_model` by what builds it.
    fn build(&self, ticket: u64, bake: impl FnOnce() -> Result<(Baked, Remap), String> + Send + 'static) {
        let tx = self.tx.clone();
        let answer = self.tx.clone();
        let sent = self.pool.run(move || {
            let _ = tx.send(Done::Built { ticket, held: None, result: bake() });
        });
        if !sent {
            let _ = answer.send(Done::Built { ticket, held: None, result: Err("no thread to build it on".to_string()) });
        }
    }

    /// Reads a picture of the disk cache on a pool thread: `file`'s PNG at both sizes, else its mark.
    /// With no thread to read on it's said to be absent, and is rendered instead.
    pub(super) fn load_picture(&self, thumb: Thumb, file: PathBuf) {
        let tx = self.tx.clone();
        let (answer, thumb_again, file_again) = (self.tx.clone(), thumb.clone(), file.clone());
        let sent = self.pool.run(move || {
            let picture = match catch_unwind(AssertUnwindSafe(|| super::load_picture(&file))) {
                Ok(Some((big, small))) => Loaded::Picture(big, small),
                Ok(None) if super::none_mark(&file).exists() => Loaded::Marked,
                _ => Loaded::Absent,
            };
            let _ = tx.send(Done::Loaded { thumb, file, picture });
        });
        if !sent {
            let _ = answer.send(Done::Loaded { thumb: thumb_again, file: file_again, picture: Loaded::Absent });
        }
    }

    /// Reads scenery archive `name` on a thread of its own, then builds the pieces asked of it
    /// through the returned sender (`PieceRequest`) until the sender is dropped (the archive let
    /// go), the `Game` and its stores dropped there, not on the main thread (tens of MB). `read` makes
    /// the `Game` (the archive's data read and decoded: 50 to 130 ms); `id` names the archive's `Held`.
    /// A thread that can't be started fails the read (a `Done::Archive` with the error), so the
    /// archive's pieces get the missing icon and nothing waits for it.
    pub(super) fn spawn_archive(&self, id: u64, name: String, read: impl FnOnce() -> Result<Game, String> + Send + 'static) -> mpsc::Sender<PieceRequest> {
        let (req_tx, req_rx) = mpsc::channel::<PieceRequest>();
        let done = self.tx.clone();
        let (failed, failed_name) = (self.tx.clone(), name.clone());
        let started = std::thread::Builder::new().name(format!("thumbnail scenery {name}")).spawn(move || {
            let began = Instant::now();
            let loaded = catch_unwind(AssertUnwindSafe(read)).unwrap_or_else(|_| Err("its reader stopped".to_string()));
            let ms = began.elapsed().as_secs_f32() * 1000.0;
            match loaded {
                Err(e) => {
                    let _ = done.send(Done::Archive { id, name, result: Err(e), ms });
                }
                Ok(game) => {
                    let _ = done.send(Done::Archive { id, name, result: Ok(()), ms });
                    let mut baker = SceneryBaker::new(game);
                    for req in req_rx {
                        let result = baker.bake(req.archetype, &req.lamps).map(|b| (b, Remap::default()));
                        if done.send(Done::Built { ticket: req.ticket, held: Some(id), result }).is_err() {
                            break;
                        }
                    }
                }
            }
        });
        if let Err(e) = started {
            let _ = failed.send(Done::Archive { id, name: failed_name, result: Err(format!("couldn't start a thread to read it: {e}")), ms: 0.0 });
        }
        req_tx
    }
}

// ---------------------------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use bf_viewer::bf::bxml::SchemaSet;

    /// A geoset of one triangle wearing material `material`.
    fn triangle(material: u32) -> Geoset {
        Geoset { positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]], normals: vec![[0.0, 0.0, 1.0]; 3], uvs: vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]],
                 joints: vec![], weights: vec![], indices: vec![0, 1, 2], material, indoor: false, frames: vec![] }
    }

    /// A model of two parts, the first at the root (its points taken as they are) and the second
    /// shifted 2 along x, is built on a worker's stores, and what's shipped is what the main thread
    /// would have made: a mesh per geoset in order, a material for each (none of the game's: the
    /// subset has no material, so each is the plain grey one), the frame's view, and the points.
    #[test]
    fn a_model_is_built_and_shipped() {
        let game = Game::empty(SchemaSet::default());
        let shifted = Transform::from_xyz(2.0, 0.0, 0.0);
        let req = ModelRequest { parts: vec![ModelPart { at: None, geosets: vec![triangle(1), triangle(2)] }, ModelPart { at: Some(shifted), geosets: vec![triangle(3)] }], game };
        let (baked, _) = bake_model(req).unwrap();
        assert_eq!((baked.meshes(), baked.points, baked.shipment.plain.len(), baked.shipment.images.len()), (3, 9, 3, 0));
        assert_eq!(baked.shipment.pieces[2].at, shifted);
        assert_eq!(baked.shipment.pieces[0].at, Transform::IDENTITY);
        assert!(baked.shipment.pieces.iter().all(|p| matches!(p.material, Which::Plain(_))));
        // (each its own material, in the order made)
        let ids: Vec<_> = baked.shipment.pieces.iter().map(|p| p.material).collect();
        assert_eq!(ids.iter().collect::<HashSet<_>>().len(), 3);
        // (the frame sees the shifted part: the camera isn't at the first part's middle)
        let (view, near) = frame(&[Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::new(2.0, 0.0, 0.0), Vec3::new(3.0, 0.0, 0.0), Vec3::new(2.0, 1.0, 0.0)]);
        assert_eq!((baked.view, baked.near), (view, near));
    }

    /// A model with nothing in it has no points and so nothing to draw (`start` marks it).
    #[test]
    fn a_model_without_geosets_has_no_points() {
        let req = ModelRequest { parts: vec![ModelPart { at: None, geosets: vec![] }], game: Game::empty(SchemaSet::default()) };
        let (baked, _) = bake_model(req).unwrap();
        assert_eq!((baked.points, baked.meshes()), (0, 0));
    }

    /// Each material a piece wears is shipped once with it, in the order met, and not again if a
    /// piece before it shipped it (`bake` marks a material shipped only once its piece is built: a piece
    /// that fails part way leaves nothing marked).
    #[test]
    fn a_material_is_shipped_with_the_first_piece_that_wears_it() {
        let mut store: Assets<StandardMaterial> = Assets::default();
        let ids: Vec<_> = (0..4).map(|_| store.add(StandardMaterial::default()).id()).collect();
        let mut shipped: HashSet<_> = [ids[3]].into_iter().collect();
        assert_eq!(unshipped(&shipped, [ids[1], ids[0], ids[1], ids[3], ids[2], ids[0]]), vec![ids[1], ids[0], ids[2]]);
        // (a piece that failed shipped nothing: the same materials come with the next one)
        assert_eq!(unshipped(&shipped, [ids[1], ids[2]]), vec![ids[1], ids[2]]);
        shipped.extend([ids[1], ids[2]]);
        assert!(unshipped(&shipped, [ids[1], ids[2], ids[3]]).is_empty());
    }

    /// A pool with no thread to run a job says so (the job dropped), and `Workers` answers the job
    /// itself, so nothing waits for a result that never comes: a model's build is an error and a
    /// picture's read is "absent" (it's rendered instead).
    #[test]
    fn a_job_with_no_thread_is_answered() {
        let (jobs, threads) = mpsc::channel::<Job>();
        drop(threads);
        let pool = Pool { tx: jobs };
        assert!(!pool.run(|| {}));
        let (tx, results) = mpsc::channel();
        let workers = Workers { pool, tx, rx: Mutex::new(results) };
        workers.build_model(4, ModelRequest { parts: vec![], game: Game::empty(SchemaSet::default()) });
        workers.load_picture(Thumb::Character(9), PathBuf::from("no_such_picture.png"));
        let got: Vec<Done> = workers.rx.lock().unwrap().try_iter().collect();
        assert_eq!(got.len(), 2);
        assert!(matches!(&got[0], Done::Built { ticket: 4, held: None, result: Err(e) } if e.contains("no thread")));
        assert!(matches!(&got[1], Done::Loaded { thumb: Thumb::Character(9), picture: Loaded::Absent, .. }));
        // (a pool whose thread runs it takes the job)
        let (jobs, threads) = mpsc::channel::<Job>();
        assert!(Pool { tx: jobs }.run(|| {}));
        assert!(threads.try_recv().is_ok());
    }

    /// A build that panics is an error, not a worker that stops.
    #[test]
    fn a_panic_is_an_error() {
        let r: Result<(), String> = guarded(|| panic!("a bad model"));
        assert_eq!(r.unwrap_err(), "its build stopped");
        assert_eq!(guarded(|| Ok::<_, String>(3)).unwrap(), 3);
    }

    /// Every image handle of a standard material is found by `for_each_image`, whichever slot holds
    /// it, and a handle replaced by `remap_images` is the app's; one the remap lacks is counted.
    #[test]
    fn images_are_found_in_every_slot() {
        let mut images: Assets<Image> = Assets::default();
        let mut mine: Assets<Image> = Assets::default();
        let (a, b, c) = (images.add(Image::default()), images.add(Image::default()), images.add(Image::default()));
        let mut m = StandardMaterial { base_color_texture: Some(a.clone()), metallic_roughness_texture: Some(b.clone()), specular_texture: Some(a.clone()),
                                       depth_map: Some(c.clone()), ..default() };
        let mut seen = vec![];
        for_each_image(as_struct(&mut m).unwrap(), &mut |h| seen.push(h.id()));
        assert_eq!(seen, vec![a.id(), b.id(), a.id(), c.id()]);
        let mut remap = Remap::default();
        let (ma, mb) = (mine.add(Image::default()), mine.add(Image::default()));
        remap.images.insert(a.id(), ma.clone());
        remap.images.insert(b.id(), mb.clone());
        let mut missed = 0;
        remap_images(&mut m, &remap, &mut missed);
        assert_eq!(missed, 1);
        assert_eq!((m.base_color_texture.map(|h| h.id()), m.metallic_roughness_texture.map(|h| h.id()), m.specular_texture.map(|h| h.id())),
                   (Some(ma.id()), Some(mb.id()), Some(ma.id())));
    }
}
