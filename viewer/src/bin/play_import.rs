//! The import of the disc's files, in bf_play (#763, viewer/docs/import.md): its ways in, where it
//! writes, and its side of the game files' screen. The import itself is the lib's (bf_viewer::import:
//! what it takes, the check of the image, the copy, the manifest, the words of a refusal).
//!
//! **The ways in:**
//!  * `bf_play --import <image>` (`console`): on the console, before anything else (no window, no
//!    settings file, no game file read): it says what the image is and how the copy goes, and exits with
//!    0 once the files are in, 1 when the image is refused or the copy stops, 2 with no image named. For
//!    the README and the tests.
//!  * `bf_play <image>` (`named`): an image named first on the command line, as Explorer starts an exe
//!    that an image is dropped on. A run of the front end imports it on the game files' screen before its
//!    boot reads anything (play_menu.rs `start_boot`), then boots; a run that starts a map imports it on
//!    the console first (`first_on_console`). An image that doesn't import, while the game's files are
//!    there already, is said on the console and the run goes on with those files (#763's review: the
//!    player isn't held on a refusal; play_game_files.rs `Screen::Start`).
//!  * an image dropped on the window while the game files' screen is up (play_game_files.rs: Bevy's
//!    `FileDragAndDrop::DroppedFile`): the screen that says the files aren't there, or don't read.
//!  * any of these with a folder the disc was copied into, as with an image.
//!
//! **Where** (`target`): BF_GAME_DIR's folder (game_dir.rs `GAME_HOOK`), else `game` beside the exe:
//! the folder game_dir.rs looks in second. Never beside an exe in a cargo build's folder (`target\debug`,
//! with its `.fingerprint` and `deps`), nor one under a cargo target folder or the `.cargo` folder (the
//! build slots, main's baseline copies in `.cargo\target\bf_main`): every later run of that exe would read
//! it (#762's and #763's reviews; `cargo_build`). BF_GAME_DIR names another. With BF_DATA_DIR set the screen offers no import and takes no drop
//! (`offered`: that run reads the folder the hook names, whatever is imported), and `--import` still
//! writes `target`; a cargo build's screen without BF_GAME_DIR says to copy the files by hand.
//!
//! **On the screen** (`Running`): the import runs on a thread of its own (it reads 1.2 GB) and the
//! screen shows what it says each frame (`lines`): the image, the disc and its warning, the folder, a bar
//! and the file being copied. When the files are in, the boot runs again in the same run, no restart
//! (play_menu.rs `finish_boot`; the DNA unlocks, the only thing read as the app was built, read again:
//! play_unlocks.rs `reload`). When the image is refused, or the copy stops, the screen says why and
//! takes a drop again. The window closed while it copies stops it, and waits for it (`Running`'s
//! drop), so the next import goes on from the files it finished. The console hears it all, as a
//! `--import` run does.
//!
//! **The movies** (#764, bf_viewer::movies): once the files are in, the import converts the disc's
//! movies with the player's ffmpeg into `converted\movies\` in the same folder, on the same thread (the
//! console's and the screen's: a bar by the frames, the movie being converted). Esc or the window's close
//! kills ffmpeg and stops it the same way, and the next import converts what is left. Without ffmpeg (or
//! with a movie that didn't convert) the import still ends with the files in: the screen says how to get
//! ffmpeg and, on a player's run, waits for Enter ("Continue without the movies": `CONTINUE`) before the
//! game starts, the menu then on black; it takes the image again too, which converts the movies once
//! ffmpeg is there. `--import` exits with 0 either way, the movies' words said.
//!
//! **The Game Demos launcher** (#790, bf_viewer::demos): after the movies, the import makes the title's
//! DEMOS launcher from the disc's `cdxmedia` files and videos into `converted\demos\`, on the same
//! thread with the same stop and the same ffmpeg (asked once for both: movies.rs `Once`); the screen
//! shows its bar by the videos' frames. Without ffmpeg it makes what needs none, and one message says
//! that the movies and the launcher wait for it (`Converted::lines`); the title leaves DEMOS out until
//! then. The call to go on names what is missing (`Converted::go_on`).
//!
//! **Test hooks** (viewer/docs/import.md): `BF_GAME_DIR=<folder>` (game_dir.rs) the folder to import into
//! and play from; `BF_TEST_DROP=<path>` (`DROP_HOOK`) an image dropped on the window as the game files'
//! screen comes up (play_game_files.rs `DROP_FRAME`), as Explorer drops one; `BF_IMPORT_SHOTS=<folder>`
//! (play_game_files.rs) the screen saved as the import goes.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use bf_viewer::demos;
use bf_viewer::game_dir::{self, Kind, Lookup, GAME, GAME_HOOK};
use bf_viewer::import::{self, Progress, Step, Summary};
use bf_viewer::movies::{self, Missing};

/// `--import <image>`: the import on the console, and exit (`console`).
pub const FLAG: &str = "--import";
/// `BF_TEST_DROP=<path>`: that image (or folder) dropped on the window once the game files' screen is
/// up, as Explorer would drop it (play_game_files.rs `DROP_FRAME`). A `BF_TEST_` hook, so a test run.
pub const DROP_HOOK: &str = "BF_TEST_DROP";

