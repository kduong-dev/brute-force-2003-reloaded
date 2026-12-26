//! What a release build of Reloaded adds (#765, viewer/docs/release.md): the version's words the
//! screens show, and the log file that takes the console's place.
//!
//! **The version** (`VERSION`): "v0.1.0 (alpha)", the crate's version (`CARGO_PKG_VERSION`, from
//! viewer/Cargo.toml) and the release's stage: the product owner called the 0.x releases alpha
//! (2026-12-13, #44). The first-run setup's pages show it in their bottom-right corner
//! (play_setup_look.rs `draw`, #801), the title screen in the same corner (play_menu.rs
//! `VERSION_CORNER`, the title's build), and so do the log's first line (`header`) and `--import`'s
//! first line on the console (play_import.rs `said_start`). The import's manifest has the crate's
//! version alone (bf_viewer::import `VERSION`).
//!
//! **No console window**: a release build (no debug assertions: `cargo build --release`,
//! tools/package.ps1) is a Windows program (play.rs's `windows_subsystem`), so a player who starts it
//! gets the game's window alone. What Reloaded says on its standard output and error (its own lines,
//! Bevy's log, a panic's message) then goes to a file, `start_log` pointing both at it first thing in
//! `main`:
//!  * `logs\latest.log` beside the exe (`LOGS`, `LATEST`), the run before's kept as
//!    `logs\previous.log` (`PREVIOUS`): a crash's log survives one start after it. A log is never
//!    written over: when the last one can't be moved aside, this run's is `logs\latest-<pid>.log`
//!    (`own_log`, with a suffix for a reused id). Open logs deny delete sharing on Windows.
//!    Beside the exe because the player's copy of the game is there too (`game\`,
//!    game_dir.rs), the folder Reloaded writes to by design (the import refuses one it can't write),
//!    and a bug report names one folder;
//!  * if that folder can't be written (an exe left under Program Files), in
//!    `%LOCALAPPDATA%\BruteForceReloaded\logs\`, Reloaded's folder for what the machine keeps (the
//!    thumbnails' cache, play_thumbs.rs), but never in a run that leaves the player's folders alone
//!    (play_settings.rs `private_run`: a test run, BF_SETTINGS set). A run with no log file keeps the
//!    handles its parent gave it: its lines go where they did (nowhere, for a run Explorer started);
//!  * once the file is open, whatever handles the parent passed are replaced, a pipe or a file
//!    included: a game whose parent stops reading a pipe would block on it, and one whose pipe closes
//!    would panic in `println!`;
//!  * a page that says Reloaded met an error names the file the error's own words are in (`said_where`,
//!    #833: "said in logs\latest.log beside bf_play.exe", where a debug build says "on the console"): the
//!    first-run setup's (play_setup.rs `Job`, its last page) and the import's (play_import.rs `panicked`).
//!
//! Bevy's log writes its colours as ANSI codes unless `NO_COLOR` is set, so `start_log` sets it when
//! the lines go to the file. **`--import`** (play_import.rs `console`) is the exception: its lines are
//! for the console it was typed on, so its output and its errors each go where the parent sends them
//! (`| more`, `> out.txt`, `2> err.txt`), else to the parent's console (`AttachConsole`; a shell
//! doesn't wait for a Windows program, so the README gives a Command Prompt's `start /wait` and
//! PowerShell's `Start-Process -Wait`), and to the file only when there is neither.
//!
//! A debug build (`cargo run`, every agent's and test's run) keeps its console and writes no file,
//! and so does a release build anywhere but Windows (the subsystem is Windows' alone).

// (elsewhere than Windows nothing calls the log's helpers: only their tests)
#![cfg_attr(not(windows), allow(dead_code))]

use std::path::{Path, PathBuf};

/// Reloaded's version as the screens and the log show it: "v", the crate's version
/// (`CARGO_PKG_VERSION`, viewer/Cargo.toml), and the stage the product owner gave the 0.x releases
/// (alpha, 2026-12-13, #44). A 1.x release would need its own word here.
pub const VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"), " (alpha)");

/// The log's folder, beside the exe or under %LOCALAPPDATA%\BruteForceReloaded (Reloaded's own name).
pub const LOGS: &str = "logs";
/// This run's log, in `LOGS` (Reloaded's own name).
pub const LATEST: &str = "latest.log";
/// The run before's log, in `LOGS`: `LATEST` renamed as a run starts (Reloaded's own name).
pub const PREVIOUS: &str = "previous.log";

