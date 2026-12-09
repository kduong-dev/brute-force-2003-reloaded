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
//!    the skies, the music, the levels, the gallery's pages, the predefined squads, and "off"; but the
//!    ground tool's textures (#195), whose pictures the tool makes itself from each texture
//!    (`Thumb::Made`, play_editor_paint.rs): shown as they are, never rendered, cached or dumped here.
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
//!    play_determinism.rs: pipelines compile as they're queued) after DET_FRAMES. The icons are drawn all
//!    at once on a thread the first time one is needed (`icons_ready`; in a repeating run, at once).
//!  - **Off the main thread** (#522): a job's meshes, materials and textures, and its camera's frame
//!    of the model, are built on worker threads and handed over finished (play_thumbs_build.rs; the
//!    scenery archive's thread builds its pieces too); the main thread prepares a request (a
//!    character's pose, `standing`: 0.3 to 2.7 ms, 1.1 on average; an object's geosets copied), adds
//!    the shipment to the app's stores (`build::import`) and spawns the model's entities. The
//!    pictures of the disk cache are read and decoded on the workers too. What the main thread does
//!    for the thumbnails in a frame stays within FRAME_BUDGET and an item: results are handled, jobs
//!    started (one whose preparation wouldn't fit what's left of it waits, START_CAP), pictures kept
//!    and a dump's items looked at (DUMP_SHARE of it) one after another until it's spent, the rest
//!    waiting for the next frame. A repeating run builds in the frame, on the main thread, as before
//!    (`Baker::Here`): what a frame shows doesn't depend on a thread.
//!  - **Nothing to draw**: a job's big picture is read back from the GPU and looked at before it's shown
//!    (`blank`): one with next to nothing on the background (under one texel in BLANK_SHARE inked: a
//!    piece whose meshes are all out of sight or a speck at that size) shows the missing mark instead,
//!    as does a model with no vertices. A repeating run shows a picture as its job ends (the frame a
//!    readback comes in varies) and swaps a blank one DET_CHECK frames later.
//!  - **On demand**: the screen asks for the pictures of the rows it shows each frame, then those of
//!    the rows just past them (`picture`, `prefetch`); what nobody asks for isn't made. At most RESIDENT
//!    pictures are kept, the least recently shown let go first (of those shown in the same frame, the
//!    first kept). Only edit mode starts new work (jobs, archive reads, a dump's items): in play the
//!    jobs and readbacks under way finish.
//!  - **The disk cache**: a picture rendered is saved as a PNG (written on a thread) in the user's cache
//!    folder, `%LOCALAPPDATA%\BruteForceReloaded\thumbs` (XDG_CACHE_HOME or ~/.cache elsewhere), under a
//!    folder named for VERSION and the data files (`data_stamp`: their names, sizes and times), by the
//!    data's file and the piece: `scenery/<archive>/<archetype>.png`, `objects/<group>/<key>.png`,
//!    `characters/<archive>/<type>.png`; one with nothing to draw is an empty `<key>.none` there
//!    (`none_mark`). The next start loads them instead of rendering (a live run's workers do, LOADS_AT_ONCE
//!    at a time; a repeating run loads DISK_LOADS a frame on the main thread). A test run
//!    (play_settings.rs `test_run`'s markers, BF_SETTINGS, or any BF_EDITOR_ hook: `test_run`) uses none,
//!    so captures repeat and the player's cache is left alone, unless BF_THUMB_DIR names a folder;
//!    BF_THUMB_DIR=none turns it off in any run. The folder's name doesn't follow the code: a change to
//!    how the pictures look (the materials, the textures, the pose, the lights, the view) needs VERSION
//!    raised, or the old pictures stay.
//!
//! Test hooks: BF_THUMB_DIR=<folder>|none (above); BF_THUMB_LOG=1 prints each picture made (rendered,
//! with its build time and frames, read back, or loaded from the cache), each archive read, the
//! cache folder and each frame whose work took over 4 ms (how long, how many jobs it started and how
//! long the whole frame took, with the run's worst frame and the count of frames over 4 and 8 ms); BF_THUMB_FAIL=<archive>[,...] makes those scenery archives' reads fail (a piece of one
//! gets the missing mark); BF_EDITOR_THUMBS (play_editor_screen.rs) renders a tool's rows into a
//! folder (`dump`) and prints how long it took and how big the cache is.

use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Mutex};
use std::time::Instant;

use bevy::asset::RenderAssetUsages;
use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
use bevy::render::camera::{ClearColorConfig, RenderTarget};
use bevy::render::gpu_readback::{Readback, ReadbackComplete};
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages};
use bevy::render::storage::ShaderStorageBuffer;
use bevy::render::view::{NoIndirectDrawing, RenderLayers};

use super::*;
use bf_viewer::level_scene::{Lamps, LevelMaterial};

#[path = "play_thumbs_build.rs"]
mod build;

/// A thumbnail's size (px, square): the grid's tiles show it a little smaller (play_editor_screen.rs
/// TILE_PIC). 128, so a row of its RGBA texels is 512 bytes, a whole number of the 256 a GPU readback
/// pads each row to (`unpad`). The demo's.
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
/// A job's frames before it may be done: the main world runs a frame ahead of the render world, so by
/// then the probe has seen the frames its model was first drawn and its pipelines queued in. The
/// demo's.
const MIN_FRAMES: u32 = 3;
/// How many frames in a row the render world must have had nothing to compile (play_warmup.rs
/// `Probe`) for a job past MIN_FRAMES to be done. The demo's.
const SETTLE: u32 = 3;
/// The most frames a job waits for SETTLE. The demo's.
const MAX_FRAMES: u32 = 90;
/// A job's frames in a repeating run, where pipelines are compiled as they're queued, so its first
/// frame is drawn whole. The demo's.
const DET_FRAMES: u32 = 3;
/// A picture with nothing to draw (`blank`): fewer than one texel in BLANK_SHARE differs from
/// BACKGROUND by more than BLANK_LEVELS in a channel (1%: under 164 of THUMB_PX's 16,384). Measured on
/// the scenery's 2,412 pictures (#521's review): the 35 that came out empty or a speck (h_f73266de,
/// h_f29724a8, h_ff297df3 none; h_fda9208e 12, h_e1455889 49, h_0521cd2a 62, h_1e289c90 90, h_0834c24b
/// 106) are all under it, the thinnest real piece over it (h_0c318d44, a railing: 226). The demo's.
const BLANK_SHARE: usize = 100;
/// How far from BACKGROUND (levels of 255, in any channel) a texel must be to count as inked for
/// `blank`: well past the rounding of the slate's clear colour (a level or two). The demo's.
const BLANK_LEVELS: u8 = 8;
/// In a repeating run a picture shows as soon as its job is done, as before it's read back (the frame
/// a readback comes in may vary), and one read back blank is swapped for the missing mark DET_CHECK
/// frames after its job was done, a frame that doesn't vary as long as the readback is in by then (one
/// later is swapped as it comes in). Measured with BF_THUMB_LOG's "read back": 3 frames after, every
/// one of m01_a's 51 in a repeating run and in a live one; up to 5 in the frames after a map change
/// (the same dump across a switch: 62 in 3, 8 in 4, 6 in 5). So 10, twice the most seen. The demo's.
const DET_CHECK: u64 = 10;
/// The most pictures kept (each about 64 KB of GPU memory), the least recently shown let go first: a
/// few pages of every tool. The demo's.
const RESIDENT: usize = 600;
/// How long the frame's thumbnail work on the main thread may take (s) before the rest waits for the
/// next frame, so a page of new rows doesn't make a frame much longer. The time is looked at before
/// each item (a result imported and its model spawned, a job prepared and started, a picture of the
/// disk cache kept, a dump's item looked at) and a result is always handled and a dump's item looked
/// at. An item runs past the budget by its own length unless it's known: a job's preparation is held
/// back when it wouldn't fit the rest (`Thumbs::prep_estimate`, START_CAP), the others are short
/// (BF_THUMB_LOG's "the main thread's": a result's import and spawn 0.03 ms for a piece, up to 0.2 for
/// the biggest, 0.05 for a character; a dump's item 25 µs; a job's preparation 0.3 to 2.7 ms, 1.1 on
/// average, for a character's pose, `standing`, and under 0.1 for the rest). A frame's other thumbnail work
/// (the readbacks looked at, the pictures written) is a few tenths. So 3 ms keeps a frame's work
/// under about 4. Before #522 the builds were on the main thread under a 4 ms budget that only held
/// back the ones after (a character took 5 to 24 ms, a big piece 6 to 13: frames of 14 to 28 ms). A
/// guess, tuned by that log. The demo's.
const FRAME_BUDGET: f32 = 0.003;
/// The longest preparation (s) a start is held back for: a job whose estimate is longer is started
/// all the same while the frame has used no more than FRAME_BUDGET less this, so the heaviest
/// character's pose (up to 2.7 ms, a 90 or 94 bone skeleton's) starts in a light frame, as a start
/// has to somewhere, and doesn't wait for a frame with room for all of it, which never comes. A
/// guess. The demo's.
const START_CAP: f32 = 0.002;
/// How much of FRAME_BUDGET the frame may have used (counted from the frame's start, what the results
/// handled before the dump's items took included) for `dump_items` to look at another item, so the jobs
/// to start have the rest: each item asks the disk what's there (two file checks, 11 µs each on this
/// machine), and without the share a long dump's first frames spent all of the budget on them. A
/// guess. The demo's.
const DUMP_SHARE: f32 = 0.33;
/// How many jobs a frame builds in a repeating run, in place of FRAME_BUDGET (a count, not the
/// machine's time). The demo's.
const DET_STARTS: usize = 2;
/// How many pictures a frame of a repeating run (BF_CAPTURE, BF_DETERMINISTIC) loads from the disk
/// cache, on the main thread (about 0.3 ms each; a live run's workers read and decode them,
/// LOADS_AT_ONCE at a time, and this isn't used). The demo's.
const DISK_LOADS: usize = 12;
/// How many pictures a live run has being read from the disk cache by the workers at once (each about
/// 0.3 ms of a worker's time): enough to keep them busy, few enough that what the screen asks for next
/// isn't behind a long queue. The demo's.
const LOADS_AT_ONCE: usize = 16;
/// How many frames the scenery archive is held with no piece of it asked for, before it's let go
/// (its data is tens of MB). The demo's.
const HOLD_FRAMES: u32 = 900;
/// The cache's version: part of its folder's name, so a change to how the pictures look (the view, the
/// lights, the size, the materials, the textures, the pose, the blank check) starts a new cache; the
/// folder's stamp follows only the data files, so such a change must raise it. 1: #521's.
const VERSION: u32 = 1;
/// The background (sRGB): a dark neutral slate, under the screen's blue text; also the browser's
/// place-holder while a picture is made (play_editor_screen.rs `slot_picture`). The demo's.
pub(super) const BACKGROUND: [u8; 3] = [50, 55, 64];
/// The icons' ink: the menu styles' text blue (play_editor_screen.rs TEXT, 153 209 251).
const INK: [u8; 3] = [153, 209, 251];
/// The icons' second tone: a darker shade of INK (the demo's: about 0.6 of it).
const INK_DARK: [u8; 3] = [92, 128, 160];
/// The icons' bright tone: the menu styles' selected white-blue (play_editor_screen.rs BRIGHT, 215
/// 236 251).
const INK_BRIGHT: [u8; 3] = [215, 236, 251];
/// The camera's vertical field of view (rad): narrow, for little perspective. The demo's: 30 degrees.
const FOV: f32 = 0.5236;
/// The way from the model to the camera: in front of it (a model faces -Z, as a character at yaw 0
/// does), 35 degrees round to its right (+X: a character's gun hand) and 25 degrees above. The demo's.
const VIEW: Vec3 = Vec3::new(0.47, 0.42, -0.77);
/// The share of the picture's half-width left clear round the model. The demo's.
const FILL_MARGIN: f32 = 0.08;
/// Where the first slot's model stands: far under any level (their render layers keep them out of
/// every other view anyway). The demo's.
const STAGE: Vec3 = Vec3::new(0.0, -5000.0, 0.0);
/// How far apart along X the slots' models stand. The demo's.
const STAGE_STEP: f32 = 1000.0;
/// The key light, from above, in front and to the right, toward the model: where it comes from and its
/// colour in linear light (`Color::linear_rgb`), at PI lux as the test floor's (play.rs `test_floor`),
/// whose colours are sRGB (key 0.85 0.82 0.76, fill 0.2 0.24 0.3, ambient 0.2 0.22 0.26: linear 0.69
/// 0.64 0.54, 0.033 0.047 0.073 and 0.033 0.040 0.055). So these are much brighter than the floor's:
/// the key 1.4 to 1.6 times, the fill and the ambient 6.5 to 10 times, so a dark texture still reads
/// on the dark background and the side away from the key isn't black. The demo's (the pictures checked
/// by eye in #521); a change to them needs a VERSION bump.
const KEY: (Vec3, [f32; 3]) = (Vec3::new(0.35, 0.8, -0.55), [0.95, 0.92, 0.86]);
/// The fill light, from the left and behind: where it comes from and its colour in linear light (6.5
/// to 9.7 times the test floor's fill: see KEY). The demo's.
const FILL: (Vec3, [f32; 3]) = (Vec3::new(-0.75, 0.25, 0.45), [0.32, 0.38, 0.48]);
/// The slots' cameras' ambient light, in linear light (6.5 to 9.1 times the test floor's: see KEY).
/// The demo's.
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
    /// a picture its tool made itself, shown as it is: its THUMB_PX one and its SMALL_PX one (the
    /// ground's textures, #195: play_editor_paint.rs makes them from each texture's picture)
    Made { big: Handle<Image>, small: Handle<Image> },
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
            Thumb::Made { .. } => write!(f, "made"),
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

