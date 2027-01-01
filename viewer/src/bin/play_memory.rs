//! What a long session keeps in memory (#1058; viewer/docs/testtools/memory.md): the process's memory and
//! what Bevy holds, printed at each map's start, and a hook that plays a match again as often as asked, to
//! see whether a restart costs any.
//!
//! Test hooks:
//!  - `BF_MEM_LOG=<s>[,<every>]`: a line that many seconds into each map (from when its LOADING cover goes:
//!    real time, a capture's steps under BF_CAPTURE) and that long after the front end opens, and with
//!    `every` another each so many seconds after it: the map's number in the run, the process's private
//!    bytes and working set, its heaps (`heaps_mb`) and which kind the main one is (`segment_heap`), the
//!    entities, the renderer's own objects (`Gpu`) and the assets of each kind (`testworld::AssetCounts`).
//!  - `BF_TEST_AGAIN=<n>`: BF_TEST_PAUSE's presses are played in each of the run's first n maps in place of
//!    the first alone, so a script that restarts the match (`esc@4;row:restart@4.5;a@5;a@5.5`) does it n
//!    times. The run ends by itself `END_AFTER` s into the map after those.

use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;

/// How long (s, the log's clock) the last map of a `BF_TEST_AGAIN` run plays before the run ends, or its
/// BF_MEM_LOG line and a second where that is later.
const END_AFTER: f32 = 6.0;

/// The maps begun so far in this run (`map_begins`): the first is 1.
static MAPS: AtomicUsize = AtomicUsize::new(0);

/// A map begins (play.rs `begin_play`).
pub fn map_begins() {
    MAPS.fetch_add(1, Ordering::Relaxed);
}

/// `BF_TEST_AGAIN`'s count of maps.
fn again() -> Option<usize> {
    static AGAIN: std::sync::OnceLock<Option<usize>> = std::sync::OnceLock::new();
    *AGAIN.get_or_init(|| std::env::var("BF_TEST_AGAIN").ok().and_then(|v| v.trim().parse().ok()))
}

/// Whether the map being played is one whose test presses are played though an earlier map had them
/// (`BF_TEST_AGAIN`).
pub fn plays_again() -> bool {
    again().is_some_and(|n| MAPS.load(Ordering::Relaxed) <= n)
}

/// `BF_MEM_LOG`'s times, s: the first line's into a map, and how long after it each further one comes (None:
/// no more).
fn log_times() -> Option<(f32, Option<f32>)> {
    static TIMES: std::sync::OnceLock<Option<(f32, Option<f32>)>> = std::sync::OnceLock::new();
    *TIMES.get_or_init(|| std::env::var("BF_MEM_LOG").ok().and_then(|v| times(&v)))
}

/// `BF_MEM_LOG`'s value read: `<s>` or `<s>,<every>`.
fn times(v: &str) -> Option<(f32, Option<f32>)> {
    let mut n = v.split(',').map(|n| n.trim().parse::<f32>().ok());
    let first = n.next()?.filter(|s| *s >= 0.0)?;
    Some((first, n.next().flatten().filter(|s| *s > 0.0)))
}

/// What the process's Win32 heaps hold, MB: the bytes handed out and the bytes committed for them (kernel32's
/// HeapSummary over GetProcessHeaps). Rust allocates from the process's main one.
#[cfg(windows)]
pub fn heaps_mb() -> Option<(f32, f32)> {
    #[repr(C)]
    #[derive(Default)]
    struct Summary {
        cb: u32,
        allocated: usize,
        committed: usize,
        reserved: usize,
        max_reserve: usize,
    }
    unsafe extern "system" {
        fn GetProcessHeaps(count: u32, heaps: *mut isize) -> u32;
        fn HeapSummary(heap: isize, flags: u32, summary: *mut Summary) -> i32;
    }
    let mut heaps = [0isize; 64];
    // SAFETY: an array of the length given
    let n = unsafe { GetProcessHeaps(heaps.len() as u32, heaps.as_mut_ptr()) } as usize;
    if n == 0 || n > heaps.len() {
        return None;
    }
    let (mut allocated, mut committed) = (0, 0);
    for &heap in &heaps[..n] {
        let mut s = Summary { cb: std::mem::size_of::<Summary>() as u32, ..Default::default() };
        // SAFETY: a heap of this process, and a struct of the size given
        if unsafe { HeapSummary(heap, 0, &mut s) } != 0 {
            (allocated, committed) = (allocated + s.allocated, committed + s.committed);
        }
    }
    Some((allocated as f32 / 1048576.0, committed as f32 / 1048576.0))
}

/// See the Windows one: nothing to say elsewhere.
#[cfg(not(windows))]
pub fn heaps_mb() -> Option<(f32, f32)> {
    None
}

/// Whether the process's main heap is Windows' segment heap, which the exe's manifest asks for (build.rs,
/// bf_play.manifest). Windows has no call that says so: the word at 0x10 of the heap's own header does, 0xDDEEDDEE in a
/// segment heap and 0xFFEEFFEE in the default kind (read from both on Windows 11; for the log alone).
#[cfg(windows)]
fn segment_heap() -> bool {
    unsafe extern "system" {
        fn GetProcessHeap() -> *const u32;
    }
    // SAFETY: the main heap's header, which stays mapped as long as the process runs
    unsafe { GetProcessHeap().add(4).read_volatile() == 0xDDEE_DDEE }
}

/// See the Windows one.
#[cfg(not(windows))]
fn segment_heap() -> bool {
    false
}