/// Whether `dir` is a cargo build's output folder (`target\debug`, `target\release`: cargo keeps its
/// `.fingerprint` and `deps` folders there), or a folder under a cargo target folder (cargo marks one with
/// a `CACHEDIR.TAG`) or under a `.cargo` folder: the developers' build slots and main's baseline copies,
/// `.cargo\target\bf_main`, which have neither (#763's review). A player's copy of Reloaded is in none.
fn cargo_build(dir: &Path) -> bool {
    (dir.join(".fingerprint").is_dir() && dir.join("deps").is_dir())
        || dir.ancestors().any(|a| a.join("CACHEDIR.TAG").is_file() || a.file_name().is_some_and(|n| n.eq_ignore_ascii_case(".cargo")))
}

/// Where the import writes: BF_GAME_DIR's folder, else `game` beside the exe, but not beside a cargo
/// build's exe (the module notes). Else why not, as a message's lines.
pub fn target() -> Result<PathBuf, Vec<(Kind, String)>> {
    target_of(&Lookup::current())
}

/// `target` for the lookup `l` (a test's).
fn target_of(l: &Lookup) -> Result<PathBuf, Vec<(Kind, String)>> {
    if let Some(game) = &l.game {
        return Ok(game.clone());
    }
    let Some(dir) = &l.exe_dir else {
        return Err(vec![(Kind::Title, "Reloaded can't tell where its exe is".into()),
                        (Kind::Text, format!("The system didn't say which folder Reloaded's exe is in. Set {GAME_HOOK} to the folder to import into."))]);
    };
    if cargo_build(dir) {
        return Err(vec![(Kind::Title, "Not beside a build's exe".into()),
                        (Kind::Text, format!("This exe is a cargo build's, or kept with the builds (under a cargo target folder or .cargo), and \
                                              every later run of it would read a copy beside it. Set {GAME_HOOK} to the folder to import into, or \
                                              copy the exe into a folder of its own first:")),
                        (Kind::Path, game_dir::shown(dir))]);
    }
    Ok(dir.join(GAME))
}

/// The folder the game files' message offers to import into (it leads with the import then, and
/// names the folder), or None when it says to copy the files by hand: BF_DATA_DIR is set (the run reads
/// that folder only), or there is no `target` (a cargo build's exe without BF_GAME_DIR: a drop on its
/// screen says why).
pub fn offered() -> Option<PathBuf> {
    if Lookup::current().hook.is_some() {
        return None;
    }
    target().ok()
}

/// An image named first on the command line (not a `--` flag): Explorer starts an exe that a file is
/// dropped on with the file's path (`argv[1]`). A relative path is taken from the working folder
/// (`whole`).
pub fn named() -> Option<PathBuf> {
    named_in(std::env::args_os().skip(1)).map(whole)
}

/// `path` from the working folder when it is relative, so the messages and the manifest name it whole
/// (#763's review: `--import data` said no folder).
fn whole(path: PathBuf) -> PathBuf {
    std::path::absolute(&path).unwrap_or(path)
}

/// `named` of these arguments (the process's, its own name left out).
fn named_in(mut args: impl Iterator<Item = OsString>) -> Option<PathBuf> {
    let first = args.next()?;
    (!first.to_string_lossy().starts_with('-')).then(|| PathBuf::from(first))
}

/// `--import <image>` (`FLAG`): the import on the console, its exit code (0 the files are in, 1 refused
/// or stopped, 2 no image named); None without the flag.
pub fn console() -> Option<i32> {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let at = args.iter().position(|a| a == FLAG)?;
    let Some(source) = args.get(at + 1).map(PathBuf::from).map(whole) else {
        eprintln!("{FLAG}: name the disc image to import:  {} {FLAG} <image.iso>", game_dir::exe_name());
        return Some(2);
    };
    Some(run_console(&source, false))
}

/// An image named on the command line in a run that starts a map (no game files' screen): imported on
/// the console first. One that doesn't import (refused, or stopped) ends the run with 1, unless the
/// game's files are there already: the run goes on with them (#763's review, as the front end's does).
pub fn first_on_console() {
    if let Some(source) = named() {
        if run_console(&source, true) != 0 {
            match game_dir::find() {
                Ok(data) => println!("import: {} wasn't imported; the game's files in {} are there, so Reloaded starts with them.",
                                     game_dir::shown(&source), game_dir::shown(&data)),
                Err(_) => std::process::exit(1),
            }
        }
    }
}

