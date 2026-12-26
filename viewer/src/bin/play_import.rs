//! The import of the disc's files, in bf_play (#763, viewer/docs/import.md): its ways in, where it
//! writes, and the thread the first-run setup runs it on (#801, play_setup.rs). The import itself is the
//! lib's (bf_viewer::import: what it takes, the check of the image, the copy, the manifest, the words of a
//! refusal).
//!
//! **The ways in:**
//!  * `bf_play --import <image>` (`console`): on the console, before anything else but the saves' install
//!    file (no window, no settings file, no game file read): it says what the image is and how the copy
//!    goes, and exits with 0 once the files are in, 1 when the image is refused or the copy stops, 2 with
//!    no image named. For the README and the tests.
//!  * `bf_play <image>` (`named`): an image named first on the command line, as Explorer starts an exe
//!    that an image is dropped on. A run of the front end opens the first-run setup with it (play_menu.rs
//!    `start_boot`, play_setup.rs: the image checked at once, the pages as without it); a run that starts a
//!    map imports it on the console first (`first_on_console`). An image that doesn't import, while the
//!    game's files are there already, is said on the console and the run goes on with those files (#763's
//!    review: the player isn't held on a refusal).
//!  * an image dropped on the window while the setup is up (play_setup.rs: Bevy's
//!    `FileDragAndDrop::DroppedFile`), or picked with its Browse buttons.
//!  * any of these with a folder the disc was copied into, as with an image.
//!
//! **Where**: the setup's copy writes the folder its third page settled (`Running::start`; play_setup.rs
//! checks it first). `--import` writes `target`: BF_GAME_DIR's folder (game_dir.rs `GAME_HOOK`), else the
//! folder a setup chose (game_dir.rs `chosen`: play.rs reads the saves' install file before the console's
//! import, #801's review, so a player whose files are on another drive fills that folder, as #764's
//! "run --import again" means), else `game` beside the exe. Never beside an exe in a cargo build's folder
//! (`target\debug`, with its `.fingerprint` and `deps`), nor one under a cargo target folder or the
//! `.cargo` folder (the build slots, main's baseline copies in `.cargo\target\bf_main`), nor a chosen
//! folder there: every later run of that exe would read it (#762's and #763's reviews; `cargo_build`,
//! which the setup's folder check uses too: `with_builds`). BF_GAME_DIR names another.
//!
//! **On the screen** (`Running`): the import runs on a thread of its own (it reads 1.2 GB) and the setup's
//! copy page shows what it says each frame (`Status`): the step, a bar, the file being copied, the time
//! left. When the files are in, the boot runs again in the same run, no restart (play_menu.rs
//! `finish_boot`; the DNA unlocks, the only thing read as the app was built, read again: play_unlocks.rs
//! `reload`). The window closed while it copies stops it, and waits for it (`Running`'s drop), so the next
//! import goes on from the files it finished. The console hears it all, as a `--import` run does.
//!
//! **The movies** (#764, bf_viewer::movies): once the files are in, the import converts the disc's
//! movies with the player's ffmpeg into `converted\movies\` in the same folder, on the same thread (a bar
//! by the frames, the movie being converted). A stop kills ffmpeg the same way, and the next import
//! converts what is left. Without ffmpeg (or with a movie that didn't convert) the import still ends with
//! the files in, and the setup's last page says what is missing and how to get it later. `--import` exits
//! with 0 either way, the movies' words said.
//!
//! **The Game Demos launcher** (#790, bf_viewer::demos): after the movies, the import makes the title's
//! DEMOS launcher from the disc's `cdxmedia` files and videos into `converted\demos\`, on the same thread
//! with the same stop and the same ffmpeg (asked once for both: movies.rs `Once`); its bar is by the
//! videos' frames. Without ffmpeg it makes what needs none, and one message says that the movies and the
//! launcher wait for it (`Converted::lines`); the title leaves DEMOS out until then.
//!
//! **Test hooks** (viewer/docs/import.md): `BF_GAME_DIR=<folder>` (game_dir.rs) the folder to import into
//! and play from; `BF_TEST_DROP=<path>` (`DROP_HOOK`) an image dropped on the window as the setup comes
//! up (play_setup.rs `DROP_FRAME`), as Explorer drops one; the setup's own (play_setup.rs) drive its
//! pages and save them.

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
/// `BF_TEST_DROP=<path>`: that image (or folder) dropped on the window once the first-run setup is up
/// (#801), as Explorer would drop it (play_setup.rs `DROP_FRAME`). A `BF_TEST_` hook, so a test run.
pub const DROP_HOOK: &str = "BF_TEST_DROP";

