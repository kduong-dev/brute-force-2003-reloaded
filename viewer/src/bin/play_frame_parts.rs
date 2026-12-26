//! Where a frame's time goes, logged (#897; viewer/docs/testtools/speed-test.md): Reloaded's own, a
//! measuring tool. **A test hook:** without it nothing here is added to the app, and the scopes in the
//! systems (`bf_viewer::frame_parts`) do nothing.
//!
//! `BF_FRAME_PARTS=<file>[,<seconds>[,<warm-up seconds>]]`: once the map is up (the LOADING cover gone,
//! every character's body made, a crowd in its places: play_crowd.rs) and the warm-up is over
//! (`WARM_UP`), each frame's times are kept for that long (`SECONDS`); then the summary goes into `<file>`
//! as JSON, every frame into the same name with `.csv`, and the run ends by itself. A run that never gets
//! that far ends after `GIVE_UP` with exit code 1 and no file.
//!
//! **What a frame is made of.** The main world's schedules and the drawing run beside each other (bevy's
//! pipelined rendering): while the main thread works out frame k, the render thread draws frame k - 1.
//! Then the main thread waits for the render thread, hands it the new frame (the extraction) and both go
//! on. So a frame takes the longer of the two, and the extraction. Per frame (ms):
//!
//!  - `frame`: from one start of the main schedules to the next.
//!  - `main`: the main schedules, and of them `update` (`Update`: the game) and `post_update` (`PostUpdate`:
//!    the particles, the text, then bevy's transforms, visibility, lights and layout: the drawing's part on
//!    the main thread); `wait`: the main thread's wait for the render thread; `extract`: the hand-over.
//!  - `render`: the render thread's schedule, the drawing's part on the CPU: `render_work` without
//!    `acquire`, its wait for the window's next image, which is where a frame the GPU holds up waits; and
//!    its steps (`STEPS`).
//!  - `gpu`: the GPU's work on a frame, from its first command to its last (bevy's `RenderDiagnosticsPlugin`,
//!    timestamps), some frames later than the rest of its row.
//!  - the parts of `frame_parts::Part`, each on its own thread's clock, and what no part has of `Update`
//!    (`update_rest`), of `PostUpdate` (`post_rest`) and of the main world's other schedules
//!    (`others_rest`): at least 0, as systems that run beside each other add up to more than their schedule.
//!
//! A frame is *held up* by the main thread where `wait` is under a tenth of it (`WAITS`); else by the GPU
//! where `acquire` is over a tenth of `render`, else by the render thread.
//!
//! **What the crowd was doing** is in the summary too (`Sample`, `Totals`), as a time read of characters that
//! stood still says nothing: how many lived, moved, had a target and were in the picture, the rounds, hits,
//! deaths and respawns, the pairs the sight tests, and how far the characters were from each other, for a
//! cheaper AI far from every player (#899).
//!
//! The timing costs a little itself: two clock reads a scope (under 0.1 ms a frame at 128 characters by
//! their number) and the GPU's timestamps and statistics round each pass.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Instant;

use bevy::app::MainScheduleOrder;
use bevy::diagnostic::DiagnosticsStore;
use bevy::ecs::schedule::{ExecutorKind, ScheduleLabel};
use bevy::render::diagnostic::{RecordDiagnostics, RenderDiagnosticsPlugin};
use bevy::render::graph::CameraDriverLabel;
use bevy::render::primitives::{Frustum, Sphere as Ball};
use bevy::render::render_graph::{Node as GraphNode, NodeRunError, RenderGraph, RenderGraphContext, RenderLabel};
use bevy::render::renderer::{RenderAdapterInfo, RenderContext};
use bevy::render::view::prepare_windows;
use bevy::render::{Render, RenderApp, RenderSet};
use bf_viewer::frame_parts::{self, Part, PARTS};
use bf_viewer::json::{self, Value};

use super::*;

/// How long (s) the frames are kept, and how long the map plays before, unless the hook says: 30 s are some
/// thousands of frames, six of the crowd's views and about 40 deaths at 128 (Reloaded's own); 20 s bring the
/// two teams to each other and the first dead back (6 s after their death).
const SECONDS: f32 = 30.0;
const WARM_UP: f32 = 20.0;

/// How long (s) the map may take to be up before the run is given up.
const GIVE_UP: f32 = 180.0;

/// How often (s) the crowd is looked at (`Sample`).
const SAMPLE_EVERY: f32 = 0.1;

/// How fast (m/s across) a character goes that counts as moving: under a walk's.
const MOVING: f32 = 0.5;

