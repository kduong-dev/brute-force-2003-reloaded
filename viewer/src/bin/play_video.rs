//! The Video tab's machinery (Settings 4, #509, of the settings epic #8; viewer/docs/settings.md
//! "Video", viewer/docs/play/running-in-the-background.md): how the window is shown, which monitor,
//! how fast it draws. The rows are the OPTIONS screen's (play_settings_menu.rs); this module owns what
//! they change. Everything here is the demo's own: the game drew 640 x 480 on a TV at 30 frames a
//! second and has no video option (FUN_00068340 makes the device; todo/settings-epic/leads.md section 7).
//!
//! **Two kinds of setting.**
//!  * Window Mode, Resolution and Monitor (`Shown`) are *tried*: the rows only stage a choice
//!    (`Video::staged`, nothing happens to the window), A on any of the three applies the whole
//!    choice (`Video::request`) and asks "Keep these settings?" in the message box h_0ec41ef2 with a
//!    15 s countdown (`KEEP_SECONDS`); A keeps it (`Video::keep`: only then does it go into
//!    `Settings`, so a crash or a window the player can't see leaves the file as it was), B or the
//!    countdown's end puts the old window back (`Video::revert`).
//!  * VSync, Frame Cap and Brightness apply at once, as the other tabs' rows do, with no box:
//!    `present_mode` follows `Settings::vsync`, `limit` waits at the end of a frame for
//!    `Settings::frame_cap`, and play_brightness.rs reads `Settings::brightness`.
//!
//! **The window.** A change is a list of `Step`s on the primary `Window` component, a few frames
//! apart (`plan`): bevy_winit turns them into winit calls in `Last` (`changed_windows`), the mode
//! first and the size after it, so a window leaving fullscreen gets its size once the system has
//! restored it, and one that moves monitor is moved before it is resized (a monitor of another DPI
//! rescales it as it arrives). Windowed sizes are logical (what bevy's `Window::resolution` and the
//! demo's 1280 x 720 default are); fullscreen sizes are the monitor's modes, physical. A fullscreen
//! mode is chosen by its size, at the monitor's current refresh rate if it has one that size, else the
//! highest (`mode_for`). The monitor is passed to bevy by its entity (`MonitorSelection::Entity`), not
//! its index: bevy_winit panics for a fullscreen window whose monitor can't be found, so nothing here
//! asks for one it hasn't seen in `Monitor`.
//!
//! **At start** (`window`, `Video::start`): the window is made from the settings before it shows (no
//! flash of the default window): a window of the saved size on the saved monitor, or, for borderless
//! and fullscreen, a borderless window on it. A saved fullscreen is switched to when the `Monitor`
//! entities exist (the first frame), once, from that borderless window. What the monitors no longer
//! have (the saved monitor isn't connected, the saved fullscreen size isn't one of its modes) falls
//! back to a window on the first monitor with a warning (stderr, and `BF_VIDEO_LOG`); the file is left
//! as it is, so the setting comes back with the monitor. **The monitors aren't known when the window is
//! made** (bevy_winit makes their `Monitor` entities as the event loop starts, after the `Window` is
//! built), so a saved window bigger than its monitor is made at that size and fitted by the first
//! frame's steps (`Video::start` plans from the size it was made at, not from the fitted one): it
//! shows oversized for the frames before the first `Update`. A window made hidden and shown after the
//! start would not, but that is a change of every start that can't be tried without a focused window.
//! A windowed window is made **at its remembered place** (`Settings::window_position`, physical
//! pixels, in `Window::position` as the window is made: a change made later is what the background
//! mode's window must not have), and the first frame checks that the place is on a monitor (its title bar
//! is), and on the pinned one if the Monitor row has one (its title bar or its centre is): if not, a
//! warning and the window is centred on its monitor, the file left as it is. A place beyond
//! `settings::MAX_PLACE` is refused by the settings and the sums made with a place saturate: no place
//! overflows. A borderless or fullscreen window whose monitor is AUTO is made borderless on the
//! primary monitor (the monitors aren't known), and the first frame opens it on the monitor the
//! remembered place is on (`Video::start`), so it shows on the primary one for the frames before.
//!
//! **The Monitor row** is AUTO, then the monitors by number (the product owner's decision of 2026-12-07).
//! AUTO is the default (`"auto"` in the file): the monitor the window is on, and at the next start the
//! one it was last on (a windowed window's place says it; a borderless or fullscreen one is saved with a
//! place on its monitor, `Video::write_to`). A monitor picked on the row is a pin: the window opens there,
//! and follows a drag to another monitor. A pick the window already shows (AUTO for the monitor it is on,
//! or that monitor by number) has nothing to try: A keeps it at once, with no box (`Requested::Saved`).
//!
//! **A window the player moves or resizes** (`watch`, `Video::track`): while the window is windowed, no
//! box is up and no step is queued, the state follows the window's own size and monitor (what the
//! player dragged or pulled), and its place (`Video::at`). So the rows show the window as it is
//! (when nothing is staged), A has nothing to try after a drag, B and the countdown bring the old
//! window back where it was (its monitor, its place, its size: `Pending::at`), and the Monitor row's pin
//! follows the window to the monitor it is dragged to. The screen is made again from this at most four
//! times a second while a window is pulled (`MARK_EVERY`), not with each frame of the pull.
//!
//! **What the player did to the window is remembered** (the product owner's decision of 2026-12-07;
//! `Video::remembered`, `remember`): a window moved or pulled by hand, or put elsewhere by a kept change,
//! goes into the settings with no box, once it has been still for a second (`REMEMBER_AFTER`; the file
//! is written at most once a second as well) or as the demo ends (`flush_on_exit`): its size
//! (`resolution`), its place (`window_position`) and, when the Monitor row is on a monitor that is connected,
//! that monitor (a pin on one that isn't is the file's to keep). Only while the window is the player's to
//! move (windowed, no box up, no step queued) and the file says windowed, and never in a test run, a capture
//! or the background mode: a run that changes nothing of its window saves nothing about it. What `watch`
//! finds of the window at its first frame is the window's start, not something the player did; a change the
//! player keeps (`Video::keep`) is not that any more, so the place the demo put the window at is saved (a
//! switch to windowed in a session that started borderless included).
//!
//! **Never under `BF_BACKGROUND` or `BF_CAPTURE`** (`dry`): the window is made as
//! play_background.rs makes it, a window on the hooks' monitor (`BF_WINDOW_MONITOR`) of the hook's
//! size (`BF_WINDOW_SIZE`), at no remembered place, and nothing is changed afterwards (winit hides a
//! window that play_background.rs showed behind its back if its mode changes: that file's
//! `show_window`). The rows and the box still work, on the state alone, so they can be driven and
//! captured with `BF_MENU_PRESS`; the log says "not applied". A capture also gets neither VSync nor the
//! frame cap, so its frames and their pace are the capture's own (#240).
//!
//! The frame cap is a sleep of the demo's own at the end of the frame (`Limiter`, `limit`): a sleep
//! up to the last 1.5 ms of the wait, then a spin, so a 144 Hz cap isn't 15 ms granular; behind by a
//! whole frame it starts again from now instead of running ahead to catch up. No new dependency
//! (bevy_framepace would do the same with a plugin and a render-thread hook).
//!
//! Test hooks: `BF_VIDEO_LOG=1` prints what is applied and why, and once a second the frames drawn
//! (so a cap can be read off it); `BF_WINDOW_SIZE=<w>x<h>` is the `resolution` setting's hook, used at
//! the window's creation in any run (it is the only way to see the demo at another size under
//! `BF_BACKGROUND`); `BF_FRAME_CAP=<n>` the `frame_cap` setting's (not under `BF_CAPTURE`); the
//! monitor's is play_background.rs's `BF_WINDOW_MONITOR`.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use bevy::prelude::*;
use bevy::window::{Monitor, MonitorSelection, PresentMode, PrimaryMonitor, PrimaryWindow, VideoMode, VideoModeSelection, WindowMode as Mode, WindowPosition,
                   WindowResizeConstraints, WindowResolution};

use super::background;
use super::settings::{self, Settings, WindowMode, MIN_FRAME_CAP, MIN_WINDOW};

/// How long the "Keep these settings?" box waits for an answer before the old settings come back:
/// the ticket's 15 s (the product owner's decision of 2026-12-06; the demo's own, as the game has none).
pub const KEEP_SECONDS: f32 = 15.0;

/// Frames between the steps of a window change (`plan`). The mode goes first and the size after it,
/// and bevy_winit and winit need the first to have happened (a window leaving fullscreen gets its old
/// size back, a window that changed monitor its new DPI) before the second means what it should. Three
/// frames is a fit, not a measured need: more than the one winit takes to deliver its resize and
/// scale-factor events to bevy (not checked in a live window: the Video tab's hand checks).
const SETTLE_FRAMES: u32 = 3;

/// The sizes a window is offered, logical pixels, by width then height (the demo's own): the
/// console's 640 x 480 and the 4:3 sizes (1024 x 768, 1280 x 960, 1600 x 1200: what the ticket asks
/// a 4:3 window be checked at), and the 16:9 ones (720p, 900p, 1080p, 1440p, 2160p) with the 1366 x 768
/// laptop panel. Those that fit the monitor are listed (`window_choices`).
pub const WINDOW_SIZES: [(u32, u32); 11] =
    [MIN_WINDOW, (800, 600), (1024, 768), (1280, 720), (1280, 960), (1366, 768), (1600, 900), (1600, 1200), (1920, 1080), (2560, 1440), (3840, 2160)];

/// The smallest video mode fullscreen offers: the console's own size (`MIN_WINDOW`, FUN_0006a750). The
/// monitors' lists hold 320 x 200 and the like, which nothing here is made for.
const MIN_MODE: (u32, u32) = MIN_WINDOW;

/// The height a window leaves its monitor for the system's own: the title bar (about 32 logical pixels
/// on Windows at 100%) and the taskbar (about 48), so a window of the monitor's full height would have
/// its bottom under the taskbar and its top edge off the screen. A fit (a window is offered when it is
/// at least this much shorter than the monitor); borderless is the mode for a monitor's own size.
const WINDOW_MARGIN: u32 = 80;

/// The frame caps the row goes through after OFF, frames a second (the demo's own): 30 is the console's
/// own pace (FUN_00068340's device runs 30 frames a second; its PAL 25 is deliberately not offered, see
/// `MIN_FRAME_CAP`), then the usual monitors' rates. A value of the settings file that isn't among them is
/// listed too, in its place (`cap_choices`).
pub const CAPS: [u32; 6] = [MIN_FRAME_CAP, 60, 90, 120, 144, 240];

/// How long the window must have been still (nothing moved or pulled it) before what the player did to it
/// goes into the settings (`Video::remembered`): a second, the demo's own and a guess at "the player has let
/// go": a drag is a stream of moves, and the file is written at most once a second anyway
/// (`settings::WRITE_EVERY`), so a shorter wait would not save more.
const REMEMBER_AFTER: f64 = 1.0;

/// The most often `Video` is marked changed, in seconds, while the window is being pulled: four times a
/// second, the demo's own. A pull changes the window's size every frame, and the front end makes the OPTIONS
/// screen again each time `Video` changes (play_menu.rs `build`), so each frame of a pull remade it (#509's review).
const MARK_EVERY: f64 = 0.25;

/// How far in from a window's top left, in physical pixels, the point is that must be on a monitor for a place
/// to count as on it (`title_point`): to the right of the corner and a little down, where the title bar is.
/// The corner itself isn't used: a window against a monitor's edge can have its outer corner a few pixels off it.
/// The demo's own choice.
const TITLE_INSET: IVec2 = IVec2::new(32, 16);

/// The last of a frame's wait, which the limiter spins instead of sleeping (`Limiter::pace`): a thread's
/// sleep ends when the system's timer next ticks, which can be a millisecond or more after the time
/// asked, so the wait is slept up to this much before the deadline and spun for the rest. The demo's own
/// choice, a fit: 1.5 ms kept a cap of 144 at 142 to 145 frames a second and a cap of 30 at 30 or 31 on
/// this machine (viewer/docs/settings.md, "How it was checked").
const SPIN: Duration = Duration::from_micros(1500);

/// What the window shows: the three settings the player confirms together (A on any of their rows).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Shown {
    /// windowed, borderless or fullscreen
    pub mode: WindowMode,
    /// the window's logical size (windowed), the video mode's physical size (fullscreen); borderless
    /// is the monitor's own and keeps the last size picked
    pub resolution: (u32, u32),
    /// the monitor, 0 for the first the system lists; none is AUTO, the Monitor row's first choice and the
    /// default: wherever the window is, and at the next start wherever it was last
    pub monitor: Option<u32>,
}

impl Shown {
    /// The three as `Settings` holds them.
    pub fn of(settings: &Settings) -> Shown {
        Shown { mode: settings.window_mode, resolution: settings.resolution, monitor: settings.monitor }
    }

    /// Writes them into `settings`.
    pub fn put(self, settings: &mut Settings) {
        settings.window_mode = self.mode;
        settings.resolution = self.resolution;
        settings.monitor = self.monitor;
    }
}

/// A monitor as the rows see it: what `bevy::window::Monitor` says, in the order the system lists them
/// (`monitor_list`), for the lists and for placing a window.
#[derive(Clone, Debug, PartialEq)]
pub struct MonitorInfo {
    /// the `Monitor` entity (bevy_winit's `MonitorSelection::Entity` finds it by this)
    pub entity: Entity,
    /// the system's name for it (`\\.\DISPLAY1` on Windows), empty if it gives none
    pub name: String,
    /// where its top left is on the desktop, physical pixels
    pub position: IVec2,
    /// its size in its current mode, physical pixels
    pub size: UVec2,
    /// its current refresh rate, millihertz
    pub refresh: Option<u32>,
    /// its DPI scale (1.5 for 150%)
    pub scale: f64,
    /// every video mode it lists (a size, a refresh rate and a bit depth each)
    pub modes: Vec<VideoMode>,
    /// the system's primary monitor
    pub primary: bool,
}

impl MonitorInfo {
    /// The monitor's size in logical pixels, which is what a window's size is.
    pub fn logical(&self) -> (u32, u32) {
        let k = self.scale.max(0.1);
        ((self.size.x as f64 / k).floor() as u32, (self.size.y as f64 / k).floor() as u32)
    }

    /// The size a window can have on this monitor, in logical pixels: its size less `WINDOW_MARGIN` of height.
    pub fn room(&self) -> (u32, u32) {
        let (w, h) = self.logical();
        (w, h.saturating_sub(WINDOW_MARGIN))
    }

    /// What the Monitor row says for monitor `index`: its number from 1 (the settings file counts
    /// from 0) and the system's name without Windows' `\\.\` prefix, "1: DISPLAY1".
    pub fn label(&self, index: usize) -> String {
        let name = self.name.trim().trim_start_matches(r"\\.\");
        if name.is_empty() { format!("MONITOR {}", index + 1) } else { format!("{}: {name}", index + 1) }
    }

    /// Whether physical point `p` is on this monitor.
    fn contains(&self, p: IVec2) -> bool {
        p.x >= self.position.x && p.y >= self.position.y && p.x < self.position.x + self.size.x as i32 && p.y < self.position.y + self.size.y as i32
    }
}

/// The monitors in the order the system lists them: the `Monitor` entities by id, which bevy_winit
/// makes in `available_monitors`' order when the app starts (a query's own order isn't kept). The
/// numbers the file's `monitor` and `BF_WINDOW_MONITOR` count are this order's.
pub fn monitor_list<'a>(monitors: impl IntoIterator<Item = (Entity, &'a Monitor, bool)>) -> Vec<MonitorInfo> {
    let mut all: Vec<MonitorInfo> = monitors.into_iter().map(|(entity, m, primary)| MonitorInfo {
        entity,
        name: m.name.clone().unwrap_or_default(),
        position: m.physical_position,
        size: m.physical_size(),
        refresh: m.refresh_rate_millihertz,
        scale: m.scale_factor,
        modes: m.video_modes.clone(),
        primary,
    }).collect();
    all.sort_by_key(|m| m.entity);
    all
}

/// The distinct sizes of a monitor's video modes from `MIN_MODE` up, by width then height; its own
/// size if it lists none (what a fullscreen row offers).
pub fn fullscreen_choices(monitor: &MonitorInfo) -> Vec<(u32, u32)> {
    let mut sizes: Vec<(u32, u32)> = monitor.modes.iter().map(|m| (m.physical_size.x, m.physical_size.y))
        .filter(|&(w, h)| w >= MIN_MODE.0 && h >= MIN_MODE.1).collect();
    sizes.sort_unstable();
    sizes.dedup();
    if sizes.is_empty() {
        sizes.push((monitor.size.x, monitor.size.y));
    }
    sizes
}

/// The sizes a window is offered: those of `WINDOW_SIZES` that fit the monitor's room for a window
/// (`MonitorInfo::room`; all of them if it isn't known), and `keep`, the size the settings hold, in its
/// place if the list has no such size (a hand-edited 1000x700 shows as itself and steps on from there).
pub fn window_choices(monitor: Option<&MonitorInfo>, keep: (u32, u32)) -> Vec<(u32, u32)> {
    let fits = |s: &&(u32, u32)| monitor.is_none_or(|m| {
        let (w, h) = m.room();
        s.0 <= w && s.1 <= h
    });
    let mut sizes: Vec<(u32, u32)> = WINDOW_SIZES.iter().filter(fits).copied().collect();
    if !sizes.contains(&keep) {
        sizes.push(keep);
        sizes.sort_unstable();
    }
    sizes
}

/// The frame caps the row offers: OFF (0) and `CAPS`, and `keep`, the setting's value, in its place
/// if it is none of them (a hand-edited 75 shows as 75 and steps on from there).
pub fn cap_choices(keep: u32) -> Vec<u32> {
    let mut caps: Vec<u32> = std::iter::once(0).chain(CAPS).collect();
    if !caps.contains(&keep) {
        caps.push(keep);
        caps.sort_unstable();
    }
    caps
}

/// A frame cap a step (-1 or 1) from `at` through `cap_choices`, round at the ends, as a spinner goes.
pub fn cap_step(at: u32, dir: i32) -> u32 {
    let caps = cap_choices(at);
    let place = caps.iter().position(|&c| c == at).unwrap_or(0);
    caps[(place as i32 + dir).rem_euclid(caps.len() as i32) as usize]
}

/// The video mode a fullscreen window of `size` on `monitor` takes: among the modes of that size the
/// one at the monitor's current refresh rate if there is one, else the highest rate, then the deepest
/// colour. None if the monitor has no mode of that size. (The demo's own rule: the game had one mode.
/// bevy_winit takes `VideoModeSelection::Specific` only for an exact size, rate and depth.)
pub fn mode_for(monitor: &MonitorInfo, size: (u32, u32)) -> Option<VideoMode> {
    let key = |m: &VideoMode| (Some(m.refresh_rate_millihertz) == monitor.refresh, m.refresh_rate_millihertz, m.bit_depth);
    monitor.modes.iter().filter(|m| (m.physical_size.x, m.physical_size.y) == size).copied().max_by_key(key)
}