/// Whether `dir` is a cargo build's output folder (`target\debug`, `target\release`: cargo keeps its
/// `.fingerprint` and `deps` folders there), or a folder under a cargo target folder (cargo marks one with
/// a `CACHEDIR.TAG`) or under a `.cargo` folder: the developers' build slots and main's baseline copies,
/// `.cargo\target\bf_main`, which have neither (#763's review). A player's copy of Reloaded is in none.
fn cargo_build(dir: &Path) -> bool {
    (dir.join(".fingerprint").is_dir() && dir.join("deps").is_dir())
        || dir.ancestors().any(|a| a.join("CACHEDIR.TAG").is_file() || a.file_name().is_some_and(|n| n.eq_ignore_ascii_case(".cargo")))
}

/// Whether the folder `dir` is in a cargo build's folder or kept with the builds (`cargo_build` of it or
/// of a folder it is in): the first-run setup refuses to put the game's files there (#801, play_setup.rs),
/// as `target` refuses `game` beside such an exe, since every later run of a build would read them.
pub fn with_builds(dir: &Path) -> bool {
    dir.ancestors().filter(|a| !a.as_os_str().is_empty()).any(cargo_build)
}

/// Where the import writes: BF_GAME_DIR's folder, else the folder a setup chose (game_dir.rs `chosen`, from
/// the saves' install file), else `game` beside the exe, but neither with the builds (the module notes).
/// Else why not, as a message's lines.
pub fn target() -> Result<PathBuf, Vec<(Kind, String)>> {
    target_of(&Lookup::current())
}

