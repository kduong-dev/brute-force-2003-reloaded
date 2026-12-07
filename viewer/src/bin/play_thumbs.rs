//! Thumbnails for the map editor's browser (#521, part 2 of the editor UX epic #519): a small picture
//! of every row, so a piece is picked by sight. Demo tooling, not the game, which has no editor: the
//! look and the sizes are the demo's.
//!
//!  - **What's drawn**: a scenery piece, an object (a pickup, weapon, grenade or breakable) and a
//!    character type (the NPC tool's and the squad tool's rows) are rendered as the tools spawn them:
//!    a piece from its own archive as its level draws it (level_scene.rs `object_parts`, held one
//!    archive at a time, read on a thread as the scenery tool reads it), an object from the object
//!    tool's model (play_testtools.rs `object_model`; a weapon turned side on, as it isn't seen from
//!    its muzzle), a character standing as a new NPC stands (play_npc_ghost.rs `standing`: its idle
//!    pose with its first gun in hand). Everything else gets an icon drawn here (`Icon`): the effects,
//!    the skies, the music, the levels, the gallery's pages, the predefined squads, and "off".
//!  - **The picture**: the model framed to fit (`frame`: its vertices seen along VIEW, the camera
//!    backed off until the farthest one is inside the picture less FILL_MARGIN), from a fixed
//!    three-quarter view (VIEW: in front, to the model's right and above), on a flat neutral background
//!    (BACKGROUND), lit by a key and a fill light and an ambient (KEY, FILL, AMBIENT, the test floor's
//!    manner, play.rs `test_floor`) with the console's look (level_scene.rs `console_look`: no tone
//!    mapping, the exposure that shows a light of 1.0 as the texture).
//!  - **How**: SLOTS render slots, each two cameras (THUMB_PX for the grid, SMALL_PX for a list row,
//!    drawn by a camera of its own as the big one drawn that small would alias) on a render layer of
//!    their own (FIRST_LAYER on), which only that slot's model and the two lights share: the world never
//!    sees them and they never see the world. Each job draws into images of its own, which are its
//!    pictures once it's done: done when the render world has had nothing to compile for SETTLE frames
//!    after MIN_FRAMES (play_warmup.rs `Probe`), or after MAX_FRAMES; in a repeating run (BF_CAPTURE,
//!    play_determinism.rs: pipelines compile as they're queued) after DET_FRAMES. Building a job's model
//!    happens on the main thread, within BUILD_BUDGET a frame (one at least), a scenery archive on a
//!    thread (in a repeating run, at once). The icons are drawn all at once on a thread the first time
//!    one is needed (`icons_ready`; in a repeating run, at once).
//!  - **On demand**: the screen asks for the pictures of the rows it shows each frame, then those of
//!    the rows just past them (`picture`, `prefetch`); what nobody asks for isn't made. At most RESIDENT
//!    pictures are kept, the least recently shown let go first.
//!  - **The disk cache**: a picture rendered is saved as a PNG (a GPU readback of its image, written on
//!    a thread) in the user's cache folder, `%LOCALAPPDATA%\BruteForceReloaded\thumbs` (XDG_CACHE_HOME
//!    or ~/.cache elsewhere), under a folder named for VERSION and the data files (`data_stamp`: their
//!    names, sizes and times), by the data's file and the piece: `scenery/<archive>/<archetype>.png`,
//!    `objects/<group>/<key>.png`, `characters/<archive>/<type>.png`. The next start loads them
//!    (DISK_LOADS a frame) instead of rendering. A test run (play_settings.rs `test_run`'s markers, or
//!    any BF_EDITOR_ hook) uses none, so captures repeat and the player's cache is left alone, unless
//!    BF_THUMB_DIR names a folder; BF_THUMB_DIR=none turns it off in any run.
//!
//! Test hooks: BF_THUMB_DIR=<folder>|none (above); BF_THUMB_LOG=1 prints each picture made (rendered,
//! with its build time and frames, or loaded from the cache), each archive read and the cache folder;
//! BF_EDITOR_THUMBS (play_editor_screen.rs) renders a tool's rows into a folder (`dump`) and prints how
//! long it took and how big the cache is.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Mutex};
use std::time::Instant;

use bevy::asset::RenderAssetUsages;
use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
use bevy::render::camera::{ClearColorConfig, RenderTarget};
use bevy::render::gpu_readback::{Readback, ReadbackComplete};
use bevy::render::mesh::VertexAttributeValues;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages};
use bevy::render::storage::ShaderStorageBuffer;
use bevy::render::view::{NoIndirectDrawing, RenderLayers};

use super::*;
use bf_viewer::level_scene::{Lamps, LevelMaterial};

/// A thumbnail's size (px, square): the grid's tiles show it a little smaller (play_editor_screen.rs
/// TILE). 128, so a row of its RGBA texels is 512 bytes, a whole number of the 256 a GPU readback pads
/// each row to (`unpad`). The demo's.
pub(super) const THUMB_PX: u32 = 128;
/// A list row's picture (px): the row's height less 2 (play_editor_screen.rs ROW_H, 20), rendered at
/// that size by a camera of its own, as the big picture drawn 7 times smaller aliases. The demo's.
pub(super) const SMALL_PX: u32 = 18;
/// How many pictures are rendered at once (each slot two cameras and a render layer). The demo's: a
/// list's page in a few frames.
const SLOTS: usize = 6;
/// The first slot's render layer: past the demo's own (play_vengar.rs HEAT_LAYER 1, play_first_person.rs
/// SHADOW_LAYER 2), a slot `k` at FIRST_LAYER + k.
const FIRST_LAYER: usize = 8;
/// A job's frames before it may be done (the main world runs a frame ahead of the render world: by
/// then the probe has seen the frames its model was first drawn and its pipelines queued in), how many
/// frames in a row the render world must have had nothing to compile (play_warmup.rs `Probe`), and
/// the most a job waits for that. In a repeating run (pipelines compiled as they're queued, so its
/// first frame is drawn whole) a job takes DET_FRAMES. The demo's.
const MIN_FRAMES: u32 = 3;
const SETTLE: u32 = 3;
const MAX_FRAMES: u32 = 90;
const DET_FRAMES: u32 = 3;
/// The most pictures kept (each about 64 KB of GPU memory), the least recently shown let go first: a
/// few pages of every tool. The demo's.
const RESIDENT: usize = 600;
/// How long building the frame's jobs may take (s) before the rest wait for the next frame (one is
/// always built), so a page of new rows never makes a frame much longer: a character takes 1.5 to 6
/// ms (its first from an archive up to 20; BF_THUMB_LOG), an object or a piece mostly under 1, a big
/// piece (26-172 meshes) 6 to 13, alone in its frame. In a repeating run the frame builds DET_STARTS
/// instead (a count, not the machine's time). The demo's.
const BUILD_BUDGET: f32 = 0.004;
const DET_STARTS: usize = 2;
/// How many pictures a frame loads from the disk cache (about 0.3 ms each). The demo's.
const DISK_LOADS: usize = 12;
/// How many frames the scenery archive is held with no piece of it asked for, before it's let go
/// (its data is tens of MB). The demo's.
const HOLD_FRAMES: u32 = 900;
/// The cache's version: part of its folder's name, so a change to how the pictures look (the view, the
/// lights, the size) starts a new cache. 1: #521's.
const VERSION: u32 = 1;
/// The background (sRGB): a dark neutral slate, under the screen's blue text; also the browser's
/// place-holder while a picture is made (play_editor_screen.rs `slot_picture`). The demo's.
pub(super) const BACKGROUND: [u8; 3] = [50, 55, 64];
/// The icons' ink: the menu styles' text blue (play_editor_screen.rs TEXT, 153 209 251), a darker
/// shade of it for a second tone, and the selected white-blue (BRIGHT, 215 236 251).
const INK: [u8; 3] = [153, 209, 251];
const INK_DARK: [u8; 3] = [92, 128, 160];
const INK_BRIGHT: [u8; 3] = [215, 236, 251];
/// The camera's vertical field of view (rad): narrow, for little perspective. The demo's: 30 degrees.
const FOV: f32 = 0.5236;
/// The way from the model to the camera: in front of it (a model faces -Z, as a character at yaw 0
/// does), 35 degrees round to its right (+X: a character's gun hand) and 25 degrees above. The demo's.
const VIEW: Vec3 = Vec3::new(0.47, 0.42, -0.77);
/// The share of the picture's half-width left clear round the model. The demo's.
const FILL_MARGIN: f32 = 0.08;
/// Where the slots' models stand: far under any level (their render layers keep them out of every
/// other view anyway), STAGE_STEP apart.
const STAGE: Vec3 = Vec3::new(0.0, -5000.0, 0.0);
const STAGE_STEP: f32 = 1000.0;
/// The key light (from above, in front and to the right, toward the model), the fill (from the left
/// and behind) and the ambient: the test floor's (play.rs `test_floor`: PI lux, key 0.85 0.82 0.76,
/// fill 0.2 0.24 0.3, ambient 0.2 0.22 0.26), turned to the camera and a little brighter, so a dark
/// texture still reads on the dark background. The demo's.
const KEY: (Vec3, [f32; 3]) = (Vec3::new(0.35, 0.8, -0.55), [0.95, 0.92, 0.86]);
const FILL: (Vec3, [f32; 3]) = (Vec3::new(-0.75, 0.25, 0.45), [0.32, 0.38, 0.48]);
const AMBIENT: [f32; 3] = [0.3, 0.32, 0.36];