/// The window size that fits monitor `monitor` nearest to `wanted`: itself if it is no bigger than the
/// monitor's logical size, else the largest of `WINDOW_SIZES` that fits its room (`MonitorInfo::room`: the
/// smallest if none does). What is *applied* is checked against the monitor's whole size, so a saved
/// 1280 x 720 window on a 1366 x 768 laptop opens as it always did; the Resolution row *offers* only
/// sizes with room for the window's frame (`window_choices`).
fn fit_window(monitor: &MonitorInfo, wanted: (u32, u32)) -> (u32, u32) {
    let (full_w, full_h) = monitor.logical();
    if wanted.0 <= full_w && wanted.1 <= full_h {
        return wanted;
    }
    let (w, h) = monitor.room();
    WINDOW_SIZES.iter().rev().find(|s| s.0 <= w && s.1 <= h).copied().unwrap_or(WINDOW_SIZES[0])
}

/// What `wanted` comes to on these monitors (monitor `current` for a choice of none): the monitor
/// is a real one (its index), a borderless window has the monitor's size, a fullscreen one a size the
/// monitor has a mode of, a window fits the monitor. **What the monitors can't give falls back to a
/// window on the first monitor** (the ticket's rule: the saved monitor isn't connected, or the saved
/// fullscreen size is none of its modes), each with its note for the warning. With no monitors (nothing
/// to check against) `wanted` as it is.
pub fn resolve(wanted: Shown, monitors: &[MonitorInfo], current: usize) -> (Shown, Vec<String>) {
    let mut notes = vec![];
    if monitors.is_empty() {
        return (wanted, notes);
    }
    let current = current.min(monitors.len() - 1);
    let (mut index, mut mode) = match wanted.monitor {
        None => (current, wanted.mode),
        Some(n) if (n as usize) < monitors.len() => (n as usize, wanted.mode),
        Some(n) => {
            notes.push(format!("monitor {n} isn't connected ({} found): a window on the first monitor instead", monitors.len()));
            (0, WindowMode::Windowed)
        }
    };
    if mode == WindowMode::Fullscreen && !fullscreen_choices(&monitors[index]).contains(&wanted.resolution) {
        let (w, h) = wanted.resolution;
        notes.push(format!("{w}x{h} isn't a video mode of monitor {index}: a window on the first monitor instead"));
        (index, mode) = (0, WindowMode::Windowed);
    }
    let on = &monitors[index];
    let resolution = match mode {
        WindowMode::Borderless => (on.size.x, on.size.y),
        WindowMode::Fullscreen => wanted.resolution,
        WindowMode::Windowed => {
            let fitted = fit_window(on, wanted.resolution);
            if fitted != wanted.resolution {
                notes.push(format!("{}x{} doesn't fit monitor {index} ({}x{}): {}x{} instead", wanted.resolution.0, wanted.resolution.1,
                                   on.logical().0, on.logical().1, fitted.0, fitted.1));
            }
            fitted
        }
    };
    (Shown { mode, resolution, monitor: Some(index as u32) }, notes)
}

/// Where a `size` window (logical) is centred on `monitor`, the window's top left in physical pixels
/// (bevy's own `WindowPosition::Centered`: the monitor's centre without the window's frame, which a
/// size set later by the OS would put off by half the title bar).
fn centred(monitor: &MonitorInfo, size: (u32, u32)) -> IVec2 {
    let (w, h) = ((size.0 as f64 * monitor.scale).round() as i32, (size.1 as f64 * monitor.scale).round() as i32);
    IVec2::new(monitor.position.x + ((monitor.size.x as i32 - w) / 2).max(0), monitor.position.y + ((monitor.size.y as i32 - h) / 2).max(0))
}

/// One change to the window's component (`plan`; bevy_winit does the rest in `Last`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Step {
    /// `Window::mode`
    Mode(Mode),
    /// `Window::resolution`: the logical size
    Size(u32, u32),
    /// `Window::position`: the top left, physical pixels
    At(IVec2),
}

impl Step {
    /// Does it to the window.
    fn apply(self, window: &mut Window) {
        match self {
            Step::Mode(mode) => window.mode = mode,
            Step::Size(w, h) => window.resolution.set(w as f32, h as f32),
            Step::At(p) => window.position = WindowPosition::At(p),
        }
    }
}

/// The steps from window `from` to window `to` (both already `resolve`d), each group with the frames to
/// wait before it. None at all if they are the same. A window gets there in two groups: the mode (and
/// the move to another monitor) now and, `SETTLE_FRAMES` later, its size and its place: a
/// fullscreen or borderless window is one step (the monitor's own size is the mode's). See the module
/// notes for why they are apart. The place of a window is the centre of its monitor, or `at` (the
/// top left, physical pixels) if given: B and the countdown bring a window back to where it was.
pub fn plan(from: &Shown, to: &Shown, monitors: &[MonitorInfo], at: Option<IVec2>) -> VecDeque<(u32, Vec<Step>)> {
    let mut out = VecDeque::new();
    if from == to {
        return out;
    }
    let on = to.monitor.and_then(|n| monitors.get(n as usize));
    match to.mode {
        WindowMode::Windowed => {
            let mut first = vec![];
            if from.mode != WindowMode::Windowed {
                first.push(Step::Mode(Mode::Windowed));
            }
            if let (Some(m), true) = (on, from.monitor != to.monitor) {
                first.push(Step::At(centred(m, to.resolution)));
            }
            let mut then = vec![Step::Size(to.resolution.0, to.resolution.1)];
            if let Some(place) = at.or_else(|| on.map(|m| centred(m, to.resolution))) {
                then.push(Step::At(place));
            }
            if !first.is_empty() {
                out.push_back((0, first));
            }
            out.push_back((if out.is_empty() { 0 } else { SETTLE_FRAMES }, then));
        }
        WindowMode::Borderless => {
            let select = on.map_or(MonitorSelection::Current, |m| MonitorSelection::Entity(m.entity));
            out.push_back((0, vec![Step::Mode(Mode::BorderlessFullscreen(select))]));
        }
        WindowMode::Fullscreen => {
            let step = match on.and_then(|m| mode_for(m, to.resolution).map(|v| (m, v))) {
                Some((m, v)) => Mode::Fullscreen(MonitorSelection::Entity(m.entity), VideoModeSelection::Specific(v)),
                // (a monitor or mode `resolve` didn't check: a borderless window, which can't fail)
                None => Mode::BorderlessFullscreen(on.map_or(MonitorSelection::Current, |m| MonitorSelection::Entity(m.entity))),
            };
            out.push_back((0, vec![Step::Mode(step)]));
        }
    }
    out
}

/// A change waiting for the player's answer: what to put back, and the seconds left.
#[derive(Clone, Copy, Debug)]
struct Pending {
    /// the rows as they were when the window last matched them (`Video::rows`), for B
    rows: Shown,
    /// the window as it was (`Video::applied`), for B
    window: Shown,
    /// where its top left was (`Video::at`), if it was a window with a place, for B
    at: Option<IVec2>,
    /// seconds until it goes back by itself
    left: f32,
    /// the whole seconds the box shows now (`left` rounded up: 15, 14 ... 1), to make the box again
    /// when it changes
    shown: u32,
}

/// What `Video::request` did.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Requested {
    /// the choices are what the window already shows: nothing to try
    Nothing,
    /// they were applied, and the box asks whether to keep them
    Asking,
    /// they differ from what the settings have only in what the window can't show (AUTO, or the monitor
    /// the window is on by number): nothing to try, so no box; they were kept at once and the caller puts them
    /// into the settings (`Video::write_to`)
    Saved,
}

/// Which of the Video tab's rows has its choices from the window and the monitors rather than from
/// one setting (play_settings_menu.rs `Control::Video`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Field {
    /// Window Mode: windowed, borderless, fullscreen (staged: A applies)
    Mode,
    /// Resolution: a window's sizes, the monitor's modes in fullscreen (staged)
    Size,
    /// Monitor: AUTO, then the monitors by name (staged)
    Monitor,
    /// Frame Cap: OFF and `CAPS` (`Settings::frame_cap`, at once)
    Cap,
}

impl Field {
    /// Whether the row's choice waits for A (the three that change the window) rather than acting at once.
    pub fn is_tried(self) -> bool {
        self != Field::Cap
    }
}

/// The window mode's three words in the rows' order, as the game's choices are written (capitals).
pub const MODES: [(WindowMode, &str); 3] = [(WindowMode::Windowed, "WINDOWED"), (WindowMode::Borderless, "BORDERLESS"), (WindowMode::Fullscreen, "FULLSCREEN")];

/// The Video tab's state: the window's three choices staged by their rows, what the window shows, the
/// change waiting for an answer, the steps still to take, and the monitors. A resource from the start
/// (`plugin`).
#[derive(Resource)]
pub struct Video {
    /// what the three rows show: the settings' values at the start, then the player's choices
    pub staged: Shown,
    /// what the window shows (`resolve`d)
    applied: Shown,
    /// the rows' own choices (not `resolve`d: a monitor of none stays none) that gave the window as it is: the
    /// settings' at the start, then each kept change; B and the countdown put them back
    rows: Shown,
    /// the size the window had last, and the video mode's last, in logical and physical pixels: a mode
    /// change brings the rows' resolution back to the one that mode last had (the setting holds only the
    /// current mode's)
    window_size: (u32, u32),
    full_size: Option<(u32, u32)>,
    /// a change the box is asking about
    pending: Option<Pending>,
    /// the window's steps still to take, each group after its frames
    queue: VecDeque<(u32, Vec<Step>)>,
    /// the monitors now (`watch`)
    monitors: Vec<MonitorInfo>,
    /// the monitor the window is on (`watch`): the one its centre is on, the last it was on when it has no place
    /// (a window minimised), the primary one before it has had a place
    current: usize,
    /// where the window's top left is (physical pixels) as `watch` last saw it while the window was the
    /// player's to move (windowed, no box, nothing queued), for B (`Pending::at`)
    at: Option<IVec2>,
    /// whether `start` has run (it waits for the first `Monitor` entities)
    booted: bool,
    /// how the window was made (`created`)
    created: Shown,
    /// the settings' three as last seen, to tell a change from elsewhere (a test hook, a later
    /// SETTINGS row) from this module's own `keep`
    saved: Shown,
    /// why the window isn't changed in this run (`dry`), if it isn't
    dry: Option<&'static str>,
    /// `BF_VIDEO_LOG`
    log: bool,
    /// seconds since the start (the log's time)
    clock: f64,
    /// the place the settings remembered at the start (`Settings::window_position`): none in a dry run, with
    /// `BF_WINDOW_MONITOR` set (`uses_place`) or if the file has none. Where a windowed window was made, and
    /// which monitor a borderless or fullscreen one on AUTO opens on
    place: Option<IVec2>,
    /// whether this run saves what the player does to the window (`remembered`): one that changes its window and
    /// isn't a test run (`plugin`)
    remember: bool,
    /// something the player did to the window (moved, pulled, or a kept change that put it elsewhere) that the
    /// settings don't have yet (`remembered` puts it there)
    unsaved: bool,
    /// the clock (`clock`'s seconds) at the last such change: `remembered` waits `REMEMBER_AFTER` from it, so a drag
    /// that goes on writes nothing
    changed_at: f64,
    /// whether `watch` has found the window the player's to move once: the place it sees then is the window's as it
    /// starts, not a move of the player's. A change the player keeps as a window (`keep`) sets it, the window being the
    /// demo's from then on: a session that started borderless never had a first place to take
    baselined: bool,
    /// whether the window has had a place: with none after that (a window minimised) `current` stays where it was
    placed_once: bool,
    /// whether `watch` found the window the player's to move (`idle`) at its last frame, for `remembered`
    watching: bool,
    /// the state changed (`track`) since `Video` was last marked changed, which the front end's screen is made again
    /// for: `watch` marks it at most every `MARK_EVERY`
    stale: bool,
    /// the real clock (`Time<Real>`) at the last mark (negative infinity before the first)
    marked: f64,
}

impl Video {
    /// The state a run starts with: the rows at the settings' values, the window as `created` made it.
    pub fn new(settings: &Settings, dry: Option<&'static str>, log: bool) -> Video {
        let created = created(settings, dry, size_hook());
        let shown = Shown::of(settings);
        let window_size = if shown.mode == WindowMode::Fullscreen { Settings::default().resolution } else { shown.resolution };
        let full_size = (shown.mode == WindowMode::Fullscreen).then_some(shown.resolution);
        let place = if uses_place(dry) { settings.window_position.map(|(x, y)| IVec2::new(x, y)) } else { None };
        Video { staged: shown, applied: created, rows: shown, window_size, full_size, pending: None, queue: VecDeque::new(), monitors: vec![], current: 0,
                at: None, booted: false, created, saved: shown, dry, log, clock: 0.0, place, remember: false, unsaved: false, changed_at: 0.0, baselined: false,
                placed_once: false, watching: false, stale: false, marked: f64::NEG_INFINITY }
    }

    /// Makes the run save what the player does to the window (`remembered`), if it may: `plugin` asks for it in a run
    /// that isn't a test run, and a dry run never does (it changes nothing of its window).
    pub fn remembering(mut self, on: bool) -> Video {
        self.remember = on && self.dry.is_none();
        self
    }

    /// Says something with `BF_VIDEO_LOG` on: "video: t 3.40: ...".
    fn say(&self, text: &str) {
        if self.log {
            println!("video: t {:.2}: {text}", self.clock);
        }
    }

    /// Whether the box is up (a change waits for A or B).
    pub fn asking(&self) -> bool {
        self.pending.is_some()
    }

    /// The whole seconds the box shows (15 down to 1); 0 with no box.
    pub fn seconds_left(&self) -> u32 {
        self.pending.map_or(0, |p| p.shown)
    }

    /// Whether the rows hold a choice that would change the window: A tries it (`request`).
    pub fn moves(&self) -> bool {
        resolve(self.staged, &self.monitors, self.current).0 != self.applied
    }

    /// Whether the rows hold a choice A has something to do with: one that would change the window (`moves`), or one
    /// the window shows already but the settings don't have (AUTO for the monitor it is on, or the other way round).
    pub fn differs(&self) -> bool {
        self.moves() || self.staged != self.rows
    }

    /// The monitors, for the rows' words.
    pub fn monitors(&self) -> &[MonitorInfo] {
        &self.monitors
    }

    /// Gives a test's `Video` the monitors a run would learn from the `Monitor` entities (`watch`) and starts it
    /// as the first frame with them does (`start`), for the menu's tests of the rows' words.
    #[cfg(test)]
    pub fn set_monitors(&mut self, monitors: Vec<MonitorInfo>) {
        self.monitors = monitors;
        self.start();
    }

    /// The monitor the staged choice means (the window's own for none), its place in `monitors`.
    pub fn staged_monitor(&self) -> usize {
        match self.staged.monitor {
            Some(n) if (n as usize) < self.monitors.len() => n as usize,
            _ => self.current.min(self.monitors.len().saturating_sub(1)),
        }
    }

    /// The sizes the Resolution row goes through for the staged mode and monitor.
    pub fn size_choices(&self) -> Vec<(u32, u32)> {
        let on = self.monitors.get(self.staged_monitor());
        match (self.staged.mode, on) {
            (WindowMode::Windowed, _) => window_choices(on, self.staged.resolution),
            (WindowMode::Borderless, Some(m)) => vec![(m.size.x, m.size.y)],
            (WindowMode::Fullscreen, Some(m)) => fullscreen_choices(m),
            (_, None) => vec![self.staged.resolution],
        }
    }

    /// The rows' choice of the staged display after a step on `field` (-1 or 1), none if the step
    /// changes nothing (borderless has one size): the rows only stage it, A applies it
    /// (`request`). The Monitor row goes AUTO, the monitors by number, round to AUTO again. A new mode or
    /// monitor brings the resolution to one the monitor has (fullscreen: the monitor's own size if the old
    /// one is no mode of it; a window: one that fits it).
    pub fn staged_after(&self, field: Field, dir: i32) -> Option<Shown> {
        let mut next = self.staged;
        match field {
            Field::Mode => {
                let at = MODES.iter().position(|m| m.0 == next.mode).unwrap_or(0) as i32;
                next.mode = MODES[(at + dir).rem_euclid(MODES.len() as i32) as usize].0;
            }
            Field::Size => {
                let sizes = self.size_choices();
                let at = sizes.iter().position(|&s| s == next.resolution).unwrap_or(0) as i32;
                next.resolution = sizes[(at + dir).rem_euclid(sizes.len() as i32) as usize];
                if next.mode == WindowMode::Borderless {
                    // (one size, the monitor's: nothing to step; the remembered window size stays)
                    return None;
                }
            }
            Field::Monitor => {
                // (AUTO first, then the monitors by number; a pin on a monitor the system no longer has counts as the last)
                let all = self.monitors.len() as i32;
                let at = next.monitor.map_or(0, |n| (n as i32 + 1).min(all));
                let to = (at + dir).rem_euclid(all + 1);
                next.monitor = (to > 0).then(|| to as u32 - 1);
            }
            Field::Cap => return None,
        }
        // (a new mode or monitor brings the resolution to the one that mode last had, if the monitor has it:
        // a window's size fitted to it, a video mode of it or its own size)
        let on = next.monitor.map_or(self.current, |n| n as usize).min(self.monitors.len().saturating_sub(1));
        if let (Some(m), true) = (self.monitors.get(on), field != Field::Size) {
            next.resolution = match next.mode {
                WindowMode::Windowed => fit_window(m, self.window_size),
                WindowMode::Fullscreen => self.full_size.filter(|s| fullscreen_choices(m).contains(s)).unwrap_or((m.size.x, m.size.y)),
                WindowMode::Borderless => self.window_size,
            };
        }
        (next != self.staged).then_some(next)
    }

    /// Stages a choice `staged_after` gave (the rows only stage it: A applies it, `request`), and keeps the
    /// size it has for its mode (`window_size`, `full_size`).
    pub fn stage(&mut self, next: Shown) {
        match next.mode {
            WindowMode::Windowed => self.window_size = next.resolution,
            WindowMode::Fullscreen => self.full_size = Some(next.resolution),
            WindowMode::Borderless => {}
        }
        self.staged = next;
    }

    /// A on one of the three rows: applies the staged choice to the window and asks whether to keep
    /// it (`Requested::Asking`); `Nothing` when it is what the window and the rows have already. The settings
    /// don't change until `keep`. A choice the window shows already but the rows don't have (AUTO for the
    /// monitor it is on, or the other way round) has nothing to try: it is kept at once (`Requested::Saved`).
    pub fn request(&mut self) -> Requested {
        let (target, notes) = resolve(self.staged, &self.monitors, self.current);
        if target == self.applied {
            if self.staged == self.rows {
                return Requested::Nothing;
            }
            self.say(&format!("kept without asking: the window shows {} already", describe(&self.staged, &self.monitors)));
            self.rows = self.staged;
            self.saved = self.staged;
            return Requested::Saved;
        }
        for note in &notes {
            self.say(&format!("note: {note}"));
        }
        self.say(&format!("applying {} because the player confirmed the Video tab's Window Mode, Resolution and Monitor (was {}); asking to keep them for {KEEP_SECONDS} s",
                          describe(&target, &self.monitors), describe(&self.applied, &self.monitors)));
        self.pending = Some(Pending { rows: self.rows, window: self.applied, at: self.at, left: KEEP_SECONDS, shown: KEEP_SECONDS.ceil() as u32 });
        self.go(target);
        Requested::Asking
    }