/// The distances (m) the characters are counted within or beyond.
const NEAR: [f32; 6] = [20.0, 30.0, 40.0, 60.0, 80.0, 120.0];

/// The share of a frame the main thread waits before the frame counts as the render thread's or the GPU's,
/// and the share of the render thread's it waits for an image before that counts as the GPU's. A rule of
/// thumb of ours.
const WAITS: f32 = 0.1;

/// How many of the worst frames the summary lists.
const WORST: usize = 10;

/// `BF_FRAME_PARTS` as it was set.
#[derive(Clone, Debug, PartialEq)]
struct Hook {
    /// the summary's file
    file: PathBuf,
    /// how long the frames are kept, s
    seconds: f32,
    /// how long the map plays before, s
    warm_up: f32,
}

impl Hook {
    /// The hook's value read; None for no file or a time that isn't one.
    fn parse(value: &str) -> Option<Hook> {
        let mut words = value.split(',').map(str::trim);
        let file = words.next().filter(|f| !f.is_empty())?;
        let mut time = |usual: f32| words.next().map_or(Some(usual), |w| w.parse().ok().filter(|t: &f32| t.is_finite() && *t >= 0.0));
        let hook = Hook { file: file.into(), seconds: time(SECONDS)?, warm_up: time(WARM_UP)? };
        (hook.seconds > 0.0 && words.next().is_none()).then_some(hook)
    }
}

/// The render schedule's steps as the log splits it, each up to the end of a set of its systems (they run one
/// after another, `Render::base_schedule`): the drawn things' data and the views made (`acquire` among them),
/// what is drawn queued and sorted, the GPU's buffers filled, the commands written and handed over; the
/// clean-up is the rest.
const STEPS: [&str; 6] = ["render_views", "render_queue", "render_sort", "render_prepare", "render_commands", "render_cleanup"];

/// One frame's times (the module's notes), ms.
#[derive(Clone, Default)]
struct Row {
    frame: f32,
    main: f32,
    wait: f32,
    extract: f32,
    render: f32,
    acquire: f32,
    steps: [f32; STEPS.len()],
    /// None on a frame that brought no new measurement
    gpu: Option<f32>,
    update: f32,
    post_update: f32,
    /// what no part has of `update`, of `post_update` and of the other schedules
    rests: [f32; 3],
    /// each part's time and how many scopes of it closed
    parts: [(f32, u32); PARTS],
    /// each main schedule's time, in the order they run
    schedules: Vec<f32>,
}

/// How many of a row's columns come before the parts and the render thread's steps, the ones a worst frame's
/// list picks from (`Row::columns`).
const WHOLES: usize = 10;

impl Row {
    /// Its columns, by name, in the log's order (the GPU's NaN with no measurement).
    fn columns(&self) -> Vec<(&'static str, f32)> {
        let mut all = vec![("frame", self.frame), ("main", self.main), ("wait", self.wait), ("extract", self.extract), ("render", self.render),
                           ("render_work", (self.render - self.acquire).max(0.0)), ("acquire", self.acquire), ("gpu", self.gpu.unwrap_or(f32::NAN)),
                           ("update", self.update), ("post_update", self.post_update)];
        all.extend(Part::ALL.iter().zip(&self.parts).map(|(p, t)| (p.name(), t.0)));
        all.extend([("update_rest", self.rests[0]), ("post_rest", self.rests[1]), ("others_rest", self.rests[2])]);
        all.extend(STEPS.into_iter().zip(self.steps));
        all
    }

    /// What held the frame up: 0 the main thread, 1 the render thread, 2 the GPU (the module's notes).
    fn held_up_by(&self) -> usize {
        if self.wait < WAITS * self.frame {
            0
        } else if self.acquire > WAITS * self.render {
            2
        } else {
            1
        }
    }
}

/// The names of what holds a frame up, `Row::held_up_by`'s.
const HOLDS: [&str; 3] = ["main", "render", "gpu"];

/// One look at the characters (`SAMPLE_EVERY`).
#[derive(Clone, Copy, Default)]
struct Sample {
    /// those alive, and of them those moving (`MOVING`), with a target (`brain::target`) and in the camera's
    /// view, behind a wall or not
    alive: usize,
    moving: usize,
    targets: usize,
    in_view: usize,
    /// how many live within each of `NEAR` of the player, or of the bot a crowd's watcher is with
    near_player: [usize; NEAR.len()],
    /// with every other one of each team taken for a person: the rest alive, and how many of those have no
    /// person alive within each of `NEAR`
    bots: usize,
    far_from_people: [usize; NEAR.len()],
}