/// A picture made: its two sizes, the frame it was last asked for, and its number in the order the
/// pictures were kept (`keep`), which settles which of two asked for in the same frame is let go first
/// past RESIDENT, the same in every run (the pictures' map has another order in every process).
struct Pic {
    big: Handle<Image>,
    small: Handle<Image>,
    used: u64,
    made: u64,
}

/// A render job: what it draws, its two images, its model's root, how many frames it has run, and
/// when it was asked for and how long it took from then to its model's spawning (for the log).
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

/// A job's big picture being read back from the GPU, to be looked at (`blank`) and written: the
/// picture, its two images, its file in the disk cache, a dump's files waiting for it, and the frame its
/// job was done.
struct Read {
    thumb: Thumb,
    big: Handle<Image>,
    small: Handle<Image>,
    cache: Option<PathBuf>,
    dump: Vec<PathBuf>,
    done: u64,
}

/// What builds a held archive's pieces: the main thread (a repeating run), or the thread that read the
/// archive, which is sent each request.
enum Baker {
    Here(Box<build::SceneryBaker>),
    Thread(mpsc::Sender<build::PieceRequest>),
}

/// The scenery archive held to build pieces from: its name, its id (what a worker's result names it
/// by), what builds its pieces and the handles of what it has shipped so far (the materials its pieces
/// share, and their images).
struct Held {
    name: String,
    id: u64,
    baker: Baker,
    remap: build::Remap,
}

/// A scenery archive being read on its own thread (`build::Workers::spawn_archive`): its id and where to
/// send the pieces asked of it once it's read.
struct Loading {
    id: u64,
    tx: mpsc::Sender<build::PieceRequest>,
}

/// A scenery archive's read that has come in while pieces of the held archive were still being built
/// (`handle_results`): their results name their archive by its id, so the held one stays until they are
/// in, and then this takes its place (`hold_arrived`). Its fields are those of `build::Done::Archive`.
struct Arrived {
    id: u64,
    name: String,
    result: Result<(), String>,
    ms: f32,
}

/// A job whose model is being built on a worker (`start`): the slot kept for it, its picture, when it
/// was asked for and how long the main thread's preparing took (ms; for the log) and, for a piece, the
/// id of the archive that builds it.
struct Building {
    slot: usize,
    thumb: Thumb,
    began: Instant,
    prep_ms: f32,
    held: Option<u64>,
}

/// What a job's model is built from (`prepare`).
enum Plan {
    /// an object's or a character's: any worker builds it from this
    Model(build::ModelRequest),
    /// a piece of the held archive, by its archetype
    Piece(u32),
}

/// Every icon's texels (RGBA) at both sizes, by the icon and whether it's the small one (`draw_icons`).
type IconTexels = HashMap<(Icon, bool), Vec<u8>>;

/// What the writer thread does: a picture's texels written as a PNG to each file, a file copied, or the
/// disk cache's mark of a picture with nothing to draw made (`none_mark`).
enum Write {
    Png { rgba: Vec<u8>, size: u32, to: Vec<PathBuf> },
    Copy { from: PathBuf, to: PathBuf },
    Mark { to: PathBuf },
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
    /// the next picture's number (`Pic::made`)
    made: u64,
    /// pictures whose model couldn't be made, or came out blank (not tried again this session)
    failed: HashSet<Thumb>,
    /// the slots made so far, by their number: a slot has its cameras once a job first needs it (they're
    /// made as the job's model is spawned, which may come in another order than the jobs were started)
    slots: Vec<Option<Slot>>,
    /// the jobs being built on the workers, by their ticket, and the next ticket
    building: HashMap<u64, Building>,
    ticket: u64,
    /// the longest a job's preparation took among the last few (s: it decays by a tenth a start), which
    /// the next start is held back by when it wouldn't fit the budget (`Budget::allows_start`, at most
    /// START_CAP)
    prep_estimate: f32,
    lights: Vec<Entity>,
    reads: HashMap<Entity, Read>,
    /// in a repeating run, the pictures read back blank, shown as rendered until the frame they're
    /// swapped for the missing mark (`DET_CHECK`)
    blank_at: Vec<(u64, Thumb)>,
    /// the disk cache's folder (None: no disk cache), once worked out, and the pictures known not to
    /// be in it
    disk: Option<Option<PathBuf>>,
    missing: HashSet<Thumb>,
    held: Option<Held>,
    loading: Option<Loading>,
    /// the archive read that has come in and waits for the held archive's pieces to be built
    arrived: Option<Arrived>,
    /// the next archive's id (`Held::id`)
    next_held: u64,
    bad_archives: HashSet<String>,
    idle_archive: u32,
    lamps: Option<Lamps>,
    writer: Option<Writer>,
    /// the files a write has been sent for, done or not (`note_written`): a dump asks it as well as the
    /// disk (`in_cache`), as the writer thread may not have got to a picture rendered a moment ago
    written: HashSet<PathBuf>,
    /// the worker threads, made when a live run first needs one (`build::Workers`), what they have sent
    /// that isn't handled yet, and the pictures of the disk cache they're reading
    workers: Option<build::Workers>,
    ready: VecDeque<build::Done>,
    loading_pics: HashSet<Thumb>,
    dump: Option<Dump>,
    /// what each frame's work has taken so far (`run`), for the log and the dump's line
    cost: Cost,
    /// when `run` last began, and what its frame's work took (ms) and started: the frame's wall time
    /// is known when the next one begins, for the log
    last_run: Option<(Instant, f32, usize)>,
}

