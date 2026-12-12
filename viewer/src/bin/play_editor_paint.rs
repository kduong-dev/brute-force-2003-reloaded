//! The map editor's paint (#195, of the map creation epic #190): the ground textures of every level's
//! terrain, painted on the editor's ground (play_editor_ground.rs: the Ground tool's texture rows, its
//! brush and its layers of paint) and drawn as the demo draws a level's terrain layers. Demo tooling,
//! not the game (which has no editor): the list, the loading and the limits are the demo's.
//!
//!  - **The textures** (bf/grounds.rs): each level of the game's list (play_testworld.rs `level_list`)
//!    with its terrain's layers, its ground first, each a texture to paint with, listed under its level
//!    in the Ground tool's list: its colour texture's name, the layer it is in its level ("ground",
//!    "layer 2"), and its picture, the texture itself (`Thumb::Made`, from its 128-texel level). Read
//!    from the archives on threads the first time the list is wanted (`grounds::scan_all`: the 139
//!    textures of the 50 levels with terrain in under a second), once a session.
//!  - **Loading** (`Painter::held`): a texture is drawn from its own archive's materials and textures,
//!    read on a thread when it's picked or a painted layer names it (`Game::load_ground`), one archive
//!    held at a time (the last one read), as the scenery tool holds its pieces' (play_testscenery.rs);
//!    each texture's look is made once a session (`Look`). In a repeating run (BF_CAPTURE,
//!    play_determinism.rs) the list and the archives are read in the frame that wants them, so a
//!    capture of the paint repeats.
//!  - **The look** (`look`): as the demo draws a level's terrain layer where there's no baked light map
//!    (level_scene.rs `spawn_level`): the layer's material (`level_scene::material`), lit by the map's
//!    lights through the ground's normals and untinted (`terrain_tint` has no level's lights here), its
//!    colour and its detail mixed by the eye's distance (`level_scene::mix_detail`: the game's c20, set
//!    by the terrain material's begin FUN_00090f50), laid on as its level lays it (`GroundTexture::uv`:
//!    its scale and its turn, the plane its level's vertices' uv fits); no bump map (spawn_level lights
//!    one only over a baked light map, which the editor's ground hasn't).
//!  - **The blend** (`draw_paint`): each layer of paint is a mesh over the ground's cells that have its
//!    paint at a corner (not one cut out, #692), in the ground's pieces (play_editor_ground.rs CHUNK), each vertex's alpha its
//!    weight, blended over the floor's checker and the layers before it in their order as a level's
//!    layers are over its ground (their masks in the vertex alpha: pixel shader 0x1a's blend), with a
//!    depth-test bias of LAYER_BIAS a layer and sorted before every other see-through thing
//!    (level_scene.rs TERRAIN_LAYER_SORT), as spawn_level draws its layers, all LAYER_LIFT over the
//!    ground; casting no shadow, as the terrain's don't. Only what changed is made again: a stroke's
//!    paint, the colours and triangles of the layers it changed over the pieces round it; a sculpting
//!    stroke's heights, every layer's pieces round it (a piece's vertices worked out once for all).
//!  - **The shade** (#705, play_editor_shade.rs): the shade's layer is drawn as the textures' are, last,
//!    its look black and unlit (`shade_material`, made at once: no archive's), each vertex's alpha its
//!    `shade_alpha`.
//!
//! Test hooks: BF_EDITOR_GROUND's `paint` and `erase` (play_editor_ground.rs). BF_TOOLS_LOG prints the
//! list's arrival and each archive read; BF_GROUND_LOG what the paint's drawing made and took (ms).

use std::collections::{HashMap, HashSet};
use std::sync::{mpsc::Receiver, Mutex};
use std::time::Instant;

use bevy::asset::RenderAssetUsages;
use bevy::pbr::NotShadowCaster;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::primitives::Aabb;
use bevy::render::storage::ShaderStorageBuffer;
use bf_viewer::bf::grounds::{GroundTexture, PICTURE_PX};
use bf_viewer::level_scene::{Lamps, LevelMaterial, TERRAIN_LAYER_SORT};

use super::*;
use super::editor_ground::{chunk_attributes, chunk_span, chunks_of, Ground, Mode, PaintKey, Painted, Redraw, Shape, CHUNK};
use super::editor_screen::ListRow;
use super::editor_shade::{is_shade, shade_alpha, shade_key, shade_material};
use super::testtools::{Panel, Tools, MESSAGE_TIME};
use super::thumbs::{picture_image, shrink, Thumb, SMALL_PX, THUMB_PX};