/// A release build's start (the module notes): on Windows, its standard output and error pointed at
/// the log file (or, with `--import`, at the console it was typed on). Called first in `main`, before
/// anything is said. A debug build, and any build elsewhere, keeps its console: nothing happens. (The
/// Windows part is compiled in a debug build too, so every build checks it, and skipped here.)
pub fn start_log() {
    if cfg!(debug_assertions) {
        return;
    }
    #[cfg(windows)]
    win32::start();
}

/// The folders the log may go in, in order (the module notes): `LOGS` beside the exe, then under
/// %LOCALAPPDATA%\BruteForceReloaded when the run may use the player's folders (`private` is
/// play_settings.rs `private_run`'s answer).
pub fn places(exe_dir: Option<&Path>, local_app_data: Option<&Path>, private: bool) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = exe_dir.map(|d| d.join(LOGS)).into_iter().collect();
    if !private {
        out.extend(local_app_data.filter(|p| p.is_absolute()).map(|p| p.join(super::settings::FOLDER).join(LOGS)));
    }
    out
}

/// The log's first line: Reloaded's version, the run's start (`seconds` since 1970, UTC)
/// and its process ID, so concurrent runs can be distinguished (#827).
pub fn header(seconds: u64, pid: u32) -> String {
    let (day, time) = ((seconds / 86_400) as i64, seconds % 86_400);
    let (y, m, d) = civil(day);
    format!("Brute Force Reloaded {VERSION}: the log of a run started {y:04}-{m:02}-{d:02} {:02}:{:02}:{:02} UTC (PID {pid})",
            time / 3600, time / 60 % 60, time % 60)
}

/// The date of `day` days after 1970-01-01 (proleptic Gregorian): year, month 1-12, day 1-31. Howard
/// Hinnant's `civil_from_days` (chrono's date algorithms, public domain), so the log needs no date crate.
fn civil(day: i64) -> (i64, u32, u32) {
    let z = day + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

/// This run's log when the last run's `LATEST` can't be moved aside (`open`): `latest-<pid>.log`, the
/// process's id making it the run's own (Reloaded's own name, #765's review).
pub fn own_log(pid: u32) -> String {
    format!("latest-{pid}.log")
}

/// A log's name when the process ID's usual name is already there (#827).
fn numbered_log(pid: u32, suffix: u32) -> String {
    format!("latest-{pid}-{suffix}.log")
}

/// Creates a new log without allowing its name to be moved or deleted while it is open.
/// On Windows, std's OpenOptions shares read, write and delete access by default. #827 keeps
/// FILE_SHARE_READ and FILE_SHARE_WRITE, omitting FILE_SHARE_DELETE to prevent renames.
fn new_log(path: &Path) -> std::io::Result<std::fs::File> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        /// Windows SDK's FILE_SHARE_READ and FILE_SHARE_WRITE flags.
        const FILE_SHARE_READ: u32 = 0x0000_0001;
        /// Windows SDK's FILE_SHARE_WRITE flag.
        const FILE_SHARE_WRITE: u32 = 0x0000_0002;
        options.share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE);
    }
    options.open(path)
}

/// Opens this run's log in `dir` (made if it isn't there). An inactive `LATEST` is renamed
/// `PREVIOUS` first. An open log cannot be renamed on Windows, so another run gets `own_log`
/// beside it. A reused process ID gets a numbered suffix if that name is already there.
/// With the file's path (`said_where` names it); None if the folder can't be written.
pub fn open(dir: &Path) -> Option<(std::fs::File, PathBuf)> {
    std::fs::create_dir_all(dir).ok()?;
    let latest = dir.join(LATEST);
    if latest.exists() {
        let _ = std::fs::rename(&latest, dir.join(PREVIOUS));
    }
    if let Ok(file) = new_log(&latest) {
        return Some((file, latest));
    }
    let pid = std::process::id();
    // Reloaded tries the process name and up to 1000 numbered names (#827).
    let names = std::iter::once(own_log(pid)).chain((0..1000).map(|n| numbered_log(pid, n)));
    for name in names {
        let path = dir.join(name);
        match new_log(&path) {
            Ok(file) => return Some((file, path)),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(_) => return None,
        }
    }
    None
}

