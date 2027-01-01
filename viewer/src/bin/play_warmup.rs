//! A level's start behind the LOADING screen (#311).
//!
//! What the game does: its LOADING screen hides the load, so the level is whole when it shows
//! (the tutorial and deathmatch takes in todo/ never show an unfinished one). What the demo did:
//! `finish_loading` (play_menu.rs) ends the front end's LOADING as soon as the map's data is read,
//! and the level is spawned on the next frame, but Bevy only draws a mesh once the render
//! pipeline for its material has compiled, and compiles each one on a worker thread the first
//! time a mesh of that kind is queued. For the first level of a session (the compiled pipelines
//! stay for the rest of it) the first ~0.7-1 s showed the character and the HUD, whose pipelines
//! are small and quick, over the sky's flat clear colour with the terrain still missing.
//! BF_CAPTURE hid it: its warm-up waits for the character, so a capture's first frames came late.
//!
//! The fix: keep the LOADING screen up until the render world has nothing waiting to compile.
//! A **cover** (a black full-window node over everything, with the LOADING ring and word as the
//! front end draws them, `menu::spawn_loading_art`) goes up as the map starts (`AppState::Playing`
//! entered) and the game clock is held (`PAUSE_LOADING`: the level's script and the AI start when
//! the screen goes, not behind it). The render world's `probe` counts the pipelines still
//! queued or being compiled (`PipelineCache::waiting_pipelines`) and how many there are in all;
//! the cover goes once the count has been zero and the total unchanged for `STABLE_FRAMES`
//! frames in a row, and at least `MIN_FRAMES` frames after the map started (the level's first
//! materials are queued over its first frames). It also goes, whatever the count says, after
//! `GIVE_UP` s in which the render world got no further, and after `HARD_END` s in all (`Patience`).
//!
//! Details found in the review rounds:
//!  - The cover is UI, and bevy_ui's own pipeline (`ui_pipeline`) compiles on the first UI node drawn:
//!    from the front end it is there already (its LOADING screen compiled it), but on a start with
//!    no front end before it (`BF_MAP`, `--test`) it compiled while the level was already drawn, so
//!    the cover was missing for 0-14 frames and the level or the sky's blue showed (seen in a
//!    failing run's render-world log: `ui_pipeline: creating` for the first three frames). The probe
//!    reports it (`ui_ready`); until it has compiled the main camera is held inactive (its frames
//!    don't count towards the wait) and the clear colour is black while the cover is up (what the
//!    map's setup chose is put back when it goes): the first frames are black, then the ring.
//!  - The cover holds the clock through `PAUSE_LOADING`, but `read_input` (play.rs) is not stopped
//!    by that bit, only by a menu's: the test hooks' steering and the first turn are worked out
//!    behind the cover as they were behind the capture's warm-up, so the first frames of a capture
//!    equal the ones with no cover (a tutorial `BF_TEST_GOTO` capture: mean luma difference 0.00
//!    in all 14 frames; with the input stopped it was 10.9, 9.9, 7.1, 1.7 ... down to 0 by frame 7).
//!
//! The game's own timing isn't known (no take shows its load past the first LOADING screen), so
//! the numbers are guesses: a few frames of margin, which the captures in menu.md's
//! "Verified" showed enough (no blue frame after the cover; the first level's wait 0.45-1.2 s, a
//! later level's the 6-frame minimum, 0.17 s), and time-outs far longer than any wait seen.
//!
//! What follows the cover (#266): the game's level start (FUN_0007f960) ends with a 1 s fade from
//! black on the app's clock, so the screen stays black under the cover (play_mission.rs
//! `Fade::waiting`, its node opaque from the map's first frame) and the fade starts as the cover
//! goes and the held clock is let go: the level comes out of black over one second of the game's
//! clock, and the title card's clock (play_title.rs) starts with it.
//!
//! **The uploads** (#1058; viewer/docs/testtools/memory.md): a map's images, all new on its first frame, go to
//! the graphics card `UPLOAD` bytes a frame while the cover is up, and the cover waits for them. In one frame,
//! as bevy sends them by default, mp1's 520 images are thousands of copies in one command buffer, and wgpu
//! records each frame's in whichever of its command pools comes up: a pool grows to the most it ever held and the
//! driver never gets that back (wgpu-hal's vulkan/command.rs `reset_all` resets a pool without releasing it), so
//! nearly every restart blew up one more of them. In smaller frames each pool stays smaller. Once the cover has gone
//! there is no limit: a picture first needed in play is there in its frame, as before. And a run that is made to repeat
//! (BF_CAPTURE) has none at all: with one it didn't repeat (play_determinism.rs).
//! The meshes' bytes aren't held back: bevy copies all of them in their first frame, limit or not (bevy_render's
//! mesh/allocator.rs, `allocate_and_free_meshes`). What waits behind the images is a mesh's record (`RenderMesh`), without
//! which it isn't drawn: its bytes count against the limit as if they were sent then, so a map with many meshes takes
//! more frames for them.
//!
//! Test hooks: `BF_WARMUP_LOG=1` prints when the cover goes up and comes down and how long the
//! wait was and how many pipelines the level needed; `BF_CAPTURE_EARLY=1` (play.rs `capture`)
//! captures from the map's first frame instead of after the warm-up, so the cover shows in
//! the frames; without it a capture starts once the cover has gone (and so at the fade's
//! start: `BF_NO_FADE=1` leaves the fade out, play_mission.rs).