/// `target` for the lookup `l` (a test's).
fn target_of(l: &Lookup) -> Result<PathBuf, Vec<(Kind, String)>> {
    if let Some(game) = &l.game {
        return Ok(game.clone());
    }
    if let Some(chosen) = &l.chosen {
        if with_builds(chosen) {
            return Err(vec![(Kind::Title, "That folder is kept with Reloaded's builds".into()),
                            (Kind::Text, format!("The folder the setup chose for the game's files is in a folder cargo builds Reloaded into, \
                                                  and every later build would read the game's files from it. Set {GAME_HOOK} to the folder to \
                                                  import into:")),
                            (Kind::Path, game_dir::shown(chosen))]);
        }
        return Ok(chosen.clone());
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

/// An image named on the command line in a run that starts a map (no first-run setup): imported on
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

/// The console's first lines of an import: Reloaded's version in the screens' and the log's words
/// (play_release.rs `VERSION`, "v0.1.0 (alpha)"), from where, into where.
fn said_start(source: &Path, target: &Path) {
    println!("Brute Force Reloaded {}: importing the disc's files", super::release::VERSION);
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
    for (kind, text) in converted.lines().into_iter().filter(|(k, _)| k.on_console()) {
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

    /// What the import says of them on the console: one message without ffmpeg when both wait for it
    /// (movies.rs `Missing::launcher`: what it is, how to get it, what the game lacks until then), else the
    /// movies' words, then the launcher's. (The setup's last page says them its own way: play_setup.rs.)
    pub fn lines(&self) -> Vec<(Kind, String)> {
        match (&self.movies, &self.demos) {
            (movies::Outcome::NoFfmpeg(no, missing), demos::Outcome::NoFfmpeg(_, made)) => {
                [no.lines(false, Missing { launcher: true, ..*missing }), made.problems()].concat()
            }
            (m, d) => [m.lines(false), d.lines(false)].concat(),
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

/// What an import on the setup's copy page has said so far (`Running::status`).
#[derive(Clone, Debug, Default)]
pub struct Status {
    /// what will be copied (`Plan::line`)
    pub plan: Option<String>,
    /// the bytes to copy (`Plan::need`), once planned: the setup's bar weighs the copy by them
    pub copy_bytes: Option<u64>,
    /// how far the copy is
    pub progress: Option<Progress>,
    /// an ffmpeg runs for the conversions (movies.rs or demos.rs said they found one): the last page's advice
    /// then doesn't say to install it, whatever the setup's own look found before the copy (#841: one
    /// installed during the copy converted the movies, and the page still said to install it)
    pub ffmpeg: bool,
    /// the files are in: what the copy did (the movies' conversion follows, #764)
    pub copied: Option<Summary>,
    /// what will be converted (bf_viewer::movies `Plan::line`)
    pub movies: Option<String>,
    /// the frames of the movies to convert (`Movie::frames`), once planned
    pub movie_frames: Option<u64>,
    /// how far the conversion is
    pub movie: Option<movies::Progress>,
    /// the movies are done: what came of them (the Game Demos launcher's conversion follows, #790)
    pub converted: Option<movies::Outcome>,
    /// what of the launcher will be made (bf_viewer::demos `Plan::line`)
    pub demos: Option<String>,
    /// the frames of the launcher's videos to make (`Part::frames`), once planned, when an ffmpeg runs
    pub demo_frames: Option<u64>,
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
}

/// An import running on a thread of its own, for the setup's copy page. Dropped (the setup taken down,
/// or the app's world dropped as the window closes) it is stopped and waited for, so a copy that stops
/// leaves no `.part` file (bf_viewer::import `copy_one`) and its manifest says what is in.
pub struct Running {
    /// the image (or folder) imported
    pub source: PathBuf,
    /// the folder it fills (the setup's third page's)
    pub target: PathBuf,
    /// what the thread has said
    shared: Arc<Mutex<Status>>,
    /// set to stop it (Cancel, Esc, or the window's close)
    stop: Arc<AtomicBool>,
    /// the thread, till it is waited for
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Running {
    /// Starts the import of `source` into `target` (`fresh`: every file copied again, bf_viewer::import
    /// `plan`) on a thread, then the movies' conversion and the launcher's; what it says goes to the console
    /// too.
    pub fn start(source: PathBuf, target: PathBuf, fresh: bool) -> Running {
        let shared = Arc::new(Mutex::new(Status::default()));
        let stop = Arc::new(AtomicBool::new(false));
        let mut running = Running { source: source.clone(), target: target.clone(), shared: shared.clone(), stop: stop.clone(), thread: None };
        running.thread = Some(std::thread::spawn(move || {
            // (a panic on the way still ends the import, so the page's Cancel and its wait for the end
            // don't hang: #764's review, a name the movies' plan sliced wrong)
            let ended = shared.clone();
            let end = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                // (BF_TEST_SETUP_FAIL=copy: a panic here, before anything is copied, play_setup.rs `FAIL_HOOK`)
                super::setup::fail_if_asked("copy");
                said_start(&source, &target);
                let mut said = Said::default();
                let told = shared.clone();
                let result = import::import(&source, &target, fresh, &mut |step| {
                    said.step(&step);
                    if let Ok(mut s) = told.lock() {
                        match step {
                            Step::Checked(_) => {}
                            Step::Planned(p) => {
                                s.plan = Some(p.line());
                                s.copy_bytes = Some(p.need);
                            }
                            Step::Copying(p) => s.progress = Some(p.clone()),
                        }
                    }
                }, &stop);
                let summary = match result {
                    Ok(summary) => summary,
                    Err(failure) => {
                        game_dir::print(&failure.lines());
                        return End::Failed { lines: failure.lines(), refused: failure.refused() };
                    }
                };
                println!("{}", summary.line());
                if let Ok(mut s) = shared.lock() {
                    s.copied = Some(summary.clone());
                }
                // (BF_TEST_SETUP_FAIL=convert: a panic here, the files in, the conversions not begun)
                super::setup::fail_if_asked("convert");
                // (the movies, #764, then the Game Demos launcher, #790: the same thread, the same stop, one
                // ffmpeg)
                let mut ffmpeg = movies::Once::default();
                let told = shared.clone();
                let outcome = movies::run_with(&source, &target, &mut |step| {
                    said.movie(&step);
                    if let Ok(mut s) = told.lock() {
                        match step {
                            movies::Step::Found(_) => s.ffmpeg = true,
                            movies::Step::Ended { .. } => {}
                            movies::Step::Planned(p) => {
                                s.movies = Some(p.line());
                                s.movie_frames = Some(p.convert.iter().fold(0u64, |sum, m| sum.saturating_add(m.frames)));
                            }
                            movies::Step::Movie(p) => s.movie = Some(p.clone()),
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
                            demos::Step::Found(_) => s.ffmpeg = true,
                            demos::Step::Ended { .. } => {}
                            demos::Step::Planned(p, ffmpeg) => {
                                s.demos = Some(p.line(ffmpeg));
                                s.demo_frames = Some(if ffmpeg { p.make.iter().fold(0u64, |sum, part| sum.saturating_add(part.frames())) } else { 0 });
                            }
                            demos::Step::Part(p) => s.demo = Some(p.clone()),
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
            })).unwrap_or_else(|_| {
                let lines = panicked(super::release::said_where());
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

    /// Stops it at its next 4 MiB (the file being copied isn't kept: the next import goes on from it), or
    /// within a tenth of a second of ffmpeg's (its folder taken away).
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

/// The words of an import whose thread panicked (#764's review: the page gets an end all the same;
/// Reloaded's own words), with where the panic's own are (`said`, play_release.rs `said_where`: "on the
/// console" in a debug build, "in logs\latest.log beside bf_play.exe" in a release build, which has no
/// console: #833; left out when a release build has no log).
fn panicked(said: Option<String>) -> Vec<(Kind, String)> {
    let said = said.map_or_else(String::new, |w| format!(", said {w}"));
    vec![(Kind::Title, "The import stopped on an error".into()),
         (Kind::Text, format!("Reloaded met something it didn't expect{said}. The files copied so far stay: copy again to go on."))]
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

    /// Where an import writes: BF_GAME_DIR's folder over the one a setup chose, and that over the exe's
    /// `game` (#801's review: `--import` fills the chosen folder); never beside a cargo build's exe (its
    /// `.fingerprint` and `deps`), nor one under a cargo target folder (its `CACHEDIR.TAG`) or a `.cargo`
    /// folder (main's baseline copies), nor a chosen folder there, which says to name a folder.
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
        let chosen = Lookup { chosen: Some(PathBuf::from(r"E:\Games\Brute Force")), ..player.clone() };
        assert_eq!(target_of(&chosen).unwrap(), PathBuf::from(r"E:\Games\Brute Force"));
        assert_eq!(target_of(&Lookup { game: Some(dir.join("scratch/game")), ..chosen.clone() }).unwrap(), dir.join("scratch/game"));
        assert!(target_of(&Lookup { chosen: Some(build.join("game")), ..player.clone() }).is_err(), "a chosen folder with the builds");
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

    /// The setup's folder check (#801): a folder in a cargo build's folder, or under a cargo target folder
    /// or a `.cargo` folder, is kept with the builds; a player's folder isn't.
    #[test]
    fn kept_with_the_builds() {
        let dir = std::env::temp_dir().join(format!("bf_play_import_builds_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let build = dir.join("target/debug");
        std::fs::create_dir_all(build.join(".fingerprint")).unwrap();
        std::fs::create_dir_all(build.join("deps")).unwrap();
        std::fs::create_dir_all(dir.join(".cargo/target/bf_main")).unwrap();
        assert!(with_builds(&build.join("game")), "game beside a build's exe");
        assert!(with_builds(&build.join("game/data")), "and in it");
        assert!(with_builds(&dir.join(".cargo/target/bf_main/game")), "beside main's baseline copies");
        assert!(!with_builds(&dir.join("Games/Brute Force")), "a player's folder");
        assert!(!with_builds(&dir.join("target")), "a folder named target alone");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The conversions' words on the console: one message for both without ffmpeg (winget's line once),
    /// else the movies' and the launcher's in turn.
    #[test]
    fn the_conversions_words() {
        let no = || movies::NoFfmpeg::NotFound(None);
        let neither = Converted { movies: movies::Outcome::NoFfmpeg(no(), movies::Missing { missing: 40, movies: 40, launcher: false }),
                                  demos: demos::Outcome::NoFfmpeg(no(), demos::Summary { made: 12, waiting: 6, ..Default::default() }) };
        let l = neither.lines();
        assert_eq!(l.iter().filter(|(k, t)| *k == Kind::Path && t.starts_with("winget install")).count(), 1, "one message for both: {l:?}");
        assert!(l.iter().any(|(_, t)| t.starts_with("The movies and the Game Demos launcher weren't converted: ")), "{l:?}");
        assert!(!neither.complete());
        let all = movies::Summary { converted: 40, ffmpeg: "7.1".into(), ..Default::default() };
        let launcher = demos::Summary { made: 22, files: 19_743, bytes: 488_000_000, seconds: 91.0, ffmpeg: Some("7.1".into()), ready: true, ..Default::default() };
        let both = Converted { movies: movies::Outcome::Converted(all), demos: demos::Outcome::Converted(launcher) };
        let l = both.lines();
        assert!(both.complete());
        assert!(l[0].1.starts_with("Converted 40 movies") && l[1].1.starts_with("Converted the Game Demos launcher (0.49 GB"), "{l:?}");
    }

    /// The words of an import whose thread panicked say where the panic's own are (#833): the console, as
    /// before, in a debug build; a release build's log by its name; nothing more without a log.
    #[test]
    fn a_panic_says_where_it_is_said() {
        let text = |said: Option<&str>| panicked(said.map(str::to_string)).into_iter().find(|(k, _)| *k == Kind::Text).map(|(_, t)| t).unwrap();
        assert_eq!(panicked(None)[0], (Kind::Title, "The import stopped on an error".to_string()));
        assert_eq!(text(Some("on the console")), "Reloaded met something it didn't expect, said on the console. The files copied so far stay: copy again to go on.");
        assert_eq!(text(Some(r"in logs\latest.log beside bf_play.exe")),
                   r"Reloaded met something it didn't expect, said in logs\latest.log beside bf_play.exe. The files copied so far stay: copy again to go on.");
        assert_eq!(text(None), "Reloaded met something it didn't expect. The files copied so far stay: copy again to go on.");
    }

    /// The copy page's steps: the copy, then the movies, then the launcher, by what the thread has said.
    #[test]
    fn the_steps() {
        let summary = Summary { target: "C:/R/game".into(), copied: 173, kept: 0, removed: 0, bytes: 1_169_186_390, seconds: 10.0 };
        let copying = Status { plan: Some("173 files to copy".into()), copy_bytes: Some(1_169_186_390), ..Default::default() };
        assert!(!copying.converting() && !copying.converting_demos());
        let movies = Status { copied: Some(summary), ..copying };
        assert!(movies.converting() && !movies.converting_demos());
        let demos = Status { converted: Some(movies::Outcome::Converted(movies::Summary::default())), ..movies };
        assert!(!demos.converting() && demos.converting_demos());
        let ended = Status { end: Some(End::Failed { lines: vec![], refused: false }), ..demos };
        assert!(!ended.converting() && !ended.converting_demos());
    }
}