/// The log file `start_log` opened (`open`'s path), in a release build on Windows: set once, first thing in
/// `main`, and read by the pages that send the player to what Reloaded said (`said_where`, #833).
static LOG_FILE: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// Where this run's lines go, in a few words for a page's sentence ("... (said in logs\latest.log beside
/// bf_play.exe)"): a page that says Reloaded met an error points the player at the error's own words there
/// (#833: a release build has no console, play.rs's `windows_subsystem`, so "said on the console" sent
/// them nowhere). `where_said` of the log `start_log` opened, the exe, and whether the run has a console:
/// a debug build (`cargo run`'s, every agent's and test's run), and a build elsewhere than Windows.
pub fn said_where() -> Option<String> {
    let exe = std::env::current_exe().ok();
    where_said(LOG_FILE.get().map(PathBuf::as_path), exe.as_deref(), cfg!(debug_assertions) || !cfg!(windows))
}

/// `said_where` for a run whose log file is `log` (None: none was opened) and whose exe is `exe`: "in" the
/// log named from the exe's folder when it is in it ("in logs\latest.log beside bf_play.exe", `own_log`'s
/// name when the run has that one), else "in" its whole path (%LOCALAPPDATA%'s, the exe's folder being one
/// Reloaded can't write); with no log, "on the console" when the run has one (`console`), else None: a
/// release build that found nowhere to write its log said its lines where its parent sent them, nowhere
/// for a run Explorer started. Reloaded's own words.
fn where_said(log: Option<&Path>, exe: Option<&Path>, console: bool) -> Option<String> {
    let Some(log) = log else { return console.then(|| "on the console".to_string()) };
    let beside = exe.and_then(|e| Some((e.parent()?, e.file_name()?))).and_then(|(dir, name)| Some((log.strip_prefix(dir).ok()?, name)));
    Some(match beside {
        Some((file, exe)) => format!("in {} beside {}", file.display(), exe.to_string_lossy()),
        None => format!("in {}", log.display()),
    })
}

/// `said_where` in a few characters, for the editor's status line, which has some 500 px (#841: "(in
/// logs\latest.log beside bf_play.exe)" was cut before the exe's name, and a %LOCALAPPDATA% path before the
/// log's). The log by its own name: `where_short` of it, the exe and whether the run has a console.
pub fn said_short() -> Option<String> {
    let exe = std::env::current_exe().ok();
    where_short(LOG_FILE.get().map(PathBuf::as_path), exe.as_deref(), cfg!(debug_assertions) || !cfg!(windows))
}

/// `said_short` for a run whose log file is `log` and whose exe is `exe`: "see logs\latest.log" for the log
/// beside the exe (or "see logs\latest-<pid>.log": the run's own), "see latest.log in AppData" for one
/// elsewhere (%LOCALAPPDATA%\BruteForceReloaded\logs, the one other place `places` gives: spelt
/// "%LOCALAPPDATA%" it didn't fit the bar beside a map's name); with no log, as `where_said`. Reloaded's own
/// words.
fn where_short(log: Option<&Path>, exe: Option<&Path>, console: bool) -> Option<String> {
    let Some(log) = log else { return console.then(|| "on the console".to_string()) };
    Some(match exe.and_then(Path::parent).and_then(|dir| log.strip_prefix(dir).ok()) {
        Some(file) => format!("see {}", file.display()),
        None => format!("see {} in AppData", log.file_name().map_or_else(|| "the log".into(), |n| n.to_string_lossy())),
    })
}

/// The kernel32 calls the log needs, declared here rather than pulling in a Windows bindings crate (as
/// play_settings.rs does for its own), and `start_log`'s work with them (a release build's alone).
/// Values from the Windows SDK's WinBase.h, processenv.h and consoleapi.h.
#[cfg(windows)]
mod win32 {
    use std::ffi::c_void;
    use std::io::Write;
    use std::os::windows::io::IntoRawHandle;

    /// `STD_OUTPUT_HANDLE` ((DWORD)-11) and `STD_ERROR_HANDLE` ((DWORD)-12).
    const STD_OUTPUT_HANDLE: u32 = -11i32 as u32;
    const STD_ERROR_HANDLE: u32 = -12i32 as u32;
    /// `ATTACH_PARENT_PROCESS` ((DWORD)-1): AttachConsole's "the parent's console".
    const ATTACH_PARENT_PROCESS: u32 = u32::MAX;
    /// GetFileType's `FILE_TYPE_DISK` (a file) and `FILE_TYPE_PIPE` (a pipe): a handle the parent
    /// redirected. `FILE_TYPE_CHAR` (a console, or NUL) and `FILE_TYPE_UNKNOWN` (none) are not.
    const FILE_TYPE_DISK: u32 = 1;
    const FILE_TYPE_PIPE: u32 = 3;