use bevy::prelude::*;
use bevy::render::render_asset::{reset_render_asset_bytes_per_frame, RenderAssetBytesPerFrame, RenderAssetBytesPerFrameLimiter};
use bevy::render::{render_resource::PipelineCache, Render, RenderApp, RenderSet};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;

use super::menu;
use super::{AppState, MainCamera, PAUSE_LOADING};

/// Frames the cover stays up at least once the map has started: the level's entities reach the
/// render world on the first, and the pipelines for them are queued over the next few. A guess
/// (not measured past the first runs' frames).
const MIN_FRAMES: u32 = 6;
/// Frames in a row with nothing compiling and no new pipeline before the level counts as ready.
/// A guess: it only has to outlast the frames between queueing a pipeline and the next one.
const STABLE_FRAMES: u32 = 4;
/// How much of a starting map's images goes to the graphics card in a frame, bytes (see the module notes, for its
/// meshes too; bevy stops after the one that passes it). Reloaded's own, from the driver's memory measured at each stage of
/// the frame: over 16 restarts of mp1 sending the images added 17 to 21 MB to it with no limit, 6 at 8 MB a frame, 3 at
/// 4, 2 at 2 and 1 at 1, and a restart's cover stayed up 6, 10, 15, 25 and 40 frames. Over 41 restarts it was 39 MB with
/// no limit and 4 at 4 MB a frame.
const UPLOAD: usize = 4 << 20;
/// Seconds without the render world getting any further after which the cover goes whatever it says
/// (a pipeline that never finishes, a window with no GPU to count): no reason to wait this long is
/// known, so it is long. Until #1058 it was counted from the map's start, the frame the map loads in
/// included: with other programs busy that one took 17.6 s on sdm_e34, and the cover went after it.
const GIVE_UP: f32 = 15.0;
/// Seconds after which the cover goes though the render world still gets further, so that it can't
/// stay up for good (something that sends an image of `UPLOAD` bytes every frame, say). A guess: at
/// `LONGEST_FRAME` a frame it leaves 120 of them, and a restart needs 15 (mp1) to 33 (the campaign's
/// e34). A run's first start has taken 204, in 6.7 s.
const HARD_END: f32 = 120.0;
/// The most one frame counts for in those two, s. The frame the map loads in, a hitch or a PC that
/// slept is one frame, in which the render world had one chance to get further. A guess: a frame of
/// the wait took 0.25 s at most on average on a busy PC (sdm_e34's 22 in under 5.6 s).
const LONGEST_FRAME: f32 = 1.0;
/// The cover's draw order: over every HUD and menu layer (the highest is the console's 200,
/// play_mission.rs `CONSOLE_Z`).
const COVER_Z: i32 = 1000;