// ---------------------------------------------------------------------------------------------
// What a row shows

/// An icon drawn by the demo (`draw_icon`), for a row with no model to render.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Icon {
    /// an ALE effect (a burst of stars)
    Effect,
    /// an effect put on a body (a figure in a ring)
    Aura,
    /// a sky (a sun over a cloud)
    Sky,
    /// a music bank or track (a pair of notes)
    Music,
    /// an ambience track (waves)
    Ambience,
    /// a level (a folded map with a pin)
    Level,
    /// none, off (a slashed circle)
    Off,
    /// a page of pictures (a framed landscape)
    Picture,
    /// a predefined squad (four figures)
    Squad,
    /// a model that couldn't be made (a cross)
    Missing,
}

/// What a row's picture shows (play_editor_screen.rs `ListRow::thumb`), and the key it's kept by.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub(super) enum Thumb {
    /// no picture: the row is text only
    #[default]
    None,
    Icon(Icon),
    /// a scenery piece: its archive (its level's, or common's) and its archetype there
    Scenery { archive: String, archetype: u32 },
    /// an object of the object tool: its group and its key there (play_testtools.rs `object_model`)
    Object { group: &'static str, key: u32 },
    /// a character type, by its key (play_npc_ghost.rs `standing`)
    Character(u32),
}

impl std::fmt::Display for Thumb {
    /// As the log and a dump's index name it: "scenery sdm_e40 h_0513f18c", "object pickups
    /// h_036ca696", "character h_f1da9590", "icon Sky", "none".
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Thumb::None => write!(f, "none"),
            Thumb::Icon(i) => write!(f, "icon {i:?}"),
            Thumb::Scenery { archive, archetype } => write!(f, "scenery {archive} h_{archetype:08x}"),
            Thumb::Object { group, key } => write!(f, "object {group} h_{key:08x}"),
            Thumb::Character(k) => write!(f, "character h_{k:08x}"),
        }
    }
}

impl Thumb {
    /// Whether it's rendered (not an icon, not none).
    fn rendered(&self) -> bool {
        matches!(self, Thumb::Scenery { .. } | Thumb::Object { .. } | Thumb::Character(_))
    }
}

// ---------------------------------------------------------------------------------------------
// The state

/// A picture made: its two sizes and the frame it was last asked for.
struct Pic {
    big: Handle<Image>,
    small: Handle<Image>,
    used: u64,
}

/// A render job: what it draws, its two images, its model's root, how many frames it has run, and
/// when and how long it took to build (for the log).
struct Job {
    thumb: Thumb,
    big: Handle<Image>,
    small: Handle<Image>,
    root: Entity,
    frames: u32,
    started: Instant,
    build_ms: f32,
}

/// A render slot: its two cameras (THUMB_PX, SMALL_PX), its job, and whether its cameras have their
/// AMBIENT yet. That's put on them a frame after they're made (`run`): bevy 0.16 copies a camera's
/// `AmbientLight` into the render world, where the component requires a `Camera` and, copied before
/// the `Camera3d` is, makes one there without the 3D render graph, which bevy warns of (a line a
/// camera). The camera's first frame is lit by the map's ambient, which no picture is taken from
/// (every job runs MIN_FRAMES or DET_FRAMES, and its picture is its last frame's).
struct Slot {
    cameras: [Entity; 2],
    job: Option<Job>,
    lit: bool,
}

/// A GPU readback under way: the picture's size and the files it's written to.
struct Read {
    size: u32,
    to: Vec<PathBuf>,
}

/// The scenery archive held to build pieces from: its name, its data, and the materials made from it
/// so far (shared by its pieces).
struct Held {
    name: String,
    game: Game,
    cache: HashMap<u32, Handle<LevelMaterial>>,
}

/// Every icon's texels (RGBA) at both sizes, by the icon and whether it's the small one (`draw_icons`).
type IconTexels = HashMap<(Icon, bool), Vec<u8>>;

/// What the writer thread does: a picture's texels written as a PNG to each file, or a file copied.
enum Write {
    Png { rgba: Vec<u8>, size: u32, to: Vec<PathBuf> },
    Copy { from: PathBuf, to: PathBuf },
}

/// The writer thread's end of things: where to send, how many were sent, how many it has done.
struct Writer {
    tx: mpsc::Sender<Write>,
    sent: usize,
    done: std::sync::Arc<AtomicUsize>,
}

/// A BF_EDITOR_THUMBS dump under way (`Thumbs::dump`): the folder, what (for the log), the items (each
/// its file's name and its picture), the next item to look at, the rendered ones still to come (their
/// files, by picture, and their order), when it started, how many came each way (rendered, from the
/// cache, icons, failed), and how many writes had been sent once every item and every readback was in
/// (`finish_dump` waits for the writer to have done that many).
struct Dump {
    dir: PathBuf,
    what: String,
    items: Vec<(String, Thumb)>,
    next: usize,
    waiting: HashMap<Thumb, Vec<PathBuf>>,
    order: Vec<Thumb>,
    started: Instant,
    counts: [usize; 4],
    sent_at_end: Option<usize>,
}

/// The thumbnails' state (the session's, but the slots' entities, which each map makes anew:
/// `start_map`).
#[derive(Resource, Default)]
pub(super) struct Thumbs {
    pics: HashMap<Thumb, Pic>,
    /// the icons' pictures made so far and those asked for, by the icon and the size (small: SMALL_PX),
    /// and every icon's texels once they're drawn (`icons_ready`) with the thread drawing them
    icons: HashMap<(Icon, bool), Handle<Image>>,
    icons_wanted: HashSet<(Icon, bool)>,
    icon_px: IconTexels,
    icon_thread: Option<Mutex<mpsc::Receiver<(IconTexels, f32)>>>,
    /// the frame's number (a picture's `used`)
    clock: u64,
    /// this frame's asks, in order: the rows shown, then the rows past them
    wants: Vec<Thumb>,
    later: Vec<Thumb>,
    /// pictures whose model couldn't be made (not tried again this session)
    failed: HashSet<Thumb>,
    slots: Vec<Slot>,
    lights: Vec<Entity>,
    reads: HashMap<Entity, Read>,
    /// the disk cache's folder (None: no disk cache), once worked out, and the pictures known not to
    /// be in it
    disk: Option<Option<PathBuf>>,
    missing: HashSet<Thumb>,
    held: Option<Held>,
    loading: Option<(String, Mutex<mpsc::Receiver<Result<Game, String>>>)>,
    bad_archives: HashSet<String>,
    idle_archive: u32,
    lamps: Option<Lamps>,
    writer: Option<Writer>,
    dump: Option<Dump>,
    /// the longest a frame's work has taken (ms; `run`), for the log and the dump's line
    worst_ms: f32,
}

/// The readbacks as they come in (the observer `read_back`), for `run` to write.
#[derive(Resource, Default)]
struct Inbox(Vec<(Entity, Vec<u8>)>);

/// Marks a slot's camera.
#[derive(Component)]
struct ThumbCamera;

impl Thumbs {
    /// The picture of `thumb` for the browser, its SMALL_PX one for a list row (`small`), if it's in;
    /// else it's asked for (this frame's asks, in the order they come: the rows shown first). None for
    /// a row with no picture; the missing icon for a model that couldn't be made.
    pub(super) fn picture(&mut self, thumb: &Thumb, small: bool) -> Option<Handle<Image>> {
        match thumb {
            Thumb::None => None,
            t if self.failed.contains(t) => self.picture(&Thumb::Icon(Icon::Missing), small),
            Thumb::Icon(i) => {
                let got = self.icons.get(&(*i, small)).cloned();
                if got.is_none() {
                    self.icons_wanted.insert((*i, small));
                }
                got
            }
            t => {
                let clock = self.clock;
                match self.pics.get_mut(t) {
                    Some(p) => {
                        p.used = clock;
                        Some(if small { p.small.clone() } else { p.big.clone() })
                    }
                    None => {
                        self.wants.push(t.clone());
                        None
                    }
                }
            }
        }
    }

    /// Asks for a picture before it's shown (the rows just past the browser's window), after this
    /// frame's `picture` asks.
    pub(super) fn prefetch(&mut self, thumb: &Thumb) {
        if thumb.rendered() && !self.pics.contains_key(thumb) {
            self.later.push(thumb.clone());
        }
    }