impl Sample {
    /// The look at `units` (the squad's list) from `eye`, the player's place, with the camera's `view`. The
    /// people of a crowd are two of each four, one of each team (play_crowd.rs `Hook::bots`).
    fn of(units: &[Player], eye: Vec3, view: Option<&Frustum>) -> Sample {
        let alive: Vec<(usize, &Player)> = units.iter().enumerate().filter(|(_, u)| !u.dead && !u.absent).collect();
        let person = |i: usize| i / 2 % 2 == 0;
        let people: Vec<Vec3> = alive.iter().filter(|(i, _)| person(*i)).map(|(_, u)| u.position).collect();
        let mut s = Sample { alive: alive.len(), ..default() };
        for &(i, u) in &alive {
            s.moving += (u.last_velocity.xz().length() > MOVING) as usize;
            s.targets += brain::target(u).is_some() as usize;
            let middle = u.position + Vec3::Y * (GROUND + u.height + 1.0);
            s.in_view += view.is_some_and(|f| f.intersects_sphere(&Ball { center: middle.into(), radius: 1.0 }, true)) as usize;
            for (n, reach) in s.near_player.iter_mut().zip(NEAR) {
                *n += (u.position.distance(eye) <= reach) as usize;
            }
            if !person(i) {
                s.bots += 1;
                let nearest = people.iter().map(|p| p.distance(u.position)).fold(f32::INFINITY, f32::min);
                for (n, reach) in s.far_from_people.iter_mut().zip(NEAR) {
                    *n += (nearest > reach) as usize;
                }
            }
        }
        s
    }
}

/// What has happened in the match so far; the log's is the difference of two.
#[derive(Clone, Copy, Default)]
struct Totals {
    /// the game's clock (`Player::sim_time`), s: under 10 frames a second it falls behind (`frame_dt`)
    clock: f32,
    /// the bots' rounds and hits (play_results.rs)
    rounds: i64,
    hits: i64,
    /// the slots' kills and deaths (play_slots.rs)
    kills: i64,
    deaths: i64,
    /// the pairs in the world's pair table, and its tests (play_pair_table.rs)
    pairs: usize,
    tests: i64,
}

impl Totals {
    /// The totals now.
    fn now(world: &World) -> Totals {
        let (rounds, hits) = results::totals();
        let slots = world.get_resource::<slots::Slots>().map_or(&[][..], |s| &s.list);
        let (pairs, tests) = world.get_resource::<pair_table::PairTable>().map_or((0, 0), |p| p.size());
        Totals { clock: world.get_resource::<Player>().map_or(0.0, |p| p.sim_time), rounds, hits, kills: slots.iter().map(|s| s.kills as i64).sum(),
                 deaths: slots.iter().map(|s| s.deaths as i64).sum(), pairs, tests: tests as i64 }
    }
}

/// How far the log has got.
#[derive(Clone, Copy)]
enum Stage {
    /// until the map is up, from then
    Waiting(Instant),
    /// the warm-up, from then
    Warming(Instant),
    /// the frames are kept, from then
    Keeping(Instant),
    /// the files are written, the app is ending
    Done,
}

/// The log (the module's notes).
#[derive(Resource)]
struct Log {
    hook: Hook,
    stage: Stage,
    /// the frame under way: when it began (None before the app's second), when its schedules ended, and its
    /// times so far
    began: Option<Instant>,
    ended: Instant,
    now: Row,
    rows: Vec<Row>,
    /// the main schedules' names, in the order they run
    schedules: Vec<String>,
    /// each pass the GPU timed: its times (ms) added up, and how many
    passes: BTreeMap<String, (f64, u32)>,
    /// when the last GPU measurement counted came in
    measured: Option<Instant>,
    samples: Vec<Sample>,
    sampled: Instant,
    before: Totals,
}

/// A span of time in ms.
fn ms(from: Instant, to: Instant) -> f32 {
    to.saturating_duration_since(from).as_secs_f32() * 1e3
}

/// The main schedules run by the log (`timed_main`), in `Main`'s place.
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
struct TimedMain;

/// The render schedule run by the log (`timed_render`), in `Render`'s place.
#[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
struct TimedRender;