/// What the render world tells the main one each frame (both hold the same `Arc`): the pipelines
/// waiting (queued or being compiled), how many there are, and for how many frames in a row
/// nothing was waiting and the total hadn't changed. The editor's thumbnails read it too
/// (play_thumbs.rs: a picture is done once its pipelines have compiled).
#[derive(Resource, Clone, Default)]
pub(super) struct Probe {
    inner: Arc<ProbeData>,
}

impl Probe {
    /// For how many frames in a row the render world has had no pipeline waiting and no new one
    /// (as of the last frame it ran).
    pub(super) fn settled(&self) -> u32 {
        self.inner.stable.load(Ordering::Relaxed)
    }
}

/// See `Probe`.
#[derive(Default)]
struct ProbeData {
    waiting: AtomicU32,
    total: AtomicU32,
    stable: AtomicU32,
    /// the total last frame (the stable count starts over when it changes)
    last_total: AtomicU32,
    /// the frames in which the render world got further (`Patience`)
    steps: AtomicU32,
    /// the UI's pipeline has compiled (the cover can be drawn)
    ui_ready: AtomicBool,
}

impl ProbeData {
    /// The end of a frame of the render world's: the pipelines waiting and in all, and whether it sent all it may of
    /// the map's images (`UPLOAD`). Such a frame counts as one still waiting: there may be more to send, and
    /// materials to come with it. It got further if it did that, or if either count changed.
    fn frame(&self, waiting: u32, total: u32, sending: bool) {
        let before = (self.waiting.swap(waiting, Ordering::Relaxed), self.last_total.swap(total, Ordering::Relaxed));
        self.total.store(total, Ordering::Relaxed);
        if waiting == 0 && before.1 == total && !sending {
            self.stable.fetch_add(1, Ordering::Relaxed);
        } else {
            self.stable.store(0, Ordering::Relaxed);
        }
        if sending || before != (waiting, total) {
            self.steps.fetch_add(1, Ordering::Relaxed);
        }
    }
}

/// How long the cover has waited, as `GIVE_UP` and `HARD_END` count it: a frame is `LONGEST_FRAME` at most.
#[derive(Default)]
struct Patience {
    /// seconds in all
    waited: f32,
    /// seconds since the render world last got further
    still: f32,
    /// its count of the frames in which it did (`ProbeData::steps`), as last seen
    steps: u32,
}

impl Patience {
    /// A frame of the wait, `seconds` after the last one, with the render world's count as it is now: why the cover
    /// has waited long enough, if it has.
    fn frame(&mut self, seconds: f32, steps: u32) -> Option<End> {
        let seconds = seconds.min(LONGEST_FRAME);
        self.waited += seconds;
        self.still = if steps == self.steps { self.still + seconds } else { 0.0 };
        self.steps = steps;
        if self.still >= GIVE_UP {
            Some(End::Still)
        } else {
            (self.waited >= HARD_END).then_some(End::TooLong)
        }
    }
}

/// Why the cover goes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum End {
    /// The level is ready to be seen.
    Ready,
    /// The render world got no further for `GIVE_UP` s.
    Still,
    /// `HARD_END` s have gone by.
    TooLong,
}

impl End {
    /// What BF_WARMUP_LOG says of it after the counts.
    fn said(self) -> &'static str {
        match self {
            End::Ready => "",
            End::Still => ", gave up: nothing new for too long",
            End::TooLong => ", gave up: too long in all",
        }
    }
}