    /// Renders every item (its file's name and its picture) into `dir`, `<name>.png` each, with an
    /// index (BF_EDITOR_THUMBS): a picture in the disk cache is copied from it, an icon drawn, any
    /// other rendered (again, if it's only in memory). When the last is written the time it took is
    /// printed, with how each came and the disk cache's size.
    pub(super) fn dump(&mut self, items: Vec<(String, Thumb)>, dir: PathBuf, what: String) {
        if let Err(e) = std::fs::create_dir_all(&dir) {
            println!("test tools: BF_EDITOR_THUMBS: can't make {}: {e}", dir.display());
            return;
        }
        let index: String = items.iter().map(|(n, t)| format!("{n}.png  {t}\n")).collect();
        if let Err(e) = std::fs::write(dir.join("index.txt"), index) {
            println!("test tools: BF_EDITOR_THUMBS: can't write the index in {}: {e}", dir.display());
        }
        println!("thumbs: rendering {} pictures of {what} into {}", items.len(), dir.display());
        self.dump = Some(Dump { dir, what, items, next: 0, waiting: HashMap::new(), order: vec![], started: Instant::now(), counts: [0; 4],
                                sent_at_end: None });
    }

    /// A job's picture's files to write as it's done: the disk cache's and the dump's.
    fn write(&mut self, w: Write) {
        let writer = self.writer.get_or_insert_with(|| {
            let (tx, rx) = mpsc::channel::<Write>();
            let done = std::sync::Arc::new(AtomicUsize::new(0));
            let count = done.clone();
            std::thread::spawn(move || {
                for w in rx {
                    write_now(w);
                    count.fetch_add(1, Ordering::Relaxed);
                }
            });
            Writer { tx, sent: 0, done }
        });
        if writer.tx.send(w).is_ok() {
            writer.sent += 1;
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The plugin

/// What building a job takes.
#[derive(bevy::ecs::system::SystemParam)]
struct Makers<'w> {
    game: ResMut<'w, GameData>,
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: ResMut<'w, Assets<StandardMaterial>>,
    images: ResMut<'w, Assets<Image>>,
    bindposes: ResMut<'w, Assets<SkinnedMeshInverseBindposes>>,
    level_materials: ResMut<'w, Assets<LevelMaterial>>,
    buffers: ResMut<'w, Assets<ShaderStorageBuffer>>,
    catalogue: Res<'w, super::testtools::Catalogue>,
}

/// The thumbnails: their state (the session's), the slots anew with each map, the readbacks'
/// observer, and the frame's work once the editor's screen has asked for this frame's pictures.
pub fn plugin(app: &mut App) {
    app.init_resource::<Thumbs>().init_resource::<Inbox>()
        .add_observer(read_back)
        .add_systems(OnEnter(AppState::Playing), start_map.after(setup).run_if(resource_exists::<super::testmap::TestMap>))
        .add_systems(Update, run.after(super::editor_screen::ScreenView).run_if(super::testtools::active));
}

/// A map starts: its slots, lights and readbacks went with the last map's entities (play.rs
/// `end_play`), and so did the jobs' models; the pictures, the held archive and the dump stay (the
/// dump's pictures still to come are asked for again).
fn start_map(mut thumbs: ResMut<Thumbs>) {
    thumbs.slots.clear();
    thumbs.lights.clear();
    thumbs.reads.clear();
}

/// A readback in (any entity's: `run` keeps those it asked for).
fn read_back(trigger: Trigger<ReadbackComplete>, mut inbox: ResMut<Inbox>) {
    inbox.0.push((trigger.target(), trigger.event().0.clone()));
}

/// The frame's work (see the module notes): the readbacks written, the icons asked for drawn, the
/// jobs done let go (their pictures kept, saved and dumped), the asks answered from the disk cache
/// or queued, the scenery archive they need loaded, new jobs started in the free slots, the pictures
/// past RESIDENT let go, and the dump moved on.
fn run(mut commands: Commands, mut thumbs: ResMut<Thumbs>, mut make: Makers, probe: Res<super::warmup::Probe>, mut inbox: ResMut<Inbox>) {
    let frame_began = Instant::now();
    let t = &mut *thumbs;
    t.clock += 1;
    let det = super::determinism::on();
    let log = std::env::var("BF_THUMB_LOG").is_ok();
    if t.disk.is_none() {
        let disk = disk_folder();
        if log {
            println!("thumbs: disk cache {}", disk.as_ref().map_or("off".to_string(), |d| d.display().to_string()));
        }
        t.disk = Some(disk);
    }
    // the readbacks in: written where they go
    for (e, bytes) in inbox.0.drain(..) {
        if let Some(r) = t.reads.remove(&e) {
            commands.entity(e).try_despawn();
            let rgba = unpad(&bytes, r.size, r.size);
            t.write(Write::Png { rgba, size: r.size, to: r.to });
        }
    }
    // the icons asked for, once their texels are in (`icons_ready`)
    if !t.icons_wanted.is_empty() && icons_ready(t, det, log) {
        for (icon, small) in std::mem::take(&mut t.icons_wanted) {
            let size = if small { SMALL_PX } else { THUMB_PX };
            let handle = make.images.add(picture_image(icon_texels(t, icon, small), size, RenderAssetUsages::RENDER_WORLD));
            t.icons.insert((icon, small), handle);
        }
    }
    // the cameras made last frame get their ambient (see `Slot`)
    for s in t.slots.iter_mut().filter(|s| !s.lit) {
        for cam in s.cameras {
            commands.entity(cam).try_insert(ambient());
        }
        s.lit = true;
    }
    // the jobs: done ones let go
    let settled = probe.settled();
    for k in 0..t.slots.len() {
        let Some(job) = t.slots[k].job.as_mut() else { continue };
        job.frames += 1;
        let done = if det { job.frames >= DET_FRAMES } else { (job.frames >= MIN_FRAMES && settled >= SETTLE) || job.frames >= MAX_FRAMES };
        if !done {
            continue;
        }
        let job = t.slots[k].job.take().expect("a job");
        for (c, cam) in t.slots[k].cameras.into_iter().enumerate() {
            commands.entity(cam).try_insert(camera(k, c == 1, if c == 1 { job.small.clone() } else { job.big.clone() }, false));
        }
        finish(t, &mut commands, &make.game.0, job, log, settled);
    }
    // the dump: its next items (an icon drawn, a picture in the disk cache copied, the rest rendered)
    dump_items(t, &make.game.0, det, log);
    // the asks, in order: the rows shown, the rows past them, the dump's still to render (again, if
    // they're only in memory)
    let forced: Vec<Thumb> = t.dump.as_ref().map_or(vec![], |d| d.order.iter().filter(|x| d.waiting.contains_key(*x)).cloned().collect());
    let asks: Vec<(Thumb, bool)> = std::mem::take(&mut t.wants).into_iter().chain(std::mem::take(&mut t.later)).map(|x| (x, false))
        .chain(forced.into_iter().map(|x| (x, true))).collect();
    let mut seen: HashSet<Thumb> = HashSet::new();
    let mut queue: Vec<Thumb> = vec![];
    let mut loads = 0;
    let busy: HashSet<Thumb> = t.slots.iter().filter_map(|s| s.job.as_ref().map(|j| j.thumb.clone())).collect();
    for (thumb, forced) in asks {
        if !thumb.rendered() || !seen.insert(thumb.clone()) || busy.contains(&thumb) || t.failed.contains(&thumb) {
            continue;
        }
        if !forced && t.pics.contains_key(&thumb) {
            continue;
        }
        // (the disk cache: a picture there is loaded, a few a frame)
        let file = if forced || t.missing.contains(&thumb) { None } else { disk_file(t, &make.game.0, &thumb) };
        if let Some(f) = file {
            if loads >= DISK_LOADS {
                continue;
            }
            loads += 1;
            match load_picture(&f) {
                Some((big, small)) => {
                    let pic = Pic { big: make.images.add(big), small: make.images.add(small), used: t.clock };
                    t.pics.insert(thumb.clone(), pic);
                    if log {
                        println!("thumbs: {} from the cache", f.display());
                    }
                    continue;
                }
                None => {
                    t.missing.insert(thumb.clone());
                }
            }
        }
        queue.push(thumb);
    }
    // the scenery archive: one read at a time, held till its pieces are done
    let wants_scenery = queue.iter().any(|q| matches!(q, Thumb::Scenery { .. }));
    t.idle_archive = if wants_scenery { 0 } else { t.idle_archive + 1 };
    if t.idle_archive > HOLD_FRAMES && t.held.is_some() {
        if log {
            println!("thumbs: let go of {}'s scenery", t.held.as_ref().map_or("", |h| h.name.as_str()));
        }
        t.held = None;
    }
    let got = t.loading.as_ref().and_then(|(a, rx)| rx.lock().ok().and_then(|r| match r.try_recv() {
        Ok(x) => Some((a.clone(), x)),
        Err(mpsc::TryRecvError::Empty) => None,
        Err(mpsc::TryRecvError::Disconnected) => Some((a.clone(), Err("the loading thread stopped".into()))),
    }));
    if let Some((archive, load)) = got {
        t.loading = None;
        took_archive(t, archive, load, log);
    }
    // the jobs to start: in the asks' order, a piece of the held archive or anything but scenery; with
    // none such and a piece of another archive asked for, that archive is read
    let began = Instant::now();
    let mut started = 0;
    for thumb in &queue {
        let free = (0..SLOTS).find(|&k| t.slots.get(k).is_none_or(|s| s.job.is_none()));
        let Some(k) = free else { break };
        let over = if det { started >= DET_STARTS } else { started > 0 && began.elapsed().as_secs_f32() > BUILD_BUDGET };
        if over {
            break;
        }
        if let Thumb::Scenery { archive, .. } = thumb {
            if t.held.as_ref().is_none_or(|h| h.name != *archive) {
                continue;
            }
        }
        start(t, &mut commands, &mut make, k, thumb.clone(), log);
        started += 1;
    }
    let first_other = queue.iter().find_map(|q| match q {
        Thumb::Scenery { archive, .. } if t.held.as_ref().is_none_or(|h| h.name != *archive) && !t.bad_archives.contains(archive) => Some(archive.clone()),
        _ => None,
    });
    let held_wanted = queue.iter().any(|q| matches!(q, Thumb::Scenery { archive, .. } if t.held.as_ref().is_some_and(|h| h.name == *archive)));
    if let (Some(archive), None, false) = (first_other, t.loading.as_ref(), held_wanted) {
        let base = make.game.0.scenery_base();
        let read = move |name: &str| {
            let mut g = base;
            g.load_scenery(&data_dir(), name).map(|_| g)
        };
        if log {
            println!("thumbs: reading {archive}'s scenery");
        }
        if det {
            // (a repeating run reads it at once: the frame it's in doesn't depend on a thread)
            let load = read(&archive);
            took_archive(t, archive, load, log);
        } else {
            let (tx, rx) = mpsc::channel();
            let name = archive.clone();
            std::thread::spawn(move || {
                let _ = tx.send(read(&name));
            });
            t.loading = Some((archive, Mutex::new(rx)));
        }
    }
    // the pictures past RESIDENT, the least recently asked for first (not this frame's)
    if t.pics.len() > RESIDENT {
        let mut by_use: Vec<(u64, Thumb)> = t.pics.iter().filter(|(_, p)| p.used < t.clock).map(|(k, p)| (p.used, k.clone())).collect();
        by_use.sort_by_key(|x| x.0);
        let over = t.pics.len() - RESIDENT;
        for (_, k) in by_use.into_iter().take(over) {
            t.pics.remove(&k);
        }
    }
    finish_dump(t);
    // (the frame's work: the longest kept, a long one logged)
    let ms = frame_began.elapsed().as_secs_f32() * 1000.0;
    t.worst_ms = t.worst_ms.max(ms);
    if log && ms > 8.0 {
        println!("thumbs: a frame's work took {ms:.1} ms ({started} started)");
    }
}

/// The scenery archive read (or not): held in place of the last.
fn took_archive(t: &mut Thumbs, archive: String, load: Result<Game, String>, log: bool) {
    match load {
        Ok(game) => {
            if log {
                println!("thumbs: holding {archive}'s scenery");
            }
            t.held = Some(Held { name: archive, game, cache: HashMap::new() });
        }
        Err(e) => {
            println!("thumbs: couldn't read {archive}'s scenery: {e}");
            t.bad_archives.insert(archive.clone());
            // (its pieces get the missing icon)
            let lost: Vec<Thumb> = t.dump.as_ref().map_or(vec![], |d| d.waiting.keys().filter(|k| matches!(k, Thumb::Scenery { archive: a, .. } if *a == archive))
                .cloned().collect());
            for k in lost {
                fail(t, k);
            }
        }
    }
}

/// A picture that can't be made: not tried again this session (`picture` gives the missing icon in
/// its place); a dump waiting for it gets the icon.
fn fail(t: &mut Thumbs, thumb: Thumb) {
    if let Some(d) = t.dump.as_mut() {
        if let Some(to) = d.waiting.remove(&thumb) {
            d.counts[3] += 1;
            let rgba = icon_texels(t, Icon::Missing, false);
            t.write(Write::Png { rgba, size: THUMB_PX, to });
        }
    }
    t.failed.insert(thumb);
}

/// A job done: its model gone, its pictures kept, and its big picture read back to be written to the
/// disk cache and to a dump waiting for it.
fn finish(t: &mut Thumbs, commands: &mut Commands, game: &Game, job: Job, log: bool, settled: u32) {
    commands.entity(job.root).try_despawn();
    let mut to: Vec<PathBuf> = disk_file(t, game, &job.thumb).into_iter().collect();
    if let Some(d) = t.dump.as_mut() {
        if let Some(files) = d.waiting.remove(&job.thumb) {
            d.counts[0] += 1;
            to.extend(files);
        }
    }
    if !to.is_empty() {
        let e = commands.spawn((Readback::texture(job.big.clone()), Name::new("thumbnail readback"))).id();
        t.reads.insert(e, Read { size: THUMB_PX, to });
    }
    if log {
        println!("thumbs: rendered {} in {} frames, {:.0} ms (built in {:.1} ms; the render world settled {settled} frames)", job.thumb, job.frames,
                 job.started.elapsed().as_secs_f32() * 1000.0, job.build_ms);
    }
    t.missing.remove(&job.thumb);
    t.pics.insert(job.thumb, Pic { big: job.big, small: job.small, used: t.clock });
}

/// The dump's next items, as many as are waiting for nothing: an icon drawn, a picture in the disk
/// cache copied, a picture that couldn't be made the missing icon; any other waits to be rendered. An
/// icon waits for the icons' texels (`icons_ready`), and the items after it with it.
fn dump_items(t: &mut Thumbs, game: &Game, det: bool, log: bool) {
    let Some(mut d) = t.dump.take() else { return };
    let icons = icons_ready(t, det, log);
    let mut n = 0;
    while d.next < d.items.len() && n < 256 {
        let (name, thumb) = d.items[d.next].clone();
        let icon = match &thumb {
            Thumb::Icon(i) => Some(*i),
            x if t.failed.contains(x) => Some(Icon::Missing),
            _ => None,
        };
        if icon.is_some() && !icons {
            break;
        }
        d.next += 1;
        n += 1;
        let file = d.dir.join(format!("{name}.png"));
        match (&thumb, icon) {
            (Thumb::None, _) => {}
            (_, Some(i)) => {
                // (an icon's row, or a model that couldn't be made: the missing icon)
                d.counts[if matches!(thumb, Thumb::Icon(_)) { 2 } else { 3 }] += 1;
                let rgba = icon_texels(t, i, false);
                t.write(Write::Png { rgba, size: THUMB_PX, to: vec![file] });
            }
            (x, None) => match disk_file(t, game, x).filter(|f| f.exists()) {
                Some(from) => {
                    d.counts[1] += 1;
                    t.write(Write::Copy { from, to: file });
                }
                None => {
                    let files = d.waiting.entry(thumb.clone()).or_default();
                    if files.is_empty() {
                        d.order.push(thumb.clone());
                    }
                    files.push(file);
                }
            },
        }
    }
    t.dump = Some(d);
}

/// The dump, once every item is written: how long it took, how each came, and the disk cache's size.
fn finish_dump(t: &mut Thumbs) {
    let (sent, done) = t.writer.as_ref().map_or((0, 0), |w| (w.sent, w.done.load(Ordering::Relaxed)));
    let Some(d) = t.dump.as_mut() else { return };
    if d.next < d.items.len() || !d.waiting.is_empty() {
        return;
    }
    // (done once every readback is in, so its picture's write is sent, and the writer has done every
    // write sent by then: counted before the last readbacks came in, the summary missed their files)
    if !t.reads.is_empty() {
        return;
    }
    let end = *d.sent_at_end.get_or_insert(sent);
    if done < end {
        return;
    }
    let d = t.dump.take().expect("a dump");
    let secs = d.started.elapsed().as_secs_f32();
    let [rendered, cached, icons, failed] = d.counts;
    let cache = match t.disk.clone().flatten() {
        Some(dir) => {
            let (files, bytes) = folder_size(&dir);
            format!("; the disk cache {} has {files} pictures, {:.1} MB", dir.display(), bytes as f64 / 1048576.0)
        }
        None => "; no disk cache".to_string(),
    };
    println!("thumbs: {} pictures of {} in {} after {secs:.1} s: {rendered} rendered, {cached} from the disk cache, {icons} icons, \
              {failed} missing{cache}; a frame's work {:.1} ms at most", d.items.len(), d.what, d.dir.display(), t.worst_ms);
}

/// Starts a job in slot `k` (made with its cameras if it's new, and the lights with the first): its
/// model built (`build`) under a root at the slot's stage on the slot's layer, its cameras framed on it
/// and drawing into two new images. A model that can't be made gets the missing icon.
fn start(t: &mut Thumbs, commands: &mut Commands, make: &mut Makers, k: usize, thumb: Thumb, log: bool) {
    let began = Instant::now();
    let lamps = t.lamps.get_or_insert_with(|| bf_viewer::level_scene::lamps_of(None, &mut make.buffers)).clone();
    let built = build(&thumb, make, t.held.as_mut(), &lamps);
    let built = match built {
        Ok(b) if !b.points.is_empty() => b,
        Ok(_) => {
            println!("thumbs: {thumb} has nothing to draw");
            fail(t, thumb);
            return;
        }
        Err(e) => {
            println!("thumbs: no picture of {thumb}: {e}");
            fail(t, thumb);
            return;
        }
    };
    if t.lights.is_empty() {
        let layers = RenderLayers::from_layers(&(FIRST_LAYER..FIRST_LAYER + SLOTS).collect::<Vec<_>>());
        for (name, (from, [r, g, b]), strength) in [("thumbnail key light", KEY, 1.0), ("thumbnail fill light", FILL, 1.0)] {
            let light = DirectionalLight { illuminance: std::f32::consts::PI * strength, color: Color::linear_rgb(r, g, b), shadows_enabled: false, ..default() };
            t.lights.push(commands.spawn((light, Transform::from_translation(from).looking_at(Vec3::ZERO, Vec3::Y), layers.clone(), Name::new(name))).id());
        }
    }
    let big = target(&mut make.images, THUMB_PX);
    let small = target(&mut make.images, SMALL_PX);
    let stage = STAGE + Vec3::X * STAGE_STEP * k as f32;
    let layer = RenderLayers::layer(FIRST_LAYER + k);
    let root = commands.spawn((Transform::from_translation(stage), Visibility::Visible, Name::new("thumbnail model"))).id();
    for (mesh, mat, at) in built.parts {
        let mut e = commands.spawn((Mesh3d(mesh), at, NotShadowCaster, layer.clone(), ChildOf(root)));
        match mat {
            Mat::Plain(m) => e.insert(MeshMaterial3d(m)),
            Mat::Level(m) => e.insert(MeshMaterial3d(m)),
        };
    }
    let (view, near) = frame(&built.points);
    let place = Transform::from_translation(stage + view.translation).with_rotation(view.rotation);
    let projection = Projection::Perspective(PerspectiveProjection { fov: FOV, near, far: 100_000.0, aspect_ratio: 1.0 });
    if t.slots.len() <= k {
        let cameras = [false, true].map(|small_one| {
            let image = if small_one { small.clone() } else { big.clone() };
            let (tonemapping, exposure, _) = bf_viewer::level_scene::console_look();
            // (its AmbientLight comes next frame: `Slot`)
            commands.spawn((ThumbCamera, bf_viewer::scene::OffscreenView, Camera3d::default(), camera(k, small_one, image, true), projection.clone(), place,
                            tonemapping, exposure, Msaa::Sample4, NoIndirectDrawing, layer.clone(),
                            Name::new(format!("thumbnail camera {k}{}", if small_one { " (small)" } else { "" })))).id()
        });
        t.slots.push(Slot { cameras, job: None, lit: false });
    } else {
        for (c, cam) in t.slots[k].cameras.into_iter().enumerate() {
            let image = if c == 1 { small.clone() } else { big.clone() };
            commands.entity(cam).try_insert((camera(k, c == 1, image, true), projection.clone(), place));
        }
    }
    let build_ms = began.elapsed().as_secs_f32() * 1000.0;
    if log {
        let model = if built.model_ms > 0.0 { format!(" (its pose {:.1} ms)", built.model_ms) } else { String::new() };
        println!("thumbs: building {thumb} in slot {k}: {build_ms:.1} ms{model}, {} meshes, {} points", built.meshes, built.points.len());
    }
    t.slots[k].job = Some(Job { thumb, big, small, root, frames: 0, started: began, build_ms });
}

/// A slot's camera's own ambient light, AMBIENT, in place of the map's (`Slot`: put on a frame after
/// the camera is made).
fn ambient() -> AmbientLight {
    let [r, g, b] = AMBIENT;
    AmbientLight { color: Color::linear_rgb(r, g, b), brightness: 1.0, ..default() }
}

/// Slot `k`'s camera (its small one, `small`): drawing into `image` before every other camera
/// (order -100 and down), cleared to BACKGROUND; `active` while it has a job.
fn camera(k: usize, small: bool, image: Handle<Image>, active: bool) -> Camera {
    Camera { target: RenderTarget::Image(image.into()), order: -100 - (2 * k + small as usize) as isize, is_active: active,
             clear_color: ClearColorConfig::Custom(Color::srgb_u8(BACKGROUND[0], BACKGROUND[1], BACKGROUND[2])), ..default() }
}

/// A job's image: `size` px square, the background until it's drawn in, to be drawn in, shown and
/// read back (RENDER_WORLD: its texels live on the GPU only).
fn target(images: &mut Assets<Image>, size: u32) -> Handle<Image> {
    let [r, g, b] = BACKGROUND;
    let mut img = Image::new_fill(Extent3d { width: size, height: size, depth_or_array_layers: 1 }, TextureDimension::D2, &[r, g, b, 255],
                                  TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD);
    img.texture_descriptor.usage = TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST | TextureUsages::COPY_SRC | TextureUsages::RENDER_ATTACHMENT;
    images.add(img)
}

// ---------------------------------------------------------------------------------------------
// The models

/// A part's material: a model's (StandardMaterial) or a level's (`LevelMaterial`).
enum Mat {
    Plain(Handle<StandardMaterial>),
    Level(Handle<LevelMaterial>),
}

/// A model built for a picture: its parts (mesh, material, place under the root), how many, and its
/// vertices (in the root's frame) to frame it by.
struct Built {
    parts: Vec<(Handle<Mesh>, Mat, Transform)>,
    meshes: usize,
    points: Vec<Vec3>,
    /// how long a character's standing pose took (ms) before its meshes and materials were made (for
    /// the log; 0 for the rest)
    model_ms: f32,
}

/// Builds `thumb`'s model (see the module notes): a piece from the held archive (`held`, which must be
/// its archive's), drawn with no lamps (`lamps`); an object from the object tool's list; a character
/// standing.
fn build(thumb: &Thumb, make: &mut Makers, held: Option<&mut Held>, lamps: &Lamps) -> Result<Built, String> {
    let began = Instant::now();
    let mut model_ms = 0.0;
    let mut parts = vec![];
    let mut points = vec![];
    match thumb {
        Thumb::Scenery { archive, archetype } => {
            let held = held.filter(|h| h.name == *archive).ok_or_else(|| format!("{archive} isn't held"))?;
            let made = bf_viewer::level_scene::object_parts(&mut held.game, *archetype, &mut make.meshes, &mut make.level_materials, &mut make.images, lamps,
                                                            &mut held.cache);
            for p in made {
                if let Some(VertexAttributeValues::Float32x3(v)) = make.meshes.get(&p.mesh).and_then(|m| m.attribute(Mesh::ATTRIBUTE_POSITION)) {
                    points.extend(v.iter().map(|q| p.at.transform_point(Vec3::from(*q))));
                }
                parts.push((p.mesh, Mat::Level(p.material), p.at));
            }
        }
        Thumb::Object { group, key } => {
            let (model, rest) = super::testtools::object_model(&make.catalogue, group, *key).ok_or("not in the object list")?;
            // (a weapon side on: it lies on its side in the world, and is modelled pointing at -Z,
            // straight at the camera)
            let turn = if *group == "weapons" { Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2) } else { rest };
            let mut assets = ModelAssets { meshes: &mut make.meshes, materials: &mut make.materials, images: &mut make.images, bindposes: &mut make.bindposes };
            for part in &model.parts {
                let at = Transform::from_rotation(turn) * Transform::from_translation(part.offset).with_rotation(part.rotation);
                for g in &part.geosets {
                    points.extend(g.positions.iter().map(|v| at.transform_point(Vec3::from(*v))));
                }
                for (mesh, mat) in bf_viewer::scene::static_meshes(&mut make.game.0, &part.geosets, &mut assets, true) {
                    parts.push((mesh, Mat::Plain(mat), at));
                }
            }
        }
        Thumb::Character(kind) => {
            let s = super::npc_ghost::standing(&make.game.0, *kind)?;
            model_ms = began.elapsed().as_secs_f32() * 1000.0;
            let mut assets = ModelAssets { meshes: &mut make.meshes, materials: &mut make.materials, images: &mut make.images, bindposes: &mut make.bindposes };
            for g in &s.geosets {
                points.extend(g.positions.iter().map(|v| Vec3::from(*v)));
            }
            for (mesh, mat) in bf_viewer::scene::static_meshes(&mut make.game.0, &s.geosets, &mut assets, true) {
                parts.push((mesh, Mat::Plain(mat), Transform::IDENTITY));
            }
            if let Some((gun, hand)) = &s.gun {
                for part in &gun.parts {
                    let at = Transform::from_matrix(*hand * Mat4::from_rotation_translation(part.rotation, part.offset));
                    for g in &part.geosets {
                        points.extend(g.positions.iter().map(|v| at.transform_point(Vec3::from(*v))));
                    }
                    for (mesh, mat) in bf_viewer::scene::static_meshes(&mut make.game.0, &part.geosets, &mut assets, true) {
                        parts.push((mesh, Mat::Plain(mat), at));
                    }
                }
            }
        }
        Thumb::None | Thumb::Icon(_) => return Err("not a model".into()),
    }
    let meshes = parts.len();
    Ok(Built { parts, meshes, points, model_ms })
}

/// The camera's place and turn (in the model's frame) and its near plane that fit `points` in a square
/// picture seen along VIEW: centred on the points' box as the view sees it, and backed off until every
/// point is inside the picture less FILL_MARGIN round it (for each point, the distance at which it
/// reaches the edge: its depth toward the camera and its offset across over the half-angle's tangent).
fn frame(points: &[Vec3]) -> (Transform, f32) {
    let back = VIEW.normalize();
    let look = Transform::from_translation(back).looking_at(Vec3::ZERO, Vec3::Y);
    let (right, up) = (*look.right(), *look.up());
    // (a large model's vertices sampled: a few thousand fix the frame as well as all of them)
    let step = (points.len() / 20_000).max(1);
    let sample = || points.iter().step_by(step);
    let (lo, hi) = sample().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| {
        let q = Vec3::new(p.dot(right), p.dot(up), p.dot(back));
        (lo.min(q), hi.max(q))
    });
    let mid = (lo + hi) * 0.5;
    let centre = right * mid.x + up * mid.y + back * mid.z;
    let tan = (FOV * 0.5).tan() * (1.0 - FILL_MARGIN);
    let mut distance = sample().map(|p| {
        let q = *p - centre;
        q.dot(back) + q.dot(right).abs().max(q.dot(up).abs()) / tan
    }).fold(0.0f32, f32::max);
    let size = (hi - lo).max_element().max(0.01);
    distance = distance.max(size * 0.5);
    let near = ((distance - (hi.z - mid.z)) * 0.5).clamp(0.005, 1.0);
    (Transform::from_translation(centre + back * distance).looking_at(centre, Vec3::Y), near)
}