    /// Puts the window on `target`: the steps are queued (or, in a dry run, said and dropped).
    fn go(&mut self, target: Shown) {
        self.go_at(target, None);
    }

    /// `go`, a window put at `at` (its top left) rather than centred on its monitor: where B brings the old one back to.
    /// Nothing is queued in a dry run (`dry`: the window's component is never touched), whatever the state says.
    fn go_at(&mut self, target: Shown, at: Option<IVec2>) {
        let steps = plan(&self.applied, &target, &self.monitors, at);
        if let Some(why) = self.dry {
            if !steps.is_empty() {
                self.say(&format!("not applied to the window: {why} (the state is as if it were)"));
            }
        } else {
            // (after what is still queued: a change asked for before the last one's steps were done)
            self.queue.extend(steps);
        }
        self.applied = target;
    }

    /// Leaving the OPTIONS screen: what the rows staged and A never tried is dropped, so the rows show the window
    /// as it is (what the last kept or reverted change made it) when the screen is opened again. Nothing while the
    /// box is up (the screen can't be left then).
    pub fn forget_staged(&mut self) {
        if self.pending.is_none() && self.staged != self.rows {
            self.say("left the Video tab: the choices that were never tried are dropped");
            let rows = self.rows;
            self.stage(rows);
        }
    }

    /// A in the box: the choice stays, and goes into the settings (where the file saves it): `write_to`. The window the demo
    /// put it at (a window centred on its monitor, say) is not the window's start any more: the first place `watch` sees of it
    /// now is a change to remember (`baselined`). A session that started borderless or fullscreen never had a first place
    /// to take, so a switch to windowed kept there was not saved, and the file kept the home place a borderless window leaves,
    /// the monitor's corner (#509's re-review).
    pub fn keep(&mut self, settings: &mut Settings) {
        let Some(_) = self.pending.take() else { return };
        self.say("kept: the player pressed A");
        self.rows = self.staged;
        self.saved = self.staged;
        self.write_to(settings);
        self.baselined = true;
    }

    /// Puts the choices the rows have kept (`rows`: after `keep` or a `Requested::Saved`) into `settings`, which the
    /// file saves. AUTO stays "auto" in the file (the product owner's decision of 2026-12-07: it is a choice, not a
    /// monitor), and for a borderless or fullscreen window, which has no place of its own to remember, it also leaves a
    /// place on the monitor the window is on (`home_point`): AUTO is where the window was last, and the file says
    /// where that is by it (`start` opens the window on the monitor that place is on).
    pub fn write_to(&self, settings: &mut Settings) {
        self.rows.put(settings);
        if self.rows.monitor.is_none() && self.rows.mode != WindowMode::Windowed {
            if let Some(p) = self.home_point() {
                settings.window_position = Some((p.x, p.y));
            }
        }
    }

    /// A place on the monitor the window is on, for AUTO's home (`write_to`): where the window last was as a window
    /// (`at`) if that is on this monitor, else this monitor's top left. None while there are no monitors.
    fn home_point(&self) -> Option<IVec2> {
        let on = self.monitors.get(self.current)?;
        Some(self.at.filter(|&p| on.contains(title_point(p))).unwrap_or(on.position))
    }

    /// The monitor a window whose top left is at `place` is on, for a place the settings remembered: the one the
    /// title bar's point (`title_point`) is on; none if it is on no monitor (one that was unplugged, or moved).
    fn place_monitor(&self, place: IVec2) -> Option<usize> {
        self.monitors.iter().position(|m| m.contains(title_point(place)))
    }

    /// B in the box, or the countdown's end (`why`): the window and the rows go back to what they were.
    pub fn revert(&mut self, why: &str) {
        let Some(p) = self.pending.take() else { return };
        self.say(&format!("reverted to {}: {why}", describe(&p.window, &self.monitors)));
        self.stage(p.rows);
        self.go_at(p.window, p.at);
    }

    /// The window's own start: the first frame the monitors are known. Checks the saved choice against
    /// them (`resolve`: a monitor or a mode that isn't there falls back to a window on the first
    /// monitor, warned of), and brings the window from how it was made (`created`) to it. The rows show
    /// what the window shows when it fell back (the file is left as it was), the settings' own
    /// otherwise. No box: nothing is being tried. It takes up the remembered place (`place`) as well: a windowed
    /// window was made at it (`made_window`) and must be on a monitor (by its title bar), and on the pinned one (by its
    /// title bar or its centre), or it is centred on its monitor with a warning (the file keeps the place, which comes
    /// back with the monitor); a borderless or fullscreen
    /// window on AUTO was made on the primary monitor, not knowing the monitors, and is opened on the monitor the place
    /// is on.
    fn start(&mut self) {
        self.booted = true;
        let primary = self.monitors.iter().position(|m| m.primary).unwrap_or(0);
        // (a monitor that wasn't there when the window was made left it where the system puts it)
        let mut made = self.created;
        if made.monitor.is_some_and(|n| n as usize >= self.monitors.len()) {
            made.monitor = None;
        }
        // (a borderless or fullscreen window on AUTO was made on the primary monitor, the monitors not being known: it opens
        // where its remembered place is, the monitor it was last on)
        if made.mode != WindowMode::Windowed && self.staged.monitor.is_none() {
            if let Some(on) = self.place.and_then(|p| self.place_monitor(p)) {
                self.current = on;
                self.placed_once = true;
            }
        }
        let (target, notes) = resolve(self.staged, &self.monitors, self.current);
        // (a window made borderless is on the monitor it was asked for, the primary one for AUTO; a windowed one is
        // where its place put it, the monitor `watch` took from that)
        let made_on = if made.mode == WindowMode::Windowed { self.current } else { primary };
        self.applied = resolve(made, &self.monitors, made_on).0;
        if made.mode == WindowMode::Windowed {
            // (a window is the size it was made at, whatever the monitor can hold: the steps below size it. Fitting it
            // here too left a window of 3840 x 2160 on a smaller monitor as it was, with the state saying it was fitted)
            self.applied.resolution = made.resolution;
        }
        // (a window made at its remembered place: that must be on a monitor, and on the pinned one, or the window is
        // centred on its monitor. The file is left as it is: the place comes back with the monitor. The place is on the
        // pinned monitor by its title bar or by the window's centre, the monitor `watch` has just taken the state's from
        // and the pin follows the window by: a window dragged until its centre crossed to the second monitor, its title bar
        // still on the first, is where the player put it; #509's re-review)
        let mut place_notes = vec![];
        let mut centre = None;
        if let (WindowMode::Windowed, Some(p)) = (made.mode, self.place) {
            let on = self.place_monitor(p);
            let centre_on = self.placed_once.then_some(self.current);
            let pinned = self.staged.monitor.filter(|&n| (n as usize) < self.monitors.len());
            if on.is_none() {
                place_notes.push(format!("the remembered window place ({}, {}) isn't on any monitor: the window is centred instead", p.x, p.y));
            } else if let Some(n) = pinned.filter(|&n| Some(n as usize) != on && Some(n as usize) != centre_on) {
                place_notes.push(format!("the remembered window place ({}, {}) isn't on monitor {n}: the window is centred on it instead", p.x, p.y));
            }
            if !place_notes.is_empty() {
                centre = target.monitor.and_then(|n| self.monitors.get(n as usize)).map(|m| centred(m, target.resolution));
            }
        }
        for note in notes.iter().chain(&place_notes) {
            eprintln!("video: warning: {note}");
            self.say(&format!("warning: {note}"));
        }
        if self.log {
            for (i, m) in self.monitors.iter().enumerate() {
                let sizes = fullscreen_choices(m).iter().map(|s| format!("{}x{}", s.0, s.1)).collect::<Vec<_>>().join(" ");
                let hz = m.refresh.map_or("?".to_string(), |r| format!("{:.0}", r as f64 / 1000.0));
                self.say(&format!("monitor {i}: {} {}x{} at ({}, {}), scale {}, {hz} Hz{}; {} video modes, fullscreen offers {sizes}", m.name, m.size.x, m.size.y,
                                  m.position.x, m.position.y, m.scale, if m.primary { ", primary" } else { "" }, m.modes.len()));
            }
        }
        self.say(&format!("start: the settings say {}; the window was made as {}", describe(&self.staged, &self.monitors), describe(&self.applied, &self.monitors)));
        if !notes.is_empty() {
            self.stage(target);
        }
        self.rows = self.staged;
        self.go(target);
        if let (Some(at), None) = (centre, self.dry) {
            self.queue.push_back((0, vec![Step::At(at)]));
        }
    }

    /// Whether the window is the player's to move: started, a window that does what it is told (not a dry run),
    /// windowed in the state and in the component, with no box up and nothing queued. Only then does `watch` take
    /// what the window shows of itself for the state's: while a change is being made (or tried) the state
    /// says what it is to be, not what the system has got to yet.
    fn idle(&self, window: &Window) -> bool {
        self.booted && self.dry.is_none() && self.pending.is_none() && self.queue.is_empty() && self.applied.mode == WindowMode::Windowed
            && window.mode == Mode::Windowed
    }

    /// Whether the window's logical `size` and the monitor `on` its centre is on (none while it has no place) are
    /// not what the state says. A pixel either way is no change: bevy rounds a logical size to physical pixels
    /// (`WindowResolution::set` cuts it), which at a scale of 110% hands back a size one short.
    fn differs_from(&self, size: (u32, u32), on: Option<usize>) -> bool {
        let near = size.0.abs_diff(self.applied.resolution.0) <= 1 && size.1.abs_diff(self.applied.resolution.1) <= 1;
        !near || on.is_some_and(|n| self.applied.monitor != Some(n as u32))
    }

    /// The window moved or pulled by the player's hand: the state takes its size and its monitor, so that B, the rows
    /// and what is saved are about the window as it is and not as the demo last put it. The rows are the window's
    /// too as long as the player staged nothing; a choice staged and not tried stays staged. A Monitor row on a
    /// monitor follows the window to the one it is dragged to. The size is taken only if it is more than a pixel off the
    /// state's (#509's review: a window moved to another monitor is not a resized one, and bevy's rounding of a logical
    /// size to physical pixels would have been recorded as one). `now` is the clock: the change waits to be saved
    /// (`remembered`) and to be shown (`MARK_EVERY`); the first thing `watch` finds of the window (`baselined`) is the window
    /// as it starts, which the state takes but the file is not rewritten for.
    fn track(&mut self, size: (u32, u32), on: Option<usize>, now: f64) {
        let was = self.applied;
        let mut shown = was;
        let resized = size.0.abs_diff(was.resolution.0) > 1 || size.1.abs_diff(was.resolution.1) > 1;
        if resized {
            shown.resolution = size;
        }
        if let Some(n) = on {
            shown.monitor = Some(n as u32);
        }
        self.say(&format!("the window was moved or resized by hand: {} (the state had {})", describe(&shown, &self.monitors), describe(&was, &self.monitors)));
        let clean = self.staged == self.rows;
        self.applied = shown;
        if self.rows.mode == WindowMode::Windowed {
            if resized {
                self.rows.resolution = size;
            }
            if self.rows.monitor.is_some() {
                self.rows.monitor = shown.monitor;
            }
        }
        if clean {
            let rows = self.rows;
            self.stage(rows);
        }
        self.stale = true;
        // (what is found at the first frame the window is watched is the window as it starts, which the state takes but the file
        // isn't rewritten for: a window whose centre is on another monitor than its pin, say; #509's re-review)
        if self.baselined {
            self.unsaved = true;
            self.changed_at = now;
        }
    }

    /// Puts what the player did to the window (`unsaved`: moved, pulled, or put elsewhere by a kept change) into `settings`
    /// once it has been still for `REMEMBER_AFTER`, or at once when `leaving` (the demo is ending): its size, its place and,
    /// when the Monitor row is on a monitor, that monitor; AUTO stays AUTO (the place says where the window is). Whether it
    /// wrote, so that the caller marks `Settings` changed only then. Only in a run that remembers (`remembering`), for a window
    /// the player has to itself (`watching`: windowed, no box up, nothing queued, which is asked again here: a request can come
    /// in the frame after `watch` and before this, and the window is then the tried one, not the player's; #509's re-review)
    /// and a file that says windowed: a window the start put on the first monitor because the file's fullscreen has no monitor
    /// to open on is the demo's, and the file keeps its answer. A pin on a monitor that isn't connected is the file's to
    /// keep as well: the window the start put on the first monitor in its place is the demo's, and what the player does to it
    /// is remembered (its place and size) without the pin leaving the monitor that will come back; one on a monitor that is
    /// there follows the window.
    fn remembered(&mut self, settings: &mut Settings, now: f64, leaving: bool) -> bool {
        if !self.remember || !self.unsaved || (!leaving && now - self.changed_at < REMEMBER_AFTER) || !self.watching || self.pending.is_some() || !self.queue.is_empty() {
            return false;
        }
        self.unsaved = false;
        if settings.window_mode != WindowMode::Windowed {
            return false;
        }
        let mut wrote = false;
        let size = self.applied.resolution;
        if size.0.abs_diff(settings.resolution.0) > 1 || size.1.abs_diff(settings.resolution.1) > 1 {
            settings.resolution = size;
            wrote = true;
        }
        if let Some(p) = self.at.filter(|p| settings.window_position != Some((p.x, p.y))) {
            settings.window_position = Some((p.x, p.y));
            wrote = true;
        }
        if let Some(n) = self.applied.monitor.filter(|&n| settings.monitor.is_some_and(|pin| (pin as usize) < self.monitors.len() && pin != n)) {
            settings.monitor = Some(n);
            wrote = true;
        }
        if wrote {
            self.saved = Shown::of(settings);
            let place = self.at.map_or("no place".to_string(), |p| format!("({}, {})", p.x, p.y));
            self.say(&format!("remembered for the next start: {}, at {place}{}", describe(&Shown::of(settings), &self.monitors), if leaving { " (the demo is ending)" } else { "" }));
        }
        wrote
    }

    /// A change of the settings from elsewhere (a test hook; a later SETTINGS row) is taken up
    /// without a box (there is nothing to keep: it was asked for from outside).
    fn adopt(&mut self, now: Shown) {
        self.say(&format!("settings changed from outside the Video tab: {}", describe(&now, &self.monitors)));
        self.saved = now;
        self.stage(now);
        self.rows = now;
        let target = resolve(now, &self.monitors, self.current).0;
        if target != self.applied {
            self.go(target);
        }
    }
}

/// A window as the log says it: "windowed 1280x720 on monitor 0 (\\.\DISPLAY1)".
fn describe(shown: &Shown, monitors: &[MonitorInfo]) -> String {
    let on = shown.monitor.map_or("wherever it is".to_string(), |n| match monitors.get(n as usize) {
        Some(m) => format!("monitor {n} ({})", m.name),
        None => format!("monitor {n}"),
    });
    let mode = MODES.iter().find(|m| m.0 == shown.mode).map_or("?", |m| m.1).to_lowercase();
    format!("{mode} {}x{} on {on}", shown.resolution.0, shown.resolution.1)
}

/// Whether `BF_VIDEO_LOG` is on (set, and not `0`): the log of what is applied and why, and of the frames a second.
pub fn log_on() -> bool {
    std::env::var("BF_VIDEO_LOG").is_ok_and(|v| v.trim() != "0")
}

/// Whether `BF_WINDOW_SIZE` is set: the window's size at its creation then comes from it in any run.
fn size_hook() -> bool {
    std::env::var("BF_WINDOW_SIZE").is_ok_and(|v| !v.trim().is_empty())
}

/// Why this run doesn't change its window, if it doesn't: `BF_BACKGROUND` (play_background.rs's trap: a
/// window it showed behind winit's back is hidden for good by a change of mode) or `BF_CAPTURE` (a
/// capture's frames are its own size, #240). The variable's name, for the log.
pub fn dry() -> Option<&'static str> {
    if background::on() {
        Some("BF_BACKGROUND")
    } else if std::env::var("BF_CAPTURE").is_ok() {
        Some("BF_CAPTURE")
    } else {
        None
    }
}

/// The window's three as it is **made** (before there are monitors to check against), the part
/// of the settings that can't fail there: a window of the size on the monitor, or, for borderless and
/// for fullscreen (bevy_winit panics for a fullscreen window whose monitor it hasn't got, and its
/// video modes are in `Monitor` only once the app runs), a borderless window on the monitor. In a
/// dry run (`dry`) a window of the default size, or `BF_WINDOW_SIZE`'s, on the monitor's setting
/// (`BF_WINDOW_MONITOR`'s hook, as before this ticket).
pub fn created(settings: &Settings, dry: Option<&str>, size_hook: bool) -> Shown {
    if dry.is_some() {
        let resolution = if size_hook { settings.resolution } else { Settings::default().resolution };
        return Shown { mode: WindowMode::Windowed, resolution, monitor: settings.monitor };
    }
    let mode = if settings.window_mode == WindowMode::Windowed { WindowMode::Windowed } else { WindowMode::Borderless };
    Shown { mode, resolution: settings.resolution, monitor: settings.monitor }
}

/// Whether a run uses the place the settings remember (`Settings::window_position`): one that changes its window
/// (not `BF_BACKGROUND` or `BF_CAPTURE`: a window put somewhere at its creation is what play_background.rs's trap
/// allows, but those runs' windows are the hooks', not the player's) and doesn't name its monitor by `BF_WINDOW_MONITOR`
/// (the hook's monitor wins over a place on another).
fn uses_place(dry: Option<&str>) -> bool {
    dry.is_none() && std::env::var_os("BF_WINDOW_MONITOR").is_none()
}

/// The point of a window whose top left is `place` that has to be on a monitor for the place to be one the player can
/// reach: a little in from the corner, on the title bar (`TITLE_INSET`). A sum that stops at the end of an `i32`: a place
/// that far out is on no monitor, not a panic (`settings::MAX_PLACE` keeps the file's places far from it; #509's re-review).
fn title_point(place: IVec2) -> IVec2 {
    place.saturating_add(TITLE_INSET)
}

/// The demo's primary window, from the settings and before it shows (the call in play.rs `main`):
/// play_background.rs's window (its monitor and its background behaviour), of the size the settings
/// hold if it is windowed, or borderless on the monitor (`created`); VSync off made as it is made, a
/// capture never. No flash of a default window.
pub fn window(settings: &Settings) -> Window {
    made_window(settings, dry(), size_hook(), std::env::var("BF_CAPTURE").is_ok())
}