/// The console's import of `source`: its exit code. `playing`: the run goes on to play (a map run's
/// image named first), so its last line doesn't say to start Reloaded.
fn run_console(source: &Path, playing: bool) -> i32 {
    let target = match target() {
        Ok(t) => t,
        Err(lines) => {
            game_dir::print(&lines);
            return 1;
        }
    };
    said_start(source, &target);
    let mut said = Said::default();
    let never = AtomicBool::new(false);
    match import::import(source, &target, false, &mut |step| said.step(&step), &never) {
        Ok(summary) => {
            println!("{}", summary.line());
            // (the movies, #764, then the Game Demos launcher, #790: the import's last parts, one ffmpeg
            // for both; without it the files are in all the same)
            let mut ffmpeg = movies::Once::default();
            let movies = movies::run_with(source, &target, &mut |step| said.movie(&step), &never, |stop| ffmpeg.find(stop));
            let demos = demos::run_with(source, &target, &mut |step| said.demo(&step), &never, |stop| ffmpeg.find(stop));
            if let (Some(movies), Some(demos)) = (movies, demos) {
                said_converted(&Converted { movies, demos });
            }
            if playing {
                println!("The game's files are in {}.", game_dir::shown(&summary.target));
            } else {
                println!("The game's files are in {}: start Brute Force Reloaded ({}).", game_dir::shown(&summary.target), game_dir::exe_name());
            }
            0
        }
        Err(failure) => {
            game_dir::print(&failure.lines());
            1
        }
    }
}

/// The console's first lines of an import: from where, into where.
fn said_start(source: &Path, target: &Path) {
    println!("Brute Force Reloaded {}: importing the disc's files", import::VERSION);
    println!("    from  {}", game_dir::shown(source));
    println!("    into  {}", game_dir::shown(target));
}

/// What the console has said of an import: the tenth of the copy it last said (it says each tenth).
#[derive(Default)]
struct Said {
    /// the tenth last said
    tenth: u32,
}

/// The conversions' outcome on the console (#764, #790: `Converted::lines`), a warning starting with
/// "Warning:".
fn said_converted(converted: &Converted) {
    for (kind, text) in converted.lines(false).into_iter().filter(|(k, _)| k.on_console()) {
        match kind {
            Kind::Warn => println!("Warning: {text}"),
            Kind::Path => println!("    {text}"),
            _ => println!("{text}"),
        }
    }
}

impl Said {
    /// A step on the console: the disc's lines, the plan, each tenth of the copy.
    fn step(&mut self, step: &Step) {
        match step {
            Step::Checked(r) => {
                for (kind, text) in r.lines() {
                    match kind {
                        Kind::Warn => println!("Warning: {text}"),
                        _ => println!("{text}"),
                    }
                }
            }
            Step::Planned(p) => println!("{}", p.line()),
            Step::Copying(p) => {
                let tenth = (p.share() * 10.0) as u32;
                if tenth > self.tenth {
                    self.tenth = tenth;
                    println!("    {}", p.line());
                }
            }
        }
    }

    /// A step of the movies' conversion on the console (#764): the ffmpeg, the plan (unless there's
    /// nothing to convert: the summary says so), each movie as it ends.
    fn movie(&mut self, step: &movies::Step) {
        match step {
            movies::Step::Found(f) => println!("Converting the movies with ffmpeg {} ({}, {}).", f.version, game_dir::shown(&f.path), f.found.says()),
            movies::Step::Planned(p) if p.convert.is_empty() => {}
            movies::Step::Planned(p) => println!("{}", p.line()),
            movies::Step::Movie(_) => {}
            movies::Step::Ended { index, movies, name, result } => match result {
                Ok((files, bytes, seconds)) => println!("    {name}, {} of {movies}: {files} files, {}, {seconds:.1} s", index + 1, import::mb(*bytes)),
                Err(why) => println!("    {name}, {} of {movies}: didn't convert: {why}", index + 1),
            },
        }
    }

    /// A step of the Game Demos launcher's conversion on the console (#790): the ffmpeg, the plan (unless
    /// there's nothing to make: the summary says so), each part as it ends.
    fn demo(&mut self, step: &demos::Step) {
        match step {
            demos::Step::Found(f) => println!("Converting the Game Demos launcher with ffmpeg {} ({}, {}).", f.version, game_dir::shown(&f.path), f.found.says()),
            demos::Step::Planned(p, _) if p.nothing() => {}
            demos::Step::Planned(p, ffmpeg) => println!("{}", p.line(*ffmpeg)),
            demos::Step::Part(_) => {}
            demos::Step::Ended { index, parts, name, result } => match result {
                Ok((files, bytes, seconds)) => println!("    {name}, {} of {parts}: {files} {}, {}, {seconds:.1} s", index + 1,
                                                        if *files == 1 { "file" } else { "files" }, size(*bytes)),
                Err(why) => println!("    {name}, {} of {parts}: didn't convert: {why}", index + 1),
            },
        }
    }
}

/// A size for the console's line of a launcher's part: kilobytes under a megabyte (its pictures and
/// sounds), else import.rs `mb`'s.
fn size(bytes: u64) -> String {
    if bytes < 1_000_000 { format!("{:.0} KB", bytes as f64 / 1e3) } else { import::mb(bytes) }
}

/// What came of the conversions that end an import: the movies' (#764) and the Game Demos launcher's
/// (#790).
#[derive(Clone, Debug)]
pub struct Converted {
    /// the movies'
    pub movies: movies::Outcome,
    /// the launcher's
    pub demos: demos::Outcome,
}

impl Converted {
    /// Whether both are whole (or the disc has no launcher): the screen goes on to the game by itself then.
    pub fn complete(&self) -> bool {
        self.movies.complete() && self.demos.complete()
    }