// ---------------------------------------------------------------------------------------------
// The disk cache

/// The disk cache's folder for this run (see the module notes): BF_THUMB_DIR's (none: off), else none
/// in a test run, else the user's cache folder's; under it the folder of this VERSION and these data
/// files (`data_stamp`).
fn disk_folder() -> Option<PathBuf> {
    let root = match std::env::var("BF_THUMB_DIR") {
        Ok(v) if v.trim().is_empty() || v.trim().eq_ignore_ascii_case("none") => None,
        Ok(v) => Some(PathBuf::from(v.trim())),
        Err(_) if test_run() => None,
        Err(_) => user_cache().map(|p| p.join("thumbs")),
    }?;
    Some(root.join(format!("v{VERSION}-{:08x}", data_stamp(&data_dir()))))
}

/// Whether this is a test run, whose disk cache is off unless BF_THUMB_DIR names one: the settings'
/// markers (play_settings.rs `test_run`: BF_CAPTURE, BF_BACKGROUND, the BF_TEST_ hooks ...) or a
/// BF_EDITOR_ hook.
fn test_run() -> bool {
    super::settings::test_run(&super::settings::Env::current()).is_some() || std::env::vars_os().any(|(k, _)| k.to_string_lossy().to_ascii_uppercase().starts_with("BF_EDITOR_"))
}