/// How much higher than the ground every layer of paint is drawn (m): level_scene.rs `spawn_level`'s
/// first terrain layer's 0.02 m, with its depth-test bias (LAYER_BIAS), so the layers are drawn over the
/// ground's checker. spawn_level lifts each further layer 0.02 m more; here they all stay at 0.02 m. A
/// see-through mesh writes no depth (bevy's blend pass), so the layers never hide one another whatever
/// their height and are drawn in their sort's order (`Look::order`), and the editor's MAX_LAYERS (8)
/// lifted a step each would put the last 0.16 m up, over the feet of whatever stands on it.
const LAYER_LIFT: f32 = 0.02;
/// A layer's depth-test bias and its sort step, a layer: level_scene.rs `spawn_level`'s 10.
const LAYER_BIAS: i32 = 10;

/// A level of the list and its ground textures, each with its row's picture.
struct LevelTextures {
    zone: String,
    title: String,
    textures: Vec<(GroundTexture, Thumb)>,
}

/// The scan's result: per level of the list (its zone and title) its ground textures or why its
/// archive couldn't be read, and how long it took (s).
struct Scan(Vec<(String, String, Result<Vec<GroundTexture>, String>)>, f32);

/// An archive read on a thread to draw textures from: a Game holding its materials and textures, how
/// many bytes of texture data that is, and how long it took (s).
type ArchiveLoad = Result<(Game, usize, f32), String>;

/// A ground texture's look (`look`): its layer material (lit, its colour and its detail mixed), the
/// plane its uv lies on (`GroundTexture::uv`), and its material at each place in the layers' order
/// (`Look::order`).
struct Look {
    material: LevelMaterial,
    uv: [[f32; 3]; 2],
    orders: HashMap<usize, Handle<LevelMaterial>>,
}

impl Look {
    /// The texture's material at place `order` in the layers' order (1 the first over the ground),
    /// blended by its vertices' alpha, sorted and depth-biased as level_scene.rs `spawn_level` does its
    /// terrain's layer of that place (TERRAIN_LAYER_SORT, LAYER_BIAS). Made once.
    fn order(&mut self, order: usize, materials: &mut Assets<LevelMaterial>) -> Handle<LevelMaterial> {
        let base = &self.material;
        self.orders.entry(order).or_insert_with(|| {
            let mut m = base.clone();
            m.base.alpha_mode = AlphaMode::Blend;
            m.base.depth_bias = TERRAIN_LAYER_SORT + (LAYER_BIAS * order as i32) as f32;
            m.extension.layer_bias = Some(LAYER_BIAS * order as i32);
            materials.add(m)
        }).clone()
    }
}

/// The paint's state: the textures' list and their looks, the archive loading and the one held (the
/// session's), and the layers' drawn pieces (the map's: `start_map` drops them).
#[derive(Resource, Default)]
pub(super) struct Painter {
    levels: Vec<LevelTextures>,
    /// the list's textures in order: (level, texture) by index
    entries: Vec<(usize, usize)>,
    scan: Option<Mutex<Receiver<Scan>>>,
    scanned: bool,
    looks: HashMap<PaintKey, Look>,
    loading: Option<(String, Mutex<Receiver<ArchiveLoad>>)>,
    /// the archive held to draw from: its name and its data
    held: Option<(String, Game)>,
    /// the archives that couldn't be read (not asked for again this session)
    failed: HashSet<String>,
    /// the textures asked for that the list hasn't (a stale key, as a map #188 loads may hold one):
    /// not looked for again, their layers not drawn; the level's other textures still are (the whole
    /// level was marked failed before, #194's review)
    unknown: HashSet<PaintKey>,
    /// the lights the looks are lit by (the flat test floor's: none of a level's, `lamps_of`)
    lamps: Option<Lamps>,
    /// the drawn pieces: by layer and piece, the entity and its mesh; and the layers as they were drawn
    /// (their textures, and whether each had its look)
    drawn: HashMap<(usize, (usize, usize)), (Entity, Handle<Mesh>)>,
    drawn_layers: Vec<(PaintKey, bool)>,
}

impl Painter {
    /// Whether the textures' list is in.
    pub(super) fn scanned(&self) -> bool {
        self.scanned
    }

    /// How many textures the list has (none before it's in).
    pub(super) fn count(&self) -> usize {
        self.entries.len()
    }

    /// The list's `i`-th texture.
    fn texture(&self, i: usize) -> Option<(&LevelTextures, &GroundTexture)> {
        let &(l, t) = self.entries.get(i)?;
        Some((&self.levels[l], &self.levels[l].textures[t].0))
    }

    /// The list's `i`-th texture's key.
    pub(super) fn key(&self, i: usize) -> Option<PaintKey> {
        self.texture(i).map(|(l, t)| PaintKey { zone: l.zone.clone(), material: t.material })
    }