/// The main schedules as `Main::run_main` runs them, each timed, with the last frame's row closed before. The
/// app's first frame is `Main`'s own: it runs the start-up schedules too, and isn't logged.
fn timed_main(world: &mut World, mut ran: Local<bool>) {
    if !std::mem::replace(&mut *ran, true) {
        world.run_schedule(Main);
        return;
    }
    close(world, Instant::now());
    let labels = world.resource::<MainScheduleOrder>().labels.clone();
    let (update, post_update) = (Update.intern(), PostUpdate.intern());
    let mut row = Row::default();
    let began = Instant::now();
    for label in &labels {
        let from = Instant::now();
        let _ = world.try_run_schedule(*label);
        let took = ms(from, Instant::now());
        let parts = frame_parts::take();
        let rest = (took - parts.iter().map(|p| p.0).sum::<f32>()).max(0.0);
        if *label == update {
            (row.update, row.rests[0]) = (took, rest);
        } else if *label == post_update {
            (row.post_update, row.rests[1]) = (took, rest);
        } else {
            row.rests[2] += rest;
        }
        for (sum, p) in row.parts.iter_mut().zip(parts) {
            *sum = (sum.0 + p.0, sum.1 + p.1);
        }
        row.schedules.push(took);
    }
    let ended = Instant::now();
    row.main = ms(began, ended);
    let mut log = world.resource_mut::<Log>();
    if log.schedules.len() != labels.len() {
        log.schedules = labels.iter().map(|l| format!("{l:?}")).collect();
    }
    (log.now, log.began, log.ended) = (row, Some(began), ended);
}

/// The frame under way is over at `at`: its row kept, the crowd looked at, and the log a stage on where it's
/// time. None of this is in any frame's time.
fn close(world: &mut World, at: Instant) {
    let since = |from: Instant| ms(from, at) * 1e-3;
    let gpu = gpu_times(world);
    let mut log = world.resource_mut::<Log>();
    let (stage, hook) = (log.stage, log.hook.clone());
    match stage {
        Stage::Done => {}
        Stage::Waiting(from) => {
            if up(world) {
                world.resource_mut::<Log>().stage = Stage::Warming(at);
            } else if since(from) > GIVE_UP {
                eprintln!("BF_FRAME_PARTS: the map wasn't up after {GIVE_UP} s: given up");
                world.send_event(AppExit::from_code(1));
                world.resource_mut::<Log>().stage = Stage::Done;
            }
        }
        Stage::Warming(from) => {
            if since(from) >= hook.warm_up {
                let before = Totals::now(world);
                let mut log = world.resource_mut::<Log>();
                (log.before, log.stage) = (before, Stage::Keeping(at));
                log.passes.clear();
            }
        }
        Stage::Keeping(from) => {
            let Some(began) = log.began else { return };
            let mut row = std::mem::take(&mut log.now);
            row.frame = ms(began, at);
            row.gpu = gpu.iter().find(|g| g.0 == "frame").map(|g| g.1 as f32);
            for (name, took) in gpu {
                let pass = log.passes.entry(name).or_default();
                *pass = (pass.0 + took, pass.1 + 1);
            }
            log.rows.push(row);
            if since(log.sampled) >= SAMPLE_EVERY {
                log.sampled = at;
                let sample = look(world);
                world.resource_mut::<Log>().samples.push(sample);
            }
            if since(from) >= hook.seconds {
                finish(world, since(from));
                world.resource_mut::<Log>().stage = Stage::Done;
            }
        }
    }
}

/// Whether the map is up: played, no cover or menu over it, every character with its body, a crowd in its
/// places.
fn up(world: &World) -> bool {
    let playing = world.get_resource::<State<AppState>>().is_some_and(|s| *s.get() == AppState::Playing);
    let bodies = || world.get_resource::<Player>().is_some_and(|p| p.loaded.is_some())
        && world.get_resource::<Squad>().is_some_and(|s| s.0.iter().all(|u| u.loaded.is_some()));
    playing && !paused() && crowd::ready() && bodies()
}

/// The characters looked at now (`Sample::of`), from the main camera.
fn look(world: &mut World) -> Sample {
    let view = world.query_filtered::<&Frustum, With<MainCamera>>().iter(world).next().copied();
    let (Some(player), Some(squad)) = (world.get_resource::<Player>(), world.get_resource::<Squad>()) else { return Sample::default() };
    Sample::of(&squad.0, player.position, view.as_ref())
}