    #[link(name = "kernel32")]
    extern "system" {
        /// kernel32's `GetStdHandle`: the process's standard handle `which` (null when it has none).
        fn GetStdHandle(which: u32) -> *mut c_void;
        /// kernel32's `SetStdHandle`: the handle `which` is, from now on (std's `print!` asks for it at
        /// every write).
        fn SetStdHandle(which: u32, handle: *mut c_void) -> i32;
        /// kernel32's `GetFileType`: what kind of thing a handle is (`FILE_TYPE_*`).
        fn GetFileType(handle: *mut c_void) -> u32;
        /// kernel32's `AttachConsole`: this process on `process`'s console (non-zero when it is).
        fn AttachConsole(process: u32) -> i32;
    }

    /// `start_log`'s work (the module notes).
    pub fn start() {
        if std::env::args_os().any(|a| a == super::super::import::FLAG) && console() {
            return;
        }
        let exe_dir = std::env::current_exe().ok().and_then(|e| e.parent().map(std::path::Path::to_path_buf));
        let local = std::env::var_os("LOCALAPPDATA").map(std::path::PathBuf::from);
        let private = super::super::settings::private_run(&super::super::settings::Env::current()).is_some();
        let Some((mut file, path)) = super::places(exe_dir.as_deref(), local.as_deref(), private).iter().find_map(|d| super::open(d)) else { return };
        // (the pages that send the player to what Reloaded said name this file: `said_where`, #833)
        let _ = super::LOG_FILE.set(path);
        let seconds = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let _ = writeln!(file, "{}", super::header(seconds, std::process::id()));
        // (no colour codes in a file: bevy_log's fmt layer reads NO_COLOR when its plugin is built;
        // edition 2021, and nothing else runs yet)
        std::env::set_var("NO_COLOR", "1");
        let handle = file.into_raw_handle();
        // SAFETY: a handle of a file this process owns, left open for the rest of the run (never
        // closed: it is the run's output from now on).
        unsafe {
            SetStdHandle(STD_OUTPUT_HANDLE, handle);
            SetStdHandle(STD_ERROR_HANDLE, handle);
        }
    }