/// The user's folder for a program's cache, the demo's in it: %LOCALAPPDATA% on Windows,
/// $XDG_CACHE_HOME or ~/.cache elsewhere (as play_settings.rs `user_folder` finds the settings').
fn user_cache() -> Option<PathBuf> {
    let base = if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from).filter(|p| p.is_absolute())
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
    };
    base.filter(|p| p.is_absolute()).map(|p| p.join(super::settings::FOLDER))
}

/// The data files' stamp: an FNV-1a hash of every archive's name, size and modified time (s) in the
/// data folder, in name order, so new data starts a new cache.
fn data_stamp(dir: &Path) -> u32 {
    let mut files: Vec<(String, u64, u64)> = std::fs::read_dir(dir).map(|r| r.flatten().filter_map(|e| {
        let name = e.file_name().to_string_lossy().into_owned();
        let meta = e.metadata().ok()?;
        let time = meta.modified().ok()?.duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        name.ends_with(".tgz").then_some((name, meta.len(), time))
    }).collect()).unwrap_or_default();
    files.sort();
    fnv(files.iter().map(|(n, s, t)| format!("{n}:{s}:{t};")).collect::<String>().as_bytes())
}

/// FNV-1a, 32 bits.
fn fnv(bytes: &[u8]) -> u32 {
    bytes.iter().fold(0x811c_9dc5u32, |h, &b| (h ^ b as u32).wrapping_mul(0x0100_0193))
}