    /// Where `key` is in the list.
    pub(super) fn entry_of(&self, key: &PaintKey) -> Option<usize> {
        (0..self.entries.len()).find(|&i| self.texture(i).is_some_and(|(l, t)| l.zone == key.zone && t.material == key.material))
    }

    /// `key`'s texture in the list.
    fn ground_texture(&self, key: &PaintKey) -> Option<&GroundTexture> {
        self.entry_of(key).and_then(|i| self.texture(i)).map(|(_, t)| t)
    }

    /// `key`'s colour texture (None before the list is in).
    pub(super) fn texture_of(&self, key: &PaintKey) -> Option<u32> {
        self.ground_texture(key).map(|t| t.texture)
    }

    /// `key`'s texture in words: which layer of its level it is and how far a repeat of it reaches.
    pub(super) fn describe(&self, key: &PaintKey) -> String {
        match self.ground_texture(key) {
            Some(t) => format!("{}, a repeat every {:.1} m", layer_word(t.layer), t.repeat()),
            None => "not in the list".into(),
        }
    }

    /// A texture by a hook's words (play_editor_ground.rs `Op::Paint`): `<level>:<n>` (the level's
    /// n-th, its layers' order, 0 its ground), `<level>:h_<texture or material>`, or `h_<...>` alone
    /// (the first level's with it).
    pub(super) fn find(&self, words: &str) -> Option<PaintKey> {
        let (zone, what) = words.split_once(':').map_or((None, words), |(z, w)| (Some(z.trim()), w.trim()));
        let hash = what.strip_prefix("h_").and_then(|x| u32::from_str_radix(x, 16).ok());
        let nth = what.parse::<usize>().ok();
        let i = (0..self.entries.len()).find(|&i| {
            let (l, t) = (self.entries[i].0, self.entries[i].1);
            let level = &self.levels[l];
            let tex = &level.textures[t].0;
            zone.is_none_or(|z| level.zone.eq_ignore_ascii_case(z)) && match (hash, nth) {
                (Some(k), _) => tex.texture == k || tex.material == k,
                (None, Some(n)) => zone.is_some() && t == n,
                _ => false,
            }
        })?;
        self.key(i)
    }

    /// The list's texture rows (play_editor_ground.rs `rows`): each under its level, by its colour
    /// texture's name, the layer it is there, its picture; its material and repeat to search by.
    pub(super) fn rows(&self) -> impl Iterator<Item = ListRow> + '_ {
        self.entries.iter().map(|&(l, t)| {
            let level = &self.levels[l];
            let (tex, thumb) = &level.textures[t];
            ListRow { label: format!("h_{:08x}", tex.texture), category: format!("{}  {}", level.zone, level.title), detail: layer_word(tex.layer),
                      keys: format!("h_{:08x} {:.0} m", tex.material, tex.repeat()), thumb: thumb.clone() }
        })
    }

    /// The archive held to draw from, if it's `zone`'s: what the pools' liquids' looks are made from too
    /// (play_editor_pools.rs `liquids`, #186), once `textures` has read it for them.
    pub(super) fn held_game(&mut self, zone: &str) -> Option<&mut Game> {
        self.held.as_mut().filter(|(a, _)| a == zone).map(|(_, g)| g)
    }

    /// Whether `zone`'s archive couldn't be read (it's not asked for again this session).
    pub(super) fn failed(&self, zone: &str) -> bool {
        self.failed.contains(zone)
    }

    /// What's under way for the pick (the panel's note): the list coming in, its texture's archive
    /// loading, or why it can't be drawn.
    pub(super) fn status(&self, mode: &Mode) -> Option<String> {
        let key = match mode {
            // (#705: the shade's look is no texture's, made at once)
            Mode::Paint(k) if is_shade(k) => return None,
            Mode::Paint(k) => Some(k),
            _ => None,
        };
        if !self.scanned {
            return self.scan.is_some().then(|| "listing every level's ground textures...".into());
        }
        let key = key.filter(|k| !self.looks.contains_key(*k))?;
        Some(if self.failed.contains(&key.zone) {
            format!("no textures from {} (it couldn't be read)", key.zone)
        } else if self.unknown.contains(key) {
            format!("{} h_{:08x} isn't among the ground textures", key.zone, key.material)
        } else {
            format!("loading {}'s textures...", key.zone)
        })
    }
}

/// A layer of a level's terrain in words: its ground, or its place over it.
fn layer_word(layer: usize) -> String {
    if layer == 0 { "ground".into() } else { format!("layer {layer}") }
}