/// The GPU's times that came in since the last look (bevy's `sync_diagnostics`, in `PreUpdate`): each pass by its
/// own name, whatever it ran inside (a pass written on another thread isn't known to be inside the frame),
/// and `frame`, the whole.
fn gpu_times(world: &mut World) -> Vec<(String, f64)> {
    let last = world.resource::<Log>().measured;
    let mut new = last;
    let mut times: BTreeMap<String, f64> = BTreeMap::new();
    if let Some(store) = world.get_resource::<DiagnosticsStore>() {
        for d in store.iter() {
            let Some(path) = d.path().as_str().strip_prefix("render/").and_then(|p| p.strip_suffix("/elapsed_gpu")) else { continue };
            let Some(m) = d.measurement().filter(|m| last.is_none_or(|l| m.time > l)) else { continue };
            new = new.max(Some(m.time));
            *times.entry(path.rsplit('/').next().unwrap_or(path).to_string()).or_default() += m.value;
        }
    }
    world.resource_mut::<Log>().measured = new;
    times.into_iter().collect()
}

/// What the render thread took for the frame it drew last (in the render world).
#[derive(Resource, Clone, Copy, Default)]
struct RenderTimes {
    began: Option<Instant>,
    whole: f32,
    /// from `began` to the end of each of `STEPS` but the last
    marks: [f32; STEPS.len() - 1],
    /// the wait for the window's image: when it began, and how long it was
    waits: Option<Instant>,
    acquire: f32,
}

/// `Render` run and timed (`RenderTimes`).
fn timed_render(world: &mut World) {
    let began = Instant::now();
    world.insert_resource(RenderTimes { began: Some(began), ..default() });
    world.run_schedule(Render);
    world.resource_mut::<RenderTimes>().whole = ms(began, Instant::now());
}

/// The node at either end of the frame's drawing in the render graph: its GPU time from the first command to
/// the last, as a span of bevy's diagnostics named `frame`.
struct FrameSpan {
    begins: bool,
}

/// `FrameSpan`'s two places in the graph.
#[derive(Clone, Debug, PartialEq, Eq, Hash, RenderLabel)]
enum FrameSpanLabel {
    Begins,
    Ends,
}

impl GraphNode for FrameSpan {
    fn run<'w>(&self, _graph: &mut RenderGraphContext, context: &mut RenderContext<'w>, _world: &'w World) -> Result<(), NodeRunError> {
        let recorder = context.diagnostic_recorder();
        if self.begins {
            recorder.begin_time_span(context.command_encoder(), "frame".into());
        } else {
            recorder.end_time_span(context.command_encoder());
        }
        Ok(())
    }
}

/// The log put round the app's schedules with `BF_FRAME_PARTS` (play.rs `main`, once every plugin has added its
/// own); nothing without it. A value that can't be read ends the run.
pub fn install(app: &mut App) {
    let Some(value) = std::env::var("BF_FRAME_PARTS").ok().filter(|v| !v.trim().is_empty()) else { return };
    let Some(hook) = Hook::parse(&value) else {
        eprintln!("BF_FRAME_PARTS={value}: not <file>[,<seconds>[,<warm-up seconds>]]");
        std::process::exit(2);
    };
    frame_parts::start();
    let now = Instant::now();
    app.insert_resource(Log { hook, stage: Stage::Waiting(now), began: None, ended: now, now: Row::default(), rows: vec![], schedules: vec![],
                              passes: BTreeMap::new(), measured: None, samples: vec![], sampled: now, before: Totals::default() })
        .add_plugins(RenderDiagnosticsPlugin);
    // (one system that runs schedules, on this thread, as `Main` is)
    let alone = |label| {
        let mut s = Schedule::new(label);
        s.set_executor_kind(ExecutorKind::SingleThreaded);
        s
    };
    let mut main = alone(TimedMain.intern());
    main.add_systems(timed_main);
    app.add_schedule(main);
    app.main_mut().update_schedule = Some(TimedMain.intern());
    let Some(render) = app.get_sub_app_mut(RenderApp) else { return };
    let mut timed = alone(TimedRender.intern());
    timed.add_systems(timed_render);
    render.add_schedule(timed);
    render.update_schedule = Some(TimedRender.intern());
    render.init_resource::<RenderTimes>()
        .add_systems(Render, (|mut t: ResMut<RenderTimes>| t.waits = Some(Instant::now())).in_set(RenderSet::ManageViews).before(prepare_windows))
        .add_systems(Render, (|mut t: ResMut<RenderTimes>| t.acquire = t.waits.map_or(0.0, |w| ms(w, Instant::now())))
            .in_set(RenderSet::ManageViews).after(prepare_windows));
    let sets = [RenderSet::ManageViews, RenderSet::Queue, RenderSet::PhaseSort, RenderSet::Prepare, RenderSet::Render, RenderSet::Cleanup];
    for (i, pair) in sets.windows(2).enumerate() {
        render.add_systems(Render, (move |mut t: ResMut<RenderTimes>| t.marks[i] = t.began.map_or(0.0, |b| ms(b, Instant::now())))
            .after(pair[0].clone()).before(pair[1].clone()));
    }
    if let Some(mut graph) = render.world_mut().get_resource_mut::<RenderGraph>() {
        graph.add_node(FrameSpanLabel::Begins, FrameSpan { begins: true });
        graph.add_node(FrameSpanLabel::Ends, FrameSpan { begins: false });
        graph.add_node_edge(FrameSpanLabel::Begins, CameraDriverLabel);
        graph.add_node_edge(CameraDriverLabel, FrameSpanLabel::Ends);
    }
    // (the hand-over: called on the main thread once the render thread is done with the frame before)
    if let Some(extract) = render.take_extract() {
        render.set_extract(move |main, render| {
            let from = Instant::now();
            let times = render.get_resource::<RenderTimes>().copied().unwrap_or_default();
            extract(main, render);
            let to = Instant::now();
            let Some(mut log) = main.get_resource_mut::<Log>() else { return };
            let ended = log.ended;
            let row = &mut log.now;
            (row.wait, row.extract, row.render, row.acquire) = (ms(ended, from), ms(from, to), times.whole, times.acquire);
            let mut last = 0.0;
            for (step, mark) in row.steps.iter_mut().zip(times.marks.into_iter().chain([times.whole])) {
                (*step, last) = ((mark - last).max(0.0), mark.max(last));
            }
        });
    }
}