/// A picture's file in the disk cache (None: no cache), by the data's file and the piece: a scenery
/// piece by its archive and archetype, an object by its group and key, a character type by the archive
/// that defines it (`squad` for a squad member's name with no type) and its key; the key in 8 hex
/// digits (`scenery/sdm_e40/0513f18c.png`).
fn disk_file(t: &Thumbs, game: &Game, thumb: &Thumb) -> Option<PathBuf> {
    let dir = t.disk.clone().flatten()?;
    let (kind, folder, key) = match thumb {
        Thumb::Scenery { archive, archetype } => ("scenery", slug(archive), *archetype),
        Thumb::Object { group, key } => ("objects", slug(group), *key),
        Thumb::Character(k) => ("characters", game.character_type(*k).map_or("squad".to_string(), |c| slug(&c.archive)), *k),
        Thumb::None | Thumb::Icon(_) => return None,
    };
    Some(dir.join(kind).join(folder).join(format!("{key:08x}.png")))
}

/// A name as a file name: letters, digits, `-` and `_`, the rest `_` (a dump's files too,
/// play_editor_screen.rs).
pub(super) fn slug(s: &str) -> String {
    s.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).collect()
}

/// A picture from the disk cache: its THUMB_PX PNG (another size, or what isn't a PNG, is no picture)
/// and its SMALL_PX one made from it (`shrink`).
fn load_picture(file: &Path) -> Option<(Image, Image)> {
    let bytes = std::fs::read(file).ok()?;
    let big = Image::from_buffer(&bytes, ImageType::Extension("png"), CompressedImageFormats::NONE, true, ImageSampler::Default,
                                 RenderAssetUsages::RENDER_WORLD).ok()?;
    let ok = big.width() == THUMB_PX && big.height() == THUMB_PX && big.texture_descriptor.format == TextureFormat::Rgba8UnormSrgb;
    let small = shrink(big.data.as_ref().filter(|_| ok)?, THUMB_PX, SMALL_PX);
    Some((big, picture_image(small, SMALL_PX, RenderAssetUsages::RENDER_WORLD)))
}

/// An sRGB RGBA picture `size` px square as an image.
fn picture_image(rgba: Vec<u8>, size: u32, usage: RenderAssetUsages) -> Image {
    Image::new(Extent3d { width: size, height: size, depth_or_array_layers: 1 }, TextureDimension::D2, rgba, TextureFormat::Rgba8UnormSrgb, usage)
}

/// An sRGB RGBA picture `from` px square made `to` px square: each texel the average of what it covers
/// (in linear light).
fn shrink(rgba: &[u8], from: u32, to: u32) -> Vec<u8> {
    let lin = |c: u8| (c as f32 / 255.0).powf(2.2);
    let table: Vec<f32> = (0..=255u8).map(lin).collect();
    let k = from as f32 / to as f32;
    let mut out = Vec::with_capacity((to * to * 4) as usize);
    for oy in 0..to {
        for ox in 0..to {
            let (x0, x1, y0, y1) = (ox as f32 * k, (ox + 1) as f32 * k, oy as f32 * k, (oy + 1) as f32 * k);
            let mut sum = [0.0f32; 4];
            let mut weight = 0.0;
            for y in y0.floor() as u32..(y1.ceil() as u32).min(from) {
                let wy = (y1.min(y as f32 + 1.0) - y0.max(y as f32)).max(0.0);
                for x in x0.floor() as u32..(x1.ceil() as u32).min(from) {
                    let w = wy * (x1.min(x as f32 + 1.0) - x0.max(x as f32)).max(0.0);
                    let i = ((y * from + x) * 4) as usize;
                    for c in 0..3 {
                        sum[c] += table[rgba[i + c] as usize] * w;
                    }
                    sum[3] += rgba[i + 3] as f32 * w;
                    weight += w;
                }
            }
            let w = weight.max(1e-6);
            for c in sum.iter().take(3) {
                out.push(((c / w).powf(1.0 / 2.2) * 255.0).round().clamp(0.0, 255.0) as u8);
            }
            out.push((sum[3] / w).round().clamp(0.0, 255.0) as u8);
        }
    }
    out
}

/// A readback's texels without the padding at each row's end (a row of a texture copied to a buffer
/// is padded to a multiple of 256 bytes, bevy_render gpu_readback.rs `layout_data`), `width` x
/// `height` RGBA.
fn unpad(bytes: &[u8], width: u32, height: u32) -> Vec<u8> {
    let row = width as usize * 4;
    let padded = row.div_ceil(256) * 256;
    (0..height as usize).flat_map(|y| bytes.get(y * padded..y * padded + row).unwrap_or(&[])).copied().collect()
}