/// `window` for a run that is `dry`, has the size hook (`size_hook`) and is a `capture` or not, so that a test can ask
/// for any. A windowed window is made at its remembered place (`Settings::window_position`, `uses_place`: physical
/// pixels, the outer corner, which bevy_winit gives the window as it makes it), and none can be pulled below the game's
/// own 640 x 480 (`MIN_WINDOW`: `WindowResizeConstraints`, which bevy_winit gives the window's minimum inner size as it
/// makes it; #509's review: the screens lay out and the rows offer nothing below it).
fn made_window(settings: &Settings, dry: Option<&str>, size_hook: bool, capture: bool) -> Window {
    let made = created(settings, dry, size_hook);
    let mut w = background::window(made.monitor);
    match made.mode {
        WindowMode::Windowed => {
            w.resolution = WindowResolution::new(made.resolution.0 as f32, made.resolution.1 as f32);
            if let (true, Some((x, y))) = (uses_place(dry), settings.window_position) {
                w.position = WindowPosition::At(IVec2::new(x, y));
            }
        }
        _ => w.mode = Mode::BorderlessFullscreen(made.monitor.map_or(MonitorSelection::Primary, |n| MonitorSelection::Index(n as usize))),
    }
    w.resize_constraints = WindowResizeConstraints { min_width: MIN_WINDOW.0 as f32, min_height: MIN_WINDOW.1 as f32, ..default() };
    if !capture {
        w.present_mode = present_mode(settings.vsync);
    }
    w
}

/// The frame limiter's clock (`limit`): when the frame in hand may end, and so how long to wait.
#[derive(Default)]
pub struct Limiter {
    /// the time the current frame is due to end; none before the first one
    due: Option<Instant>,
}

impl Limiter {
    /// How long a frame ending at `now` has to wait to last `period`, and the deadline of the next:
    /// the old deadline plus a period, so a frame that ran short is made up by the next and the rate
    /// is `period` on average; one more than a period late starts again from `now` rather than
    /// running ahead to catch up. The first frame waits for nothing.
    pub fn wait(&mut self, now: Instant, period: Duration) -> Duration {
        let due = self.due.unwrap_or(now);
        self.due = Some(if now > due + period { now + period } else { due + period });
        due.saturating_duration_since(now)
    }

    /// The wait done: a sleep to `SPIN` short of the deadline, a spin for the rest.
    pub fn pace(&mut self, period: Duration) {
        let wait = self.wait(Instant::now(), period);
        if wait.is_zero() {
            return;
        }
        let end = Instant::now() + wait;
        if wait > SPIN {
            std::thread::sleep(wait - SPIN);
        }
        while Instant::now() < end {
            std::hint::spin_loop();
        }
    }

    /// Forget the deadline (the cap went off): the next cap starts from its own first frame.
    pub fn reset(&mut self) {
        self.due = None;
    }
}

/// The frame's last step (`Last`): waits for the cap, if there is one. Not in a capture's run
/// (`plugin`).
fn limit(settings: Res<Settings>, mut limiter: Local<Limiter>) {
    if settings.frame_cap == 0 {
        limiter.reset();
        return;
    }
    limiter.pace(Duration::from_secs_f64(1.0 / settings.frame_cap as f64));
}

/// Writes how many frames were drawn each second to the log (`BF_VIDEO_LOG`), so a cap can be read
/// off it: "video: 30 frames in 1.00 s (cap 30)".
fn fps_log(time: Res<Time<Real>>, settings: Res<Settings>, mut seen: Local<(f64, u32)>) {
    seen.1 += 1;
    let now = time.elapsed_secs_f64();
    if seen.0 == 0.0 {
        seen.0 = now;
    }
    if now - seen.0 >= 1.0 {
        let cap = if settings.frame_cap == 0 { "no cap".to_string() } else { format!("cap {}", settings.frame_cap) };
        println!("video: t {now:.2}: {} frames in {:.2} s ({cap}, vsync {})", seen.1, now - seen.0, if settings.vsync { "on" } else { "off" });
        *seen = (now, 0);
    }
}

/// Keeps the monitor list, the window's monitor and (while it is the player's to move) the window's own size and place
/// up to date. The list is made again only when a `Monitor` is added, changed or removed (it copies every video mode);
/// `Video` is written only when something changes: the place, which isn't shown, without marking it, and a pull of the
/// window, which is shown, marked at most every `MARK_EVERY` (the front end is made again at each mark).
fn watch(monitors: Query<(Entity, &Monitor, Has<PrimaryMonitor>)>, news: Query<(), Or<(Changed<Monitor>, Added<PrimaryMonitor>)>>, mut gone: RemovedComponents<Monitor>,
         window: Query<&Window, With<PrimaryWindow>>, mut video: ResMut<Video>, time: Res<Time<Real>>) {
    let now = time.elapsed_secs_f64();
    video.bypass_change_detection().clock = now;
    let gone = gone.read().count() > 0;
    if gone || !news.is_empty() {
        let list = monitor_list(monitors.iter());
        if list != video.monitors {
            video.monitors = list;
        }
    }
    // (the window's monitor: the one its centre is on, once it has a place)
    let window = window.single().ok();
    let place = window.and_then(|w| match w.position {
        WindowPosition::At(p) => Some(p),
        _ => None,
    });
    let placed = window.zip(place).and_then(|(w, p)| {
        // (saturating: a place at the end of the numbers is on no monitor, not an overflow)
        let centre = p.saturating_add(IVec2::new((w.resolution.physical_width() / 2) as i32, (w.resolution.physical_height() / 2) as i32));
        video.monitors.iter().position(|m| m.contains(centre))
    });
    // (with no place, or one off every monitor, which is what a minimised window has: the monitor it was last on, and
    // before it has had a place the primary one)
    let fallback = if video.placed_once { video.current } else { video.monitors.iter().position(|m| m.primary).unwrap_or(0) };
    let on = placed.unwrap_or(fallback).min(video.monitors.len().saturating_sub(1));
    if placed.is_some() && !video.placed_once {
        video.bypass_change_detection().placed_once = true;
    }
    if on != video.current {
        video.current = on;
    }
    // (a window the player drags or pulls: its size, monitor and place are the state's: `Video::track`. Not a window
    // minimised, which has no size or a place off every monitor, nor while the demo itself is changing it)
    let idle = window.is_some_and(|w| video.idle(w));
    if idle != video.watching {
        video.bypass_change_detection().watching = idle;
    }
    if let Some(w) = window.filter(|_| idle) {
        let size = (w.resolution.width().round() as u32, w.resolution.height().round() as u32);
        if size.0 > 0 && size.1 > 0 {
            if placed.is_some() && video.at != place {
                // (the first place seen is the window's as it starts; one after it is a move, by hand or by a kept change, to remember)
                let v = video.bypass_change_detection();
                if v.baselined {
                    v.unsaved = true;
                    v.changed_at = now;
                }
                v.at = place;
            }
            if video.differs_from(size, placed) {
                video.bypass_change_detection().track(size, placed, now);
            }
            if !video.baselined {
                video.bypass_change_detection().baselined = true;
            }
        }
    }
    // (a pull is a change every frame: the front end is told four times a second, and once more after the last)
    if video.stale && now - video.marked >= MARK_EVERY {
        let v = video.bypass_change_detection();
        v.stale = false;
        v.marked = now;
        video.set_changed();
    }
}

/// The first frame with monitors: `Video::start`.
fn boot(mut video: ResMut<Video>) {
    if video.booted || video.monitors.is_empty() {
        return;
    }
    video.start();
}

/// Takes up a change of the settings' three made from outside (`Video::adopt`), when no box is up.
fn follow(settings: Res<Settings>, mut video: ResMut<Video>) {
    if !settings.is_changed() || video.pending.is_some() || !video.booted {
        return;
    }
    let now = Shown::of(&settings);
    if now != video.saved {
        video.adopt(now);
    }
}

/// Saves what the player did to the window once it has been still (`Video::remembered`): the settings are marked
/// changed only when something is written (the file is written at most once a second, `settings::save`).
fn remember(time: Res<Time<Real>>, mut video: ResMut<Video>, mut settings: ResMut<Settings>) {
    if !video.remember || !video.unsaved {
        return;
    }
    let now = time.elapsed_secs_f64();
    let mut next = (*settings).clone();
    if video.bypass_change_detection().remembered(&mut next, now, false) && next != *settings {
        *settings = next;
    }
}

/// As the demo ends, saves what the player did to the window and hasn't been still for a second to be saved (a drag and a
/// close within the second), before `settings::save` (`SaveSet`) writes the file for the last time (it does at an `AppExit`).
fn flush_on_exit(mut exit: EventReader<AppExit>, time: Res<Time<Real>>, mut video: ResMut<Video>, mut settings: ResMut<Settings>) {
    if exit.read().next().is_none() || !video.remember || !video.unsaved {
        return;
    }
    let mut next = (*settings).clone();
    if video.bypass_change_detection().remembered(&mut next, time.elapsed_secs_f64(), true) && next != *settings {
        *settings = next;
    }
}

/// Does the window's queued steps, a group at a time as its frames pass (nothing to do, and no
/// write to `Video`, with an empty queue).
fn drive(mut video: ResMut<Video>, mut windows: Query<&mut Window, With<PrimaryWindow>>) {
    if video.queue.is_empty() {
        return;
    }
    let Some(wait) = video.queue.front().map(|g| g.0) else { return };
    if wait > 0 {
        if let Some(g) = video.queue.front_mut() {
            g.0 -= 1;
        }
        return;
    }
    let Some((_, steps)) = video.queue.pop_front() else { return };
    let Ok(mut window) = windows.single_mut() else { return };
    for step in steps {
        video.say(&format!("window: {step:?}"));
        step.apply(&mut window);
    }
}

/// Counts the box's 15 s down, and sends the old window back when it runs out. It is the player's own 15
/// seconds, so it runs on the real clock (`Time<Real>`, which a game paused under a menu doesn't stop; in a
/// menu capture, `BF_CAPTURE` with `BF_MENU_PRESS`, that clock is the capture's fixed 1/15 s a frame, as
/// everything else's). The resource is marked changed once a second only, when the seconds the box shows
/// change (the screen is made again then, not every frame).
fn countdown(time: Res<Time<Real>>, mut video: ResMut<Video>) {
    let Some(p) = video.pending else { return };
    let left = p.left - time.delta_secs();
    if left <= 0.0 {
        video.revert("the countdown ran out");
        return;
    }
    let shown = left.ceil() as u32;
    if shown != p.shown {
        if let Some(p) = video.pending.as_mut() {
            (p.left, p.shown) = (left, shown);
        }
    } else if let Some(p) = video.bypass_change_detection().pending.as_mut() {
        p.left = left;
    }
}

/// The present mode a VSync setting means: ON is bevy's own default for a window, `Fifo` (so the default
/// run presents as it did before this ticket). The ticket's text says `AutoVsync`, which is not the same
/// mode: it takes `FifoRelaxed` where the graphics card has it (a frame that is late is shown at once, which
/// tears) and `Fifo` where not; the demo keeps the window's own. OFF is `AutoNoVsync` (immediate, else
/// mailbox, else the vsync'd mode).
pub fn present_mode(vsync: bool) -> PresentMode {
    if vsync { PresentMode::default() } else { PresentMode::AutoNoVsync }
}

/// VSync follows `Settings::vsync` at once (`Window::present_mode`, which bevy_render takes up by
/// reconfiguring the surface). Never in a capture.
fn present(settings: Res<Settings>, video: Res<Video>, mut windows: Query<&mut Window, With<PrimaryWindow>>) {
    if !settings.is_changed() || std::env::var("BF_CAPTURE").is_ok() {
        return;
    }
    let want = present_mode(settings.vsync);
    for mut window in &mut windows {
        if window.present_mode != want {
            video.say(&format!("vsync {}: present mode {want:?}", if settings.vsync { "on" } else { "off" }));
            window.present_mode = want;
        }
    }
}

/// Says a change of the frame cap or the brightness with `BF_VIDEO_LOG` (they act by themselves:
/// `limit` reads the cap, play_brightness.rs the brightness).
fn log_changes(settings: Res<Settings>, video: Res<Video>, mut last: Local<Option<(u32, f32)>>) {
    if !video.log || !settings.is_changed() {
        return;
    }
    let now = (settings.frame_cap, settings.brightness);
    if let Some(before) = *last {
        if before.0 != now.0 {
            video.say(&format!("frame cap {} -> {}", before.0, now.0));
        }
        if before.1 != now.1 {
            video.say(&format!("brightness {:.0}% -> {:.0}%", before.1 * 100.0, now.1 * 100.0));
        }
    }
    *last = Some(now);
}

/// The systems that work the window and what the player did to it, in the order a frame runs them: the monitors and the
/// window's own moves (`watch`), the start, a change from outside, the window's steps, the box's countdown, what the player
/// did saved once the window has been still, VSync and the log; and, as the demo ends, the last of what the player did
/// (`flush_on_exit`), before `settings::save` writes the file for the last time (`settings::SaveSet`). `plugin` and the tests'
/// apps both add them through this, so the tests run the order a demo does.
fn add_window_systems(app: &mut App) {
    app.add_systems(Update, (watch, boot, follow, drive, countdown, remember, present, log_changes).chain())
        .add_systems(Last, flush_on_exit.before(settings::SaveSet));
}