/// The paint's state (its systems are the ground's schedule's: play_editor_ground.rs `plugin`).
pub fn plugin(app: &mut App) {
    app.init_resource::<Painter>();
}

/// A map starts: the last map's drawn pieces went with it (the list, the looks and the archive held
/// stay: the session's). Called by play_editor.rs `start_map`.
pub(super) fn start_map(painter: &mut Painter) {
    painter.drawn.clear();
    painter.drawn_layers.clear();
}

/// A thread's result, if it's in: its own, or `stopped` if the thread ended without one (it
/// panicked), so nothing waits on it for ever. The pools' list's too (play_editor_pools.rs, #186).
pub(super) fn poll<T>(rx: &Mutex<Receiver<T>>, stopped: impl FnOnce() -> T) -> Option<T> {
    match rx.lock().ok()?.try_recv() {
        Ok(x) => Some(x),
        Err(std::sync::mpsc::TryRecvError::Empty) => None,
        Err(std::sync::mpsc::TryRecvError::Disconnected) => Some(stopped()),
    }
}

/// What making looks and pictures takes: the level materials, their textures and the lights' buffer.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct PaintAssets<'w> {
    materials: ResMut<'w, Assets<LevelMaterial>>,
    images: ResMut<'w, Assets<Image>>,
    buffers: ResMut<'w, Assets<ShaderStorageBuffer>>,
}