    /// What the import says of them, `screen` as movies.rs `Outcome::lines`: one message without ffmpeg
    /// when both wait for it (movies.rs `Missing::launcher`: what it is, how to get it, what the game lacks
    /// until then), else the movies' words, then the launcher's. On the screen, the launcher's message
    /// without ffmpeg goes without the movies' "All 40 movies were there already" over it (the console
    /// keeps it): with it, BF_FFMPEG's path and the PAL image's lines put the screen's last line, its
    /// Esc line, below the window's edge (#790's check).
    pub fn lines(&self, screen: bool) -> Vec<(Kind, String)> {
        match (&self.movies, &self.demos) {
            (movies::Outcome::NoFfmpeg(no, missing), demos::Outcome::NoFfmpeg(_, made)) => {
                [no.lines(screen, Missing { launcher: true, ..*missing }), made.problems()].concat()
            }
            (movies::Outcome::Converted(s), d @ demos::Outcome::NoFfmpeg(..)) if screen && s.converted == 0 && s.complete() => d.lines(screen),
            (m, d) => [m.lines(screen), d.lines(screen)].concat(),
        }
    }

    /// The call under the words on a player's run, which waits for Enter when they aren't both whole
    /// (Reloaded's own words): without the movies (`CONTINUE`), without the launcher (when its config
    /// isn't in: the title leaves DEMOS out), without them both, or on with what there is.
    pub fn go_on(&self) -> &'static str {
        match (self.movies.complete(), self.demos.complete()) {
            (false, false) => CONTINUE_BOTH,
            (false, true) => CONTINUE,
            (true, false) if !self.demos.ready() => CONTINUE_DEMOS,
            _ => CONTINUE_ANYWAY,
        }
    }
}

/// How an import on the screen ended.
#[derive(Clone, Debug)]
pub enum End {
    /// the files are in, and what came of the movies (#764) and of the Game Demos launcher (#790)
    Done(Summary, Converted),
    /// refused or stopped: its message, and whether it was refused before anything was written
    Failed { lines: Vec<(Kind, String)>, refused: bool },
}

/// What an import on the screen has said so far (`Running::status`).
#[derive(Clone, Debug, Default)]
pub struct Status {
    /// the disc's lines, once checked (bf_viewer::import `Report::lines`)
    pub report: Vec<(Kind, String)>,
    /// what will be copied (`Plan::line`)
    pub plan: Option<String>,
    /// how far the copy is
    pub progress: Option<Progress>,
    /// the files are in: what the copy did (the movies' conversion follows, #764)
    pub copied: Option<Summary>,
    /// the ffmpeg the movies are converted with (a line)
    pub ffmpeg: Option<String>,
    /// what will be converted (bf_viewer::movies `Plan::line`)
    pub movies: Option<String>,
    /// how far the conversion is
    pub movie: Option<movies::Progress>,
    /// the movies are done: what came of them (the Game Demos launcher's conversion follows, #790)
    pub converted: Option<movies::Outcome>,
    /// the ffmpeg the launcher is converted with (a line)
    pub demos_ffmpeg: Option<String>,
    /// what of the launcher will be made (bf_viewer::demos `Plan::line`)
    pub demos: Option<String>,
    /// how far the launcher's conversion is
    pub demo: Option<demos::Progress>,
    /// how it ended
    pub end: Option<End>,
}

impl Status {
    /// Whether the files are in and the movies are being converted (#764).
    pub fn converting(&self) -> bool {
        self.copied.is_some() && self.converted.is_none() && self.end.is_none()
    }

    /// Whether the movies are done and the Game Demos launcher is being converted (#790).
    pub fn converting_demos(&self) -> bool {
        self.converted.is_some() && self.end.is_none()
    }

    /// The bar's share and the line under it: the launcher's conversion's, else the movies', else the
    /// copy's (None before any says how far it is).
    pub fn bar(&self) -> Option<(f32, String)> {
        if let Some(d) = self.demo.as_ref().filter(|_| self.converted.is_some()) {
            return Some((d.share(), d.line()));
        }
        match (&self.movie, &self.progress) {
            (Some(m), _) if self.copied.is_some() => Some((m.share(), m.line())),
            (_, Some(p)) => Some((p.share(), p.line())),
            _ => None,
        }
    }
}