/// Does a `Write` (the writer thread's): a picture's texels as a PNG (fully opaque: a material's alpha
/// in the picture isn't coverage) to each of its files, each written whole under another name first and
/// then renamed, so a run stopped meanwhile leaves no half file; or a file copied.
fn write_now(w: Write) {
    match w {
        Write::Png { mut rgba, size, to } => {
            for p in rgba.chunks_exact_mut(4) {
                p[3] = 255;
            }
            let Ok(img) = picture_image(rgba, size, RenderAssetUsages::MAIN_WORLD).try_into_dynamic() else { return };
            for file in to {
                if let Some(dir) = file.parent() {
                    let _ = std::fs::create_dir_all(dir);
                }
                let part = file.with_extension("part.png");
                match img.save(&part).map_err(|e| e.to_string()).and_then(|_| std::fs::rename(&part, &file).map_err(|e| e.to_string())) {
                    Ok(()) => {}
                    Err(e) => println!("thumbs: couldn't write {}: {e}", file.display()),
                }
            }
        }
        Write::Copy { from, to } => {
            if let Some(dir) = to.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            if let Err(e) = std::fs::copy(&from, &to) {
                println!("thumbs: couldn't copy {} to {}: {e}", from.display(), to.display());
            }
        }
    }
}

/// How many files a folder holds, all its folders down, and their bytes.
fn folder_size(dir: &Path) -> (usize, u64) {
    let Ok(entries) = std::fs::read_dir(dir) else { return (0, 0) };
    entries.flatten().fold((0, 0), |(n, b), e| match e.metadata() {
        Ok(m) if m.is_dir() => {
            let (n2, b2) = folder_size(&e.path());
            (n + n2, b + b2)
        }
        Ok(m) => (n + 1, b + m.len()),
        Err(_) => (n, b),
    })
}

// ---------------------------------------------------------------------------------------------
// The icons

/// Signed distances in the icon's square (0 to 1 across and down; less than 0 inside): a circle,
/// a segment's (a capsule less its radius), a box's (centre, half size), a polygon's.
fn circle(p: Vec2, c: Vec2, r: f32) -> f32 {
    p.distance(c) - r
}

fn segment(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let (pa, ba) = (p - a, b - a);
    let h = (pa.dot(ba) / ba.dot(ba).max(1e-9)).clamp(0.0, 1.0);
    (pa - ba * h).length()
}

fn boxed(p: Vec2, c: Vec2, half: Vec2) -> f32 {
    let d = (p - c).abs() - half;
    d.max(Vec2::ZERO).length() + d.x.max(d.y).min(0.0)
}

fn polygon(p: Vec2, v: &[Vec2]) -> f32 {
    let mut d = (p - v[0]).length_squared();
    let mut s = 1.0;
    let mut j = v.len() - 1;
    for i in 0..v.len() {
        let (e, w) = (v[j] - v[i], p - v[i]);
        let b = w - e * (w.dot(e) / e.dot(e).max(1e-9)).clamp(0.0, 1.0);
        d = d.min(b.length_squared());
        let c = [p.y >= v[i].y, p.y < v[j].y, e.x * w.y > e.y * w.x];
        if c.iter().all(|&x| x) || c.iter().all(|&x| !x) {
            s = -s;
        }
        j = i;
    }
    s * d.sqrt()
}

/// A star of `points` points round `c` (outer radius `r`, inner `inner`), the first pointing up.
fn star(p: Vec2, c: Vec2, points: usize, r: f32, inner: f32) -> f32 {
    let v: Vec<Vec2> = (0..points * 2).map(|i| {
        let a = std::f32::consts::PI * i as f32 / points as f32;
        c + Vec2::new(a.sin(), -a.cos()) * if i % 2 == 0 { r } else { inner }
    }).collect();
    polygon(p, &v)
}

/// A figure (a head and a body) standing at `x`, its head's centre at `y`, `k` its size.
fn figure(p: Vec2, x: f32, y: f32, k: f32) -> f32 {
    circle(p, Vec2::new(x, y), 0.07 * k).min(segment(p, Vec2::new(x, y + 0.15 * k), Vec2::new(x, y + 0.27 * k)) - 0.08 * k)
}

/// An icon's shapes: each a distance function and its ink, drawn in order.
type Shapes = Vec<(Box<dyn Fn(Vec2) -> f32>, [u8; 3])>;

/// The shapes of `icon` (see `Icon`).
fn shapes(icon: Icon) -> Shapes {
    let v = Vec2::new;
    let mut out: Shapes = vec![];
    match icon {
        Icon::Effect => {
            out.push((Box::new(move |p| star(p, v(0.45, 0.53), 4, 0.31, 0.065)), INK));
            out.push((Box::new(move |p| star(p, v(0.73, 0.28), 4, 0.12, 0.03)), INK_BRIGHT));
            out.push((Box::new(move |p| star(p, v(0.74, 0.74), 4, 0.08, 0.022)), INK_DARK));
            out.push((Box::new(move |p| star(p, v(0.2, 0.25), 4, 0.06, 0.018)), INK_DARK));
        }
        Icon::Aura => {
            out.push((Box::new(move |p| (circle(p, v(0.5, 0.52), 0.3)).abs() - 0.025), INK_DARK));
            out.push((Box::new(move |p| (circle(p, v(0.5, 0.52), 0.37)).abs() - 0.012), INK_DARK));
            out.push((Box::new(move |p| figure(p, 0.5, 0.36, 1.2)), INK));
        }
        Icon::Sky => {
            out.push((Box::new(move |p| circle(p, v(0.64, 0.36), 0.12)), INK_BRIGHT));
            for i in 0..8 {
                let a = std::f32::consts::TAU * i as f32 / 8.0;
                let d = v(a.cos(), a.sin());
                out.push((Box::new(move |p| segment(p, v(0.64, 0.36) + d * 0.17, v(0.64, 0.36) + d * 0.24) - 0.016), INK_BRIGHT));
            }
            out.push((Box::new(move |p| {
                let cloud = circle(p, v(0.33, 0.62), 0.1).min(circle(p, v(0.46, 0.56), 0.13)).min(circle(p, v(0.6, 0.63), 0.09));
                cloud.min(boxed(p, v(0.46, 0.67), v(0.19, 0.05)))
            }), INK));
        }
        Icon::Music => {
            out.push((Box::new(move |p| circle((p - v(0.36, 0.7)) * v(1.0, 1.3) + v(0.36, 0.7), v(0.36, 0.7), 0.08)), INK));
            out.push((Box::new(move |p| circle((p - v(0.66, 0.63)) * v(1.0, 1.3) + v(0.66, 0.63), v(0.66, 0.63), 0.08)), INK));
            out.push((Box::new(move |p| (segment(p, v(0.43, 0.7), v(0.43, 0.3)) - 0.018).min(segment(p, v(0.73, 0.63), v(0.73, 0.23)) - 0.018)), INK));
            out.push((Box::new(move |p| segment(p, v(0.43, 0.32), v(0.73, 0.25)) - 0.04), INK));
        }
        Icon::Ambience => {
            for i in 0..3 {
                let y0 = 0.34 + 0.16 * i as f32;
                let ink = if i == 1 { INK } else { INK_DARK };
                out.push((Box::new(move |p| {
                    let wave = (p.y - (y0 + 0.05 * (std::f32::consts::TAU * (p.x * 2.2 + i as f32 * 0.3)).sin())).abs() * 0.8 - 0.02;
                    wave.max(boxed(p, v(0.5, y0), v(0.3, 0.2)))
                }), ink));
            }
        }
        Icon::Level => {
            // a map folded in four, the panels in two shades, and a pin
            let xs = [0.16, 0.33, 0.5, 0.67, 0.84];
            for k in 0..4 {
                let (top, bottom) = if k % 2 == 0 { (0.3, 0.74) } else { (0.26, 0.7) };
                let (top2, bottom2) = if k % 2 == 0 { (0.26, 0.7) } else { (0.3, 0.74) };
                let poly = [v(xs[k], top), v(xs[k + 1], top2), v(xs[k + 1], bottom2), v(xs[k], bottom)];
                out.push((Box::new(move |p| polygon(p, &poly)), if k % 2 == 0 { INK } else { INK_DARK }));
            }
            out.push((Box::new(move |p| circle(p, v(0.56, 0.38), 0.075).min(polygon(p, &[v(0.495, 0.41), v(0.625, 0.41), v(0.56, 0.56)]))), INK_BRIGHT));
            out.push((Box::new(move |p| circle(p, v(0.56, 0.38), 0.03)), BACKGROUND));
        }
        Icon::Off => {
            out.push((Box::new(move |p| circle(p, v(0.5, 0.5), 0.26).abs() - 0.035), INK_DARK));
            out.push((Box::new(move |p| segment(p, v(0.32, 0.68), v(0.68, 0.32)) - 0.035), INK_DARK));
        }
        Icon::Picture => {
            out.push((Box::new(move |p| boxed(p, v(0.5, 0.5), v(0.31, 0.24)).abs() - 0.025), INK));
            out.push((Box::new(move |p| polygon(p, &[v(0.26, 0.68), v(0.43, 0.42), v(0.58, 0.68)]).min(polygon(p, &[v(0.48, 0.68), v(0.62, 0.5), v(0.75, 0.68)]))),
                      INK_DARK));
            out.push((Box::new(move |p| circle(p, v(0.66, 0.37), 0.055)), INK_BRIGHT));
        }
        Icon::Squad => {
            for (k, x) in [0.22, 0.41, 0.59, 0.78].into_iter().enumerate() {
                out.push((Box::new(move |p| figure(p, x, 0.38, 1.0)), if k % 2 == 0 { INK } else { INK_DARK }));
            }
        }
        Icon::Missing => {
            out.push((Box::new(move |p| boxed(p, v(0.5, 0.5), v(0.22, 0.22)).abs() - 0.015), INK_DARK));
            out.push((Box::new(move |p| (segment(p, v(0.38, 0.38), v(0.62, 0.62)) - 0.025).min(segment(p, v(0.62, 0.38), v(0.38, 0.62)) - 0.025)), INK_DARK));
        }
    }
    out
}