/// Adds the Video tab's systems: the monitors, the start, the window's steps, the box's countdown, what the player did to the
/// window saved (`add_window_systems`), the frame cap (not in a capture) and the brightness (play_brightness.rs). After
/// `settings::install`. A run that changes its window and isn't a test run (`settings::test_run`) saves what the player does to it.
pub fn plugin(app: &mut App) {
    let settings = app.world().resource::<Settings>().clone();
    let log = log_on();
    let dry = dry();
    let capture = std::env::var("BF_CAPTURE").is_ok();
    let remembers = dry.is_none() && settings::test_run(&settings::Env::current()).is_none();
    app.insert_resource(Video::new(&settings, dry, log).remembering(remembers));
    add_window_systems(app);
    if !capture {
        app.add_systems(Last, limit);
    }
    if log {
        app.add_systems(Last, fps_log);
    }
    app.add_plugins(super::brightness::plugin);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::time::TimeUpdateStrategy;

    /// A monitor of `w` x `h` (physical) at `scale`, `x` pixels along the desktop, with the video modes
    /// `modes` (size and refresh rate in Hz): entity `id`.
    fn monitor(id: u32, name: &str, x: i32, (w, h): (u32, u32), scale: f64, hz: u32, modes: &[((u32, u32), u32)]) -> MonitorInfo {
        MonitorInfo {
            entity: Entity::from_raw(id),
            name: name.into(),
            position: IVec2::new(x, 0),
            size: UVec2::new(w, h),
            refresh: Some(hz * 1000),
            scale,
            modes: modes.iter().map(|&(s, r)| VideoMode { physical_size: UVec2::new(s.0, s.1), bit_depth: 32, refresh_rate_millihertz: r * 1000 }).collect(),
            primary: id == 1,
        }
    }

    /// Two monitors as a desk has them: a 2560 x 1440 at 144 Hz (primary, 100%) and a 1920 x 1080 at 60 Hz
    /// at 150% (1280 x 720 logical: room for a window of 1280 x 640 at most), to the right of it.
    fn desk() -> Vec<MonitorInfo> {
        vec![
            monitor(1, r"\\.\DISPLAY1", 0, (2560, 1440), 1.0, 144,
                    &[((320, 200), 60), ((640, 480), 60), ((1280, 720), 60), ((1920, 1080), 60), ((1920, 1080), 144), ((2560, 1440), 60), ((2560, 1440), 144)]),
            monitor(2, r"\\.\DISPLAY2", 2560, (1920, 1080), 1.5, 60, &[((1280, 720), 60), ((1920, 1080), 50), ((1920, 1080), 60)]),
        ]
    }

    /// The Monitor row's words: its number from 1 and the system's name without Windows' prefix.
    #[test]
    fn a_monitor_is_labelled_by_number_and_name() {
        let d = desk();
        assert_eq!((d[0].label(0), d[1].label(1)), ("1: DISPLAY1".to_string(), "2: DISPLAY2".to_string()));
        assert_eq!(monitor(3, "", 0, (800, 600), 1.0, 60, &[]).label(2), "MONITOR 3");
        assert_eq!(monitor(3, "DELL U2720Q", 0, (800, 600), 1.0, 60, &[]).label(0), "1: DELL U2720Q");
    }

    /// The monitors come in the order their entities were made (the system's order), not the query's.
    #[test]
    fn monitors_are_listed_by_entity() {
        let (a, b) = (Monitor { name: Some("A".into()), physical_height: 10, physical_width: 20, physical_position: IVec2::ZERO, refresh_rate_millihertz: None, scale_factor: 1.0, video_modes: vec![] },
                      Monitor { name: Some("B".into()), physical_height: 10, physical_width: 20, physical_position: IVec2::new(20, 0), refresh_rate_millihertz: None, scale_factor: 1.0, video_modes: vec![] });
        let list = monitor_list([(Entity::from_raw(9), &b, false), (Entity::from_raw(4), &a, true)]);
        assert_eq!(list.iter().map(|m| m.name.as_str()).collect::<Vec<_>>(), ["A", "B"]);
        assert!(list[0].primary && !list[1].primary);
    }

    /// A window is offered the sizes that fit the monitor's room for a window (its logical size less `WINDOW_MARGIN`
    /// of height: not 2560 x 1440 on a 2560 x 1440 monitor, whose title bar would be off the screen), with the saved
    /// size in its place when it isn't one of them; the second monitor (150%) has room for 1280 x 640.
    #[test]
    fn a_window_is_offered_the_sizes_that_fit() {
        let d = desk();
        assert_eq!(window_choices(Some(&d[0]), (1280, 720)), [(640, 480), (800, 600), (1024, 768), (1280, 720), (1280, 960), (1366, 768), (1600, 900), (1600, 1200), (1920, 1080)]);
        // (the second monitor has no room for 1024 x 768 or 1280 x 720; the saved 1280 x 720 is listed all the same)
        assert_eq!(window_choices(Some(&d[1]), (1280, 720)), [(640, 480), (800, 600), (1280, 720)]);
        assert_eq!(window_choices(Some(&d[1]), (800, 600)), [(640, 480), (800, 600)]);
        // a size of the file that is none of them is listed, in its place
        assert_eq!(window_choices(Some(&d[1]), (1000, 700)), [(640, 480), (800, 600), (1000, 700)]);
        // no monitor: all of them
        assert_eq!(window_choices(None, (1280, 720)).len(), WINDOW_SIZES.len());
    }

    /// Fullscreen offers the monitor's sizes once each (a size at two refresh rates is one row), without the
    /// tiny ones, by width.
    #[test]
    fn fullscreen_offers_the_monitors_sizes_once() {
        let d = desk();
        assert_eq!(fullscreen_choices(&d[0]), [(640, 480), (1280, 720), (1920, 1080), (2560, 1440)]);
        assert_eq!(fullscreen_choices(&d[1]), [(1280, 720), (1920, 1080)]);
        // a monitor that lists no modes has its own size
        assert_eq!(fullscreen_choices(&monitor(5, "x", 0, (1024, 768), 1.0, 60, &[])), [(1024, 768)]);
    }

    /// A fullscreen size is taken at the monitor's current refresh rate if it has it, else the highest;
    /// None for a size it has no mode of.
    #[test]
    fn a_video_mode_is_chosen_by_the_current_refresh_rate_then_the_highest() {
        let d = desk();
        assert_eq!(mode_for(&d[0], (1920, 1080)).map(|m| m.refresh_rate_millihertz), Some(144_000));
        // (the second monitor runs at 60: the 50 isn't taken, nor would a 75 be)
        assert_eq!(mode_for(&d[1], (1920, 1080)).map(|m| m.refresh_rate_millihertz), Some(60_000));
        let mut odd = monitor(7, "odd", 0, (1920, 1080), 1.0, 59, &[((1920, 1080), 30), ((1920, 1080), 75)]);
        assert_eq!(mode_for(&odd, (1920, 1080)).map(|m| m.refresh_rate_millihertz), Some(75_000), "none at 59: the highest");
        odd.refresh = None;
        assert_eq!(mode_for(&odd, (1920, 1080)).map(|m| m.refresh_rate_millihertz), Some(75_000));
        assert_eq!(mode_for(&d[1], (640, 480)), None);
    }

    /// A choice that the monitors can give is itself, with the monitor a real index; borderless has the
    /// monitor's own size; a window that doesn't fit is the biggest that does.
    #[test]
    fn a_choice_the_monitors_can_give_comes_out_as_it_is() {
        let d = desk();
        let go = |mode, resolution, monitor| resolve(Shown { mode, resolution, monitor }, &d, 0);
        assert_eq!(go(WindowMode::Windowed, (1600, 900), Some(0)), (Shown { mode: WindowMode::Windowed, resolution: (1600, 900), monitor: Some(0) }, vec![]));
        assert_eq!(go(WindowMode::Fullscreen, (1920, 1080), Some(1)).0, Shown { mode: WindowMode::Fullscreen, resolution: (1920, 1080), monitor: Some(1) });
        assert_eq!(go(WindowMode::Borderless, (800, 600), Some(1)).0, Shown { mode: WindowMode::Borderless, resolution: (1920, 1080), monitor: Some(1) });
        // none means where the window is
        assert_eq!(resolve(Shown { mode: WindowMode::Windowed, resolution: (1280, 720), monitor: None }, &d, 1).0.monitor, Some(1));
        // a window bigger than the 150% monitor (1280 x 720 logical): the biggest that has room (800 x 600), said
        let (shown, notes) = go(WindowMode::Windowed, (1920, 1080), Some(1));
        assert_eq!((shown.resolution, notes.len()), ((800, 600), 1));
        assert!(notes[0].contains("1920x1080 doesn't fit monitor 1"), "{notes:?}");
        // one that is no bigger than the monitor is applied as it is, with no note, though the row would not offer it
        let (shown, notes) = go(WindowMode::Windowed, (1280, 720), Some(1));
        assert_eq!((shown.resolution, notes.len()), ((1280, 720), 0));
    }

    /// The ticket's fallback: a monitor that isn't connected, or a fullscreen size the monitor has no mode of,
    /// is a window on the first monitor, with a note for the warning; with nothing to check against, as it is.
    #[test]
    fn what_the_monitors_no_longer_have_falls_back_to_a_window_on_the_first() {
        let d = desk();
        let (shown, notes) = resolve(Shown { mode: WindowMode::Fullscreen, resolution: (1920, 1080), monitor: Some(3) }, &d, 1);
        assert_eq!(shown, Shown { mode: WindowMode::Windowed, resolution: (1920, 1080), monitor: Some(0) });
        assert_eq!(notes, ["monitor 3 isn't connected (2 found): a window on the first monitor instead"]);
        let (shown, notes) = resolve(Shown { mode: WindowMode::Fullscreen, resolution: (1024, 768), monitor: Some(1) }, &d, 0);
        assert_eq!((shown.mode, shown.monitor, shown.resolution), (WindowMode::Windowed, Some(0), (1024, 768)));
        assert_eq!(notes, ["1024x768 isn't a video mode of monitor 1: a window on the first monitor instead"]);
        let wanted = Shown { mode: WindowMode::Fullscreen, resolution: (1024, 768), monitor: Some(9) };
        assert_eq!(resolve(wanted, &[], 0), (wanted, vec![]));
    }

    /// The window is centred on its monitor (physical pixels, the monitor's own scale), never off its top left.
    #[test]
    fn a_window_is_centred_on_its_monitor() {
        let d = desk();
        assert_eq!(centred(&d[0], (1280, 720)), IVec2::new(640, 360));
        // 1280 x 720 logical at 150% is 1920 x 1080 physical: the whole of the second monitor
        assert_eq!(centred(&d[1], (1280, 720)), IVec2::new(2560, 0));
        assert_eq!(centred(&d[1], (3840, 2160)), IVec2::new(2560, 0), "bigger than the monitor: its corner");
    }

    /// What `plan` makes of a change: the same window nothing; a window to fullscreen one step (the mode, by
    /// the monitor's entity and the exact video mode); fullscreen to a window two groups (the mode and the
    /// move now, the size and the place after the settle); a window to another monitor moves before it is sized.
    #[test]
    fn a_change_is_planned_in_groups_a_few_frames_apart() {
        let d = desk();
        let win = |size, monitor| Shown { mode: WindowMode::Windowed, resolution: size, monitor: Some(monitor) };
        let full = |size, monitor| Shown { mode: WindowMode::Fullscreen, resolution: size, monitor: Some(monitor) };
        assert!(plan(&win((1280, 720), 0), &win((1280, 720), 0), &d, None).is_empty());
        // a size on the same monitor: the size and the place at once
        let steps = plan(&win((1280, 720), 0), &win((1600, 900), 0), &d, None);
        assert_eq!(steps, VecDeque::from([(0, vec![Step::Size(1600, 900), Step::At(IVec2::new(480, 270))])]));
        // to fullscreen: the mode on the monitor's entity at its refresh rate
        let steps = plan(&win((1280, 720), 0), &full((1920, 1080), 0), &d, None);
        let mode = VideoMode { physical_size: UVec2::new(1920, 1080), bit_depth: 32, refresh_rate_millihertz: 144_000 };
        assert_eq!(steps, VecDeque::from([(0, vec![Step::Mode(Mode::Fullscreen(MonitorSelection::Entity(d[0].entity), VideoModeSelection::Specific(mode)))])]));
        // back to a window: the mode now, the size and the place SETTLE_FRAMES after
        let steps = plan(&full((1920, 1080), 0), &win((1280, 720), 0), &d, None);
        assert_eq!(steps, VecDeque::from([(0, vec![Step::Mode(Mode::Windowed)]), (SETTLE_FRAMES, vec![Step::Size(1280, 720), Step::At(IVec2::new(640, 360))])]));
        // a window to the other monitor: moved first, sized after
        let steps = plan(&win((1280, 720), 0), &win((1280, 720), 1), &d, None);
        assert_eq!(steps, VecDeque::from([(0, vec![Step::At(IVec2::new(2560, 0))]), (SETTLE_FRAMES, vec![Step::Size(1280, 720), Step::At(IVec2::new(2560, 0))])]));
        // borderless: the mode on the monitor's entity
        let steps = plan(&win((1280, 720), 0), &Shown { mode: WindowMode::Borderless, resolution: (2560, 1440), monitor: Some(1) }, &d, None);
        assert_eq!(steps, VecDeque::from([(0, vec![Step::Mode(Mode::BorderlessFullscreen(MonitorSelection::Entity(d[1].entity)))])]));
        // a window put back where the player had it (B): the place it was at, not the centre of its monitor
        let steps = plan(&full((1920, 1080), 0), &win((1280, 720), 0), &d, Some(IVec2::new(300, 200)));
        assert_eq!(steps, VecDeque::from([(0, vec![Step::Mode(Mode::Windowed)]), (SETTLE_FRAMES, vec![Step::Size(1280, 720), Step::At(IVec2::new(300, 200))])]));
        // and to another monitor first: moved there, then sized and put at the place
        let steps = plan(&win((1280, 720), 1), &win((1280, 720), 0), &d, Some(IVec2::new(300, 200)));
        assert_eq!(steps, VecDeque::from([(0, vec![Step::At(IVec2::new(640, 360))]), (SETTLE_FRAMES, vec![Step::Size(1280, 720), Step::At(IVec2::new(300, 200))])]));
    }

    /// The frame caps: OFF and the six rates; a value of the file that is none of them is listed in its
    /// place; the row goes round both ways.
    #[test]
    fn the_frame_cap_row_goes_through_off_and_the_rates() {
        assert_eq!(cap_choices(0), [0, 30, 60, 90, 120, 144, 240]);
        assert_eq!(cap_choices(75), [0, 30, 60, 75, 90, 120, 144, 240]);
        assert_eq!((cap_step(0, 1), cap_step(0, -1), cap_step(240, 1), cap_step(60, 1), cap_step(60, -1)), (30, 240, 0, 90, 30));
        assert_eq!((cap_step(75, 1), cap_step(75, -1)), (90, 60), "from a value between the rates, to the neighbours");
    }

    /// The limiter's deadline: the first frame waits for nothing, a short frame waits out the rest of its
    /// period, a frame that ran short is made up (the average is the cap's), and one a whole period late starts
    /// again from now instead of running ahead.
    #[test]
    fn the_limiter_waits_out_the_period_and_never_runs_ahead() {
        let (start, period) = (Instant::now(), Duration::from_millis(20));
        let ms = Duration::from_millis;
        let mut l = Limiter::default();
        assert_eq!(l.wait(start, period), Duration::ZERO);
        // a frame of 5 ms waits 15 more; the next, ending 3 ms into its period, waits 17
        assert_eq!(l.wait(start + ms(5), period), ms(15));
        assert_eq!(l.wait(start + ms(23), period), ms(17));
        // a frame 100 ms in (late by 40 ms): no wait, and the next deadline is a period from now
        assert_eq!(l.wait(start + ms(100), period), Duration::ZERO);
        assert_eq!(l.wait(start + ms(105), period), ms(15));
        // reset forgets it
        l.reset();
        assert_eq!(l.wait(start + ms(500), period), Duration::ZERO);
    }

    /// The real wait: ten frames of nothing at a cap of 50 take 180 to 260 ms (the first waits for nothing, the
    /// nine after it for 20 ms each), so the cap holds to within the machine's timer.
    #[test]
    fn the_limiter_really_waits() {
        let mut l = Limiter::default();
        let start = Instant::now();
        for _ in 0..10 {
            l.pace(Duration::from_millis(20));
        }
        let took = start.elapsed();
        assert!(took >= Duration::from_millis(178) && took < Duration::from_millis(300), "{took:?}");
    }

    /// The window is made from the settings before it shows: a window of the saved size, borderless for
    /// borderless and for fullscreen (switched to once the monitors are known); in a dry run (a capture, the
    /// background mode) a window of the default size unless the hook gives one, the monitor as before.
    #[test]
    fn the_window_is_made_from_the_settings_in_the_part_that_cannot_fail() {
        let base = Settings { window_mode: WindowMode::Windowed, resolution: (1600, 900), monitor: Some(1), ..Settings::default() };
        assert_eq!(created(&base, None, false), Shown { mode: WindowMode::Windowed, resolution: (1600, 900), monitor: Some(1) });
        let full = Settings { window_mode: WindowMode::Fullscreen, ..base.clone() };
        assert_eq!(created(&full, None, false).mode, WindowMode::Borderless, "fullscreen is switched to after, from a borderless window");
        assert_eq!(created(&Settings { window_mode: WindowMode::Borderless, ..base.clone() }, None, false).mode, WindowMode::Borderless);
        // a dry run: windowed, the default size unless BF_WINDOW_SIZE gave one, the monitor kept
        assert_eq!(created(&full, Some("BF_CAPTURE"), false), Shown { mode: WindowMode::Windowed, resolution: (1280, 720), monitor: Some(1) });
        assert_eq!(created(&full, Some("BF_BACKGROUND"), true), Shown { mode: WindowMode::Windowed, resolution: (1600, 900), monitor: Some(1) });
    }

    /// A bevy app with the Video tab's systems, a primary window made as the demo makes it (`made_window`) and `monitors` (and no
    /// windowing system): what a run does with the `Monitor` entities and the window's component, without a window. It
    /// doesn't remember what the player does to the window (`app_saving` does).
    fn app(settings: Settings, dry: Option<&'static str>, monitors: &[MonitorInfo]) -> App {
        app_with(settings, dry, monitors, false)
    }

    /// `app` in a run that remembers what the player does to the window (`Video::remembering`: not a test run).
    fn app_saving(settings: Settings, monitors: &[MonitorInfo]) -> App {
        app_with(settings, None, monitors, true)
    }

    /// `app`, remembering or not: the systems are the plugin's (`add_window_systems`).
    fn app_with(settings: Settings, dry: Option<&'static str>, monitors: &[MonitorInfo], remembers: bool) -> App {
        let mut app = bare_app(settings, dry, monitors, remembers);
        add_window_systems(&mut app);
        app
    }

    /// `app_with` before it has its systems, for a test that adds one of its own ahead of them.
    fn bare_app(settings: Settings, dry: Option<&'static str>, monitors: &[MonitorInfo], remembers: bool) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).insert_resource(settings.clone());
        app.world_mut().spawn((made_window(&settings, dry, false, false), PrimaryWindow));
        for m in monitors {
            // (the entities are spawned in order, as bevy_winit makes them)
            let mut e = app.world_mut().spawn(Monitor {
                name: Some(m.name.clone()),
                physical_height: m.size.y,
                physical_width: m.size.x,
                physical_position: m.position,
                refresh_rate_millihertz: m.refresh,
                scale_factor: m.scale,
                video_modes: m.modes.clone(),
            });
            if m.primary {
                e.insert(PrimaryMonitor);
            }
        }
        app.insert_resource(Video::new(&settings, dry, false).remembering(remembers));
        app
    }

    /// The primary window's component.
    fn window_of(app: &mut App) -> Window {
        app.world_mut().query_filtered::<&Window, With<PrimaryWindow>>().single(app.world()).expect("one window").clone()
    }

    /// `n` frames, each `dt` seconds of the app's time.
    fn frames(app: &mut App, n: usize, dt: f32) {
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(dt)));
        for _ in 0..n {
            app.update();
        }
    }

    /// The Video resource.
    fn video(app: &App) -> &Video {
        app.world().resource::<Video>()
    }

    /// Stages `next` on the app's rows, as the screen's steps do.
    fn stage(app: &mut App, next: Shown) {
        app.world_mut().resource_mut::<Video>().stage(next);
    }

    /// The rows step through the modes and the monitor's modes as the screen's Left and Right do: a mode
    /// change brings the resolution to what that mode last had (a fullscreen with none yet: the monitor's own
    /// size), a size step goes through the mode's list (a window's sizes that fit, the monitor's video modes,
    /// borderless has none to step), and the second monitor gets a window that fits it. Nothing but
    /// `staged` moves.
    #[test]
    fn the_rows_stage_their_choices_per_mode_and_monitor() {
        let mut v = Video::new(&Settings::default(), None, false);
        v.monitors = desk();
        let go = |v: &mut Video, f, d| {
            let next = v.staged_after(f, d).expect("a step");
            v.stage(next);
            v.staged
        };
        // windowed -> borderless keeps the window's size in the setting; -> fullscreen: the monitor's own size
        assert_eq!(go(&mut v, Field::Mode, 1), Shown { mode: WindowMode::Borderless, resolution: (1280, 720), monitor: None });
        assert_eq!(v.size_choices(), [(2560, 1440)]);
        assert_eq!(v.staged_after(Field::Size, 1), None, "borderless has one size");
        assert_eq!(go(&mut v, Field::Mode, 1), Shown { mode: WindowMode::Fullscreen, resolution: (2560, 1440), monitor: None });
        assert_eq!(go(&mut v, Field::Size, -1).resolution, (1920, 1080));
        assert_eq!(go(&mut v, Field::Size, -1).resolution, (1280, 720));
        assert_eq!(go(&mut v, Field::Size, 1).resolution, (1920, 1080));
        // and back to a window: the window's own size again, not the video mode's
        assert_eq!(go(&mut v, Field::Mode, 1).mode, WindowMode::Windowed);
        assert_eq!(v.staged.resolution, (1280, 720));
        // a size step in the window: through the sizes that fit; the Monitor row goes AUTO, the first monitor, the second (150%, 1280 x 720
        // logical), so the 1280 x 960 window the step made is brought to 800 x 600 there, the biggest with room for the frame; and round to AUTO
        assert_eq!(go(&mut v, Field::Size, 1).resolution, (1280, 960));
        assert_eq!(go(&mut v, Field::Monitor, 1), Shown { mode: WindowMode::Windowed, resolution: (1280, 960), monitor: Some(0) }, "AUTO, then the first monitor");
        assert_eq!(go(&mut v, Field::Monitor, 1), Shown { mode: WindowMode::Windowed, resolution: (800, 600), monitor: Some(1) });
        assert_eq!(v.staged_after(Field::Monitor, 1).map(|s| s.monitor), Some(None), "round to AUTO again");
        assert_eq!(v.staged_after(Field::Monitor, -1).map(|s| s.monitor), Some(Some(0)), "and the other way");
        // fullscreen on the second monitor: its video modes, and the mode the first one had if this has it
        assert_eq!(go(&mut v, Field::Mode, -1).mode, WindowMode::Fullscreen);
        assert_eq!(v.size_choices(), [(1280, 720), (1920, 1080)]);
        assert_eq!(v.staged.resolution, (1920, 1080), "the fullscreen size the first monitor had, the second has it too");
        // one monitor: the row still goes AUTO and that monitor, and back, whichever of them it is on (a pin on a monitor that is gone is
        // the last choice: a step on goes to AUTO)
        v.monitors.truncate(1);
        assert_eq!(v.staged_after(Field::Monitor, 1).map(|s| s.monitor), Some(None), "a pin on a monitor that is gone: on to AUTO");
        v.staged.monitor = None;
        assert_eq!(v.staged_after(Field::Monitor, 1).map(|s| s.monitor), Some(Some(0)));
        assert_eq!(v.staged_after(Field::Monitor, -1).map(|s| s.monitor), Some(Some(0)));
        v.staged.monitor = Some(0);
        assert_eq!(v.staged_after(Field::Monitor, 1).map(|s| s.monitor), Some(None));
        // with no monitor known yet there is only AUTO: nothing to step
        v.monitors.clear();
        v.staged.monitor = None;
        assert_eq!(v.staged_after(Field::Monitor, 1), None);
        v.monitors = desk();
        v.monitors.truncate(1);
        // none of this touched the window's state
        assert_eq!(v.applied.mode, WindowMode::Windowed);
        // leaving the screen drops what was staged and never tried: the rows are the window's again
        assert_ne!(v.staged, v.rows);
        v.forget_staged();
        assert_eq!(v.staged, v.rows);
        assert_eq!(v.staged, Shown { mode: WindowMode::Windowed, resolution: (1280, 720), monitor: None });
    }

    /// A on the rows applies the staged choice to the window in its groups, the box asks for 15 s and the
    /// seconds count down, the settings don't change; A keeps it (the settings take the three) and nothing goes back.
    #[test]
    fn a_confirmed_change_is_applied_asked_about_and_kept_on_a() {
        let mut app = app(Settings::default(), None, &desk());
        frames(&mut app, 2, 0.01);
        assert!(video(&app).booted && !video(&app).asking());
        let monitors = video(&app).monitors.clone();
        // the rows step to fullscreen 1920 x 1080; nothing has happened to the window yet
        stage(&mut app, Shown { mode: WindowMode::Fullscreen, resolution: (1920, 1080), monitor: None });
        assert_eq!(window_of(&mut app).mode, Mode::Windowed);
        assert_eq!(app.world().resource::<Settings>().window_mode, WindowMode::Windowed);
        assert!(video(&app).differs());
        assert_eq!(app.world_mut().resource_mut::<Video>().request(), Requested::Asking);
        assert!(video(&app).asking() && video(&app).seconds_left() == 15);
        frames(&mut app, 1, 0.01);
        // the mode: on the first monitor's entity, at its refresh rate (144 Hz), the exact video mode
        match window_of(&mut app).mode {
            Mode::Fullscreen(MonitorSelection::Entity(e), VideoModeSelection::Specific(m)) => {
                assert_eq!((e, m.physical_size, m.refresh_rate_millihertz), (monitors[0].entity, UVec2::new(1920, 1080), 144_000));
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(app.world().resource::<Settings>().window_mode, WindowMode::Windowed, "the settings wait for the answer");
        // the countdown: 15 s, one second shown at a time
        frames(&mut app, 5, 0.2);
        assert_eq!(video(&app).seconds_left(), 14);
        frames(&mut app, 25, 0.2);
        assert_eq!(video(&app).seconds_left(), 9);
        // A: kept; the settings hold the three (AUTO stays AUTO, and a fullscreen window leaves a place on the monitor it was confirmed
        // on, the first: its top left), the rows are the window's now
        let mut settings = app.world().resource::<Settings>().clone();
        app.world_mut().resource_mut::<Video>().keep(&mut settings);
        assert_eq!((settings.window_mode, settings.resolution, settings.monitor, settings.window_position), (WindowMode::Fullscreen, (1920, 1080), None, Some((0, 0))));
        assert!(!video(&app).asking() && !video(&app).differs());
        frames(&mut app, 120, 0.2);
        assert!(matches!(window_of(&mut app).mode, Mode::Fullscreen(..)), "kept: it stays, past the 15 s");
    }

    /// B and the countdown's end put the old window back (the size, in the groups the change went in), the
    /// rows with it; the settings never changed.
    #[test]
    fn b_and_the_countdown_put_the_old_window_back() {
        for answer in ["B", "the countdown"] {
            let mut app = app(Settings::default(), None, &desk());
            frames(&mut app, 2, 0.01);
            stage(&mut app, Shown { mode: WindowMode::Windowed, resolution: (1600, 900), monitor: Some(0) });
            assert_eq!(app.world_mut().resource_mut::<Video>().request(), Requested::Asking, "{answer}");
            frames(&mut app, 2, 0.01);
            assert_eq!(window_of(&mut app).resolution.width(), 1600.0, "{answer}: the new size");
            if answer == "B" {
                app.world_mut().resource_mut::<Video>().revert("B");
            } else {
                // 74 frames of 0.2 s: 14.8 s, still asking; two more run it out
                frames(&mut app, 74, 0.2);
                assert!(video(&app).asking() && video(&app).seconds_left() == 1);
                frames(&mut app, 2, 0.2);
            }
            frames(&mut app, 6, 0.01);
            assert!(!video(&app).asking(), "{answer}");
            let w = window_of(&mut app);
            assert_eq!((w.resolution.width(), w.resolution.height()), (1280.0, 720.0), "{answer}: back at its size");
            assert_eq!(video(&app).staged, Shown { mode: WindowMode::Windowed, resolution: (1280, 720), monitor: None }, "{answer}: the rows as they were");
            assert_eq!(*app.world().resource::<Settings>(), Settings::default(), "{answer}: the settings never changed");
        }
    }

    /// A change that is only a pick of the first monitor for AUTO (what the window shows already) has nothing to try: no box, no
    /// change of the window; A keeps it at once (`Requested::Saved`) and the caller puts it in the settings (`write_to`: a pin); a
    /// second A has nothing left to do; and the pick of AUTO again, after a pin, is kept the same way (the product owner's decision of
    /// 2026-12-07: AUTO is a choice that can be made again).
    #[test]
    fn a_choice_the_window_already_shows_is_kept_without_asking() {
        let mut app = app(Settings::default(), None, &desk());
        frames(&mut app, 2, 0.01);
        assert_eq!(app.world_mut().resource_mut::<Video>().request(), Requested::Nothing, "nothing staged: nothing to do");
        stage(&mut app, Shown { mode: WindowMode::Windowed, resolution: (1280, 720), monitor: Some(0) });
        assert!(video(&app).differs() && !video(&app).moves(), "a choice, but not one that moves the window");
        assert_eq!(app.world_mut().resource_mut::<Video>().request(), Requested::Saved);
        assert!(!video(&app).asking() && !video(&app).differs());
        let mut settings = app.world().resource::<Settings>().clone();
        video(&app).write_to(&mut settings);
        assert_eq!((settings.monitor, settings.window_mode, settings.resolution, settings.window_position), (Some(0), WindowMode::Windowed, (1280, 720), None));
        assert_eq!(app.world_mut().resource_mut::<Video>().request(), Requested::Nothing, "a second A: nothing left");
        // AUTO again, the window not moved
        stage(&mut app, Shown { mode: WindowMode::Windowed, resolution: (1280, 720), monitor: None });
        assert_eq!(app.world_mut().resource_mut::<Video>().request(), Requested::Saved);
        video(&app).write_to(&mut settings);
        assert_eq!(settings.monitor, None);
        frames(&mut app, 10, 0.1);
        assert_eq!((window_of(&mut app).resolution.width(), window_of(&mut app).mode), (1280.0, Mode::Windowed), "the window was not touched");
    }

    /// Under `BF_BACKGROUND` or `BF_CAPTURE` the state works (the box, the rows, the keep) and the window's
    /// component is left alone: winit would hide a window `show_window` showed behind its back.
    #[test]
    fn a_dry_run_asks_and_keeps_but_never_touches_the_window() {
        for why in ["BF_BACKGROUND", "BF_CAPTURE"] {
            let mut app = app(Settings::default(), Some(why), &desk());
            frames(&mut app, 2, 0.01);
            let before = window_of(&mut app);
            stage(&mut app, Shown { mode: WindowMode::Fullscreen, resolution: (1920, 1080), monitor: Some(1) });
            assert_eq!(app.world_mut().resource_mut::<Video>().request(), Requested::Asking, "{why}");
            frames(&mut app, 10, 0.1);
            let after = window_of(&mut app);
            assert_eq!((after.mode, after.position, after.resolution.width()), (before.mode, before.position, before.resolution.width()), "{why}: the window is as it was");
            let mut settings = app.world().resource::<Settings>().clone();
            app.world_mut().resource_mut::<Video>().keep(&mut settings);
            assert_eq!((settings.window_mode, settings.monitor), (WindowMode::Fullscreen, Some(1)), "{why}");
        }
    }

    /// The ticket's fallback at the start: the saved fullscreen on a monitor that isn't connected is a window on the
    /// first monitor (the window was made borderless, then goes to a window), the rows show that window, and the
    /// settings are left as the file had them.
    #[test]
    fn a_saved_monitor_that_is_gone_starts_a_window_on_the_first_and_leaves_the_file() {
        let saved = Settings { window_mode: WindowMode::Fullscreen, resolution: (1920, 1080), monitor: Some(3), ..Settings::default() };
        let mut app = app(saved.clone(), None, &desk());
        assert_eq!(window_of(&mut app).mode, Mode::BorderlessFullscreen(MonitorSelection::Index(3)), "made borderless, on the monitor the file names");
        frames(&mut app, 12, 0.01);
        let w = window_of(&mut app);
        assert_eq!((w.mode, w.resolution.width(), w.resolution.height()), (Mode::Windowed, 1920.0, 1080.0));
        assert_eq!(video(&app).staged, Shown { mode: WindowMode::Windowed, resolution: (1920, 1080), monitor: Some(0) });
        assert_eq!(*app.world().resource::<Settings>(), saved, "the file is left as it was");
        assert!(!video(&app).asking());
    }

    /// A saved fullscreen on a monitor that has the mode is switched to once the monitors are known, from the
    /// borderless window it was made as; a saved window of the right place isn't touched at all.
    #[test]
    fn a_saved_fullscreen_is_switched_to_at_the_first_frame_and_a_saved_window_is_left_alone() {
        let saved = Settings { window_mode: WindowMode::Fullscreen, resolution: (1920, 1080), monitor: Some(0), ..Settings::default() };
        let mut app = app(saved, None, &desk());
        frames(&mut app, 3, 0.01);
        assert!(matches!(window_of(&mut app).mode, Mode::Fullscreen(MonitorSelection::Entity(_), VideoModeSelection::Specific(m)) if m.physical_size == UVec2::new(1920, 1080)));
        let mut app = app_with_window_untouched();
        let before = window_of(&mut app);
        frames(&mut app, 12, 0.01);
        let after = window_of(&mut app);
        assert_eq!((after.mode, after.position, after.resolution.width(), after.resolution.height()), (before.mode, before.position, before.resolution.width(), before.resolution.height()));
    }

    /// An app with a saved window of the first monitor's, at its size: the start has nothing to change.
    fn app_with_window_untouched() -> App {
        app(Settings { window_mode: WindowMode::Windowed, resolution: (1600, 900), monitor: Some(0), ..Settings::default() }, None, &desk())
    }

    /// A change of the settings from outside the screen (a test hook, a later SETTINGS row) is taken up without a box.
    #[test]
    fn a_change_of_the_settings_from_outside_is_applied_without_asking() {
        let mut app = app(Settings::default(), None, &desk());
        frames(&mut app, 2, 0.01);
        app.world_mut().resource_mut::<Settings>().window_mode = WindowMode::Borderless;
        frames(&mut app, 2, 0.01);
        assert!(matches!(window_of(&mut app).mode, Mode::BorderlessFullscreen(MonitorSelection::Entity(_))));
        assert!(!video(&app).asking());
        assert_eq!(video(&app).staged.mode, WindowMode::Borderless);
    }

    /// Sets the window component's size and place as bevy_winit does when the player pulls an edge or drags the title bar (a
    /// `Resized` and a `Moved` event): the physical size, and where the top left is.
    fn hand(app: &mut App, size: Option<(u32, u32)>, at: Option<IVec2>) {
        let mut windows = app.world_mut().query_filtered::<&mut Window, With<PrimaryWindow>>();
        let mut window = windows.single_mut(app.world_mut()).expect("one window");
        if let Some((w, h)) = size {
            window.resolution.set_physical_resolution(w, h);
        }
        if let Some(at) = at {
            window.position = WindowPosition::At(at);
        }
    }

    /// A saved window bigger than its monitor is made at that size (the monitors aren't known when it is made) and the
    /// first frame's steps bring it to the size that fits: the window itself, not only the state's idea of it (#509's
    /// review: the state said it was fitted while a 3840 x 2160 window stayed as big as it was made, and A on
    /// Resolution found nothing to try). The file is left as it was.
    #[test]
    fn a_saved_window_bigger_than_its_monitor_is_resized_at_the_start() {
        for monitor in [Some(0), None] {
            let saved = Settings { window_mode: WindowMode::Windowed, resolution: (3840, 2160), monitor, ..Settings::default() };
            let mut app = app(saved.clone(), None, &desk());
            assert_eq!(window_of(&mut app).resolution.width(), 3840.0, "{monitor:?}: made at the saved size");
            frames(&mut app, 4, 0.01);
            let w = window_of(&mut app);
            assert_eq!((w.resolution.width(), w.resolution.height()), (1920.0, 1080.0), "{monitor:?}: fitted to the first monitor's room");
            assert_eq!(w.position, WindowPosition::At(IVec2::new(320, 180)), "{monitor:?}: centred on it");
            assert_eq!(video(&app).staged, Shown { mode: WindowMode::Windowed, resolution: (1920, 1080), monitor: Some(0) }, "{monitor:?}");
            assert!(!video(&app).differs(), "{monitor:?}");
            assert_eq!(app.world_mut().resource_mut::<Video>().request(), Requested::Nothing, "{monitor:?}: the window shows it");
            assert_eq!(*app.world().resource::<Settings>(), saved, "{monitor:?}: the file's value is left as it was");
        }
        // a dry run says the same of its state and leaves the window as it was made
        let saved = Settings { resolution: (3840, 2160), monitor: Some(0), ..Settings::default() };
        let mut app = app(saved, Some("BF_BACKGROUND"), &desk());
        frames(&mut app, 4, 0.01);
        assert_eq!(window_of(&mut app).resolution.width(), 1280.0, "a dry run is made at the default size");
        assert_eq!(video(&app).staged.resolution, (1920, 1080));
    }

    /// The player drags the window to the second monitor with nothing staged: the state follows it, the rows are the window's
    /// still (the Monitor row says the second one), and A has nothing to try instead of moving the window to the middle of
    /// the monitor it is on (#509's review).
    #[test]
    fn a_window_dragged_to_another_monitor_is_still_what_the_rows_show() {
        let mut app = app(Settings::default(), None, &desk());
        frames(&mut app, 6, 0.01);
        assert_eq!(video(&app).applied.monitor, Some(0));
        hand(&mut app, None, Some(IVec2::new(2700, 100)));
        frames(&mut app, 1, 0.01);
        assert_eq!(video(&app).applied.monitor, Some(1), "the state follows the window");
        assert_eq!(video(&app).at, Some(IVec2::new(2700, 100)));
        assert_eq!(video(&app).staged_monitor(), 1);
        assert!(!video(&app).differs());
        assert_eq!(app.world_mut().resource_mut::<Video>().request(), Requested::Nothing, "A has nothing to try");
        assert_eq!(window_of(&mut app).position, WindowPosition::At(IVec2::new(2700, 100)), "and the window stayed where the player put it");
        // a drag back
        hand(&mut app, None, Some(IVec2::new(100, 100)));
        frames(&mut app, 1, 0.01);
        assert_eq!((video(&app).applied.monitor, video(&app).at), (Some(0), Some(IVec2::new(100, 100))));
    }

    /// A window the player pulled to another size: the Resolution row says so (nothing was staged) and A has nothing to try;
    /// a choice staged and not tried stays staged while the window's own state follows; leaving the screen drops it.
    /// A pixel's difference is no change (bevy cuts a logical size to physical pixels); the size is the logical one at a
    /// scale of 150%.
    #[test]
    fn the_rows_follow_a_window_the_player_resizes_unless_they_staged_a_choice() {
        let mut app = app(Settings::default(), None, &desk());
        frames(&mut app, 6, 0.01);
        hand(&mut app, Some((1500, 850)), None);
        frames(&mut app, 1, 0.01);
        assert_eq!((video(&app).applied.resolution, video(&app).staged.resolution, video(&app).rows.resolution), ((1500, 850), (1500, 850), (1500, 850)));
        assert!(!video(&app).differs() && video(&app).size_choices().contains(&(1500, 850)), "the row lists the window's own size");
        assert_eq!(app.world_mut().resource_mut::<Video>().request(), Requested::Nothing);
        // a pixel off: no change
        hand(&mut app, Some((1501, 849)), None);
        frames(&mut app, 1, 0.01);
        assert_eq!(video(&app).applied.resolution, (1500, 850));
        // staged and not tried: stays; the window's state still follows
        stage(&mut app, Shown { mode: WindowMode::Windowed, resolution: (1600, 900), monitor: None });
        hand(&mut app, Some((1400, 800)), None);
        frames(&mut app, 1, 0.01);
        assert_eq!((video(&app).staged.resolution, video(&app).rows.resolution, video(&app).applied.resolution), ((1600, 900), (1400, 800), (1400, 800)));
        assert!(video(&app).differs());
        app.world_mut().resource_mut::<Video>().forget_staged();
        assert_eq!(video(&app).staged.resolution, (1400, 800), "leaving the screen: the window's size again");
        // a window at 150%: the logical size is what is kept
        hand(&mut app, Some((2400, 1350)), None);
        app.world_mut().query_filtered::<&mut Window, With<PrimaryWindow>>().single_mut(app.world_mut()).unwrap().resolution.set_scale_factor_override(Some(1.5));
        frames(&mut app, 1, 0.01);
        assert_eq!(video(&app).applied.resolution, (1600, 900), "2400 x 1350 physical at 150% is 1600 x 900");
    }

    /// B and the countdown's end bring the window back as the player left it: its monitor (not the first), its place and the
    /// size they pulled it to, not the middle of the first monitor and the size the demo last gave it (#509's review).
    #[test]
    fn the_old_window_comes_back_where_the_player_left_it() {
        for answer in ["B", "the countdown"] {
            let mut app = app(Settings::default(), None, &desk());
            frames(&mut app, 6, 0.01);
            let monitors = video(&app).monitors.clone();
            hand(&mut app, Some((1500, 850)), Some(IVec2::new(2700, 100)));
            frames(&mut app, 1, 0.01);
            // borderless on the monitor the window is on
            stage(&mut app, Shown { mode: WindowMode::Borderless, resolution: (1500, 850), monitor: None });
            assert_eq!(app.world_mut().resource_mut::<Video>().request(), Requested::Asking, "{answer}");
            frames(&mut app, 2, 0.01);
            match window_of(&mut app).mode {
                Mode::BorderlessFullscreen(MonitorSelection::Entity(e)) => assert_eq!(e, monitors[1].entity, "{answer}: on the monitor the window was dragged to"),
                other => panic!("{answer}: {other:?}"),
            }
            // (what the system does to a window that goes borderless and back isn't a window's own: put its place and size elsewhere
            // to see them come back, and pull it about while the box is up: the state doesn't follow then)
            hand(&mut app, Some((1920, 1080)), Some(IVec2::new(2560, 0)));
            frames(&mut app, 2, 0.01);
            if answer == "B" {
                app.world_mut().resource_mut::<Video>().revert("B");
            } else {
                frames(&mut app, 74, 0.2);
                assert!(video(&app).asking(), "{answer}: still asking at 14.8 s");
                frames(&mut app, 2, 0.2);
            }
            frames(&mut app, 6, 0.01);
            assert!(!video(&app).asking(), "{answer}");
            let w = window_of(&mut app);
            assert_eq!(w.mode, Mode::Windowed, "{answer}");
            assert_eq!((w.resolution.width(), w.resolution.height()), (1500.0, 850.0), "{answer}: the size the player had pulled it to");
            assert_eq!(w.position, WindowPosition::At(IVec2::new(2700, 100)), "{answer}: where the player had put it");
            assert_eq!(video(&app).staged, Shown { mode: WindowMode::Windowed, resolution: (1500, 850), monitor: None }, "{answer}: the rows as they were");
            assert_eq!(video(&app).applied.monitor, Some(1), "{answer}");
        }
    }

    /// What is kept keeps the Monitor row's choice: AUTO stays "auto" in the file (the product owner's decision of 2026-12-07: it is
    /// a choice, not a monitor), and a borderless or fullscreen window leaves a place on the monitor it was confirmed on instead, so the
    /// next start opens it there (#509's review: saved as "auto" with no place the window would have opened on the primary one); a monitor
    /// picked on the row is saved as picked.
    #[test]
    fn what_is_kept_on_auto_stays_auto_and_leaves_a_place_on_its_monitor() {
        for mode in [WindowMode::Borderless, WindowMode::Fullscreen] {
            let mut app = app(Settings::default(), None, &desk());
            frames(&mut app, 6, 0.01);
            hand(&mut app, None, Some(IVec2::new(2700, 100)));
            frames(&mut app, 1, 0.01);
            stage(&mut app, Shown { mode, resolution: (1920, 1080), monitor: None });
            assert_eq!(app.world_mut().resource_mut::<Video>().request(), Requested::Asking, "{mode:?}");
            let mut settings = app.world().resource::<Settings>().clone();
            app.world_mut().resource_mut::<Video>().keep(&mut settings);
            assert_eq!((settings.window_mode, settings.monitor, settings.window_position), (mode, None, Some((2700, 100))), "{mode:?}: AUTO, the window's place on the second monitor");
            assert_eq!(video(&app).staged.monitor, None, "{mode:?}: the row is still AUTO");
            assert!(!video(&app).differs(), "{mode:?}: the rows are the window's");
            // the next start opens it on that monitor: made on the primary one, then taken to the second
            let mut next = self::app(settings, None, &desk());
            assert_eq!(window_of(&mut next).mode, Mode::BorderlessFullscreen(MonitorSelection::Primary), "{mode:?}: made on the primary monitor");
            frames(&mut next, 3, 0.01);
            let monitors = video(&next).monitors.clone();
            match window_of(&mut next).mode {
                Mode::BorderlessFullscreen(MonitorSelection::Entity(e)) => assert_eq!(e, monitors[1].entity, "{mode:?}: borderless on the second monitor"),
                Mode::Fullscreen(MonitorSelection::Entity(e), _) => assert_eq!(e, monitors[1].entity, "{mode:?}: fullscreen on the second monitor"),
                other => panic!("{mode:?}: {other:?}"),
            }
            assert_eq!(video(&next).staged.monitor, None, "{mode:?}: the rows still say AUTO");
        }
        // the window never moved off the primary monitor, or has no place saved: the primary monitor, nothing to change
        let mut app = app(Settings { window_mode: WindowMode::Borderless, window_position: None, ..Settings::default() }, None, &desk());
        frames(&mut app, 6, 0.01);
        assert_eq!(window_of(&mut app).mode, Mode::BorderlessFullscreen(MonitorSelection::Primary), "no place: it stays where it was made");
        // a window of another size on that monitor, with the Monitor row never touched: "auto"
        let mut app = app_on(Settings::default());
        hand(&mut app, None, Some(IVec2::new(2700, 100)));
        frames(&mut app, 1, 0.01);
        stage(&mut app, Shown { mode: WindowMode::Windowed, resolution: (800, 600), monitor: None });
        assert_eq!(app.world_mut().resource_mut::<Video>().request(), Requested::Asking);
        let mut settings = app.world().resource::<Settings>().clone();
        app.world_mut().resource_mut::<Video>().keep(&mut settings);
        assert_eq!((settings.window_mode, settings.resolution, settings.monitor), (WindowMode::Windowed, (800, 600), None));
        // and one the player gave a monitor on the row: that monitor, as picked, and no place is written for it
        let mut app = app_on(Settings::default());
        stage(&mut app, Shown { mode: WindowMode::Borderless, resolution: (800, 600), monitor: Some(1) });
        assert_eq!(app.world_mut().resource_mut::<Video>().request(), Requested::Asking);
        let mut settings = app.world().resource::<Settings>().clone();
        app.world_mut().resource_mut::<Video>().keep(&mut settings);
        assert_eq!((settings.monitor, settings.window_position), (Some(1), None));
    }

    /// A started app on the two monitors with the window as the settings made it.
    fn app_on(settings: Settings) -> App {
        let mut app = app(settings, None, &desk());
        frames(&mut app, 6, 0.01);
        app
    }

    /// A dry run (`BF_BACKGROUND`, `BF_CAPTURE`) doesn't follow the window: its state is "as if" and the component was never
    /// changed by it.
    #[test]
    fn a_dry_run_does_not_follow_the_window() {
        let mut app = app(Settings::default(), Some("BF_BACKGROUND"), &desk());
        frames(&mut app, 6, 0.01);
        hand(&mut app, Some((1500, 850)), Some(IVec2::new(2700, 100)));
        frames(&mut app, 2, 0.01);
        assert_eq!((video(&app).applied.resolution, video(&app).applied.monitor, video(&app).at), ((1280, 720), Some(0), None));
    }

    /// The monitor list is made again only when a `Monitor` comes, changes or goes (it copies every video mode), not every frame:
    /// a mark put in it stays through idle frames and goes when a monitor changes.
    #[test]
    fn the_monitor_list_is_made_again_only_when_a_monitor_comes_changes_or_goes() {
        let mut app = app(Settings::default(), None, &desk());
        frames(&mut app, 3, 0.01);
        assert_eq!(video(&app).monitors.len(), 2);
        app.world_mut().resource_mut::<Video>().monitors[0].name = "mark".into();
        frames(&mut app, 5, 0.01);
        assert_eq!(video(&app).monitors[0].name, "mark", "an idle frame leaves the list alone");
        // a monitor changed (its refresh rate): the list is made again
        let (first, second) = (video(&app).monitors[0].entity, video(&app).monitors[1].entity);
        app.world_mut().entity_mut(first).get_mut::<Monitor>().expect("a monitor").refresh_rate_millihertz = Some(120_000);
        frames(&mut app, 1, 0.01);
        assert_eq!((video(&app).monitors[0].name.as_str(), video(&app).monitors[0].refresh), (r"\\.\DISPLAY1", Some(120_000)));
        // one unplugged, another plugged in
        app.world_mut().entity_mut(second).despawn();
        frames(&mut app, 1, 0.01);
        assert_eq!(video(&app).monitors.len(), 1);
        app.world_mut().spawn(Monitor { name: Some("new".into()), physical_height: 768, physical_width: 1024, physical_position: IVec2::new(4480, 0), refresh_rate_millihertz: Some(60_000), scale_factor: 1.0, video_modes: vec![] });
        frames(&mut app, 1, 0.01);
        assert_eq!(video(&app).monitors.iter().map(|m| m.name.as_str()).collect::<Vec<_>>(), [r"\\.\DISPLAY1", "new"]);
    }

    /// VSync is the window's present mode at once, the window's own default for ON; never in a capture
    /// (`present` reads `BF_CAPTURE`, not set in a test).
    #[test]
    fn vsync_is_the_present_mode() {
        let mut app = app(Settings::default(), None, &desk());
        frames(&mut app, 2, 0.01);
        assert_eq!(window_of(&mut app).present_mode, PresentMode::Fifo, "on is the window's own default: the default run is as it was");
        app.world_mut().resource_mut::<Settings>().vsync = false;
        frames(&mut app, 1, 0.01);
        assert_eq!(window_of(&mut app).present_mode, PresentMode::AutoNoVsync);
        app.world_mut().resource_mut::<Settings>().vsync = true;
        frames(&mut app, 1, 0.01);
        assert_eq!(window_of(&mut app).present_mode, PresentMode::Fifo);
    }

    /// The front end is made again each time `Video` changes (play_menu.rs `build`), so the resource must be marked
    /// changed only when something on screen does: the seconds the box shows (once a second), a step of the
    /// window's plan, the answer; never in a frame with nothing to do.
    #[test]
    fn the_resource_is_marked_only_when_something_shows_a_change() {
        /// How many frames the probe saw `Video` changed in.
        #[derive(Resource, Default)]
        struct Seen(u32);
        let mut app = app(Settings::default(), None, &desk());
        app.init_resource::<Seen>().add_systems(Update, (|video: Res<Video>, mut seen: ResMut<Seen>| if video.is_changed() { seen.0 += 1 }).after(log_changes));
        frames(&mut app, 10, 0.1);
        // idle: no frame marks it
        app.world_mut().resource_mut::<Seen>().0 = 0;
        frames(&mut app, 30, 0.1);
        assert_eq!(app.world().resource::<Seen>().0, 0, "nothing to show, nothing marked");
        // the box up for 3 s of 0.1 s frames: the request, the plan's steps and the seconds, a handful of frames of the 30
        stage(&mut app, Shown { mode: WindowMode::Windowed, resolution: (1600, 900), monitor: Some(0) });
        assert_eq!(app.world_mut().resource_mut::<Video>().request(), Requested::Asking);
        app.world_mut().resource_mut::<Seen>().0 = 0;
        frames(&mut app, 30, 0.1);
        let asking = app.world().resource::<Seen>().0;
        assert!((3..=9).contains(&asking), "{asking} frames of 30 marked it (the request, 3 seconds, the window's steps)");
        assert_eq!(video(&app).seconds_left(), 12);
        // kept: the resource is marked for the answer and then no more
        let mut settings = app.world().resource::<Settings>().clone();
        app.world_mut().resource_mut::<Video>().keep(&mut settings);
        frames(&mut app, 2, 0.1);
        app.world_mut().resource_mut::<Seen>().0 = 0;
        frames(&mut app, 30, 0.1);
        assert_eq!(app.world().resource::<Seen>().0, 0, "kept: quiet again");
    }

    /// The settings the app holds now.
    fn settings_of(app: &App) -> Settings {
        app.world().resource::<Settings>().clone()
    }

    /// A on a kept change as the menu does it: the box's A (`Video::keep`) into the app's own settings.
    fn keep(app: &mut App) {
        let mut next = settings_of(app);
        app.world_mut().resource_mut::<Video>().keep(&mut next);
        *app.world_mut().resource_mut::<Settings>() = next;
    }

    /// A window the player moves is remembered for the next start (the product owner's decision of 2026-12-07): its place goes into
    /// the settings a second after it was last moved, never while it is being dragged, with no box; AUTO stays AUTO (the place says
    /// where the window is: here the second monitor), the size and the mode are as they were, and the rows are still the window's.
    #[test]
    fn a_window_the_player_moves_is_remembered_once_it_has_been_still_for_a_second() {
        let mut app = app_saving(Settings::default(), &desk());
        frames(&mut app, 6, 0.01);
        assert_eq!(settings_of(&app).window_position, None);
        // a drag to the second monitor, a move every frame for two seconds
        for i in 0..40 {
            hand(&mut app, None, Some(IVec2::new(2600 + i * 5, 100)));
            frames(&mut app, 1, 0.05);
            assert_eq!(settings_of(&app).window_position, None, "frame {i}: not while it is being dragged");
        }
        // let go at (2795, 100): 0.9 s later nothing, 1.1 s later saved
        frames(&mut app, 18, 0.05);
        assert_eq!(settings_of(&app).window_position, None, "0.9 s after the last move");
        frames(&mut app, 4, 0.05);
        let s = settings_of(&app);
        assert_eq!((s.window_position, s.monitor, s.resolution, s.window_mode), (Some((2795, 100)), None, (1280, 720), WindowMode::Windowed));
        assert!(!video(&app).asking() && !video(&app).differs(), "no box, and the rows are the window's");
        assert_eq!(video(&app).staged, video(&app).rows);
        frames(&mut app, 30, 0.05);
        assert_eq!(settings_of(&app), s, "and nothing more");
    }

    /// A move that stays on one monitor is remembered as well (the test above drags to the second monitor, where `track` takes the
    /// move up too, so it would not notice a plain move going unsaved): the place alone goes into the settings a second after the last
    /// move, AUTO stays AUTO, the size is as it was, and a later move is remembered again.
    #[test]
    fn a_move_within_a_monitor_is_remembered_too() {
        let mut app = app_saving(Settings::default(), &desk());
        frames(&mut app, 6, 0.01);
        hand(&mut app, None, Some(IVec2::new(300, 200)));
        frames(&mut app, 10, 0.05);
        assert_eq!(settings_of(&app).window_position, None, "0.5 s: not yet");
        frames(&mut app, 12, 0.05);
        let s = settings_of(&app);
        assert_eq!((s.window_position, s.monitor, s.resolution), (Some((300, 200)), None, (1280, 720)));
        hand(&mut app, None, Some(IVec2::new(340, 220)));
        frames(&mut app, 22, 0.05);
        assert_eq!(settings_of(&app).window_position, Some((340, 220)), "the next move too");
    }

    /// A window the player pulls to another size is remembered the same way, with its size (and no place if it never had one).
    #[test]
    fn a_window_the_player_pulls_is_remembered_with_its_size() {
        let mut app = app_saving(Settings::default(), &desk());
        frames(&mut app, 6, 0.01);
        hand(&mut app, Some((1500, 850)), None);
        frames(&mut app, 10, 0.05);
        assert_eq!(settings_of(&app).resolution, (1280, 720), "0.5 s: not yet");
        frames(&mut app, 12, 0.05);
        let s = settings_of(&app);
        assert_eq!((s.resolution, s.window_position, s.monitor), ((1500, 850), None, None));
        assert_eq!(app.world_mut().resource_mut::<Video>().request(), Requested::Nothing, "the rows are the window's: A has nothing to try");
        // a pixel's difference isn't a resize (bevy cuts a logical size to physical pixels): nothing is written for it
        hand(&mut app, Some((1501, 849)), None);
        frames(&mut app, 30, 0.05);
        assert_eq!(settings_of(&app), s);
    }

    /// With the Monitor row on a monitor the pin follows the window to the monitor it is dragged to, and what is remembered says so.
    #[test]
    fn a_pinned_monitor_follows_the_window_the_player_drags() {
        let mut app = app_saving(Settings { monitor: Some(0), ..Settings::default() }, &desk());
        frames(&mut app, 6, 0.01);
        hand(&mut app, None, Some(IVec2::new(2700, 100)));
        frames(&mut app, 1, 0.01);
        assert_eq!((video(&app).staged.monitor, video(&app).rows.monitor, video(&app).applied.monitor), (Some(1), Some(1), Some(1)), "the row follows at once");
        frames(&mut app, 30, 0.05);
        let s = settings_of(&app);
        assert_eq!((s.monitor, s.window_position), (Some(1), Some((2700, 100))));
        assert_eq!(video(&app).staged_monitor(), 1);
    }

    /// The demo ending saves what the player did to the window within the last second (`flush_on_exit`), as the player's file is written
    /// at the end; not before there is anything to save, and nothing twice.
    #[test]
    fn the_demo_ending_saves_what_the_window_has_not_been_still_long_enough_to_save() {
        let mut app = app_saving(Settings::default(), &desk());
        frames(&mut app, 6, 0.01);
        app.world_mut().send_event(AppExit::Success);
        frames(&mut app, 1, 0.05);
        assert_eq!(settings_of(&app), Settings::default(), "an exit with nothing to save writes nothing");
        let mut app = app_saving(Settings::default(), &desk());
        frames(&mut app, 6, 0.01);
        hand(&mut app, Some((1500, 850)), Some(IVec2::new(300, 200)));
        frames(&mut app, 2, 0.05);
        assert_eq!(settings_of(&app), Settings::default(), "0.1 s after the move: not yet");
        app.world_mut().send_event(AppExit::Success);
        frames(&mut app, 1, 0.05);
        let s = settings_of(&app);
        assert_eq!((s.resolution, s.window_position), ((1500, 850), Some((300, 200))), "the demo ended: saved at once");
    }

    /// What the demo saves as it ends is in the settings before `settings::save` (the systems in `SaveSet`) writes the file for the last
    /// time: a stand-in for it, added ahead of the plugin's systems, sees what the player did within the last second. (With
    /// `flush_on_exit` not ordered before `SaveSet` the stand-in runs first and sees the settings as they were.)
    #[test]
    fn what_the_demo_saves_as_it_ends_is_there_before_the_file_is_written() {
        /// The settings the stand-in for the file's last write saw.
        #[derive(Resource, Default)]
        struct Written(Option<Settings>);
        let mut app = bare_app(Settings::default(), None, &desk(), true);
        app.init_resource::<Written>().add_systems(Last, (|settings: Res<Settings>, mut exit: EventReader<AppExit>, mut written: ResMut<Written>| {
            if exit.read().next().is_some() {
                written.0 = Some(settings.clone());
            }
        }).in_set(settings::SaveSet));
        add_window_systems(&mut app);
        frames(&mut app, 6, 0.01);
        hand(&mut app, Some((1500, 850)), Some(IVec2::new(300, 200)));
        frames(&mut app, 2, 0.05);
        app.world_mut().send_event(AppExit::Success);
        frames(&mut app, 1, 0.05);
        let seen = app.world().resource::<Written>().0.clone().expect("the file's last write ran");
        assert_eq!((seen.resolution, seen.window_position), ((1500, 850), Some((300, 200))), "the file's last write sees what the demo saved as it ended");
    }

    /// Nothing is remembered in a dry run (`BF_BACKGROUND`, `BF_CAPTURE`: the window isn't the player's) nor in a run that doesn't
    /// remember (a test run), and not while the box is up (the window then shows what is being tried); after a kept change that
    /// put the window elsewhere (here a bigger window, centred) its new size and place are remembered once the box is gone.
    #[test]
    fn nothing_is_remembered_in_a_dry_run_a_test_run_or_while_the_box_is_up_and_a_kept_change_is() {
        for (why, mut app) in [("BF_BACKGROUND", app_with(Settings::default(), Some("BF_BACKGROUND"), &desk(), true)), ("a test run", app(Settings::default(), None, &desk()))] {
            frames(&mut app, 6, 0.01);
            hand(&mut app, Some((1500, 850)), Some(IVec2::new(2700, 100)));
            frames(&mut app, 40, 0.05);
            app.world_mut().send_event(AppExit::Success);
            frames(&mut app, 2, 0.05);
            assert_eq!(settings_of(&app), Settings::default(), "{why}");
        }
        let mut app = app_saving(Settings::default(), &desk());
        frames(&mut app, 6, 0.01);
        stage(&mut app, Shown { mode: WindowMode::Windowed, resolution: (1600, 900), monitor: None });
        assert_eq!(app.world_mut().resource_mut::<Video>().request(), Requested::Asking);
        frames(&mut app, 30, 0.05);
        assert_eq!(window_of(&mut app).position, WindowPosition::At(IVec2::new(480, 270)), "the window was sized and centred");
        assert_eq!(settings_of(&app).window_position, None, "the box is up: nothing is saved");
        keep(&mut app);
        assert_eq!(settings_of(&app).resolution, (1600, 900));
        frames(&mut app, 30, 0.05);
        let s = settings_of(&app);
        assert_eq!((s.resolution, s.window_position, s.monitor), ((1600, 900), Some((480, 270)), None), "after the answer: the place it was put at");
        // and a change the player did not keep isn't remembered: B puts the window back, and the file never changed
        let mut app = app_saving(Settings::default(), &desk());
        frames(&mut app, 6, 0.01);
        hand(&mut app, None, Some(IVec2::new(300, 200)));
        frames(&mut app, 30, 0.05);
        let before = settings_of(&app);
        assert_eq!(before.window_position, Some((300, 200)));
        stage(&mut app, Shown { mode: WindowMode::Windowed, resolution: (1600, 900), monitor: None });
        assert_eq!(app.world_mut().resource_mut::<Video>().request(), Requested::Asking);
        frames(&mut app, 10, 0.05);
        app.world_mut().resource_mut::<Video>().revert("B");
        frames(&mut app, 40, 0.05);
        assert_eq!(settings_of(&app), before, "B: back where it was, and nothing to remember");
        assert_eq!(window_of(&mut app).position, WindowPosition::At(IVec2::new(300, 200)));
    }

    /// A file that says fullscreen on a monitor that isn't there leaves the demo a window on the first monitor (the start's fallback: the file is
    /// left as it is); a player's drag of that window changes the state, not the file's fullscreen.
    #[test]
    fn a_fallback_window_the_player_drags_leaves_the_file_as_it_is() {
        let saved = Settings { window_mode: WindowMode::Fullscreen, resolution: (1920, 1080), monitor: Some(3), ..Settings::default() };
        let mut app = app_saving(saved.clone(), &desk());
        frames(&mut app, 12, 0.01);
        hand(&mut app, Some((1500, 850)), Some(IVec2::new(300, 200)));
        frames(&mut app, 40, 0.05);
        app.world_mut().send_event(AppExit::Success);
        frames(&mut app, 2, 0.05);
        assert_eq!(settings_of(&app), saved);
    }

    /// The remembered place is where a windowed window is made (before it shows) and, when it is on a monitor, where it stays: the start
    /// moves nothing, the state says which monitor it is on, the file is as it was. A borderless window is made on the monitor the file names
    /// (a pin) or the primary one, and its place only picks the monitor (AUTO).
    #[test]
    fn a_remembered_place_is_where_the_window_is_made_and_left() {
        let saved = Settings { window_position: Some((2700, 100)), ..Settings::default() };
        let mut app = app(saved.clone(), None, &desk());
        assert_eq!(window_of(&mut app).position, WindowPosition::At(IVec2::new(2700, 100)), "made at the place");
        assert_eq!(made_window(&Settings { window_mode: WindowMode::Borderless, ..saved.clone() }, None, false, false).position, WindowPosition::Automatic, "a borderless window has no place to be made at");
        assert_eq!(made_window(&saved, Some("BF_CAPTURE"), false, false).position, WindowPosition::Automatic, "a dry run's window is the hooks'");
        frames(&mut app, 12, 0.01);
        let w = window_of(&mut app);
        assert_eq!((w.position, w.mode, w.resolution.width()), (WindowPosition::At(IVec2::new(2700, 100)), Mode::Windowed, 1280.0), "nothing moved it");
        assert_eq!(video(&app).applied.monitor, Some(1), "the monitor that place is on");
        assert!(!video(&app).asking() && !video(&app).differs());
        assert_eq!(settings_of(&app), saved);
        // a borderless window on a pinned monitor: made there, and nothing to do at the start
        let pinned = Settings { window_mode: WindowMode::Borderless, monitor: Some(1), window_position: Some((100, 100)), ..Settings::default() };
        let mut app = app_with(pinned, None, &desk(), false);
        assert_eq!(window_of(&mut app).mode, Mode::BorderlessFullscreen(MonitorSelection::Index(1)));
        frames(&mut app, 8, 0.01);
        assert_eq!(window_of(&mut app).mode, Mode::BorderlessFullscreen(MonitorSelection::Index(1)), "the start has nothing to change");
    }

    /// A remembered place that is on no monitor (one that was unplugged, or moved), or on another than the pinned one, is not used: the
    /// window is centred on its monitor with a warning, and the file keeps its place, so the place comes back with the monitor. A dry run
    /// doesn't read it at all.
    #[test]
    fn a_remembered_place_off_every_monitor_is_not_used_and_not_forgotten() {
        for (place, monitor, centre) in [((9000, 9000), None, IVec2::new(640, 360)), ((-5000, 100), None, IVec2::new(640, 360)), ((2700, 100), Some(0), IVec2::new(640, 360)),
                                          ((100, 100), Some(1), IVec2::new(2560, 0))] {
            let saved = Settings { window_position: Some(place), monitor, ..Settings::default() };
            let mut app = app_saving(saved.clone(), &desk());
            assert_eq!(window_of(&mut app).position, WindowPosition::At(IVec2::new(place.0, place.1)), "{place:?}: made at it, the monitors not being known");
            frames(&mut app, 12, 0.01);
            assert_eq!(window_of(&mut app).position, WindowPosition::At(centre), "{place:?} {monitor:?}: centred on its monitor");
            frames(&mut app, 60, 0.05);
            app.world_mut().send_event(AppExit::Success);
            frames(&mut app, 2, 0.05);
            assert_eq!(settings_of(&app), saved, "{place:?} {monitor:?}: the file keeps its place, nothing the demo did is remembered");
        }
        let saved = Settings { window_position: Some((9000, 9000)), ..Settings::default() };
        let mut app = app(saved, Some("BF_BACKGROUND"), &desk());
        frames(&mut app, 12, 0.01);
        assert_eq!(window_of(&mut app).position, WindowPosition::Automatic, "a dry run reads no place, and doesn't centre a window");
    }

    /// A switch to WINDOWED kept in a session that started borderless or fullscreen is remembered (#509's re-review): such a session never had a
    /// window of its own to take a first place of, so the first place `watch` saw after the keep, where the demo had centred the window, was
    /// taken for the window's start and never saved, and the file kept the home place a borderless window leaves (the monitor's corner): the
    /// next start opened the window in the top left corner.
    #[test]
    fn a_switch_to_windowed_kept_in_a_session_that_started_borderless_is_remembered() {
        for mode in [WindowMode::Borderless, WindowMode::Fullscreen] {
            let saved = Settings { window_mode: mode, resolution: (1920, 1080), window_position: Some((0, 0)), ..Settings::default() };
            let mut app = app_saving(saved, &desk());
            frames(&mut app, 12, 0.01);
            stage(&mut app, Shown { mode: WindowMode::Windowed, resolution: (1280, 720), monitor: None });
            assert_eq!(app.world_mut().resource_mut::<Video>().request(), Requested::Asking, "{mode:?}");
            frames(&mut app, 10, 0.05);
            assert_eq!(window_of(&mut app).position, WindowPosition::At(IVec2::new(640, 360)), "{mode:?}: the demo centred it on its monitor");
            keep(&mut app);
            frames(&mut app, 24, 0.05);
            let s = settings_of(&app);
            assert_eq!((s.window_mode, s.resolution, s.monitor, s.window_position), (WindowMode::Windowed, (1280, 720), None, Some((640, 360))), "{mode:?}: where the window is, not the old home place");
        }
    }

    /// A pin on a monitor that isn't connected is the file's to keep (#509's re-review: the first move of the window replaced it with the
    /// monitor the window happened to be on, so the monitor's return changed nothing): the window the start put on the first monitor in its
    /// place is the demo's, and the player's moving or pulling it is remembered, its place and its size, with the pin as it was.
    #[test]
    fn a_pin_on_a_monitor_that_is_not_connected_survives_the_player_moving_the_window() {
        let saved = Settings { monitor: Some(5), ..Settings::default() };
        let mut app = app_saving(saved, &desk());
        frames(&mut app, 12, 0.01);
        assert_eq!(video(&app).applied.monitor, Some(0), "the window is on the first monitor");
        hand(&mut app, Some((1500, 850)), Some(IVec2::new(300, 200)));
        frames(&mut app, 30, 0.05);
        let s = settings_of(&app);
        assert_eq!((s.monitor, s.window_position, s.resolution), (Some(5), Some((300, 200)), (1500, 850)), "the pin stays; the place and the size are remembered");
        // and the same as the demo ends
        hand(&mut app, None, Some(IVec2::new(340, 220)));
        app.world_mut().send_event(AppExit::Success);
        frames(&mut app, 1, 0.05);
        let s = settings_of(&app);
        assert_eq!((s.monitor, s.window_position), (Some(5), Some((340, 220))));
    }

    /// The start accepts a remembered place on the pinned monitor by the window's title bar or by its centre (#509's re-review: only the
    /// title bar counted, while `watch` and the pin that follows the window go by the centre): a window dragged until its centre crossed to the
    /// second monitor, its title bar still on the first, is where it was put when the pin says the second, and is not centred on it.
    #[test]
    fn a_remembered_place_whose_centre_is_on_the_pinned_monitor_is_kept() {
        // (2300, 100) at 1024 x 600: the title bar's point (2332, 116) is on the first monitor, the centre (2812, 400) on the second
        let saved = Settings { resolution: (1024, 600), monitor: Some(1), window_position: Some((2300, 100)), ..Settings::default() };
        let mut app = app_saving(saved.clone(), &desk());
        frames(&mut app, 12, 0.01);
        assert_eq!(window_of(&mut app).position, WindowPosition::At(IVec2::new(2300, 100)), "kept where it was put, not centred on the pinned monitor");
        assert_eq!((video(&app).applied.monitor, video(&app).staged.monitor), (Some(1), Some(1)));
        frames(&mut app, 60, 0.05);
        app.world_mut().send_event(AppExit::Success);
        frames(&mut app, 2, 0.05);
        assert_eq!(settings_of(&app), saved, "the start changed nothing in the file");
    }

    /// What `watch` finds at the first frame the window is the player's is the window's start, not something the player did (#509's
    /// re-review: `track` marked it unsaved all the same): a window whose centre is on the second monitor, its title bar on the pinned
    /// first, has the state follow the centre, and the file is not rewritten for it, as the demo ends either.
    #[test]
    fn the_first_frame_the_window_is_watched_saves_nothing() {
        let saved = Settings { resolution: (1024, 600), monitor: Some(0), window_position: Some((2300, 100)), ..Settings::default() };
        let mut app = app_saving(saved.clone(), &desk());
        frames(&mut app, 12, 0.01);
        assert_eq!(window_of(&mut app).position, WindowPosition::At(IVec2::new(2300, 100)), "the title bar is on the pinned monitor: kept");
        assert_eq!(video(&app).applied.monitor, Some(1), "the state follows the centre");
        frames(&mut app, 60, 0.05);
        app.world_mut().send_event(AppExit::Success);
        frames(&mut app, 2, 0.05);
        assert_eq!(settings_of(&app), saved, "nothing the player did: nothing saved");
        // a move by hand after that is remembered, as before
        let mut app = app_saving(saved, &desk());
        frames(&mut app, 12, 0.01);
        hand(&mut app, None, Some(IVec2::new(300, 200)));
        frames(&mut app, 30, 0.05);
        assert_eq!((settings_of(&app).monitor, settings_of(&app).window_position), (Some(0), Some((300, 200))));
    }

    /// A place far enough off to overflow an `i32` when a title bar's offset or half the window is added to it (a hand-edited
    /// `"2147483647,0"`, though the settings refuse one: `settings::MAX_PLACE`) is a place off every monitor, not a panic (#509's re-review).
    #[test]
    fn a_place_at_the_end_of_the_numbers_is_off_every_monitor_and_does_not_overflow() {
        assert_eq!(title_point(IVec2::MAX), IVec2::MAX);
        assert_eq!(title_point(IVec2::new(i32::MIN, 5)), IVec2::new(i32::MIN + TITLE_INSET.x, 5 + TITLE_INSET.y));
        for place in [(i32::MAX, 0), (0, i32::MAX), (i32::MAX, i32::MAX), (i32::MIN, i32::MIN)] {
            let saved = Settings { window_position: Some(place), ..Settings::default() };
            let mut app = app_saving(saved.clone(), &desk());
            frames(&mut app, 12, 0.01);
            assert_eq!(window_of(&mut app).position, WindowPosition::At(IVec2::new(640, 360)), "{place:?}: centred on its monitor");
            frames(&mut app, 30, 0.05);
            app.world_mut().send_event(AppExit::Success);
            frames(&mut app, 2, 0.05);
            assert_eq!(settings_of(&app), saved, "{place:?}: the file keeps its place");
        }
    }

    /// What the player did to the window is not saved while a change is being tried (#509's re-review): a request that comes in the frame
    /// the second is up, after `watch` has said the window is the player's and before `remember` runs, would save the tried window (its
    /// size) as the player's, whether its steps are still queued or (a change of one group, taken up in that frame) already
    /// gone; and not while the steps of B's undo are queued, the box being gone.
    #[test]
    fn a_change_being_tried_is_not_saved_as_the_players_window() {
        let mut app = app_saving(Settings::default(), &desk());
        frames(&mut app, 6, 0.01);
        hand(&mut app, None, Some(IVec2::new(300, 200)));
        frames(&mut app, 4, 0.01);
        assert!(video(&app).unsaved && video(&app).watching, "a move waiting to be saved, the window the player's");
        stage(&mut app, Shown { mode: WindowMode::Windowed, resolution: (1600, 900), monitor: None });
        assert_eq!(app.world_mut().resource_mut::<Video>().request(), Requested::Asking);
        let mut settings = settings_of(&app);
        let later = video(&app).changed_at + REMEMBER_AFTER + 0.5;
        assert!(!app.world_mut().resource_mut::<Video>().remembered(&mut settings, later, false), "the box is up");
        assert!(!app.world_mut().resource_mut::<Video>().remembered(&mut settings, later, true), "and as the demo ends");
        // (a change of one group is taken up by `drive` in the frame it is asked in, so the box can be up with nothing queued, and `watching`
        // still the one `watch` found before the request: the box alone has to say no)
        let queued = std::mem::take(&mut app.world_mut().resource_mut::<Video>().queue);
        assert!(video(&app).asking() && video(&app).watching);
        assert!(!app.world_mut().resource_mut::<Video>().remembered(&mut settings, later, false), "the box is up, with nothing queued");
        assert!(!app.world_mut().resource_mut::<Video>().remembered(&mut settings, later, true), "and as the demo ends, with nothing queued");
        app.world_mut().resource_mut::<Video>().queue = queued;
        assert_eq!(settings, Settings::default(), "the tried 1600 x 900 is not saved");
        // B: the box is gone, the undo's steps are queued
        app.world_mut().resource_mut::<Video>().revert("B");
        assert!(!video(&app).asking() && !video(&app).queue.is_empty());
        assert!(!app.world_mut().resource_mut::<Video>().remembered(&mut settings, later, false), "the steps of the undo are still queued");
        assert_eq!(settings, Settings::default());
        // and once they are done the move before all this is saved
        frames(&mut app, 40, 0.05);
        assert_eq!(settings_of(&app).window_position, Some((300, 200)));
    }

    /// A window moved to another monitor is not a window resized: the size the state had stays unless it is more than a pixel off (#509's
    /// review: bevy's rounding of a logical size handed back a pixel short was recorded as the window's new size).
    #[test]
    fn a_move_to_another_monitor_keeps_the_size_the_state_had() {
        let mut app = app(Settings::default(), None, &desk());
        frames(&mut app, 6, 0.01);
        hand(&mut app, Some((1279, 719)), Some(IVec2::new(2700, 100)));
        frames(&mut app, 1, 0.01);
        assert_eq!((video(&app).applied.resolution, video(&app).applied.monitor, video(&app).rows.resolution), ((1280, 720), Some(1), (1280, 720)), "the monitor, not the rounded size");
        // two pixels is a resize
        hand(&mut app, Some((1277, 719)), None);
        frames(&mut app, 1, 0.01);
        assert_eq!((video(&app).applied.resolution, video(&app).rows.resolution), ((1277, 719), (1277, 719)));
    }

    /// No window can be pulled below the game's own 640 x 480 (`WindowResizeConstraints`, which bevy_winit gives the window as it is made), a dry
    /// run's included.
    #[test]
    fn a_window_cannot_be_pulled_below_the_games_size() {
        for dry in [None, Some("BF_BACKGROUND"), Some("BF_CAPTURE")] {
            let w = made_window(&Settings::default(), dry, false, false);
            assert_eq!((w.resize_constraints.min_width, w.resize_constraints.min_height), (640.0, 480.0), "{dry:?}");
            assert!(w.resize_constraints.max_width.is_infinite() && w.resize_constraints.max_height.is_infinite(), "{dry:?}: no upper limit");
        }
    }

    /// The front end makes the OPTIONS screen again each time `Video` is marked changed, so a window pulled by its edge, which changes its
    /// size every frame, marks it four times a second and once more when it stops, not with each frame (#509's review).
    #[test]
    fn a_pull_marks_the_resource_a_few_times_a_second_not_every_frame() {
        /// How many frames the probe saw `Video` changed in.
        #[derive(Resource, Default)]
        struct Seen(u32);
        let mut app = app(Settings::default(), None, &desk());
        app.init_resource::<Seen>().add_systems(Update, (|video: Res<Video>, mut seen: ResMut<Seen>| if video.is_changed() { seen.0 += 1 }).after(log_changes));
        frames(&mut app, 10, 0.02);
        app.world_mut().resource_mut::<Seen>().0 = 0;
        // an edge pulled for two seconds, a new size every frame
        for i in 0..100 {
            hand(&mut app, Some((1280 + i * 5, 720 + i * 3)), None);
            frames(&mut app, 1, 0.02);
        }
        let marks = app.world().resource::<Seen>().0;
        assert!((6..=11).contains(&marks), "{marks} marks in a pull of 100 frames");
        // the state is the last size, shown once the pull has stopped, and then it is quiet
        frames(&mut app, 20, 0.02);
        assert_eq!((video(&app).applied.resolution, video(&app).staged.resolution), ((1775, 1017), (1775, 1017)));
        let after = app.world().resource::<Seen>().0;
        assert!(after > marks, "the last size is shown by a mark after the pull stops");
        frames(&mut app, 30, 0.02);
        assert_eq!(app.world().resource::<Seen>().0, after, "quiet again");
    }

    /// A window with no place (a window minimised is off every monitor) stays on the monitor it was last on, not the primary one (#509's
    /// review); before it has had a place, the primary one.
    #[test]
    fn a_window_with_no_place_stays_on_the_last_monitor() {
        let mut monitors = desk();
        (monitors[0].primary, monitors[1].primary) = (false, true);
        let mut app = app(Settings::default(), None, &monitors);
        frames(&mut app, 6, 0.01);
        assert_eq!(video(&app).current, 1, "no place yet: the primary monitor");
        hand(&mut app, None, Some(IVec2::new(100, 100)));
        frames(&mut app, 1, 0.01);
        assert_eq!(video(&app).current, 0, "placed on the first monitor");
        hand(&mut app, None, Some(IVec2::new(-32000, -32000)));
        frames(&mut app, 3, 0.01);
        assert_eq!(video(&app).current, 0, "minimised: where it was, not the primary monitor");
        let mut window = app.world_mut().query_filtered::<&mut Window, With<PrimaryWindow>>();
        window.single_mut(app.world_mut()).expect("one window").position = WindowPosition::Automatic;
        frames(&mut app, 3, 0.01);
        assert_eq!(video(&app).current, 0, "and with no position at all");
    }
}