/// The cover's state while a map starts: its entity, how many frames and seconds the wait has
/// lasted (the game's clock is held meanwhile, so these are the app's own; the seconds are the
/// machine's, from `started`: under a capture the app's clock steps by the capture's step a frame,
/// play_determinism.rs, and the time-outs are on how long the render world takes).
#[derive(Resource, Default)]
struct Cover {
    entity: Option<Entity>,
    frames: u32,
    seconds: f32,
    /// what the time-outs count
    patience: Patience,
    /// the machine's clock when the wait began
    started: Option<std::time::Instant>,
    log: bool,
    /// the clear colour the map's setup chose, put back when the cover goes
    clear: Color,
    /// `clear` has been taken (the first frame of the wait)
    saved: bool,
}

impl Cover {
    /// A frame of the wait, `seconds` after the last one (the first: after the map started, so the frame it loaded
    /// in): why the cover goes now, if it does.
    fn frame(&mut self, seconds: f32, p: &ProbeData) -> Option<End> {
        let ui_ready = p.ui_ready.load(Ordering::Relaxed);
        if ui_ready {
            self.frames += 1;
        }
        let out = self.patience.frame(seconds, p.steps.load(Ordering::Relaxed));
        if ui_ready && self.frames >= MIN_FRAMES && p.stable.load(Ordering::Relaxed) >= STABLE_FRAMES {
            return Some(End::Ready);
        }
        out
    }
}

/// Render world, every frame: the pipeline cache's counts into the `Probe` (after the frame's
/// pipeline queue has been processed, `RenderSet::Cleanup`), and whether it sent all it may (`ProbeData::frame`).
fn probe(cache: Res<PipelineCache>, probe: Res<Probe>, uploads: Res<RenderAssetBytesPerFrameLimiter>) {
    // the UI's own pipeline (bevy_ui's, labelled "ui_pipeline") has compiled: until it has, nothing
    // of the cover can be drawn (it compiles on the first UI node drawn, so on a start that
    // comes with no front end before it, `BF_MAP` or `--test`, it is a first-use compile like
    // the level's)
    let ui_ready = cache.pipelines().any(|p| matches!(p.state, bevy::render::render_resource::CachedPipelineState::Ok(_))
        && matches!(&p.descriptor, bevy::render::render_resource::PipelineDescriptor::RenderPipelineDescriptor(d) if d.label.as_deref() == Some("ui_pipeline")));
    probe.inner.ui_ready.store(ui_ready, Ordering::Relaxed);
    let sending = uploads.max_bytes.is_some_and(|most| uploads.bytes_written.load(Ordering::Relaxed) >= most);
    probe.inner.frame(cache.waiting_pipelines().count() as u32, cache.pipelines().count() as u32, sending);
}

/// One cover: black over the window with the LOADING ring and word (when the front end's art is
/// there), drawn through the default UI camera (the heat camera).
fn spawn_cover(commands: &mut Commands, assets: Option<&menu::Assets2>, k: f32) -> Entity {
    let root = commands.spawn((Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0),
                                      justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
                               BackgroundColor(Color::BLACK), GlobalZIndex(COVER_Z), Name::new("loading cover"))).id();
    if let Some(assets) = assets {
        let screen = commands.spawn((Node { width: Val::Px(640.0 * k), height: Val::Px(480.0 * k), ..default() }, ChildOf(root))).id();
        menu::spawn_loading_art(commands, assets, screen, k);
    }
    root
}

/// The map has started: hold the game's clock and put the cover up (the LOADING screen the front
/// end took down as the map's data arrived), with the ring when the front end's art is there (a
/// map started with `BF_MAP` installs the front end's art too, `play.rs`: the ring is there).
fn begin(mut commands: Commands, mut cover: ResMut<Cover>, probe: Res<Probe>, assets: Option<Res<menu::Assets2>>,
         window: Query<&Window, With<bevy::window::PrimaryWindow>>, mut uploads: ResMut<RenderAssetBytesPerFrame>) {
    super::set_paused(PAUSE_LOADING, true);
    uploads.max_bytes = (!super::determinism::on()).then_some(UPLOAD);
    probe.inner.stable.store(0, Ordering::Relaxed);
    let size = window.single().map(|w| w.size()).unwrap_or(Vec2::new(640.0, 480.0));
    // (the 640 x 480 screen the ring is laid out on, fitted to the window as the front end's
    // UI scale does)
    let k = (size.x / 640.0).min(size.y / 480.0).max(0.01);
    let root = spawn_cover(&mut commands, assets.as_deref(), k);
    cover.entity = Some(root);
    cover.saved = false;
    cover.frames = 0;
    cover.seconds = 0.0;
    cover.patience = Patience { steps: probe.inner.steps.load(Ordering::Relaxed), ..default() };
    cover.started = Some(std::time::Instant::now());
    cover.log = std::env::var("BF_WARMUP_LOG").is_ok();
    if cover.log {
        println!("warmup: cover up");
    }
}