/// How long the thumbnails' work took in the frames of a run (`run`: the frame's whole work on the main
/// thread, builds, loads and all), for BF_THUMB_LOG and the dump's last line: the longest (ms), and how
/// many frames took over 4 ms (#522's goal: none) and over 8.
#[derive(Clone, Copy, Default)]
struct Cost {
    worst: f32,
    over4: u32,
    over8: u32,
}

impl Cost {
    /// A frame's work of `ms`.
    fn add(&mut self, ms: f32) {
        self.worst = self.worst.max(ms);
        self.over4 += (ms > 4.0) as u32;
        self.over8 += (ms > 8.0) as u32;
    }

    /// The totals as the log and the dump's line say them.
    fn say(&self) -> String {
        format!("worst {:.1} ms, {} frames over 4 ms, {} over 8", self.worst, self.over4, self.over8)
    }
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
    /// a row with no picture; the missing icon for a model that couldn't be made or has nothing to draw.
    pub(super) fn picture(&mut self, thumb: &Thumb, small: bool) -> Option<Handle<Image>> {
        match thumb {
            Thumb::None => None,
            Thumb::Made { big, small: little } => Some(if small { little.clone() } else { big.clone() }),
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

    /// Whether slot `k` has no job: none rendering, none being built for it.
    fn slot_free(&self, k: usize) -> bool {
        self.slots.get(k).and_then(|s| s.as_ref()).is_none_or(|s| s.job.is_none()) && !self.building.values().any(|b| b.slot == k)
    }

    /// Whether a piece of the held archive is being built on its thread: while one is, the archive
    /// can't be replaced (their results name it by its id and would be dropped).
    fn pieces_in_flight(&self) -> bool {
        self.building.values().any(|b| b.held.is_some())
    }

    /// Remembers the files `w` will write (`written`).
    fn note_written(&mut self, w: &Write) {
        match w {
            Write::Png { to, .. } => self.written.extend(to.iter().cloned()),
            Write::Copy { to, .. } | Write::Mark { to } => {
                self.written.insert(to.clone());
            }
        }
    }

    /// Whether `file` is in the disk cache: written, or sent to the writer thread to be (which comes
    /// first in its queue, so a copy of it asked for now finds it).
    fn in_cache(&self, file: &Path) -> bool {
        self.written.contains(file) || file.exists()
    }

    /// A job's picture's files to write as it's done: the disk cache's and the dump's.
    fn write(&mut self, w: Write) {
        self.note_written(&w);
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

/// What a job takes on the main thread: the app's game and stores (the workers' shipments go into them,
/// `build::import`) and the object tool's list.
#[derive(bevy::ecs::system::SystemParam)]
struct Makers<'w> {
    game: ResMut<'w, GameData>,
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: ResMut<'w, Assets<StandardMaterial>>,
    images: ResMut<'w, Assets<Image>>,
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
/// `end_play`), and so did the jobs' models. The pictures, the held archive, the workers and the dump
/// stay. A picture whose job was under way is made again when it's next asked for (a dump still waits for it,
/// so it asks); so is one whose readback was under way: it's taken out of the pictures shown (a
/// repeating run shows it before it's read back) and given back to a dump waiting for it. One read
/// back blank and still waiting for its swap (a repeating run) is swapped now.
fn start_map(mut thumbs: ResMut<Thumbs>) {
    let t = &mut *thumbs;
    t.slots.clear();
    t.lights.clear();
    // (the jobs being built are made again when they're next asked for too: what a worker sends for one
    // comes in with no job to spawn, and a piece's materials still go in, `handle_results`)
    t.building.clear();
    for (_, r) in std::mem::take(&mut t.reads) {
        t.pics.remove(&r.thumb);
        if let (Some(d), false) = (t.dump.as_mut(), r.dump.is_empty()) {
            // (still in the dump's order: it's asked for again while it waits)
            d.waiting.entry(r.thumb).or_default().extend(r.dump);
        }
    }
    for (_, thumb) in std::mem::take(&mut t.blank_at) {
        t.pics.remove(&thumb);
        fail(t, thumb);
    }
}

/// A readback in (any entity's: `run` keeps those it asked for).
fn read_back(trigger: Trigger<ReadbackComplete>, mut inbox: ResMut<Inbox>) {
    inbox.0.push((trigger.target(), trigger.event().0.clone()));
}

/// The frame's thumbnail work against FRAME_BUDGET: `over` once it has run that long. A repeating
/// run is never over (what its frame does is counted, DET_STARTS, not timed).
struct Budget {
    began: Instant,
    det: bool,
}

impl Budget {
    /// How long the frame's work has gone on (s).
    fn used(&self) -> f32 {
        self.began.elapsed().as_secs_f32()
    }

    /// Whether the work so far has used the budget up.
    fn over(&self) -> bool {
        self.lacks(0.0)
    }

    /// Whether the work so far has used `share` (0 to 1) of the budget.
    fn spent(&self, share: f32) -> bool {
        Self::spent_at(self.det, self.used(), share)
    }

    /// Whether a job expected to take `estimate` (s) to prepare may start now: it fits what's left of
    /// the budget, its estimate taken as no more than START_CAP (a longer one starts in a frame that
    /// has used no more than the budget less START_CAP). A repeating run's starts are counted instead.
    fn allows_start(&self, estimate: f32) -> bool {
        Self::allows_start_at(self.det, self.used(), estimate)
    }

    /// Whether an item that takes `secs` doesn't fit what's left of the budget.
    fn lacks(&self, secs: f32) -> bool {
        Self::lacks_at(self.det, self.used(), secs)
    }

    /// `lacks` for a frame whose work has gone on `used` seconds, with no clock in it (the others ask
    /// the clock and give these its reading, so a test says what each means without one).
    fn lacks_at(det: bool, used: f32, secs: f32) -> bool {
        !det && used + secs > FRAME_BUDGET
    }

    /// `spent` for a frame whose work has gone on `used` seconds.
    fn spent_at(det: bool, used: f32, share: f32) -> bool {
        !det && used > FRAME_BUDGET * share
    }

    /// `allows_start` for a frame whose work has gone on `used` seconds.
    fn allows_start_at(det: bool, used: f32, estimate: f32) -> bool {
        !Self::lacks_at(det, used, estimate.min(START_CAP))
    }
}

/// The frame's work (see the module notes): the readbacks looked at, kept and written, the icons asked
/// for drawn, the jobs done let go (their pictures read back), what the workers sent in (archives read,
/// models built and spawned, pictures of the disk cache kept), the dump's items, the asks answered from
/// the disk cache or queued, the scenery archive they need read, new jobs started in the free slots,
/// the pictures past RESIDENT let go, and the dump moved on. Only edit mode, where the browser is,
/// starts new work (jobs, archive reads, the dump's items): in play the jobs and readbacks under way
/// finish. What comes after the readbacks is held to FRAME_BUDGET (`Budget`).
fn run(mut commands: Commands, mut thumbs: ResMut<Thumbs>, mut make: Makers, probe: Res<super::warmup::Probe>, mut inbox: ResMut<Inbox>,
       tools: Res<super::testtools::Tools>) {
    let frame_began = Instant::now();
    let t = &mut *thumbs;
    t.clock += 1;
    let det = super::determinism::on();
    let log = std::env::var("BF_THUMB_LOG").is_ok();
    let budget = Budget { began: frame_began, det };
    // (the last frame, over 4 ms of work: logged with how long the whole frame took, which came to an end
    // as this one began)
    if let Some((began, work, started)) = t.last_run {
        if log && work > 4.0 {
            println!("thumbs: a frame's work took {work:.1} ms ({started} started; the whole frame {:.1} ms; {})",
                     frame_began.duration_since(began).as_secs_f32() * 1000.0, t.cost.say());
        }
    }
    let edit = tools.edit;
    if t.disk.is_none() {
        let disk = disk_folder();
        if log {
            println!("thumbs: disk cache {}", disk.as_ref().map_or("off".to_string(), |d| d.display().to_string()));
        }
        t.disk = Some(disk);
    }
    // the readbacks in: each picture looked at (`blank`), written where it goes and shown (a repeating
    // run showed it when its job was done, and swaps a blank one DET_CHECK frames after that)
    for (e, bytes) in inbox.0.drain(..) {
        let Some(r) = t.reads.remove(&e) else { continue };
        commands.entity(e).try_despawn();
        let rgba = unpad(&bytes, THUMB_PX, THUMB_PX);
        let empty = blank(&rgba);
        if log {
            println!("thumbs: {} read back {} frames after its job was done{}", r.thumb, t.clock - r.done,
                     if empty { ": blank, the missing mark in its place" } else { "" });
        }
        // (the dump's files for it: those it had when the job was done, and any it has asked for since)
        let mut dump = r.dump;
        if let Some(more) = t.dump.as_mut().and_then(|d| d.waiting.remove(&r.thumb)) {
            dump.extend(more);
        }
        if let Some(d) = t.dump.as_mut().filter(|_| !dump.is_empty()) {
            d.counts[if empty { 3 } else { 0 }] += 1;
        }
        if empty {
            if let Some(f) = &r.cache {
                t.write(Write::Mark { to: none_mark(f) });
            }
            if !dump.is_empty() {
                let rgba = icon_texels(t, Icon::Missing, false);
                t.write(Write::Png { rgba, size: THUMB_PX, to: dump });
            }
            if det {
                t.blank_at.push((r.done + DET_CHECK, r.thumb));
            } else {
                fail(t, r.thumb);
            }
        } else {
            let to: Vec<PathBuf> = r.cache.into_iter().chain(dump).collect();
            if !to.is_empty() {
                t.write(Write::Png { rgba, size: THUMB_PX, to });
            }
            if !det {
                keep(t, r.thumb, r.big, r.small);
            }
        }
    }
    // (a repeating run: the blank pictures due swapped for the missing mark)
    if !t.blank_at.is_empty() {
        let clock = t.clock;
        let (due, later): (Vec<_>, Vec<_>) = std::mem::take(&mut t.blank_at).into_iter().partition(|(at, _)| *at <= clock);
        t.blank_at = later;
        for (_, thumb) in due {
            t.pics.remove(&thumb);
            fail(t, thumb);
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
    for s in t.slots.iter_mut().flatten().filter(|s| !s.lit) {
        for cam in s.cameras {
            commands.entity(cam).try_insert(ambient());
        }
        s.lit = true;
    }
    // the jobs: done ones let go
    let settled = probe.settled();
    for k in 0..t.slots.len() {
        let Some(job) = t.slots[k].as_mut().and_then(|s| s.job.as_mut()) else { continue };
        job.frames += 1;
        let done = if det { job.frames >= DET_FRAMES } else { (job.frames >= MIN_FRAMES && settled >= SETTLE) || job.frames >= MAX_FRAMES };
        if !done {
            continue;
        }
        let Some(slot) = t.slots[k].as_mut() else { continue };
        let job = slot.job.take().expect("a job");
        for (c, cam) in slot.cameras.into_iter().enumerate() {
            commands.entity(cam).try_insert(camera(k, c == 1, if c == 1 { job.small.clone() } else { job.big.clone() }, false));
        }
        finish(t, &mut commands, &make.game.0, job, log, settled, det);
    }
    // what the workers sent: archives read, models built (imported, their jobs spawned), pictures of the
    // disk cache
    handle_results(t, &mut commands, &mut make, &budget, log);
    // the dump: its next items (an icon drawn, a picture in the disk cache copied, the rest rendered)
    if edit {
        dump_items(t, &make.game.0, &budget, det, log);
    }
    // the asks, in order: the rows shown, the rows past them, the dump's still to render (again, if
    // they're only in memory)
    let forced: Vec<Thumb> = t.dump.as_ref().map_or(vec![], |d| d.order.iter().filter(|x| d.waiting.contains_key(*x)).cloned().collect());
    let asks: Vec<(Thumb, bool)> = std::mem::take(&mut t.wants).into_iter().chain(std::mem::take(&mut t.later)).map(|x| (x, false))
        .chain(forced.into_iter().map(|x| (x, true))).collect();
    let mut seen: HashSet<Thumb> = HashSet::new();
    let mut queue: Vec<Thumb> = vec![];
    let mut loads = 0;
    // (rendering, being built, read back and not yet shown, or being read from the disk cache)
    let busy: HashSet<Thumb> = t.slots.iter().flatten().filter_map(|s| s.job.as_ref().map(|j| j.thumb.clone()))
        .chain(t.reads.values().map(|r| r.thumb.clone())).chain(t.building.values().map(|b| b.thumb.clone())).chain(t.loading_pics.iter().cloned()).collect();
    for (thumb, forced) in asks {
        if !thumb.rendered() || !seen.insert(thumb.clone()) || busy.contains(&thumb) || t.failed.contains(&thumb) {
            continue;
        }
        if !forced && t.pics.contains_key(&thumb) {
            continue;
        }
        // (the disk cache: a picture there is loaded, a few a frame; its mark of one with nothing to
        // draw gives the missing mark again)
        let file = if forced || t.missing.contains(&thumb) { None } else { disk_file(t, &make.game.0, &thumb) };
        if let Some(f) = file {
            if !det {
                // (a live run: a worker reads and decodes it, and it comes in as a result; one it
                // has no file for goes on to be rendered once that's said)
                if t.loading_pics.len() < LOADS_AT_ONCE {
                    t.loading_pics.insert(thumb.clone());
                    t.workers.get_or_insert_with(build::Workers::new).load_picture(thumb, f);
                }
                continue;
            }
            if loads >= DISK_LOADS {
                continue;
            }
            loads += 1;
            // (a picture this run wrote a moment ago: the writer thread is waited for, so a repeating run
            // finds it as it would any other, whatever the thread's speed)
            if t.written.contains(&f) {
                settle_writes(t);
            }
            match load_picture(&f) {
                Some((big, small)) => {
                    let (big, small) = (make.images.add(big), make.images.add(small));
                    keep(t, thumb, big, small);
                    if log {
                        println!("thumbs: {} from the cache", f.display());
                    }
                    continue;
                }
                None if none_mark(&f).exists() => {
                    if log {
                        println!("thumbs: {} from the cache: nothing to draw", none_mark(&f).display());
                    }
                    fail(t, thumb);
                    continue;
                }
                None => {
                    t.missing.insert(thumb.clone());
                }
            }
        }
        // (a piece of an archive that couldn't be read gets the missing mark, and a dump waiting for it
        // the missing icon, so it still ends)
        if matches!(&thumb, Thumb::Scenery { archive, .. } if t.bad_archives.contains(archive)) {
            fail(t, thumb);
            continue;
        }
        queue.push(thumb);
    }
    // (out of edit mode nothing new is built or read)
    if !edit {
        queue.clear();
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
    // the jobs to start: in the asks' order, a piece of the held archive or anything but scenery; with
    // none such and a piece of another archive asked for, that archive is read
    let mut started = 0;
    for thumb in &queue {
        let Some(k) = (0..SLOTS).find(|&k| t.slot_free(k)) else { break };
        let over = if det { started >= DET_STARTS } else { !budget.allows_start(t.prep_estimate) };
        if over {
            break;
        }
        if let Thumb::Scenery { archive, .. } = thumb {
            // (a piece of the held archive waits while an archive that's been read waits for the pieces
            // in flight, so those come in and it can be held: `hold_arrived`)
            if t.held.as_ref().is_none_or(|h| h.name != *archive) || t.arrived.is_some() {
                continue;
            }
        }
        start(t, &mut commands, &mut make, k, thumb.clone(), log, det);
        started += 1;
    }
    let first_other = queue.iter().find_map(|q| match q {
        Thumb::Scenery { archive, .. } if t.held.as_ref().is_none_or(|h| h.name != *archive) && !t.bad_archives.contains(archive) => Some(archive.clone()),
        _ => None,
    });
    let held_wanted = queue.iter().any(|q| matches!(q, Thumb::Scenery { archive, .. } if t.held.as_ref().is_some_and(|h| h.name == *archive)));
    if let (Some(archive), None, false) = (first_other, t.loading.as_ref(), held_wanted) {
        read_archive(t, &mut make, archive, det, log);
    }
    evict(t);
    finish_dump(t);
    // (the frame's work: kept in the totals, a long one logged as the next frame begins)
    let ms = frame_began.elapsed().as_secs_f32() * 1000.0;
    t.cost.add(ms);
    t.last_run = Some((frame_began, ms, started));
}

/// What the workers sent, taken from their channel and handled in order while the budget lasts (the
/// first whatever has been spent): an archive read is held, a model built is imported and its job
/// spawned (`spawn_job`), a picture of the disk cache is kept.
fn handle_results(t: &mut Thumbs, commands: &mut Commands, make: &mut Makers, budget: &Budget, log: bool) {
    if let Some(w) = t.workers.as_ref() {
        if let Ok(rx) = w.rx.lock() {
            while let Ok(done) = rx.try_recv() {
                t.ready.push_back(done);
            }
        }
    }
    let mut handled = 0;
    while !t.ready.is_empty() {
        if handled > 0 && budget.over() {
            break;
        }
        let Some(done) = t.ready.pop_front() else { break };
        handled += 1;
        match done {
            build::Done::Archive { id, name, result, ms } => {
                // (the read of the archive asked for last, held once the pieces of the held one are in:
                // `hold_arrived`; one let go or asked for again meanwhile is dropped)
                if t.loading.as_ref().is_some_and(|l| l.id == id) {
                    t.arrived = Some(Arrived { id, name, result, ms });
                }
            }
            build::Done::Built { ticket, held, result } => match t.building.remove(&ticket) {
                Some(b) => spawn_job(t, commands, make, b, result, log),
                // (a job that's gone, its map ended: a piece's materials and images still go in, as its
                // archive's next pieces don't ship them again)
                None => {
                    if let (Some(id), Ok((baked, _))) = (held, result) {
                        if let Some(h) = t.held.as_mut().filter(|h| h.id == id) {
                            let _ = build::import(baked.shipment, &mut h.remap, make);
                        }
                    }
                }
            },
            build::Done::Loaded { thumb, file, picture } => {
                t.loading_pics.remove(&thumb);
                match picture {
                    build::Loaded::Picture(big, small) => {
                        let (big, small) = (make.images.add(big), make.images.add(small));
                        keep(t, thumb, big, small);
                        if log {
                            println!("thumbs: {} from the cache", file.display());
                        }
                    }
                    build::Loaded::Marked => {
                        if log {
                            println!("thumbs: {} from the cache: nothing to draw", none_mark(&file).display());
                        }
                        fail(t, thumb);
                    }
                    build::Loaded::Absent => {
                        t.missing.insert(thumb);
                    }
                }
            }
        }
    }
    hold_arrived(t, log);
}

/// The archive read that has come in (`Arrived`) held in place of the last, once no piece of that is
/// being built: their results name their archive by its id, so one replaced under them would be
/// dropped, its picture asked for again and the archive read again (50 to 130 ms each time). A read
/// that failed changes no held archive, so it's taken at once.
fn hold_arrived(t: &mut Thumbs, log: bool) {
    if t.arrived.as_ref().is_some_and(|a| a.result.is_ok()) && t.pieces_in_flight() {
        return;
    }
    let Some(Arrived { id, name, result, ms }) = t.arrived.take() else { return };
    let Some(l) = t.loading.take() else { return };
    if log {
        println!("thumbs: read {name}'s scenery in {ms:.0} ms (on a thread)");
    }
    took_archive(t, name, id, result.map(|_| Baker::Thread(l.tx)), log);
}

/// Starts reading scenery archive `archive` (BF_THUMB_FAIL=<archive>[,...]: those archives' reads fail,
/// to try a piece whose archive can't be read): on a thread that then builds its pieces, or in a
/// repeating run at once, here (the frame it's in doesn't depend on a thread).
fn read_archive(t: &mut Thumbs, make: &mut Makers, archive: String, det: bool, log: bool) {
    let base = make.game.0.scenery_base();
    let fails = std::env::var("BF_THUMB_FAIL").unwrap_or_default();
    let name = archive.clone();
    let read = move || {
        if fails.split(',').any(|a| a.trim().eq_ignore_ascii_case(&name)) {
            return Err("BF_THUMB_FAIL names it".to_string());
        }
        let mut g = base;
        g.load_scenery(&data_dir(), &name).map(|_| g)
    };
    if log {
        println!("thumbs: reading {archive}'s scenery");
    }
    t.next_held += 1;
    let id = t.next_held;
    if det {
        let load = read().map(|g| Baker::Here(Box::new(build::SceneryBaker::new(g))));
        took_archive(t, archive, id, load, log);
    } else {
        let tx = t.workers.get_or_insert_with(build::Workers::new).spawn_archive(id, archive.clone(), read);
        t.loading = Some(Loading { id, tx });
    }
}

/// The pictures past RESIDENT let go: the least recently asked for first, and of those asked for in
/// the same frame the first kept (`Pic::made`), so the same go in every run. None the screen asked for
/// this frame (it asks before `run` moves the clock on, so theirs is the clock less 1) or kept this
/// frame (the clock's).
fn evict(t: &mut Thumbs) {
    if t.pics.len() <= RESIDENT {
        return;
    }
    let clock = t.clock;
    let mut by_use: Vec<(u64, u64, Thumb)> = t.pics.iter().filter(|(_, p)| p.used + 1 < clock).map(|(k, p)| (p.used, p.made, k.clone())).collect();
    by_use.sort_by_key(|x| (x.0, x.1));
    let over = t.pics.len() - RESIDENT;
    for (_, _, k) in by_use.into_iter().take(over) {
        t.pics.remove(&k);
    }
}

/// The scenery archive read (or not): held in place of the last (its `Baker` the thread that read it, or
/// this one's). One that couldn't be read gets its pieces the missing icon.
fn took_archive(t: &mut Thumbs, archive: String, id: u64, load: Result<Baker, String>, log: bool) {
    match load {
        Ok(baker) => {
            if log {
                println!("thumbs: holding {archive}'s scenery");
            }
            t.held = Some(Held { name: archive, id, baker, remap: build::Remap::default() });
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

/// A job done: its model gone, and its big picture read back (`Read`), to be looked at (`blank`),
/// written to the disk cache and to a dump waiting for it, and shown (`run`); a repeating run shows it
/// now, as the frame a readback comes in varies.
fn finish(t: &mut Thumbs, commands: &mut Commands, game: &Game, job: Job, log: bool, settled: u32, det: bool) {
    commands.entity(job.root).try_despawn();
    let cache = disk_file(t, game, &job.thumb);
    let dump = t.dump.as_mut().and_then(|d| d.waiting.remove(&job.thumb)).unwrap_or_default();
    if log {
        println!("thumbs: rendered {} in {} frames, {:.0} ms (built in {:.1} ms; the render world settled {settled} frames)", job.thumb, job.frames,
                 job.started.elapsed().as_secs_f32() * 1000.0, job.build_ms);
    }
    t.missing.remove(&job.thumb);
    if det {
        keep(t, job.thumb.clone(), job.big.clone(), job.small.clone());
    }
    let e = commands.spawn((Readback::texture(job.big.clone()), Name::new("thumbnail readback"))).id();
    t.reads.insert(e, Read { thumb: job.thumb, big: job.big, small: job.small, cache, dump, done: t.clock });
}

/// A picture made (rendered, or loaded from the disk cache) kept to be shown: asked for this frame,
/// and numbered in the order kept (`Pic::made`).
fn keep(t: &mut Thumbs, thumb: Thumb, big: Handle<Image>, small: Handle<Image>) {
    t.pics.insert(thumb, Pic { big, small, used: t.clock, made: t.made });
    t.made += 1;
}

/// Whether a picture's texels (RGBA, sRGB) have (almost) nothing drawn on the background: fewer than
/// one texel in BLANK_SHARE differs from BACKGROUND by more than BLANK_LEVELS in a channel. Such a
/// picture shows the missing mark instead, as a bare slate or a speck tells nothing.
fn blank(rgba: &[u8]) -> bool {
    let texels = rgba.len() / 4;
    let inked = rgba.chunks_exact(4).filter(|p| p.iter().zip(BACKGROUND).any(|(a, b)| a.abs_diff(b) > BLANK_LEVELS)).count();
    inked * BLANK_SHARE < texels
}

/// The disk cache's mark of a picture with nothing to draw (one read back blank, or a model with no
/// vertices): an empty file beside where its PNG would be (`<key>.none`), so the next start shows the
/// missing mark without rendering it again.
fn none_mark(png: &Path) -> PathBuf {
    png.with_extension("none")
}

/// The dump's next items, as many as are waiting for nothing (and DUMP_SHARE of the frame's budget lasts): an icon
/// drawn, a picture in the disk cache copied, a picture that couldn't be made the missing icon; any
/// other waits to be rendered. An icon waits for the icons' texels (`icons_ready`), and the items after
/// it with it.
fn dump_items(t: &mut Thumbs, game: &Game, budget: &Budget, det: bool, log: bool) {
    let Some(mut d) = t.dump.take() else { return };
    let icons = icons_ready(t, det, log);
    let mut n = 0;
    // (an item looks for its picture in the disk cache: two files asked about, so DUMP_SHARE of the
    // frame's budget ends the pass, with one item at least)
    while d.next < d.items.len() && n < 256 && (n == 0 || !budget.spent(DUMP_SHARE)) {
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
            // (a made picture is its tool's: none to write here)
            (Thumb::None | Thumb::Made { .. }, _) => {}
            (_, Some(i)) => {
                // (an icon's row, or a model that couldn't be made: the missing icon)
                d.counts[if matches!(thumb, Thumb::Icon(_)) { 2 } else { 3 }] += 1;
                let rgba = icon_texels(t, i, false);
                t.write(Write::Png { rgba, size: THUMB_PX, to: vec![file] });
            }
            (x, None) => match disk_file(t, game, x) {
                Some(from) if t.in_cache(&from) => {
                    d.counts[1] += 1;
                    t.write(Write::Copy { from, to: file });
                }
                // (marked in the disk cache as having nothing to draw: the missing icon)
                Some(png) if t.in_cache(&none_mark(&png)) => {
                    d.counts[3] += 1;
                    t.failed.insert(thumb.clone());
                    let rgba = icon_texels(t, Icon::Missing, false);
                    t.write(Write::Png { rgba, size: THUMB_PX, to: vec![file] });
                }
                _ => {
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

/// The longest a repeating run waits for the writer thread (s): it writes a picture in a few ms, and one
/// that has stopped mustn't stop the frame. A guess. The demo's.
const WRITE_WAIT: f32 = 10.0;

/// Waits for the writer thread to have done every write sent so far (at most WRITE_WAIT).
fn settle_writes(t: &Thumbs) {
    let Some(w) = t.writer.as_ref() else { return };
    let until = Instant::now() + std::time::Duration::from_secs_f32(WRITE_WAIT);
    while w.done.load(Ordering::Relaxed) < w.sent && Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_micros(200));
    }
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
    let disk = t.disk.clone().flatten();
    let (total, what, dir, cost) = (d.items.len(), d.what, d.dir, t.cost.say());
    // (the cache's size: every file's size asked for, 5 ms for the scenery's 2,354 pictures, so on a thread
    // in a live run)
    let say = move || {
        let cache = match disk {
            Some(dir) => {
                let (files, bytes) = folder_size(&dir);
                format!("; the disk cache {} has {files} pictures, {:.1} MB", dir.display(), bytes as f64 / 1048576.0)
            }
            None => "; no disk cache".to_string(),
        };
        println!("thumbs: {total} pictures of {what} in {} after {secs:.1} s: {rendered} rendered, {cached} from the disk cache, {icons} icons, {failed} missing{cache}; the frames' work: {cost}", dir.display());
    };
    if super::determinism::on() {
        say();
    } else {
        std::thread::spawn(say);
    }
}

/// Starts a job in slot `k`: its model prepared on the main thread (`prepare`) and built, then spawned
/// (`spawn_job`). A live run hands the build to a worker and keeps the slot (`Building`) till the result
/// comes in (`handle_results`); a repeating run builds it here and now (`build::bake_model`, the
/// archive's `SceneryBaker`). A model that can't be made gets the missing icon.
fn start(t: &mut Thumbs, commands: &mut Commands, make: &mut Makers, k: usize, thumb: Thumb, log: bool, det: bool) {
    let began = Instant::now();
    let lamps = t.lamps.get_or_insert_with(|| bf_viewer::level_scene::lamps_of(None, &mut make.buffers)).clone();
    let plan = match prepare(&thumb, make, t.held.as_ref()) {
        Ok(p) => p,
        Err(e) => {
            println!("thumbs: no picture of {thumb}: {e}");
            fail(t, thumb);
            return;
        }
    };
    let prep_ms = began.elapsed().as_secs_f32() * 1000.0;
    t.prep_estimate = (t.prep_estimate * 0.9).max(prep_ms / 1000.0);
    let held = match &plan {
        Plan::Piece(_) => t.held.as_ref().map(|h| h.id),
        Plan::Model(_) => None,
    };
    let job = Building { slot: k, thumb, began, prep_ms, held };
    if det {
        let built = match plan {
            Plan::Model(req) => build::bake_model(req),
            Plan::Piece(archetype) => match t.held.as_mut().map(|h| &mut h.baker) {
                Some(Baker::Here(baker)) => baker.bake(archetype, &lamps).map(|b| (b, build::Remap::default())),
                _ => Err("its archive isn't built on this thread".to_string()),
            },
        };
        spawn_job(t, commands, make, job, built, log);
        return;
    }
    t.ticket += 1;
    let ticket = t.ticket;
    match plan {
        Plan::Model(req) => t.workers.get_or_insert_with(build::Workers::new).build_model(ticket, req),
        Plan::Piece(archetype) => {
            let sent = match t.held.as_ref().map(|h| &h.baker) {
                Some(Baker::Thread(tx)) => tx.send(build::PieceRequest { ticket, archetype, lamps }).is_ok(),
                _ => false,
            };
            if !sent {
                println!("thumbs: no picture of {}: its archive's thread stopped", job.thumb);
                fail(t, job.thumb);
                return;
            }
        }
    }
    t.building.insert(ticket, job);
}

/// A job's model built (a worker's result, or `start`'s own in a repeating run): added to the app's
/// stores (`build::import`; a piece's materials go to its archive's remap, which its next pieces share
/// and so kept even for a picture with nothing to draw) and spawned in the job's slot: its root at the
/// slot's stage on the slot's layer, its parts under it, its cameras (made with the slot's first job, and
/// the lights with the first of all) framed on it (the frame a worker made of it, `frame`) and drawing
/// into two new images. A model with nothing to draw is marked so in the disk cache and gets the
/// missing icon, as does one that couldn't be built (a line says why).
fn spawn_job(t: &mut Thumbs, commands: &mut Commands, make: &mut Makers, job: Building, built: Result<(build::Baked, build::Remap), String>, log: bool) {
    let Building { slot: k, thumb, began, prep_ms, held } = job;
    let (baked, mut own) = match built {
        Ok(b) => b,
        Err(e) => {
            println!("thumbs: no picture of {thumb}: {e}");
            fail(t, thumb);
            return;
        }
    };
    let importing = Instant::now();
    let (view, near, points, worker_ms, meshes) = (baked.view, baked.near, baked.points, baked.ms, baked.meshes());
    let (parts, missed) = match held {
        Some(id) => match t.held.as_mut().filter(|h| h.id == id) {
            Some(h) => build::import(baked.shipment, &mut h.remap, make),
            // (its archive was let go or replaced meanwhile, which `hold_arrived` keeps from happening to a
            // piece in flight: the picture is asked for again)
            None => {
                println!("thumbs: {thumb}: its archive was let go or replaced while the piece was built, so it's asked for again");
                return;
            }
        },
        None if points > 0 => build::import(baked.shipment, &mut own, make),
        None => (vec![], 0),
    };
    if points == 0 {
        println!("thumbs: {thumb} has nothing to draw");
        // (marked so in the disk cache, as a picture read back blank is)
        if let Some(f) = disk_file(t, &make.game.0, &thumb) {
            t.write(Write::Mark { to: none_mark(&f) });
        }
        fail(t, thumb);
        return;
    }
    if missed > 0 {
        println!("thumbs: {thumb}: {missed} handles (a material's texture, or a part's material) didn't come across: the worker's shipment lacks them");
    }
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
    for (mesh, mat, at) in parts {
        let mut e = commands.spawn((Mesh3d(mesh), at, NotShadowCaster, layer.clone(), ChildOf(root)));
        match mat {
            Mat::Plain(m) => e.insert(MeshMaterial3d(m)),
            Mat::Level(m) => e.insert(MeshMaterial3d(m)),
        };
    }
    let place = Transform::from_translation(stage + view.translation).with_rotation(view.rotation);
    let projection = Projection::Perspective(PerspectiveProjection { fov: FOV, near, far: 100_000.0, aspect_ratio: 1.0 });
    if t.slots.len() <= k {
        t.slots.resize_with(k + 1, || None);
    }
    match t.slots[k].as_mut() {
        None => {
            let cameras = [false, true].map(|small_one| {
                let image = if small_one { small.clone() } else { big.clone() };
                let (tonemapping, exposure, _) = bf_viewer::level_scene::console_look();
                // (its AmbientLight comes next frame: `Slot`)
                commands.spawn((ThumbCamera, bf_viewer::scene::OffscreenView, Camera3d::default(), camera(k, small_one, image, true), projection.clone(), place,
                                tonemapping, exposure, Msaa::Sample4, NoIndirectDrawing, layer.clone(),
                                Name::new(format!("thumbnail camera {k}{}", if small_one { " (small)" } else { "" })))).id()
            });
            t.slots[k] = Some(Slot { cameras, job: None, lit: false });
        }
        Some(slot) => {
            for (c, cam) in slot.cameras.into_iter().enumerate() {
                let image = if c == 1 { small.clone() } else { big.clone() };
                commands.entity(cam).try_insert((camera(k, c == 1, image, true), projection.clone(), place));
            }
        }
    }
    let build_ms = began.elapsed().as_secs_f32() * 1000.0;
    if log {
        let main_ms = prep_ms + importing.elapsed().as_secs_f32() * 1000.0;
        println!("thumbs: building {thumb} in slot {k}: {build_ms:.1} ms from the request (the main thread's {main_ms:.1}: prepared in {prep_ms:.1}; a worker's {worker_ms:.1}), \
                  {meshes} meshes, {points} points");
    }
    if let Some(slot) = t.slots[k].as_mut() {
        slot.job = Some(Job { thumb, big, small, root, frames: 0, started: began, build_ms });
    }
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

/// What a job's model is built from, as the main thread prepares it (see the module notes): a piece of
/// the held archive (`held`, which must be its archive's) by its archetype, to be drawn with no lamps
/// (the archive's thread has the lamps); an object from the object tool's list, its geosets copied; a
/// character standing (`standing`: its pose is the main thread's, as it takes the app's game), its
/// geosets and its gun's moved. An object's or a character's materials come with it as a `Game` of its
/// own (`Game::material_subset`).
fn prepare(thumb: &Thumb, make: &mut Makers, held: Option<&Held>) -> Result<Plan, String> {
    match thumb {
        Thumb::Scenery { archive, archetype } => {
            held.filter(|h| h.name == *archive).ok_or_else(|| format!("{archive} isn't held"))?;
            Ok(Plan::Piece(*archetype))
        }
        Thumb::Object { group, key } => {
            let (model, rest) = super::testtools::object_model(&make.catalogue, group, *key).ok_or("not in the object list")?;
            // (a weapon side on: it lies on its side in the world, and is modelled pointing at -Z,
            // straight at the camera)
            let turn = if *group == "weapons" { Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2) } else { rest };
            let parts = model.parts.iter().map(|part| build::ModelPart {
                at: Some(Transform::from_rotation(turn) * Transform::from_translation(part.offset).with_rotation(part.rotation)),
                geosets: part.geosets.clone(),
            }).collect();
            Ok(Plan::Model(request(parts, &mut make.game.0)))
        }
        Thumb::Character(kind) => {
            let s = super::npc_ghost::standing(&make.game.0, *kind, None)?;
            let mut parts = vec![build::ModelPart { at: None, geosets: s.geosets }];
            if let Some((gun, hand)) = s.gun {
                for part in gun.parts {
                    parts.push(build::ModelPart { at: Some(Transform::from_matrix(hand * Mat4::from_rotation_translation(part.rotation, part.offset))), geosets: part.geosets });
                }
            }
            Ok(Plan::Model(request(parts, &mut make.game.0)))
        }
        Thumb::None | Thumb::Icon(_) | Thumb::Made { .. } => Err("not a model".into()),
    }
}

/// A model's request: its parts and the tables of the materials they wear.
fn request(parts: Vec<build::ModelPart>, game: &mut Game) -> build::ModelRequest {
    let ids: Vec<u32> = parts.iter().flat_map(|p| p.geosets.iter().map(|g| g.material)).collect();
    build::ModelRequest { game: game.material_subset(&ids), parts }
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
/// markers (play_settings.rs `test_run`: BF_CAPTURE, BF_BACKGROUND, the BF_TEST_ hooks ...), or this
/// module's own (`own_markers`).
fn test_run() -> bool {
    let vars: Vec<(String, String)> = std::env::vars_os().map(|(k, v)| (k.to_string_lossy().to_ascii_uppercase(), v.to_string_lossy().into_owned()))
        .collect();
    super::settings::test_run(&super::settings::Env::current()).is_some() || own_markers(&vars)
}

/// The thumbnails' own test-run markers among a run's variables (names in capitals): any BF_EDITOR_
/// hook, or BF_SETTINGS set (play_settings.rs FILE_HOOK; empty is unset there too). An agent's run
/// with none of the settings' markers (a sound or an input check) sets BF_SETTINGS=none to leave the
/// player's settings alone, and so leaves their cache alone too.
fn own_markers(vars: &[(String, String)]) -> bool {
    vars.iter().any(|(k, v)| (k == super::settings::FILE_HOOK && !v.trim().is_empty()) || k.starts_with("BF_EDITOR_"))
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
        Thumb::None | Thumb::Icon(_) | Thumb::Made { .. } => return None,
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
pub(super) fn picture_image(rgba: Vec<u8>, size: u32, usage: RenderAssetUsages) -> Image {
    Image::new(Extent3d { width: size, height: size, depth_or_array_layers: 1 }, TextureDimension::D2, rgba, TextureFormat::Rgba8UnormSrgb, usage)
}

/// An sRGB RGBA picture `from` px square made `to` px square: each texel the average of what it covers
/// (in linear light).
pub(super) fn shrink(rgba: &[u8], from: u32, to: u32) -> Vec<u8> {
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
/// then renamed, so a run stopped meanwhile leaves no half file; a file copied; or a mark (an empty
/// file) made.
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
        Write::Mark { to } => {
            if let Some(dir) = to.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            if let Err(e) = std::fs::write(&to, []) {
                println!("thumbs: couldn't write {}: {e}", to.display());
            }
        }
    }
}

/// How many pictures (PNG files) a folder holds, all its folders down, and the bytes of every file
/// (the marks of pictures with nothing to draw are empty).
fn folder_size(dir: &Path) -> (usize, u64) {
    let Ok(entries) = std::fs::read_dir(dir) else { return (0, 0) };
    entries.flatten().fold((0, 0), |(n, b), e| match e.metadata() {
        Ok(m) if m.is_dir() => {
            let (n2, b2) = folder_size(&e.path());
            (n + n2, b + b2)
        }
        Ok(m) => (n + e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("png")) as usize, b + m.len()),
        Err(_) => (n, b),
    })
}

// ---------------------------------------------------------------------------------------------
// The icons

/// The signed distance from `p` to a circle (centre `c`, radius `r`) in the icon's square (0 to 1
/// across and down; less than 0 inside, as for every shape here).
fn circle(p: Vec2, c: Vec2, r: f32) -> f32 {
    p.distance(c) - r
}

/// The distance from `p` to the segment from `a` to `b` (never below 0: less a radius `r`, it's the
/// signed distance to a capsule, a stroke 2r wide, as the icons draw their lines).
fn segment(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let (pa, ba) = (p - a, b - a);
    let h = (pa.dot(ba) / ba.dot(ba).max(1e-9)).clamp(0.0, 1.0);
    (pa - ba * h).length()
}

/// The signed distance from `p` to a box square to the picture: its centre `c` and half its size
/// `half` (its outline, as `.abs()` less a width).
fn boxed(p: Vec2, c: Vec2, half: Vec2) -> f32 {
    let d = (p - c).abs() - half;
    d.max(Vec2::ZERO).length() + d.x.max(d.y).min(0.0)
}

/// The signed distance from `p` to a polygon of corners `v` in order (either way round): the nearest
/// edge's distance, less than 0 inside (by the crossings of a line from `p`).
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

    /// A picture is blank under one inked texel in BLANK_SHARE: the bare background, a speck (163
    /// texels, h_0834c24b's 106 among them) and a near-background shade (BLANK_LEVELS off) are blank;
    /// 164 inked texels (h_0c318d44's railing has 226) and an icon are not. The blank mark is cached
    /// beside the picture's file.
    #[test]
    fn blank_pictures() {
        let texels = (THUMB_PX * THUMB_PX) as usize;
        let [r, g, b] = BACKGROUND;
        let slate: Vec<u8> = [r, g, b, 255].repeat(texels);
        assert!(blank(&slate));
        let inked = |n: usize, ink: [u8; 3]| -> Vec<u8> {
            let mut px = slate.clone();
            for p in px.chunks_exact_mut(4).take(n) {
                p[..3].copy_from_slice(&ink);
            }
            px
        };
        assert!(blank(&inked(163, [200, 180, 150])));
        assert!(!blank(&inked(164, [200, 180, 150])));
        assert!(blank(&inked(texels, [r + BLANK_LEVELS, g, b - BLANK_LEVELS])));
        assert!(!blank(&inked(texels, [r, g + BLANK_LEVELS + 1, b])));
        assert!(!blank(&draw_icon(Icon::Missing, THUMB_PX)));
        assert_eq!(none_mark(Path::new("thumbs/v1-0/scenery/m01_a/f73266de.png")), Path::new("thumbs/v1-0/scenery/m01_a/f73266de.none"));
    }

    /// Past RESIDENT the least recently asked for go first, of those asked for in the same frame the
    /// first kept, and never one asked for this frame (the clock less 1) or kept this frame (the clock).
    #[test]
    fn eviction_is_ordered() {
        let mut t = Thumbs { clock: 100, ..default() };
        let piece = |k: u32| Thumb::Scenery { archive: "m01_a".into(), archetype: k };
        // (RESIDENT - 4 asked for this frame, 2 kept this frame, and 5 older ones kept in another order
        // than their keys: 3 past RESIDENT)
        for k in 0..RESIDENT as u32 - 4 {
            t.pics.insert(piece(k), Pic { big: default(), small: default(), used: 99, made: k as u64 });
        }
        for k in 0..2u32 {
            t.pics.insert(piece(5000 + k), Pic { big: default(), small: default(), used: 100, made: 900 + k as u64 });
        }
        for (k, used, made) in [(9000u32, 50u64, 7u64), (9001, 50, 3), (9002, 50, 5), (9003, 40, 9), (9004, 60, 1)] {
            t.pics.insert(piece(k), Pic { big: default(), small: default(), used, made });
        }
        evict(&mut t);
        assert_eq!(t.pics.len(), RESIDENT);
        // (40 first, then the two of 50 kept first: made 3 and 5)
        for gone in [9003, 9001, 9002] {
            assert!(!t.pics.contains_key(&piece(gone)), "h_{gone:08x} stays");
        }
        for kept in [9000, 9004, 5000, 5001, 0] {
            assert!(t.pics.contains_key(&piece(kept)), "h_{kept:08x} went");
        }
        // (with nothing old enough to go, nothing goes)
        let mut t = Thumbs { clock: 100, ..default() };
        for k in 0..RESIDENT as u32 + 5 {
            t.pics.insert(piece(k), Pic { big: default(), small: default(), used: 99, made: k as u64 });
        }
        evict(&mut t);
        assert_eq!(t.pics.len(), RESIDENT + 5);
    }

    /// A run with BF_SETTINGS set (none or a file) or a BF_EDITOR_ hook is a test run (no disk cache
    /// unless BF_THUMB_DIR names one); BF_SETTINGS empty, and a run with only the plain switches
    /// (BF_MAP, BF_MUTE, BF_THUMB_LOG), are not.
    #[test]
    fn the_cache_markers() {
        let vars = |pairs: &[(&str, &str)]| pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect::<Vec<_>>();
        assert!(own_markers(&vars(&[("BF_MAP", "flat"), ("BF_SETTINGS", "none")])));
        assert!(own_markers(&vars(&[("BF_SETTINGS", "C:/tests/settings.toml")])));
        assert!(own_markers(&vars(&[("BF_EDITOR_TOOL", "0.3,scenery")])));
        assert!(!own_markers(&vars(&[("BF_SETTINGS", "  ")])));
        assert!(!own_markers(&vars(&[("BF_MAP", "flat"), ("BF_MUTE", "1"), ("BF_THUMB_LOG", "1")])));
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

    /// The frames' cost: the worst, and how many went over 4 ms and over 8 (a frame of exactly 4 or 8 is
    /// not over), as the log and the dump's line say them.
    #[test]
    fn the_cost_counts_frames_over_4_and_8_ms() {
        let mut c = Cost::default();
        assert_eq!(c.say(), "worst 0.0 ms, 0 frames over 4 ms, 0 over 8");
        for ms in [0.5, 4.0, 4.1, 7.9, 8.0, 8.1, 27.6] {
            c.add(ms);
        }
        assert_eq!((c.over4, c.over8), (5, 2));
        assert_eq!(c.worst, 27.6);
        assert_eq!(c.say(), "worst 27.6 ms, 5 frames over 4 ms, 2 over 8");
    }

    /// The budget's rules for a frame whose work has gone on a given time (the `_at` forms, which hold no
    /// clock: a test thread that's paused can't change what they say). A live frame fits an item that
    /// takes less than what's left of FRAME_BUDGET and lacks the room for one that takes more, and is
    /// over once its work has run that long; a repeating run's is never over or short, however long it
    /// has run.
    #[test]
    fn the_budget_is_timed_only_in_a_live_run() {
        let ms = |x: f32| x / 1000.0;
        assert!(!Budget::lacks_at(false, 0.0, 0.0) && !Budget::lacks_at(false, 0.0, FRAME_BUDGET * 0.5));
        assert!(Budget::lacks_at(false, 0.0, FRAME_BUDGET * 2.0));
        // (1 ms in, 2 ms of room: an item of 1.5 fits, one of 2.5 doesn't)
        assert!(!Budget::lacks_at(false, ms(1.0), ms(1.5)) && Budget::lacks_at(false, ms(1.0), ms(2.5)));
        // (over once the work has run the budget out: 3 ms of it is all there is, 3.1 is over)
        assert!(!Budget::lacks_at(false, ms(2.9), 0.0) && Budget::lacks_at(false, ms(3.1), 0.0));
        assert!(Budget::lacks_at(false, FRAME_BUDGET + 0.05, 0.0));
        // (a repeating run's frame is never over, or short of room)
        assert!(!Budget::lacks_at(true, 1.0, 0.0) && !Budget::lacks_at(true, 0.0, 10.0));
    }

    /// A start waits for a frame with room for its preparation, but a long one starts in a light frame
    /// (START_CAP: the heaviest character's pose takes up to 2.7 ms, over what's left of the budget in
    /// all but a frame that has used under a third of it), and a share of the budget is the dump's
    /// (`spent_at`: its items stop once the frame has used the share, counted from the frame's start).
    #[test]
    fn a_long_preparation_starts_in_a_light_frame() {
        let ms = |x: f32| x / 1000.0;
        // (nothing used: any estimate starts, one over START_CAP counted as START_CAP)
        for estimate in [ms(0.1), START_CAP, ms(3.4), 1.0] {
            assert!(Budget::allows_start_at(false, 0.0, estimate), "{estimate}");
        }
        // (1.5 ms used, 1.5 left: 2 ms of preparation and a longer one's 2 don't start, a short one does)
        let used = FRAME_BUDGET - START_CAP + ms(0.5);
        assert!(!Budget::allows_start_at(false, used, ms(3.4)) && !Budget::allows_start_at(false, used, START_CAP) && Budget::allows_start_at(false, used, ms(0.1)));
        // (0.5 ms used: the 2 ms one fits, the 3.4 ms one, held to 2, fits too)
        assert!(Budget::allows_start_at(false, ms(0.5), START_CAP) && Budget::allows_start_at(false, ms(0.5), ms(3.4)));
        // (the dump's share: under it more items, over it none)
        assert!(!Budget::spent_at(false, 0.0, 0.5) && !Budget::spent_at(false, FRAME_BUDGET * DUMP_SHARE - ms(0.05), DUMP_SHARE));
        assert!(Budget::spent_at(false, FRAME_BUDGET * DUMP_SHARE + ms(0.05), DUMP_SHARE));
        // (a repeating run's starts are never held back by the time)
        assert!(Budget::allows_start_at(true, 1.0, 0.0034) && !Budget::spent_at(true, 1.0, DUMP_SHARE));
    }

    /// The methods read the clock and give it to those rules: a frame that began in the future has used
    /// none of the budget (`elapsed` doesn't go below zero), however long the test thread is paused; one
    /// that began a second ago is over it and spent (the time only goes on); a repeating run's is
    /// neither.
    #[test]
    fn the_budget_asks_the_clock() {
        let ago = |secs: f32| Instant::now().checked_sub(std::time::Duration::from_secs_f32(secs)).expect("the clock has run that long");
        let fresh = Budget { began: Instant::now() + std::time::Duration::from_secs(3600), det: false };
        assert_eq!(fresh.used(), 0.0);
        assert!(!fresh.over() && !fresh.lacks(FRAME_BUDGET * 0.5) && fresh.lacks(FRAME_BUDGET * 2.0));
        assert!(fresh.allows_start(0.0034) && !fresh.spent(DUMP_SHARE));
        let late = Budget { began: ago(1.0), det: false };
        assert!(late.over() && late.lacks(0.0) && late.spent(DUMP_SHARE) && !late.allows_start(0.0));
        let det = Budget { began: ago(1.0), det: true };
        assert!(!det.over() && !det.lacks(10.0) && !det.spent(DUMP_SHARE) && det.allows_start(1.0));
    }

    /// A file a write was sent for is in the cache for a dump's copy before the writer thread has made
    /// it (`in_cache`; the writer does its writes in the order sent, so the copy comes after the
    /// picture): the tester's repeating dump found the picture of a piece it had just rendered missing
    /// on the disk and rendered it again.
    #[test]
    fn a_write_sent_is_in_the_cache_before_it_is_done() {
        let mut t = Thumbs::default();
        let file = PathBuf::from("thumbs/v1-0/scenery/m01_a/0513f18c.png");
        assert!(!t.in_cache(&file));
        t.note_written(&Write::Png { rgba: vec![], size: 0, to: vec![file.clone(), PathBuf::from("dump/0001_x.png")] });
        assert!(t.in_cache(&file) && t.in_cache(Path::new("dump/0001_x.png")));
        let mark = none_mark(Path::new("thumbs/v1-0/scenery/m01_a/f73266de.png"));
        assert!(!t.in_cache(&mark));
        t.note_written(&Write::Mark { to: mark.clone() });
        assert!(t.in_cache(&mark));
        // (a file on the disk is in it, written by this run or not)
        assert!(t.in_cache(Path::new("Cargo.toml")));
    }

    /// An archive read that comes in while pieces of the held archive are being built waits for them (a
    /// model being built has no archive and doesn't hold it up), the held archive staying meanwhile; one
    /// that failed changes no held archive and is taken at once.
    #[test]
    fn a_new_archive_waits_for_the_held_ones_pieces() {
        let (tx, _rx) = mpsc::channel();
        let held = |name: &str, id: u64| Held { name: name.into(), id, baker: Baker::Thread(tx.clone()), remap: build::Remap::default() };
        let building = |held: Option<u64>| Building { slot: 0, thumb: Thumb::Scenery { archive: "m01_a".into(), archetype: 5 }, began: Instant::now(), prep_ms: 0.0, held };
        let mut t = Thumbs { held: Some(held("m01_a", 1)), ..default() };
        t.loading = Some(Loading { id: 2, tx: tx.clone() });
        t.arrived = Some(Arrived { id: 2, name: "m02_b".into(), result: Ok(()), ms: 60.0 });
        t.building.insert(7, building(Some(1)));
        t.building.insert(8, building(None));
        assert!(t.pieces_in_flight());
        hold_arrived(&mut t, false);
        assert_eq!(t.held.as_ref().map(|h| h.id), Some(1));
        assert!(t.arrived.is_some() && t.loading.is_some());
        t.building.remove(&7);
        assert!(!t.pieces_in_flight());
        hold_arrived(&mut t, false);
        assert_eq!(t.held.as_ref().map(|h| (h.id, h.name.as_str())), Some((2, "m02_b")));
        assert!(t.arrived.is_none() && t.loading.is_none());
        // (a read that failed: the held archive stays, the archive is marked bad, at once)
        t.building.insert(9, building(Some(2)));
        t.loading = Some(Loading { id: 3, tx: tx.clone() });
        t.arrived = Some(Arrived { id: 3, name: "m03_a".into(), result: Err("no such archive".into()), ms: 5.0 });
        hold_arrived(&mut t, false);
        assert_eq!(t.held.as_ref().map(|h| h.id), Some(2));
        assert!(t.arrived.is_none() && t.loading.is_none() && t.bad_archives.contains("m03_a"));
    }

    /// A slot is free with no job rendering in it and none being built for it (a `Building` keeps its
    /// slot, which has no cameras yet if it's the first job there), and one never made is free.
    #[test]
    fn a_slot_is_kept_by_the_job_built_for_it() {
        let thumb = || Thumb::Object { group: "pickups", key: 1 };
        let mut t = Thumbs::default();
        assert!(t.slot_free(0) && t.slot_free(SLOTS - 1));
        t.slots = vec![Some(Slot { cameras: [Entity::PLACEHOLDER; 2], job: None, lit: true }), None];
        assert!(t.slot_free(0) && t.slot_free(1));
        t.building.insert(7, Building { slot: 1, thumb: thumb(), began: Instant::now(), prep_ms: 0.0, held: None });
        assert!(t.slot_free(0) && !t.slot_free(1));
        t.building.clear();
        assert!(t.slot_free(1));
        let job = Job { thumb: thumb(), big: default(), small: default(), root: Entity::PLACEHOLDER, frames: 0, started: Instant::now(), build_ms: 0.0 };
        t.slots[0].as_mut().expect("slot 0").job = Some(job);
        assert!(!t.slot_free(0) && t.slot_free(1));
    }
}