/// An import running on a thread of its own, for the game files' screen. Dropped (the screen taken
/// down, or the app's world dropped as the window closes) it is stopped and waited for, so a copy
/// that stops leaves no `.part` file (bf_viewer::import `copy_one`) and its manifest says what is in.
pub struct Running {
    /// the image (or folder) dropped
    pub source: PathBuf,
    /// the folder it fills (`target`), when there is one
    pub target: Option<PathBuf>,
    /// what the thread has said
    shared: Arc<Mutex<Status>>,
    /// set to stop it (Esc, or the window's close)
    stop: Arc<AtomicBool>,
    /// the thread, till it is waited for
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Running {
    /// Starts the import of `source` (`fresh`: every file copied again, bf_viewer::import `plan`) into
    /// `target` on a thread; what it says goes to the console too.
    pub fn start(source: PathBuf, fresh: bool) -> Running {
        let shared = Arc::new(Mutex::new(Status::default()));
        let stop = Arc::new(AtomicBool::new(false));
        let target = target();
        let mut running = Running { source: source.clone(), target: target.as_ref().ok().cloned(), shared: shared.clone(), stop: stop.clone(), thread: None };
        running.thread = Some(std::thread::spawn(move || {
            // (a panic on the way still ends the import, so the screen's Esc and its wait for the end
            // don't hang: #764's review, a name the movies' plan sliced wrong)
            let ended = shared.clone();
            let end = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match target {
                Err(lines) => {
                    game_dir::print(&lines);
                    End::Failed { lines, refused: true }
                }
                Ok(target) => {
                    said_start(&source, &target);
                    let mut said = Said::default();
                    let told = shared.clone();
                    let result = import::import(&source, &target, fresh, &mut |step| {
                        said.step(&step);
                        if let Ok(mut s) = told.lock() {
                            match step {
                                Step::Checked(r) => s.report = r.lines(),
                                Step::Planned(p) => s.plan = Some(p.line()),
                                Step::Copying(p) => s.progress = Some(p.clone()),
                            }
                        }
                    }, &stop);
                    match result {
                        Ok(summary) => {
                            println!("{}", summary.line());
                            if let Ok(mut s) = shared.lock() {
                                s.copied = Some(summary.clone());
                            }
                            // (the movies, #764, then the Game Demos launcher, #790: the same thread, the same
                            // stop, one ffmpeg)
                            let mut ffmpeg = movies::Once::default();
                            let told = shared.clone();
                            let outcome = movies::run_with(&source, &target, &mut |step| {
                                said.movie(&step);
                                if let Ok(mut s) = told.lock() {
                                    match step {
                                        movies::Step::Found(f) => s.ffmpeg = Some(format!("Converting the movies with ffmpeg {} ({}).", f.version, f.found.says())),
                                        movies::Step::Planned(p) => s.movies = Some(p.line()),
                                        movies::Step::Movie(p) => s.movie = Some(p.clone()),
                                        movies::Step::Ended { .. } => {}
                                    }
                                }
                            }, &stop, |stop| ffmpeg.find(stop));
                            let Some(movies) = outcome else {
                                let lines = movies::Failure::Stopped.lines();
                                game_dir::print(&lines);
                                return End::Failed { lines, refused: false };
                            };
                            if let Ok(mut s) = shared.lock() {
                                s.converted = Some(movies.clone());
                            }
                            let told = shared.clone();
                            let outcome = demos::run_with(&source, &target, &mut |step| {
                                said.demo(&step);
                                if let Ok(mut s) = told.lock() {
                                    match step {
                                        demos::Step::Found(f) => s.demos_ffmpeg = Some(format!("Converting the Game Demos launcher with ffmpeg {} ({}).", f.version,
                                                                                               f.found.says())),
                                        demos::Step::Planned(p, ffmpeg) => s.demos = Some(p.line(ffmpeg)),
                                        demos::Step::Part(p) => s.demo = Some(p.clone()),
                                        demos::Step::Ended { .. } => {}
                                    }
                                }
                            }, &stop, |stop| ffmpeg.find(stop));
                            match outcome {
                                Some(demos) => {
                                    let converted = Converted { movies, demos };
                                    said_converted(&converted);
                                    End::Done(summary, converted)
                                }
                                None => {
                                    let lines = demos::Failure::Stopped.lines();
                                    game_dir::print(&lines);
                                    End::Failed { lines, refused: false }
                                }
                            }
                        }
                        Err(failure) => {
                            game_dir::print(&failure.lines());
                            End::Failed { lines: failure.lines(), refused: failure.refused() }
                        }
                    }
                }
            })).unwrap_or_else(|_| {
                let lines = PANICKED.iter().map(|(k, t)| (*k, t.to_string())).collect::<Vec<_>>();
                game_dir::print(&lines);
                End::Failed { lines, refused: false }
            });
            // (a lock a panic left poisoned still takes the end)
            ended.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).end = Some(end);
        }));
        running
    }

    /// What it has said so far (also from a lock a panic on the thread poisoned).
    pub fn status(&self) -> Status {
        self.shared.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).clone()
    }

    /// Stops it at its next 4 MiB (the file being copied isn't kept: the next import goes on from it).
    pub fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