/// The textures each frame: the list's scan started the first time it's wanted (the Ground tool open, a
/// hook's texture waiting for it, a texture or a liquid wanted) and taken in, each texture's pictures
/// made; then the archive of a texture wanted (the pick, the ground's layers: `Ground::wanted`) that
/// has no look yet read, one at a time, and the looks of all the wanted ones it holds made from it;
/// with none such, the archive of a liquid wanted that has no look (the pools', #186:
/// play_editor_pools.rs `Pourer::missing`), whose looks `liquids` makes from it.
#[allow(clippy::too_many_arguments)]
pub(super) fn textures(mut painter: ResMut<Painter>, ground: Res<Ground>, pourer: Res<super::editor_pools::Pourer>, tools: Res<Tools>, game: Res<GameData>,
                       mut assets: PaintAssets, mut status: ResMut<UsePanel>) {
    let p = &mut *painter;
    let log = std::env::var("BF_TOOLS_LOG").is_ok();
    let det = super::determinism::on();
    let (wanted, hooked) = ground.wanted();
    let liquids = ground.wanted_liquids();
    // the shade's look (#705, play_editor_shade.rs): no archive's, made the first time it's wanted
    let shade = shade_key();
    if wanted.contains(&&shade) && !p.looks.contains_key(&shade) {
        let lamps = p.lamps.get_or_insert_with(|| bf_viewer::level_scene::lamps_of(None, &mut assets.buffers)).clone();
        p.looks.insert(shade, Look { material: shade_material(&lamps), uv: [[0.0; 3]; 2], orders: HashMap::new() });
    }
    let wanted: Vec<&PaintKey> = wanted.into_iter().filter(|k| !is_shade(k)).collect();
    // the scan, the first time the list is wanted (in a repeating run, in this frame)
    if !p.scanned && p.scan.is_none() && (tools.panel == Panel::Ground || hooked || !wanted.is_empty() || !liquids.is_empty() || ground.waits_for_liquids()) {
        let (tx, rx) = std::sync::mpsc::channel();
        let base = game.0.scenery_base();
        let zones: Vec<(String, String)> = super::testworld::level_list(&game.0).into_iter().filter(|e| e.zone != "flat").map(|e| (e.zone, e.title)).collect();
        let run = move || {
            let t = Instant::now();
            let names: Vec<String> = zones.iter().map(|z| z.0.clone()).collect();
            let found = bf_viewer::bf::grounds::scan_all(&base, &data_dir(), &names);
            let out = zones.into_iter().zip(found).map(|((zone, title), (_, r))| (zone, title, r)).collect();
            let _ = tx.send(Scan(out, t.elapsed().as_secs_f32()));
        };
        if det {
            run();
        } else {
            std::thread::spawn(run);
        }
        p.scan = Some(Mutex::new(rx));
    }
    if let Some(Scan(found, secs)) = p.scan.as_ref().and_then(|r| poll(r, || Scan(vec![], 0.0))) {
        p.scan = None;
        p.scanned = true;
        for (zone, title, r) in found {
            match r {
                Ok(list) if !list.is_empty() => {
                    let textures = list.into_iter().map(|mut t| {
                        // (its row's pictures: the grid's, and the list's made small from it)
                        let thumb = t.picture.take().map_or(Thumb::None, |pic| {
                            let small = shrink(&pic, PICTURE_PX, SMALL_PX);
                            let big = if PICTURE_PX == THUMB_PX { pic } else { shrink(&pic, PICTURE_PX, THUMB_PX) };
                            Thumb::Made { big: assets.images.add(picture_image(big, THUMB_PX, RenderAssetUsages::RENDER_WORLD)),
                                          small: assets.images.add(picture_image(small, SMALL_PX, RenderAssetUsages::RENDER_WORLD)) }
                        });
                        (t, thumb)
                    }).collect();
                    p.levels.push(LevelTextures { zone, title, textures });
                }
                Ok(_) => {}
                Err(e) => eprintln!("ground textures: none from {zone}: {e}"),
            }
        }
        p.entries = p.levels.iter().enumerate().flat_map(|(l, v)| (0..v.textures.len()).map(move |t| (l, t))).collect();
        if log {
            for (i, &(l, t)) in p.entries.iter().enumerate() {
                let (level, tex) = (&p.levels[l], &p.levels[l].textures[t].0);
                println!("  ground texture {i}: {}:{} material h_{:08x} texture h_{:08x} ({}), a repeat every {:.2} m, u {:.4?} v {:.4?}, its plane misses by {:.3}",
                         level.zone, t, tex.material, tex.texture, layer_word(tex.layer), tex.repeat(), tex.uv[0], tex.uv[1], tex.miss);
            }
        }
        println!("test tools: ground textures of {} levels, {} textures, listed in {secs:.1} s", p.levels.len(), p.entries.len());
    }
    // the archive loading, once in: held in place of the last
    let got = p.loading.as_ref().and_then(|(a, r)| poll(r, || Err("the loading thread stopped".into())).map(|x| (a.clone(), x)));
    if let Some((archive, load)) = got {
        p.loading = None;
        match load {
            Ok((g, bytes, secs)) => {
                if log {
                    println!("ground textures: {archive} read in {secs:.2} s ({:.1} MB of textures)", bytes as f32 / 1048576.0);
                }
                p.held = Some((archive, g));
            }
            Err(e) => {
                eprintln!("ground textures: couldn't read {archive}: {e}");
                status.message = Some((format!("No ground textures from {archive}"), MESSAGE_TIME));
                p.failed.insert(archive);
            }
        }
    }
    if !p.scanned {
        return;
    }
    // the looks wanted: from the archive held, else that archive read first (one at a time); then the
    // pools' liquids' archives
    let missing: Vec<PaintKey> = wanted.into_iter().filter(|k| !p.looks.contains_key(*k) && !p.failed.contains(&k.zone) && !p.unknown.contains(*k))
        .cloned().collect();
    let Some(zone) = missing.first().map(|k| k.zone.clone()).or_else(|| pourer.missing(&liquids).into_iter().find(|z| !p.failed.contains(z))) else { return };
    if p.held.as_ref().is_some_and(|(a, _)| *a == zone) {
        let lamps = p.lamps.get_or_insert_with(|| bf_viewer::level_scene::lamps_of(None, &mut assets.buffers)).clone();
        for key in missing.iter().filter(|k| k.zone == zone) {
            let Some(t) = p.ground_texture(key).cloned() else {
                println!("ground textures: {} h_{:08x} isn't in the list", key.zone, key.material);
                p.unknown.insert(key.clone());
                continue;
            };
            let started = Instant::now();
            let game = &mut p.held.as_mut().expect("held").1;
            let look = look(game, &mut assets.images, &mut assets.materials, &lamps, &t);
            if log {
                println!("ground textures: {} h_{:08x}'s look made in {:.1} ms (detail {:?})", key.zone, t.texture, started.elapsed().as_secs_f32() * 1000.0,
                         look.material.extension.detail);
            }
            p.looks.insert(key.clone(), look);
        }
    } else if p.loading.is_none() {
        let (tx, rx) = std::sync::mpsc::channel();
        let base = game.0.scenery_base();
        let name = zone.clone();
        let run = move || {
            let t = Instant::now();
            let mut g = base;
            let load = g.load_ground(&data_dir(), &name).map(|bytes| (g, bytes, t.elapsed().as_secs_f32()));
            let _ = tx.send(load);
        };
        if det {
            run();
        } else {
            std::thread::spawn(run);
        }
        if log {
            println!("ground textures: reading {zone}");
        }
        p.loading = Some((zone, Mutex::new(rx)));
    }
}