/// Each frame of the wait: the cover comes down once the render world is ready (see the module
/// notes), and the game's clock goes on.
fn wait(mut commands: Commands, mut cover: ResMut<Cover>, probe: Res<Probe>, time: Res<Time<Real>>, mut clear: ResMut<ClearColor>,
        mut main: Query<&mut Camera, With<MainCamera>>, mut uploads: ResMut<RenderAssetBytesPerFrame>) {
    let Some(entity) = cover.entity else { return };
    // the clear colour black while the cover is up, the map's own kept for when it goes (and
    // followed if it changes)
    if !cover.saved || clear.0 != Color::BLACK {
        cover.clear = clear.0;
        cover.saved = true;
        clear.0 = Color::BLACK;
    }
    // the level isn't drawn until the UI's own pipeline has compiled, since it compiles on the first
    // UI node drawn: on a start with no front end before it (`BF_MAP`, `--test`) the cover itself
    // was missing for 1-9 frames and the level or the sky's blue showed (#311 tester); the main
    // camera waits (its frames, and the count of them below, from the frame the UI can be drawn),
    // so the first frames are the black clear colour, then the ring. From the front end the
    // pipeline is there already (its LOADING screen compiled it): no wait.
    let ui_ready = probe.inner.ui_ready.load(Ordering::Relaxed);
    for mut camera in &mut main {
        if camera.is_active != ui_ready {
            camera.is_active = ui_ready;
        }
    }
    let before = cover.seconds;
    cover.seconds = cover.started.map_or(before + time.delta_secs(), |t| t.elapsed().as_secs_f32());
    let (seconds, p) = (cover.seconds - before, &probe.inner);
    if let Some(end) = cover.frame(seconds, p) {
        if cover.log {
            println!("warmup: cover down after {} frames, {:.2} s ({} pipelines, {} waiting{})", cover.frames, cover.seconds,
                     p.total.load(Ordering::Relaxed), p.waiting.load(Ordering::Relaxed), end.said());
        }
        commands.entity(entity).try_despawn();
        for mut camera in &mut main {
            camera.is_active = true;
        }
        cover.entity = None;
        clear.0 = cover.clear;
        uploads.max_bytes = None;
        super::set_paused(PAUSE_LOADING, false);
    }
}

/// The map ends (or the app leaves it) while the cover is up: it goes, the clock is let go and the uploads' limit
/// with them.
fn end(mut commands: Commands, mut cover: ResMut<Cover>, mut clear: ResMut<ClearColor>, mut main: Query<&mut Camera, With<MainCamera>>,
       mut uploads: ResMut<RenderAssetBytesPerFrame>) {
    uploads.max_bytes = None;
    if let Some(e) = cover.entity.take() {
        for mut camera in &mut main {
            camera.is_active = true;
        }
        // (try: the map's teardown may have taken it already)
        commands.entity(e).try_despawn();
        clear.0 = cover.clear;
    }
    super::set_paused(PAUSE_LOADING, false);
}