/// The value `share` of the way through `sorted` (0 to 1, the nearest above): the median at 0.5, the 99th
/// percentile at 0.99.
fn percentile(sorted: &[f32], share: f32) -> f32 {
    let n = sorted.len();
    if n == 0 {
        return 0.0;
    }
    sorted[((n as f32 * share).ceil() as usize).clamp(1, n) - 1]
}

/// A column's summary: its mean, median, 95th and 99th percentile and worst.
fn spread_of(mut values: Vec<f32>) -> Value {
    values.retain(|v| v.is_finite());
    values.sort_by(f32::total_cmp);
    let mean = values.iter().sum::<f32>() / values.len().max(1) as f32;
    Value::object(vec![("mean", short(mean)), ("median", short(percentile(&values, 0.5))), ("p95", short(percentile(&values, 0.95))),
                       ("p99", short(percentile(&values, 0.99))), ("worst", short(values.last().copied().unwrap_or(0.0)))])
}

/// A number of the summary, to the thousandth.
fn short(x: f32) -> Value {
    if x.is_finite() { Value::Number(format!("{x:.3}")) } else { Value::Null }
}

/// The log written (the module's notes): `seconds` of frames, and the app ended.
fn finish(world: &mut World, seconds: f32) {
    let after = Totals::now(world);
    let meta = about(world);
    let log = world.resource::<Log>();
    let (rows, n) = (&log.rows, log.rows.len().max(1) as f32);
    let names: Vec<&str> = Row::default().columns().iter().map(|c| c.0).collect();
    let table: Vec<Vec<f32>> = rows.iter().map(|r| r.columns().iter().map(|c| c.1).collect()).collect();
    let columns = names.iter().enumerate().map(|(i, &name)| (name, spread_of(table.iter().map(|r| r[i]).collect()))).collect();
    let share = |keep: &dyn Fn(&Row) -> bool| short(rows.iter().filter(|r| keep(r)).count() as f32 / n);
    let means = |names: &[String], of: &dyn Fn(usize) -> f32| Value::Object(names.iter().enumerate().map(|(i, s)| (s.clone(), short(of(i)))).collect());
    let mut worst: Vec<usize> = (0..rows.len()).collect();
    worst.sort_by(|&a, &b| rows[b].frame.total_cmp(&rows[a].frame));
    // (each worst frame with when it was and what took the most of it, of the parts and the render thread's steps)
    let mut at = 0.0;
    let times: Vec<f32> = rows.iter().map(|r| { at += r.frame * 1e-3; at }).collect();
    let worst = worst.into_iter().take(WORST).map(|i| {
        let r = &rows[i];
        let mut most = r.columns()[WHOLES..].to_vec();
        most.sort_by(|a, b| b.1.total_cmp(&a.1));
        let most = most.iter().take(4).map(|(name, t)| format!("{name} {t:.1}")).collect::<Vec<_>>().join(", ");
        Value::object(vec![("at_s", short(times[i])), ("frame", short(r.frame)), ("main", short(r.main)), ("wait", short(r.wait)),
                           ("render", short(r.render)), ("new_bodies", Value::uint(r.parts[Part::NewBodies as usize].1 as u64)), ("most", Value::text(most))])
    }).collect();
    let calls = Part::ALL.iter().map(|p| (p.name(), short(rows.iter().map(|r| r.parts[*p as usize].1 as f32).sum::<f32>() / n))).collect();
    let passes = log.passes.iter().map(|(name, (sum, times))| (name.clone(), short((sum / (*times).max(1) as f64) as f32))).collect();
    let held = HOLDS.iter().enumerate().map(|(i, &name)| (name, share(&|r| r.held_up_by() == i))).collect();
    let mean_frame = rows.iter().map(|r| r.frame).sum::<f32>() / n;
    let mut all = meta;
    all.extend([("frames", Value::uint(rows.len() as u64)), ("seconds", short(seconds)), ("fps", short(1e3 / mean_frame.max(1e-3))),
                ("over_16_7_ms", share(&|r| r.frame > 1e3 / 60.0)), ("over_33_3_ms", share(&|r| r.frame > 1e3 / 30.0)),
                ("held_up_by", Value::object(held)), ("columns", Value::object(columns)),
                ("schedules", means(&log.schedules, &|i| rows.iter().map(|r| r.schedules.get(i).copied().unwrap_or(0.0)).sum::<f32>() / n)),
                ("gpu_passes", Value::Object(passes)), ("scopes", Value::object(calls)),
                ("activity", activity(&log.samples, &log.before, &after, seconds)), ("worst", Value::Array(worst))]);
    let summary = json::write(&Value::object(all));
    let mut csv = names.join(",") + "\n";
    for r in &table {
        csv += &r.iter().map(|v| if v.is_finite() { format!("{v:.4}") } else { String::new() }).collect::<Vec<_>>().join(",");
        csv += "\n";
    }
    let file = log.hook.file.clone();
    let wrote = std::fs::write(&file, summary).and_then(|()| std::fs::write(file.with_extension("csv"), csv));
    match wrote {
        Ok(()) => println!("BF_FRAME_PARTS: {} frames in {seconds:.1} s, {mean_frame:.2} ms on average: {}", rows.len(), file.display()),
        Err(ref e) => eprintln!("BF_FRAME_PARTS: {}: {e}", file.display()),
    }
    world.send_event(if wrote.is_ok() { AppExit::Success } else { AppExit::from_code(1) });
}