/// Texture `t`'s look (see the module's notes), from `game` (its archive's materials and textures):
/// its layer material as level_scene.rs `spawn_level` makes a terrain layer's where there's no baked
/// light map, lit and untinted, its colour and detail mixed.
fn look(game: &mut Game, images: &mut Assets<Image>, materials: &mut Assets<LevelMaterial>, lamps: &Lamps, t: &GroundTexture) -> Look {
    let mut cache = HashMap::new();
    let made = bf_viewer::level_scene::material(game, images, materials, lamps, &mut cache, t.material, false, false);
    let mut m = materials.get(&made).cloned().unwrap_or_default();
    // (spawn_level tints a layer by its level's terrain lights, `terrain_tint`: here there are none)
    m.base.base_color = Color::WHITE;
    bf_viewer::level_scene::mix_detail(game, images, &mut m, t.material);
    Look { material: m, uv: t.uv, orders: HashMap::new() }
}

/// A piece's vertices as the ground's drawing has them (play_editor_ground.rs `chunk_attributes`: places,
/// normals, the floor's uv, the box), worked out once for all the layers drawn over it.
type Vertices = (Vec<[f32; 3]>, Vec<[f32; 3]>, Vec<[f32; 2]>, Aabb);

/// Layer `k`'s paint over piece `c` of `shape`'s ground (None where it has none there): each vertex's
/// colour (white, the layer's weight its alpha; the shade's layer, #705, its `shade_alpha`) and the
/// triangles of the piece's cells with paint at a corner, split as the ground's (play_editor_ground.rs
/// `chunk_indices`); none over a cell cut out (#692: a hole shows no paint) or taken by the volume ground
/// (#714: its rock isn't painted or shaded yet, #653's part 3; `Shape::shown`).
fn paint_of(shape: &Shape, k: usize, c: (usize, usize)) -> Option<(Vec<[f32; 4]>, Vec<u32>)> {
    let grid = &shape.grid;
    let side = grid.side();
    let ((i0, j0), (i1, j1)) = chunk_span(grid, c);
    let layer = shape.paint.get(k)?;
    let alpha: fn(f32) -> f32 = if is_shade(&layer.key) { shade_alpha } else { |w| w };
    let w = &layer.weights;
    let at = |i: usize, j: usize| w[j * side + i];
    let row = i1 - i0 + 1;
    let v = |i: usize, j: usize| ((j - j0) * row + (i - i0)) as u32;
    let mut idx = vec![];
    for j in j0..j1 {
        for i in i0..i1 {
            if (at(i, j) > 0.0 || at(i + 1, j) > 0.0 || at(i, j + 1) > 0.0 || at(i + 1, j + 1) > 0.0) && shape.shown(i, j) {
                idx.extend([v(i, j), v(i, j + 1), v(i + 1, j), v(i + 1, j), v(i, j + 1), v(i + 1, j + 1)]);
            }
        }
    }
    if idx.is_empty() {
        return None;
    }
    let colors = (j0..=j1).flat_map(|j| (i0..=i1).map(move |i| [1.0, 1.0, 1.0, alpha(at(i, j))])).collect();
    Some((colors, idx))
}

/// A layer's mesh over a piece and its box: the piece's vertices (`Vertices`) LAYER_LIFT higher, the
/// texture's uv at each (`Look::uv`), and its paint (`paint_of`).
fn layer_mesh(vertices: &Vertices, uv: &[[f32; 3]; 2], (colors, idx): (Vec<[f32; 4]>, Vec<u32>)) -> (Mesh, Aabb) {
    let (pos, nor, _, aabb) = vertices;
    let lift = LAYER_LIFT;
    let pos: Vec<[f32; 3]> = pos.iter().map(|p| [p[0], p[1] + lift, p[2]]).collect();
    let plane = |p: &[f32; 3], q: [f32; 3]| q[0] * p[0] + q[1] * p[2] + q[2];
    let tex: Vec<[f32; 2]> = pos.iter().map(|p| [plane(p, uv[0]), plane(p, uv[1])]).collect();
    let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, nor.clone())
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, tex)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
        .with_inserted_indices(Indices::U32(idx));
    let up = Vec3A::Y * lift;
    (mesh, Aabb { center: aabb.center + up, half_extents: aabb.half_extents })
}