/// The log's clock: how long the map or the front end has been up (s), and how many of its lines are out.
#[derive(Resource, Default)]
struct Clock {
    at: f32,
    said: u32,
}

/// The renderer's graphics instance, for its counts of the objects it holds (wgpu's `generate_report`):
/// bevy keeps it in the render world alone (`hand_over`).
#[derive(Resource)]
struct Gpu(bevy::render::renderer::RenderInstance);

/// The renderer's instance to the main world, once (`Gpu`).
fn hand_over(instance: Res<bevy::render::renderer::RenderInstance>, mut main: ResMut<bevy::render::MainWorld>) {
    if !main.contains_resource::<Gpu>() {
        main.insert_resource(Gpu(instance.clone()));
    }
}

/// The systems, only with a hook: a schedule gains none in a run without (a system added to one re-sorts
/// it: play_determinism.rs `SCHEDULE_DUMP`).
pub fn plugin(app: &mut App) {
    if log_times().is_none() && again().is_none() {
        return;
    }
    app.init_resource::<Clock>()
        .add_systems(OnEnter(AppState::Playing), restart_clock)
        .add_systems(OnEnter(AppState::Menu), restart_clock)
        .add_systems(Last, (say.run_if(in_state(AppState::Playing).or(in_state(AppState::Menu))), end_run.run_if(in_state(AppState::Playing))).chain());
    if let Some(render) = app.get_sub_app_mut(bevy::render::RenderApp) {
        render.add_systems(ExtractSchedule, hand_over);
    }
}

/// A map or the front end starts: its clock from 0.
fn restart_clock(mut clock: ResMut<Clock>) {
    *clock = Clock::default();
}

/// BF_MEM_LOG's lines, once a map or a front end has been up that long.
fn say(world: &mut World, counts: &mut bevy::ecs::system::SystemState<testworld::AssetCounts>) {
    let dt = pause_menu::real_dt(world.resource::<Time<Real>>());
    let mut clock = world.resource_mut::<Clock>();
    clock.at += dt;
    let Some((first, every)) = log_times() else { return };
    let due = if clock.said == 0 { Some(first) } else { every.map(|e| first + e * clock.said as f32) };
    if due.is_none_or(|t| clock.at < t) {
        return;
    }
    clock.said += 1;
    let at = clock.at;
    let playing = *world.resource::<State<AppState>>().get() == AppState::Playing;
    let map = MAPS.load(Ordering::Relaxed);
    let what = if playing { format!("map {map} ({})", world.resource::<CurrentMap>().0) } else { format!("the front end after map {map}") };
    let (set, private) = testworld::process_mb().unwrap_or_default();
    let (heap, committed) = heaps_mb().unwrap_or_default();
    let kept = world.get_resource::<Before>().map_or(0, |b| b.0.len());
    let assets = counts.get(world).counts();
    let gpu = world.get_resource::<Gpu>().and_then(|g| g.0.generate_report()).map(|r| {
        format!("buffers {}, textures {}, bind groups {}", r.hub.buffers.num_allocated, r.hub.textures.num_allocated, r.hub.bind_groups.num_allocated)
    }).unwrap_or_default();
    println!("memory: {what}, {at:.1} s in: private {private:.1} MB, working set {set:.1} MB, heaps {heap:.1} MB in {committed:.1} MB ({}); entities {} (slots {}, kept {kept}), archetypes {}; gpu {gpu}; {assets}",
             if segment_heap() { "segment heap" } else { "default heap" }, world.entities().len(), world.entities().total_count(), world.archetypes().len());
}

/// The end of a `BF_TEST_AGAIN` run: its last map, the first that plays no presses, has run `END_AFTER`.
fn end_run(clock: Res<Clock>, mut exit: EventWriter<AppExit>) {
    if again().is_some_and(|n| MAPS.load(Ordering::Relaxed) > n) && clock.at >= log_times().map_or(END_AFTER, |(s, _)| END_AFTER.max(s + 1.0)) {
        exit.write(AppExit::Success);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// BF_MEM_LOG's values: a time alone, one with how often after it, and what isn't one.
    #[test]
    fn the_logs_times() {
        assert_eq!(times("3"), Some((3.0, None)));
        assert_eq!(times(" 0.5 , 10 "), Some((0.5, Some(10.0))));
        assert_eq!(times("3,0"), Some((3.0, None)), "no line for ever at one time");
        assert_eq!(times("3,x"), Some((3.0, None)));
        assert_eq!((times(""), times("-1"), times("x,3")), (None, None, None));
    }

    /// This test's exe is linked as bf_play's is, its manifest included (build.rs gives both the same arguments), so it
    /// runs on the segment heap. It fails for an exe without viewer/bf_play.manifest (#1058): in a build folder
    /// that another tree used last, cargo can take that tree's build script's output for this one's (`touch
    /// viewer/build.rs` has it run again). Or for a Windows older than 10 2004, which doesn't read the line.
    #[test]
    #[cfg(windows)]
    fn the_exe_has_the_segment_heap() {
        assert!(segment_heap(), "bf_play was linked without viewer/bf_play.manifest: touch viewer/build.rs and build again");
    }

    /// The process's heaps can be read, and what is handed out fits in what is committed.
    #[test]
    #[cfg(windows)]
    fn the_heaps_are_read() {
        let (used, committed) = heaps_mb().expect("this process's heaps");
        assert!(used > 0.0 && used <= committed, "{used} MB in {committed} MB");
    }
}