/// What the run was: the build, the map, the crowd, the window (its size in the screen's own pixels) and the
/// graphics device.
fn about(world: &mut World) -> Vec<(&'static str, Value)> {
    let window = world.query_filtered::<&Window, With<bevy::window::PrimaryWindow>>().iter(world).next()
        .map(|w| (w.physical_width(), w.physical_height(), format!("{:?}", w.present_mode)));
    let (w, h, present) = window.unwrap_or_default();
    let adapter = world.get_resource::<RenderAdapterInfo>().map(|a| format!("{} ({:?})", a.name, a.backend)).unwrap_or_default();
    let map = world.get_resource::<CurrentMap>().map(|m| m.0.clone()).unwrap_or_default();
    let count = world.get_resource::<Squad>().map_or(0, |s| s.0.iter().filter(|u| !u.absent).count());
    let what = match crowd::asked() {
        Some(c) if c.fights() => "fight",
        Some(_) => "stand",
        None => "no crowd",
    };
    vec![("version", Value::text(env!("CARGO_PKG_VERSION"))), ("debug_assertions", Value::Bool(cfg!(debug_assertions))), ("map", Value::text(map)),
         ("crowd", Value::text(what)), ("options", Value::text(std::env::var("BF_TEST_CROWD").unwrap_or_default())), ("characters", Value::uint(count as u64)),
         ("width", Value::uint(w as u64)), ("height", Value::uint(h as u64)), ("present", Value::text(present)), ("adapter", Value::text(adapter))]
}