impl Drop for Running {
    /// Stops the import and waits for its thread (a check or a 4 MiB step at most).
    fn drop(&mut self) {
        self.stop();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// The drop line under a refused or stopped import's words (Reloaded's own).
pub const AGAIN: &str = "Drop your Brute Force disc image (.iso) on this window to try again.";
/// The words of an import whose thread panicked (#764's review: the screen gets an end all the same;
/// Reloaded's own words, the panic's own on the console above them).
const PANICKED: [(Kind, &str); 2] = [
    (Kind::Title, "The import stopped on an error"),
    (Kind::Text, "Reloaded met something it didn't expect, said on the console. The files copied so far stay: drop the image again to go on."),
];
/// The line under an import while it copies (Reloaded's own).
pub const STOPS: &str = "Esc, or closing this window, stops the import; import the image again to go on from where it stopped.";
/// The line under the movies' conversion (#764, Reloaded's own), and the Game Demos launcher's (#790).
pub const STOPS_MOVIES: &str = "Esc, or closing this window, stops the conversion; import the image again to convert the rest.";
/// The call under the movies' words when they weren't all converted, on a player's run, which waits for
/// Enter (#764: "Continue without movies", the leads' §4; Reloaded's own words).
pub const CONTINUE: &str = "Press Enter to continue without the movies.";
/// `CONTINUE` when the Game Demos launcher isn't in either (#790; `Converted::go_on`).
pub const CONTINUE_BOTH: &str = "Press Enter to continue without them.";
/// `CONTINUE` when the movies are in and the Game Demos launcher isn't (#790): the title leaves DEMOS out.
pub const CONTINUE_DEMOS: &str = "Press Enter to continue without the Game Demos launcher.";
/// `CONTINUE` when the movies and the launcher are in but a part of the launcher didn't convert (#790).
pub const CONTINUE_ANYWAY: &str = "Press Enter to continue.";

/// The game files' screen's lines for an import, by what it has said (`status`): the title, the image,
/// the disc's lines, the folder and the plan while it checks and copies (the screen draws the bar and
/// the progress under them), the copy's summary and the movies' plan while they're converted (#764),
/// then the movies' summary and the Game Demos launcher's plan while it is converted (#790), the
/// summaries once it is done, the refusal's words and the drop line again when it didn't happen.
/// `waits`: the screen waits for Enter when the movies or the launcher weren't all converted (a
/// player's run), and says so (`Converted::go_on`). Then the disc's lines, read during the copy, give
/// way to the conversions' words, which wouldn't fit under them (the message without ffmpeg: #764's
/// screen check).
pub fn lines(r: &Running, status: &Status, waits: bool) -> Vec<(Kind, String)> {
    let mut out = Vec::new();
    if let Some(End::Failed { lines, .. }) = &status.end {
        out.extend(lines.iter().cloned());
        out.push((Kind::Drop, AGAIN.into()));
        return out;
    }
    let done = matches!(status.end, Some(End::Done(..)));
    let short = matches!(&status.end, Some(End::Done(_, converted)) if !converted.complete());
    out.push((Kind::Title, if done {
        "The game's files are in"
    } else if status.converting_demos() {
        "Converting the Game Demos launcher"
    } else if status.converting() {
        "Converting the movies"
    } else {
        "Importing the game's files"
    }.into()));
    out.push((Kind::Path, game_dir::shown(&r.source)));
    if status.report.is_empty() {
        out.push((Kind::Note, "Checking the image...".into()));
    } else if !short {
        out.extend(status.report.iter().cloned());
    }
    if let Some(target) = &r.target {
        out.push((Kind::Text, "Into this folder:".into()));
        out.push((Kind::Path, game_dir::shown(target)));
    }
    match (&status.end, &status.copied) {
        (Some(End::Done(summary, converted)), _) => {
            out.push((Kind::Text, summary.line()));
            out.extend(converted.lines(true));
            if waits && !converted.complete() {
                out.push((Kind::Drop, converted.go_on().into()));
            } else {
                out.push((Kind::Text, "Starting the game...".into()));
            }
        }
        (_, Some(copied)) => {
            out.push((Kind::Text, copied.line()));
            match &status.converted {
                None => {
                    for line in [&status.ffmpeg, &status.movies].into_iter().flatten() {
                        out.push((Kind::Note, line.clone()));
                    }
                }
                // (#790: the launcher's turn. Over its plan, the movies' line when they converted some,
                // which names the ffmpeg both turns share (`movies::Once`), else the launcher's ffmpeg
                // line; the movies' other words at the end. So the screen holds about the movies' turn's
                // lines, and the bar and the Esc line stay on it: with the PAL image's lines, the movies'
                // line and the ffmpeg line both put the Esc line below the window's edge.)
                Some(movies) => {
                    let converted = match movies {
                        movies::Outcome::Converted(s) if s.converted > 0 => s.lines().into_iter().next(),
                        _ => None,
                    };
                    let ffmpeg = status.demos_ffmpeg.clone().filter(|_| converted.is_none()).map(|l| (Kind::Note, l));
                    out.extend(converted);
                    out.extend(ffmpeg);
                    out.extend(status.demos.clone().map(|l| (Kind::Note, l)));
                }
            }
        }
        _ => {
            if let Some(plan) = &status.plan {
                out.push((Kind::Note, plan.clone()));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The image on the command line: the first argument, unless it is a flag.
    #[test]
    fn the_named_image() {
        let os = |v: &[&str]| v.iter().map(OsString::from).collect::<Vec<_>>().into_iter();
        assert_eq!(named_in(os(&["D:\\ISO\\Brute Force.iso"])), Some(PathBuf::from("D:\\ISO\\Brute Force.iso")));
        assert_eq!(named_in(os(&["--test"])), None);
        assert_eq!(named_in(os(&["--import", "x.iso"])), None);
        assert_eq!(named_in(os(&[])), None);
    }

    /// Where an import writes: BF_GAME_DIR's folder over the exe's `game`; never beside a cargo build's
    /// exe (its `.fingerprint` and `deps`), nor one under a cargo target folder (its `CACHEDIR.TAG`) or a
    /// `.cargo` folder (main's baseline copies), which says to name a folder.
    #[test]
    fn where_it_writes() {
        let dir = std::env::temp_dir().join(format!("bf_play_import_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let build = dir.join("target/debug");
        std::fs::create_dir_all(build.join(".fingerprint")).unwrap();
        std::fs::create_dir_all(build.join("deps")).unwrap();
        let l = Lookup { exe_dir: Some(build.clone()), ..Default::default() };
        let refused = target_of(&l).unwrap_err();
        assert!(refused.iter().any(|(k, t)| *k == Kind::Text && t.contains(GAME_HOOK)), "{refused:?}");
        let named = Lookup { game: Some(dir.join("scratch/game")), ..l.clone() };
        assert_eq!(target_of(&named).unwrap(), dir.join("scratch/game"));
        let player = Lookup { exe_dir: Some(dir.join("BruteForceReloaded")), ..Default::default() };
        assert_eq!(target_of(&player).unwrap(), dir.join("BruteForceReloaded").join(GAME));
        for kept in [".cargo/target/bf_main", "slot/release/examples"] {
            std::fs::create_dir_all(dir.join(kept)).unwrap();
        }
        std::fs::write(dir.join("slot/CACHEDIR.TAG"), "Signature: 8a477f597d28d172789f06886806bc55").unwrap();
        for kept in [".cargo/target/bf_main", "slot/release/examples"] {
            assert!(target_of(&Lookup { exe_dir: Some(dir.join(kept)), ..Default::default() }).is_err(), "{kept}");
        }
        assert!(target_of(&Lookup::default()).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The screen's lines: while it checks, while it copies (the plan), while the movies are converted
    /// (#764: the copy's summary, the ffmpeg, the movies' plan; the bar the conversion's), while the Game
    /// Demos launcher is (#790: the movies' summary, its plan, its bar), once done (the summaries; without
    /// ffmpeg one message for both, and on a player's run the call to continue), and a refusal's words
    /// with the drop line under them.
    #[test]
    fn the_screens_lines() {
        let r = Running { source: "D:/ISO/Brute Force.iso".into(), target: Some("C:/R/game".into()), shared: Default::default(), stop: Default::default(), thread: None };
        let checking = lines(&r, &Status::default(), true);
        assert_eq!(checking[0], (Kind::Title, "Importing the game's files".to_string()));
        assert!(checking.iter().any(|(_, t)| t == "Checking the image..."));
        assert!(checking.iter().any(|(k, t)| *k == Kind::Path && t.ends_with("game")));
        let copying = Status { report: vec![(Kind::Text, "The disc: Brute Force".into())], plan: Some("173 files to copy".into()), ..Default::default() };
        let l = lines(&r, &copying, true);
        assert!(l.iter().any(|(_, t)| t == "The disc: Brute Force") && l.iter().any(|(_, t)| t == "173 files to copy"));
        let copy = Progress { file: "data/common.tgz".into(), index: 172, files: 173, done: 1_169_186_390, total: 1_169_186_390 };
        assert_eq!(Status { progress: Some(copy.clone()), ..copying.clone() }.bar().map(|b| b.0), Some(1.0));
        let summary = Summary { target: "C:/R/game".into(), copied: 173, kept: 0, removed: 0, bytes: 1_169_186_390, seconds: 10.0 };
        let movie = movies::Progress { name: "mb01".into(), index: 18, movies: 40, frame: 1234, frames: 3982, done: 20_000, total: 60_000 };
        let converting = Status { progress: Some(copy), copied: Some(summary.clone()), movies: Some("40 movies to convert".into()), movie: Some(movie.clone()),
                                  ..copying.clone() };
        let l = lines(&r, &converting, true);
        assert_eq!(l[0].1, "Converting the movies");
        assert!(l.iter().any(|(_, t)| t.starts_with("Copied 173 files")) && l.iter().any(|(_, t)| t == "40 movies to convert"));
        assert_eq!(converting.bar(), Some((movie.share(), movie.line())), "the bar is the conversion's");
        let all = movies::Summary { converted: 40, ffmpeg: "7.1".into(), ..Default::default() };
        let launcher = demos::Summary { made: 22, files: 19_743, bytes: 488_000_000, seconds: 91.0, ffmpeg: Some("7.1".into()), ready: true, ..Default::default() };
        let demo = demos::Progress { name: "videos/amped2".into(), index: 16, parts: 22, frame: 100, frames: 3987, done: 0, total: 19_000 };
        let on_demos = Status { converted: Some(movies::Outcome::Converted(all.clone())), demos: Some("The Game Demos launcher: 22 parts to make".into()),
                                demo: Some(demo.clone()), ..converting.clone() };
        let l = lines(&r, &on_demos, true);
        assert_eq!(l[0].1, "Converting the Game Demos launcher");
        assert!(l.iter().any(|(_, t)| t.starts_with("Converted 40 movies")) && l.iter().any(|(_, t)| t == "The Game Demos launcher: 22 parts to make"));
        assert!(!l.iter().any(|(_, t)| t == "40 movies to convert"), "the movies' plan gives way to the launcher's");
        // (the movies' line when they converted some, naming the ffmpeg they share; else the launcher's
        // ffmpeg line: one of the two, so the screen holds about the movies' turn's lines)
        let found = "Converting the Game Demos launcher with ffmpeg 7.1 (BF_FFMPEG).".to_string();
        let named = lines(&r, &Status { demos_ffmpeg: Some(found.clone()), ..on_demos.clone() }, true);
        assert!(!named.iter().any(|(_, t)| *t == found) && named.len() == l.len(), "{named:?}");
        let there = Status { converted: Some(movies::Outcome::Converted(movies::Summary { kept: 40, ..Default::default() })), demos_ffmpeg: Some(found.clone()),
                             ..on_demos.clone() };
        let l2 = lines(&r, &there, true);
        assert!(!l2.iter().any(|(_, t)| t.starts_with("All 40 movies")) && l2.iter().any(|(_, t)| *t == found) && l2.len() == l.len(), "{l2:?}");
        assert_eq!(on_demos.bar(), Some((demo.share(), demo.line())), "the bar is the launcher's");
        assert!(on_demos.converting_demos() && !on_demos.converting());
        let both = Converted { movies: movies::Outcome::Converted(all.clone()), demos: demos::Outcome::Converted(launcher.clone()) };
        let done = lines(&r, &Status { end: Some(End::Done(summary.clone(), both)), ..on_demos.clone() }, true);
        assert_eq!(done[0].1, "The game's files are in");
        assert!(done.iter().any(|(_, t)| t.starts_with("Copied 173 files (1.17 GB)")));
        assert!(done.iter().any(|(_, t)| t.starts_with("Converted 40 movies")) && done.last().unwrap().1 == "Starting the game...");
        assert!(done.iter().any(|(_, t)| t.starts_with("Converted the Game Demos launcher (0.49 GB")));
        assert!(done.iter().any(|(_, t)| t == "The disc: Brute Force"), "all in: the disc's lines stay");
        let no = || movies::NoFfmpeg::NotFound(None);
        let neither = Converted { movies: movies::Outcome::NoFfmpeg(no(), movies::Missing { missing: 40, movies: 40, launcher: false }),
                                  demos: demos::Outcome::NoFfmpeg(no(), demos::Summary { made: 12, waiting: 6, ..Default::default() }) };
        let none = Status { end: Some(End::Done(summary, neither)), ..converting };
        let player = lines(&r, &none, true);
        assert!(player.iter().any(|(k, t)| *k == Kind::Path && t.starts_with("winget install")));
        assert_eq!(player.iter().filter(|(k, t)| *k == Kind::Path && t.starts_with("winget install")).count(), 1, "one message for both");
        assert!(player.iter().any(|(_, t)| t.starts_with("The movies and the Game Demos launcher weren't converted: ")), "{player:?}");
        assert_eq!(player.last().unwrap(), &(Kind::Drop, CONTINUE_BOTH.to_string()));
        assert!(!player.iter().any(|(_, t)| t == "The disc: Brute Force"), "the movies' words take the disc's lines' room");
        assert!(player.iter().any(|(_, t)| t.starts_with("Copied 173 files")) && player.iter().any(|(_, t)| t.ends_with("game")));
        assert_eq!(lines(&r, &none, false).last().unwrap().1, "Starting the game...", "a test run goes on");
        // (the calls to go on, by what is missing)
        let movies_only = Converted { movies: movies::Outcome::NoFfmpeg(no(), movies::Missing { missing: 1, movies: 40, launcher: false }),
                                      demos: demos::Outcome::Converted(launcher.clone()) };
        assert_eq!(movies_only.go_on(), CONTINUE);
        let demos_only = Converted { movies: movies::Outcome::Converted(all.clone()), demos: demos::Outcome::NoFfmpeg(no(), demos::Summary::default()) };
        assert_eq!(demos_only.go_on(), CONTINUE_DEMOS);
        assert!(demos_only.lines(true)[1].1.starts_with("The Game Demos launcher wasn't converted: "), "{:?}", demos_only.lines(true));
        // (the movies all there already: on the screen the launcher's message alone, on the console both)
        let there = Converted { movies: movies::Outcome::Converted(movies::Summary { kept: 40, ..Default::default() }),
                                demos: demos::Outcome::NoFfmpeg(no(), demos::Summary::default()) };
        assert!(there.lines(true)[0].1.starts_with("The Game Demos launcher wasn't converted: "), "{:?}", there.lines(true));
        assert_eq!(there.lines(false)[0].1, "All 40 movies were there already: nothing was converted.");
        assert_eq!(there.lines(false).len(), there.lines(true).len() + 1);
        let a_video = demos::Summary { failed: vec![("videos/pso".into(), "Invalid data".into())], ..launcher };
        assert_eq!(Converted { movies: movies::Outcome::Converted(all), demos: demos::Outcome::Converted(a_video) }.go_on(), CONTINUE_ANYWAY);
        let failed = lines(&r, &Status { end: Some(End::Failed { lines: vec![(Kind::Title, "That isn't Brute Force".into())], refused: true }), ..Default::default() }, true);
        assert_eq!(failed, [(Kind::Title, "That isn't Brute Force".to_string()), (Kind::Drop, AGAIN.to_string())]);
    }
}