/// The paint's drawing (after the ground's tool and `reseat`, before the ground's own drawing, which
/// settles what changed: play_editor_ground.rs `draw_ground`): every layer's pieces made anew when the
/// ground was made anew, its layers changed or a texture's look came in (a layer is drawn once its
/// look is in); else every layer's pieces round the vertices whose heights changed made again, or only
/// the colours and triangles of the changed layers' pieces round the vertices whose paint alone changed
/// (`Redraw`), a piece's mesh spawned where a layer's paint came into it and taken away where it left.
/// A piece's vertices are worked out once for all its layers.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_paint(mut commands: Commands, ground: Res<Ground>, mut painter: ResMut<Painter>, mut meshes: ResMut<Assets<Mesh>>,
                         mut materials: ResMut<Assets<LevelMaterial>>, mut boxes: Query<&mut Aabb>, player: Res<Player>) {
    let p = &mut *painter;
    let shape = ground.shape();
    let layers: Vec<(PaintKey, bool)> = shape.map_or(vec![], |s| s.paint.iter().map(|l| (l.key.clone(), p.looks.contains_key(&l.key))).collect());
    let what = match ground.redraw() {
        _ if layers != p.drawn_layers => Redraw::All,
        r => r,
    };
    if what == Redraw::Nothing {
        return;
    }
    let started = Instant::now();
    let mut made = 0;
    if what == Redraw::All {
        for (_, (e, _)) in p.drawn.drain() {
            commands.entity(e).despawn();
        }
    }
    if let Some(s) = shape {
        // (the pieces holding a cell round the changed vertices, or every piece; the layers changed)
        let all = chunks_of(&s.grid);
        let (span, layers, heights) = match what {
            Redraw::Heights(span) => (Some(span), u64::MAX, true),
            Redraw::Paint(Painted { span, layers }) => (Some(span), layers, false),
            _ => (None, u64::MAX, true),
        };
        let pieces: Vec<(usize, usize)> = match span {
            Some((lo, hi)) => {
                let (clo, chi) = ((lo.0.saturating_sub(1) / CHUNK, lo.1.saturating_sub(1) / CHUNK), ((hi.0 + 1) / CHUNK, (hi.1 + 1) / CHUNK));
                all.into_iter().filter(|c| c.0 >= clo.0 && c.0 <= chi.0 && c.1 >= clo.1 && c.1 <= chi.1).collect()
            }
            None => all,
        };
        let mut vertices: HashMap<(usize, usize), Vertices> = HashMap::new();
        for (k, layer) in s.paint.iter().enumerate() {
            let Some(look) = p.looks.get_mut(&layer.key).filter(|_| layers & 1u64.checked_shl(k as u32).unwrap_or(u64::MAX) != 0) else { continue };
            let material = look.order(k + 1, &mut materials);
            for &c in &pieces {
                let Some(paint) = paint_of(s, k, c) else {
                    if let Some((e, _)) = p.drawn.remove(&(k, c)) {
                        commands.entity(e).despawn();
                    }
                    continue;
                };
                // (the paint alone changed: the mesh's places, normals and uv are as they were)
                if let Some((_, h)) = p.drawn.get(&(k, c)).filter(|_| !heights) {
                    if let Some(m) = meshes.get_mut(h) {
                        m.insert_attribute(Mesh::ATTRIBUTE_COLOR, paint.0);
                        m.insert_indices(Indices::U32(paint.1));
                    }
                    made += 1;
                    continue;
                }
                let v = vertices.entry(c).or_insert_with(|| chunk_attributes(s, c));
                match (layer_mesh(v, &look.uv, paint), p.drawn.get(&(k, c))) {
                    ((mesh, aabb), Some((e, h))) => {
                        if let Some(m) = meshes.get_mut(h) {
                            *m = mesh;
                        }
                        if let Ok(mut b) = boxes.get_mut(*e) {
                            *b = aabb;
                        }
                    }
                    ((mesh, aabb), None) => {
                        let h = meshes.add(mesh);
                        let e = commands.spawn((Name::new(format!("editor paint {k}")), Mesh3d(h.clone()), MeshMaterial3d(material.clone()), Transform::IDENTITY,
                                                aabb, NotShadowCaster)).id();
                        p.drawn.insert((k, c), (e, h));
                    }
                }
                made += 1;
            }
        }
    }
    p.drawn_layers = layers;
    if std::env::var("BF_GROUND_LOG").is_ok() {
        println!("t {:.2}: ground: paint {}: {made} pieces drawn again ({} drawn), {:.2} ms", player.sim_time,
                 if what == Redraw::All { "made anew" } else { "changed" }, p.drawn.len(), started.elapsed().as_secs_f32() * 1000.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::editor_ground::Layer;
    use bevy::render::mesh::VertexAttributeValues;
    use bf_viewer::arena::GroundGrid;

    /// A flat ground 8 m a side at 1 m, with one layer whose paint is `paint` at each vertex.
    fn painted(paint: impl Fn(usize, usize) -> f32) -> Shape {
        let grid = GroundGrid { origin: Vec2::splat(-4.0), spacing: 1.0, cells: 8 };
        let side = grid.side();
        let weights = (0..side * side).map(|k| paint(k % side, k / side)).collect();
        Shape { grid, heights: vec![GROUND; side * side], paint: vec![Layer { key: PaintKey { zone: "e34".into(), material: 1 }, weights }], holes: vec![false; 64],
                volume: default() }
    }

    /// A layer's mesh covers the cells with its paint at a corner and no other, LAYER_LIFT over the
    /// ground, its alpha the weights, its uv the texture's plane; a piece with no paint has none.
    #[test]
    fn a_layer_is_drawn_where_its_paint_is() {
        let s = painted(|i, j| if (i, j) == (3, 3) { 0.5 } else { 0.0 });
        let uv = [[0.125, 0.0, 0.25], [0.0, -0.125, 0.0]];
        let (mesh, aabb) = layer_mesh(&chunk_attributes(&s, (0, 0)), &uv, paint_of(&s, 0, (0, 0)).expect("its paint"));
        let (Some(VertexAttributeValues::Float32x3(pos)), Some(VertexAttributeValues::Float32x2(tex)), Some(VertexAttributeValues::Float32x4(col)),
             Some(Indices::U32(idx))) = (mesh.attribute(Mesh::ATTRIBUTE_POSITION), mesh.attribute(Mesh::ATTRIBUTE_UV_0),
                                         mesh.attribute(Mesh::ATTRIBUTE_COLOR), mesh.indices()) else { panic!("its attributes") };
        // (the four cells round vertex (3, 3), two triangles each)
        assert_eq!(idx.len(), 4 * 6);
        assert!(pos.iter().all(|p| (p[1] - (GROUND + LAYER_LIFT)).abs() < 1e-6));
        let k = 3 * 9 + 3;
        assert_eq!(col[k], [1.0, 1.0, 1.0, 0.5]);
        assert_eq!(pos[k], [-1.0, GROUND + LAYER_LIFT, -1.0]);
        assert!((tex[k][0] - (-1.0 * 0.125 + 0.25)).abs() < 1e-6 && (tex[k][1] - 0.125).abs() < 1e-6);
        assert!((aabb.center.y - (GROUND + LAYER_LIFT)).abs() < 1e-6);
        assert!(paint_of(&painted(|_, _| 0.0), 0, (0, 0)).is_none());
        // (#692: a cell cut out shows none of it; all four cut, none at all)
        let mut s = painted(|i, j| if (i, j) == (3, 3) { 0.5 } else { 0.0 });
        s.holes[2 * 8 + 2] = true;
        assert_eq!(paint_of(&s, 0, (0, 0)).expect("its paint").1.len(), 3 * 6);
        for (i, j) in [(3, 2), (2, 3), (3, 3)] {
            s.holes[j * 8 + i] = true;
        }
        assert!(paint_of(&s, 0, (0, 0)).is_none());
    }

    /// The hooks' words find a texture by its level and place, or by its hash; nothing before the list.
    #[test]
    fn a_texture_is_found_by_its_words() {
        let mut p = Painter::default();
        assert!(p.find("e34:0").is_none());
        let tex = |material: u32, texture: u32, layer: usize| (GroundTexture { material, texture, layer, uv: [[0.1, 0.0, 0.0], [0.0, 0.1, 0.0]], miss: 0.0,
                                                                                 triangles: 1, picture: None }, Thumb::None);
        p.levels = vec![LevelTextures { zone: "e34".into(), title: "A".into(), textures: vec![tex(1, 10, 0), tex(2, 20, 1)] },
                        LevelTextures { zone: "e40".into(), title: "B".into(), textures: vec![tex(3, 20, 0)] }];
        p.entries = vec![(0, 0), (0, 1), (1, 0)];
        let key = |zone: &str, material: u32| Some(PaintKey { zone: zone.into(), material });
        assert_eq!(p.find("e34:1"), key("e34", 2));
        assert_eq!(p.find("E40:0"), key("e40", 3));
        assert_eq!(p.find("h_00000014"), key("e34", 2));
        assert_eq!(p.find("e40:h_00000014"), key("e40", 3));
        assert_eq!(p.find("e40:h_00000003"), key("e40", 3));
        assert_eq!(p.find("1"), None);
        assert_eq!(p.find("e34:5"), None);
        assert_eq!(p.entry_of(&PaintKey { zone: "e40".into(), material: 3 }), Some(2));
        assert_eq!(p.rows().map(|r| r.category).collect::<Vec<_>>(), ["e34  A", "e34  A", "e40  B"]);
        assert_eq!(p.describe(&PaintKey { zone: "e34".into(), material: 2 }), "layer 1, a repeat every 10.0 m");
    }
}