/// What the characters did over the log's `seconds`: the looks at them averaged, and what the match counted
/// between `before` and `after`.
fn activity(samples: &[Sample], before: &Totals, after: &Totals, seconds: f32) -> Value {
    let n = samples.len().max(1) as f32;
    let mean = |of: &dyn Fn(&Sample) -> usize| short(samples.iter().map(|s| of(s) as f32).sum::<f32>() / n);
    let by_reach = |of: &dyn Fn(&Sample, usize) -> usize| Value::Object(NEAR.iter().enumerate().map(|(i, r)| (format!("{r:.0}_m"), mean(&|s| of(s, i)))).collect());
    let count = |a: i64, b: i64| Value::uint((b - a).max(0) as u64);
    Value::object(vec![("alive", mean(&|s| s.alive)), ("moving", mean(&|s| s.moving)), ("with_a_target", mean(&|s| s.targets)),
                       ("in_view", mean(&|s| s.in_view)), ("least_alive", Value::uint(samples.iter().map(|s| s.alive).min().unwrap_or(0) as u64)),
                       ("rounds", count(before.rounds, after.rounds)), ("hits", count(before.hits, after.hits)), ("kills", count(before.kills, after.kills)),
                       ("deaths", count(before.deaths, after.deaths)), ("pairs", Value::uint(after.pairs as u64)),
                       ("pair_tests_a_second", short((after.tests - before.tests).max(0) as f32 / seconds.max(1e-3))),
                       ("game_seconds", short(after.clock - before.clock)), ("within_of_the_player", by_reach(&|s, i| s.near_player[i])),
                       ("bots_if_half_are_people", mean(&|s| s.bots)), ("of_them_no_person_within", by_reach(&|s, i| s.far_from_people[i]))])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The hook reads a file and two times, each with a value of its own where it's left out.
    #[test]
    fn the_hook_reads() {
        assert_eq!(Hook::parse("C:/out/a b.json"), Some(Hook { file: "C:/out/a b.json".into(), seconds: SECONDS, warm_up: WARM_UP }));
        assert_eq!(Hook::parse("a.json, 12.5, 0"), Some(Hook { file: "a.json".into(), seconds: 12.5, warm_up: 0.0 }));
        for bad in ["", ",30", "a.json,x", "a.json,0", "a.json,-1", "a.json,30,5,1", "a.json,nan"] {
            assert_eq!(Hook::parse(bad), None, "{bad:?}");
        }
    }

    /// The median, the percentiles and the worst of a column.
    #[test]
    fn the_percentiles_are_the_nearest_above() {
        let hundred: Vec<f32> = (1..=100).map(|i| i as f32).collect();
        assert_eq!([0.5, 0.95, 0.99, 1.0].map(|s| percentile(&hundred, s)), [50.0, 95.0, 99.0, 100.0]);
        assert_eq!((percentile(&[7.0], 0.5), percentile(&[], 0.5)), (7.0, 0.0));
        // (a frame with no GPU measurement is left out)
        let v = spread_of(vec![3.0, f32::NAN, 1.0]);
        assert_eq!((v.get("mean").and_then(Value::as_f32), v.get("worst").and_then(Value::as_f32)), (Some(2.0), Some(3.0)));
    }

    /// The parts begin where a worst frame's list starts to pick from.
    #[test]
    fn the_parts_come_after_the_wholes() {
        assert_eq!(Row::default().columns()[WHOLES].0, Part::ALL[0].name());
    }

    /// What holds a frame up: the main thread when it hardly waits; else the GPU when the render thread waits
    /// for an image, else the render thread.
    #[test]
    fn a_frame_is_held_up_by_the_longest() {
        let row = |wait: f32, acquire: f32| HOLDS[Row { frame: 20.0, wait, render: 19.0, acquire, ..default() }.held_up_by()];
        assert_eq!((row(0.5, 9.0), row(9.0, 0.2), row(9.0, 9.0)), ("main", "render", "gpu"));
    }

    /// A look at a crowd: the living ones, those that go, and how far the rest are from every other one of
    /// their team, who stand for the people.
    #[test]
    fn a_look_counts_the_crowd() {
        let mut units: Vec<Player> = (0..8).map(|_| Player::new(0)).collect();
        for (i, u) in units.iter_mut().enumerate() {
            u.position = Vec3::X * 25.0 * i as f32;
        }
        units[1].last_velocity = Vec3::new(3.0, 0.0, 0.0);
        units[7].dead = true;
        let s = Sample::of(&units, Vec3::ZERO, None);
        assert_eq!((s.alive, s.moving, s.targets, s.in_view), (7, 1, 0, 0));
        // (the people are 0, 1, 4 and 5; the bots 2, 3 and 6, each 25 m from one)
        assert_eq!((s.bots, s.far_from_people[0], s.far_from_people[1]), (3, 3, 0));
        assert_eq!((s.near_player[0], s.near_player[1], s.near_player[5]), (1, 2, 5));
    }
}