    /// `--import`'s output and errors, each on its own: left where the parent sends it when that's a
    /// file or a pipe (`> out.txt`, `2> err.txt`, `| more`), else on the parent's console, attached
    /// (its `CONOUT$`), as a console program's would be. With no console to attach to (a shortcut's
    /// run) the one that has a file or pipe takes both. Whether they have somewhere to go; if not, the
    /// log file takes them.
    fn console() -> bool {
        // SAFETY: GetStdHandle and GetFileType only read the process's table; a null handle (a Windows
        // program started with none) is FILE_TYPE_UNKNOWN.
        let (out, err) = unsafe { (GetStdHandle(STD_OUTPUT_HANDLE), GetStdHandle(STD_ERROR_HANDLE)) };
        let sent = |handle| unsafe { matches!(GetFileType(handle), FILE_TYPE_DISK | FILE_TYPE_PIPE) };
        let (out_sent, err_sent) = (sent(out), sent(err));
        if out_sent && err_sent {
            return true;
        }
        // SAFETY: AttachConsole has no arguments to get wrong; it fails when there's no parent console.
        let attached = unsafe { AttachConsole(ATTACH_PARENT_PROCESS) } != 0;
        // SAFETY (each SetStdHandle in this function): a handle this process holds for the rest of the
        // run, the console's opened here or the parent's file or pipe.
        if attached {
            // (attaching may point the standard handles at the console: the ones the parent sent to a
            // file or pipe are put back, #765's review)
            unsafe {
                if out_sent {
                    SetStdHandle(STD_OUTPUT_HANDLE, out);
                }
                if err_sent {
                    SetStdHandle(STD_ERROR_HANDLE, err);
                }
            }
        }
        let conout = attached.then(|| std::fs::OpenOptions::new().read(true).write(true).open("CONOUT$").ok()).flatten();
        match conout {
            Some(mut conout) => {
                // (the shell has put its prompt back already: start on a line of our own)
                let _ = writeln!(conout);
                let handle = conout.into_raw_handle();
                unsafe {
                    if !out_sent {
                        SetStdHandle(STD_OUTPUT_HANDLE, handle);
                    }
                    if !err_sent {
                        SetStdHandle(STD_ERROR_HANDLE, handle);
                    }
                }
                true
            }
            None if out_sent => unsafe { SetStdHandle(STD_ERROR_HANDLE, out) != 0 },
            None if err_sent => unsafe { SetStdHandle(STD_OUTPUT_HANDLE, err) != 0 },
            None => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The version's words: "v", the crate's version and the stage, as the screens show them.
    #[test]
    fn the_version() {
        assert_eq!(VERSION, format!("v{} (alpha)", env!("CARGO_PKG_VERSION")));
        assert!(VERSION.starts_with("v0."), "0.x releases are the alpha ones");
    }

    /// The log's places: beside the exe first, then %LOCALAPPDATA%'s, which a private run (a test run)
    /// never uses; a relative LOCALAPPDATA isn't one.
    #[test]
    fn the_places() {
        let exe = Path::new("C:/Games/BruteForceReloaded");
        let local = Path::new("C:/Users/p/AppData/Local");
        assert_eq!(places(Some(exe), Some(local), false),
                   [exe.join("logs"), local.join("BruteForceReloaded").join("logs")]);
        assert_eq!(places(Some(exe), Some(local), true), [exe.join("logs")]);
        assert_eq!(places(None, Some(Path::new("relative")), false), Vec::<PathBuf>::new());
    }

    /// The header's date and time, UTC, from the seconds since 1970 (checked against known days).
    #[test]
    fn the_header() {
        assert_eq!(civil(0), (1970, 1, 1));
        assert_eq!(civil(11_016), (2000, 2, 29));
        assert_eq!(civil(11_017), (2000, 3, 1));
        assert_eq!(civil(-1), (1969, 12, 31));
        // 2026-12-18 21:30:05 UTC
        assert_eq!(header(1_797_629_405, 1234), format!("Brute Force Reloaded {VERSION}: the log of a run started 2026-12-18 21:30:05 UTC (PID 1234)"));
    }

    /// `open`: the folder made, the last run's log kept as the previous one, a fresh log for this run;
    /// and when the last run's log can't be moved aside (here `PREVIOUS` is a folder, which a file
    /// can't be renamed over), that log is left whole and the run writes its own beside it.
    #[test]
    fn the_rename() {
        use std::io::Write;
        let dir = std::env::temp_dir().join(format!("bf_play_release_test_{}", std::process::id())).join(LOGS);
        let _ = std::fs::remove_dir_all(&dir);
        {
            let (mut first, path) = open(&dir).expect("the first run's log");
            assert_eq!(path, dir.join(LATEST));
            writeln!(first, "first").unwrap();
        }
        {
            let (mut second, _) = open(&dir).expect("the second run's log");
            writeln!(second, "second").unwrap();
        }
        assert_eq!(std::fs::read_to_string(dir.join(PREVIOUS)).unwrap().trim(), "first");
        assert_eq!(std::fs::read_to_string(dir.join(LATEST)).unwrap().trim(), "second");
        // the rename refused: the second run's log stays as it was, the third run's is its own
        std::fs::remove_file(dir.join(PREVIOUS)).unwrap();
        std::fs::create_dir(dir.join(PREVIOUS)).unwrap();
        {
            let (mut third, path) = open(&dir).expect("the third run's log");
            assert_eq!(path, dir.join(own_log(std::process::id())), "the path is the file's own");
            writeln!(third, "third").unwrap();
        }
        assert_eq!(std::fs::read_to_string(dir.join(LATEST)).unwrap().trim(), "second");
        assert_eq!(std::fs::read_to_string(dir.join(own_log(std::process::id()))).unwrap().trim(), "third");
        assert_eq!(own_log(1234), "latest-1234.log");
        let _ = std::fs::remove_dir_all(dir.parent().unwrap());
    }

    /// Three open logs keep their names and contents until their writers close them (Windows).
    #[cfg(windows)]
    #[test]
    fn concurrent_logs_keep_their_names() {
        use std::io::Write;
        let dir = std::env::temp_dir().join(format!("bf_release_concurrent_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (mut first, first_path) = open(&dir).unwrap();
        let (mut second, second_path) = open(&dir).unwrap();
        let (mut third, third_path) = open(&dir).unwrap();
        assert_eq!(first_path, dir.join(LATEST));
        assert_ne!(first_path, second_path);
        assert_ne!(first_path, third_path);
        assert_ne!(second_path, third_path);
        writeln!(first, "first").unwrap();
        writeln!(second, "second").unwrap();
        writeln!(third, "third").unwrap();
        drop((first, second, third));
        for (path, text) in [(first_path, "first"), (second_path, "second"), (third_path, "third")] {
            assert_eq!(std::fs::read_to_string(path).unwrap().trim(), text);
        }
        assert!(!dir.join(PREVIOUS).exists());
        let _ = std::fs::remove_dir_all(dir);
    }

    /// A log viewer can hold the latest file open without letting a new run rename it (Windows).
    #[cfg(windows)]
    #[test]
    fn a_held_log_is_left_in_place() {
        use std::io::Write;
        use std::os::windows::fs::OpenOptionsExt;
        let dir = std::env::temp_dir().join(format!("bf_release_held_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let latest = dir.join(LATEST);
        std::fs::write(&latest, "held").unwrap();
        let held = std::fs::OpenOptions::new().read(true).share_mode(1).open(&latest).unwrap();
        let (mut file, path) = open(&dir).unwrap();
        assert_eq!(path, dir.join(own_log(std::process::id())));
        writeln!(file, "new").unwrap();
        drop((file, held));
        assert_eq!(std::fs::read_to_string(&latest).unwrap(), "held");
        assert_eq!(std::fs::read_to_string(path).unwrap().trim(), "new");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Where a page says Reloaded's lines are (#833): a release build's log named from the exe's folder
    /// (`logs\latest.log`, or the run's own log), or whole when it is elsewhere (%LOCALAPPDATA%'s); the
    /// console with no log in a run that has one (a debug build's); nothing for a release build that
    /// opened no log.
    #[test]
    fn where_it_is_said() {
        let exe = Path::new(r"C:\Games\Brute Force Reloaded\bf_play.exe");
        assert_eq!(where_said(None, Some(exe), true).as_deref(), Some("on the console"));
        assert_eq!(where_said(None, Some(exe), false), None, "a release build with no log");
        if !cfg!(windows) {
            return;
        }
        let beside = Path::new(r"C:\Games\Brute Force Reloaded").join(LOGS);
        let said = |log: &Path| where_said(Some(log), Some(exe), false);
        assert_eq!(said(&beside.join(LATEST)).as_deref(), Some(r"in logs\latest.log beside bf_play.exe"));
        assert_eq!(said(&beside.join(own_log(42))).as_deref(), Some(r"in logs\latest-42.log beside bf_play.exe"), "the run's own log");
        assert_eq!(where_said(Some(&beside.join(LATEST)), Some(exe), true).as_deref(), Some(r"in logs\latest.log beside bf_play.exe"),
                   "a log is named whether or not there is a console");
        let local = Path::new(r"C:\Users\p\AppData\Local\BruteForceReloaded\logs\latest.log");
        assert_eq!(said(local).as_deref(), Some(r"in C:\Users\p\AppData\Local\BruteForceReloaded\logs\latest.log"), "elsewhere: its whole path");
        assert_eq!(where_said(Some(local), None, false).as_deref(), Some(r"in C:\Users\p\AppData\Local\BruteForceReloaded\logs\latest.log"),
                   "no exe known");
        // (the editor's short form, #841: the log's own name whole in both places)
        let short = |log: &Path| where_short(Some(log), Some(exe), false);
        assert_eq!(short(&beside.join(LATEST)).as_deref(), Some(r"see logs\latest.log"));
        assert_eq!(short(&beside.join(own_log(42))).as_deref(), Some(r"see logs\latest-42.log"), "the run's own log");
        assert_eq!(short(local).as_deref(), Some("see latest.log in AppData"));
        assert_eq!(where_short(Some(local), None, false).as_deref(), Some("see latest.log in AppData"), "no exe known");
        assert_eq!(where_short(None, Some(exe), true).as_deref(), Some("on the console"));
        assert_eq!(where_short(None, Some(exe), false), None, "a release build with no log");
    }
}