/// Every icon (`draw_icons` draws them all).
const ICONS: [Icon; 10] = [Icon::Effect, Icon::Aura, Icon::Sky, Icon::Music, Icon::Ambience, Icon::Level, Icon::Off, Icon::Picture, Icon::Squad,
                           Icon::Missing];

/// Every icon at both sizes (`draw_icon`).
fn draw_icons() -> IconTexels {
    ICONS.iter().flat_map(|&i| [(i, false), (i, true)])
        .map(|(i, small)| ((i, small), draw_icon(i, if small { SMALL_PX } else { THUMB_PX }))).collect()
}

/// Whether the icons' texels are in (`Thumbs::icon_px`). They're drawn all at once the first time an
/// icon is needed, on a thread, as `draw_icon` takes its time (it goes over the whole picture once a
/// shape): the lot in about 33 ms (BF_THUMB_LOG), most of it the effect's burst at THUMB_PX (the
/// objects' dump, which drew its 139 effects' and 2 auras' icons one by one in a frame, took 3.2 s
/// there). In a repeating run they're drawn at once (the frame they're in mustn't depend on a
/// thread). Meanwhile an icon's place shows the background.
fn icons_ready(t: &mut Thumbs, det: bool, log: bool) -> bool {
    if !t.icon_px.is_empty() {
        return true;
    }
    if det {
        t.icon_px = draw_icons();
        return true;
    }
    let Some(rx) = t.icon_thread.as_ref() else {
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let began = Instant::now();
            let px = draw_icons();
            let _ = tx.send((px, began.elapsed().as_secs_f32() * 1000.0));
        });
        t.icon_thread = Some(Mutex::new(rx));
        return false;
    };
    let got = rx.lock().map_or(Err(mpsc::TryRecvError::Disconnected), |r| r.try_recv());
    match got {
        Ok((px, ms)) => {
            if log {
                println!("thumbs: the icons drawn in {ms:.0} ms (on a thread)");
            }
            t.icon_px = px;
        }
        Err(mpsc::TryRecvError::Empty) => return false,
        // (the thread stopped: drawn here)
        Err(mpsc::TryRecvError::Disconnected) => t.icon_px = draw_icons(),
    }
    t.icon_thread = None;
    true
}

/// An icon's texels at a size (small: SMALL_PX): the ones drawn (`icons_ready`), else drawn now.
fn icon_texels(t: &Thumbs, icon: Icon, small: bool) -> Vec<u8> {
    t.icon_px.get(&(icon, small)).cloned().unwrap_or_else(|| draw_icon(icon, if small { SMALL_PX } else { THUMB_PX }))
}

/// `icon` drawn `size` px square on BACKGROUND (sRGB RGBA): each shape's ink over what's under it by
/// how much of the texel it covers (its distance at the texel's centre, a texel's width soft).
fn draw_icon(icon: Icon, size: u32) -> Vec<u8> {
    let shapes = shapes(icon);
    let [r, g, b] = BACKGROUND;
    let mut px: Vec<[f32; 3]> = vec![[r as f32, g as f32, b as f32]; (size * size) as usize];
    // (a small picture's lines kept at least about a texel wide: a shape is grown by what it loses)
    let grow = if size < 48 { 0.6 / size as f32 } else { 0.0 };
    for (shape, ink) in &shapes {
        for y in 0..size {
            for x in 0..size {
                let p = Vec2::new((x as f32 + 0.5) / size as f32, (y as f32 + 0.5) / size as f32);
                let cover = (0.5 - (shape(p) - grow) * size as f32).clamp(0.0, 1.0);
                if cover > 0.0 {
                    let t = &mut px[(y * size + x) as usize];
                    for c in 0..3 {
                        t[c] += (ink[c] as f32 - t[c]) * cover;
                    }
                }
            }
        }
    }
    px.iter().flat_map(|t| [t[0].round() as u8, t[1].round() as u8, t[2].round() as u8, 255]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A readback's rows lose their padding: 128 px rows are 512 bytes, already a multiple of 256; an
    /// 18 px row is 72 bytes padded to 256.
    #[test]
    fn readback_rows_unpadded() {
        let (w, h) = (18u32, 3u32);
        let mut padded = vec![0u8; 256 * h as usize];
        for y in 0..h as usize {
            for x in 0..(w as usize * 4) {
                padded[y * 256 + x] = (y * 100 + x) as u8;
            }
        }
        let out = unpad(&padded, w, h);
        assert_eq!(out.len(), (w * h * 4) as usize);
        assert_eq!(out[0], 0);
        assert_eq!(out[72], 100);
        assert_eq!(out[72 * 2 + 5], (200 + 5) as u8);
        let big = vec![7u8; (THUMB_PX * THUMB_PX * 4) as usize];
        assert_eq!(unpad(&big, THUMB_PX, THUMB_PX), big);
    }

    /// The frame puts every point inside the picture, the farthest across near its edge: the points
    /// seen from the camera are within the half-angle less the margin, and one is close to it.
    #[test]
    fn the_frame_fits() {
        let points: Vec<Vec3> = [-1.0f32, 1.0].iter().flat_map(|&x| [-0.5f32, 2.0].iter().flat_map(move |&y| [-0.3f32, 0.3].iter().map(move |&z| Vec3::new(x, y, z))))
            .collect();
        let (view, near) = frame(&points);
        let tan = (FOV * 0.5).tan();
        let mut most = 0.0f32;
        for p in &points {
            let q = view.compute_matrix().inverse().transform_point3(*p);
            assert!(q.z < -near, "{p} is behind the near plane: {q}");
            let across = (q.x.abs().max(q.y.abs())) / -q.z;
            assert!(across <= tan * (1.0 - FILL_MARGIN) + 1e-4, "{p} is outside: {across} > {tan}");
            most = most.max(across);
        }
        assert!(most > tan * 0.6, "the model fills the picture: {most} of {tan}");
        // (seen from in front, to the right and above)
        let eye = view.translation - points.iter().sum::<Vec3>() / points.len() as f32;
        assert!(eye.z < 0.0 && eye.x > 0.0 && eye.y > 0.0, "{eye}");
    }

    /// Each icon has ink on the background and is drawn at both sizes; the small ones keep some ink.
    #[test]
    fn icons_are_drawn() {
        for icon in ICONS {
            for size in [THUMB_PX, SMALL_PX] {
                let px = draw_icon(icon, size);
                assert_eq!(px.len(), (size * size * 4) as usize);
                let inked = px.chunks_exact(4).filter(|p| p[0..3] != BACKGROUND).count();
                let share = inked as f32 / (size * size) as f32;
                assert!(share > 0.03 && share < 0.7, "{icon:?} at {size}: {share}");
            }
        }
    }

    /// A shrunk picture is the average of what each texel covers: a flat picture stays flat; a picture
    /// black left of x 60 and white right of it is grey where a small texel straddles 60 (texel 8,
    /// 56.9 to 64.0 of the big one's).
    #[test]
    fn shrinking_averages() {
        let flat = vec![[90u8, 120, 200, 255]; (THUMB_PX * THUMB_PX) as usize].concat();
        let small = shrink(&flat, THUMB_PX, SMALL_PX);
        assert_eq!(small.len(), (SMALL_PX * SMALL_PX * 4) as usize);
        assert!(small.chunks_exact(4).all(|p| (p[0] as i32 - 90).abs() <= 1 && (p[2] as i32 - 200).abs() <= 1 && p[3] == 255));
        let halves: Vec<u8> = (0..THUMB_PX * THUMB_PX).flat_map(|i| if i % THUMB_PX < 60 { [0, 0, 0, 255] } else { [255, 255, 255, 255] }).collect();
        let small = shrink(&halves, THUMB_PX, SMALL_PX);
        assert_eq!(small[0], 0);
        assert_eq!(small[((SMALL_PX - 1) * 4) as usize], 255);
        let middle = small[8 * 4];
        assert!(middle > 0 && middle < 255, "{middle}");
    }

    /// The data stamp is a hash of the archives' names, sizes and times: the same folder the same
    /// stamp; another file another.
    #[test]
    fn the_stamp_follows_the_files() {
        assert_eq!(fnv(b"common.tgz:1:2;"), fnv(b"common.tgz:1:2;"));
        assert_ne!(fnv(b"common.tgz:1:2;"), fnv(b"common.tgz:1:3;"));
        assert_eq!(fnv(b""), 0x811c_9dc5);
        assert_eq!(slug("ALE effects (unused)"), "ALE_effects__unused_");
    }
}