/// The plugin: the probe in the render world, the cover on entering and leaving a map.
pub fn plugin(app: &mut App) {
    let shared = Probe::default();
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render.insert_resource(shared.clone()).add_systems(Render, probe.in_set(RenderSet::Cleanup).before(reset_render_asset_bytes_per_frame));
    }
    app.insert_resource(shared)
        .init_resource::<Cover>()
        .add_systems(OnEnter(AppState::Playing), begin)
        .add_systems(Update, (menu::animate_ring, wait).run_if(in_state(AppState::Playing)))
        .add_systems(OnExit(AppState::Playing), end);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How long sdm_e34's load frame took in the run whose cover went after it (#1058), s.
    const LOAD_FRAME: f32 = 17.6;

    /// A wait, frame by frame: how long each took (s) and what the render world had at its end (the pipelines waiting and
    /// in all, and whether it sent all it may). The frames and seconds after which the cover went, and why; None: it is
    /// up when the frames end.
    fn wait_out(ui_ready: bool, frames: impl IntoIterator<Item = (f32, u32, u32, bool)>) -> Option<(u32, f32, End)> {
        let (mut cover, p) = (Cover::default(), ProbeData::default());
        p.ui_ready.store(ui_ready, Ordering::Relaxed);
        let (mut n, mut gone) = (0, 0.0);
        for (seconds, waiting, total, sending) in frames {
            (n, gone) = (n + 1, gone + seconds);
            if let Some(end) = cover.frame(seconds, &p) {
                return Some((n, gone, end));
            }
            p.frame(waiting, total, sending);
        }
        None
    }

    /// A slow PC's start of sdm_e34 is waited for to its end, a minute and a half of it: the load frame, 21 more
    /// that send images (the PC sleeps through the last), two that compile pipelines and the settled ones, 1.5 s each.
    #[test]
    fn a_slow_load_is_waited_for() {
        let sending = |seconds| (seconds, 0, 60, true);
        let settled = (1.5, 0, 65, false);
        let mut frames = vec![sending(LOAD_FRAME)];
        frames.extend([sending(1.5); 20]);
        frames.push(sending(30.0));
        frames.extend([(1.5, 5, 65, false), (1.5, 2, 65, false)]);
        frames.extend([settled; 10]);
        let (n, seconds, end) = wait_out(true, frames).expect("the cover goes");
        assert_eq!((n, end), (1 + 21 + 2 + STABLE_FRAMES + 1, End::Ready));
        assert!(seconds > 80.0, "{seconds}");
    }

    /// A start whose render world gets no further is given up `GIVE_UP` s after the last time it did, and no
    /// sooner: with one pipeline that never compiles, and with no graphics card to draw the cover at all.
    #[test]
    fn no_progress_is_given_up() {
        for (ui_ready, still) in [(true, (0.1, 1, 60, false)), (false, (0.1, 0, 0, false))] {
            let frames = [(LOAD_FRAME, still.1, still.2, false)].into_iter().chain(std::iter::repeat_n(still, 1000));
            let (_, seconds, end) = wait_out(ui_ready, frames).expect("the cover goes");
            assert_eq!(end, End::Still);
            // (the load frame is a second of it where the render world hadn't moved before)
            let waited = seconds - LOAD_FRAME;
            assert!((GIVE_UP - LONGEST_FRAME - 0.05..GIVE_UP + 0.25).contains(&waited), "{waited} s after the load frame");
        }
    }

    /// One that gets further every frame and is never done ends too, at any speed: `HARD_END` s, or as many frames of
    /// `LONGEST_FRAME` where they are longer.
    #[test]
    fn progress_for_ever_ends_too() {
        let (_, seconds, end) = wait_out(true, std::iter::repeat_n((1.0 / 60.0, 0, 60, true), 10_000)).expect("the cover goes");
        assert_eq!(end, End::TooLong);
        assert!((seconds - HARD_END).abs() < 0.5, "{seconds}");
        let (n, _, end) = wait_out(true, std::iter::repeat_n((5.0, 0, 60, true), 10_000)).expect("the cover goes");
        assert_eq!((n, end), ((HARD_END / LONGEST_FRAME) as u32, End::TooLong));
    }
}
