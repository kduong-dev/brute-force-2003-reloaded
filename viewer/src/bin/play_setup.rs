//! The first-run setup (#801, viewer/docs/setup.md): the pages that take a player from no game files to
//! the menu, in the place of #762's message (play_game_files.rs) when the boot finds no game files, or
//! files that don't read, and when an image is named on the command line (an .iso dropped on the exe:
//! play_import.rs `named`). The import machinery is #763's, #764's and #790's (play_import.rs `Running`:
//! the copy, the movies, the Game Demos launcher); this is its front: six pages with Back and Next, in
//! Reloaded's own words, drawn in the front end's look (play_setup_look.rs). OPTIONS' Game Folder opens
//! it over the menu too (`open_change`: below).
//!
//! **The pages** (`Page`):
//!  1. **Welcome**: what Reloaded needs (the player's own disc: the European one, the one it is made and
//!     tested with; the room; ffmpeg) and what the setup does. When the boot found files that don't read,
//!     it says so first; when an image was named and the game's files are there, it offers to play. When
//!     the saves' install file names a folder and the files aren't in it (`Came::Gone`: #801's review, an
//!     unplugged drive), it names that folder and what is wrong with it (a background look, #830), with Look again (the boot reads
//!     again, "Looking for the game's files..." and the buttons off while it does; after `LOOK_GRACE` without an
//!     answer, as from a network folder that can't be reached, Next and Quit are on and give the look up, #873;
//!     then that it looked when they still aren't there: #825) beside Next.
//!  2. **The disc**: Browse for an image (.iso) or for a folder the disc was copied into (Windows' own
//!     dialogs, through `rfd`), or a drop on the window; checked at once on a thread with #763's checks
//!     (bf_viewer::import `open`, `check`), each refusal in its plain words. A disc Reloaded isn't tested
//!     with (the Japan/Asia one, a US one) is warned of and may be used anyway ("Use it anyway": the
//!     product owner's decision 4 of 2026-12-13, #767: warn and continue).
//!  3. **Where the game's files go**: `game` beside the exe at first (game_dir.rs `default_home`; the
//!     folder an earlier setup chose, when the files went missing from it), Browse for another (a folder
//!     that holds other things gets a `Brute Force` folder of its own in it, `game_folder_in`, or the one
//!     there already, which the page says: #828). Checked on
//!     a thread (`survey`): a folder kept with Reloaded's builds, one Windows doesn't let Reloaded write in
//!     (Program Files: said so), a drive that isn't there, a file in the way, the disc's own folder, and a
//!     drive without the room for the files are refused, each with what to do; the room for the movies and
//!     the launcher, and a folder in OneDrive, are warned of. The space needed and free is said. A survey
//!     is kept for the disc as chosen (a copy's `data` folder checks as the copy's root) and, when its
//!     thread panics, as a refusal that says so: either way it answers once (#829).
//!  4. **Movies and demos**: whether ffmpeg is there (movies.rs `find`, on a thread, looked for again every
//!     `RECHECK` while it isn't, so one installed while the page is up is seen); without it, what goes
//!     missing in a line, "Install with winget" (winget in a console window of its own, through cmd.exe's
//!     `start /wait`, `winget_line`, where the player answers its questions and which stays up when winget
//!     fails: the setup installs nothing by itself), the command, ffmpeg.org's way, and "Continue without".
//!  5. **Copying**: one bar over the copy, the movies and the launcher (weighed by the time each takes:
//!     `pace`), the step named, the file or movie at hand, the time left, and Cancel, which asks first
//!     ("Cancel the copy?", Keep copying in focus: #801's review) and then stops it as the window's close
//!     does (#763's rule: no half-made file, and a folder without its `common.tgz` until the copy is whole,
//!     so nothing half-made is played); "Copy again" goes on from where it stopped. When the files are in
//!     and only their conversion was cancelled or stopped, "Play without them" goes on to the last page
//!     (#770's review: it booted at once, past the tick box).
//!  6. **Done**: what was copied and converted, what is missing and how to add it later (in one line:
//!     #833), where the files are and that they are remembered, the tick box Check for new releases when
//!     Reloaded starts (#770: ticked as the settings are, what it sends and where it changes later; each
//!     press keeps it in the settings' `game_files.check_updates` at once, so the choice holds however the
//!     page is left, the window closed too: #834; the check for a newer release waits until the setup is
//!     done, play_update.rs), and Play: the boot runs again in the same run (play_menu.rs `finish_boot`, as
//!     after #763's import). An error a page reports names where its own words are: the console, or a
//!     release build's log file (play_release.rs `said_where`, #833).
//!
//! **A start that failed** (#1027, `Came::Stopped`, `stopped`): when the boot's thread stops without an answer
//! (a panic), a page of its own in the boot screen's place, or in the setup's, says so with the error's words,
//! and has Quit alone.
//!
//! **Where the choice is kept**: in the saves' install file (`%APPDATA%\BruteForceReloaded\saves\
//! install.toml`, its `[game-files]` section: play_saves.rs `GameFiles`), written as the copy starts, when
//! the folder isn't `game` beside the exe (choosing that one again clears it). bf_play reads it as it
//! starts (play_saves.rs `start`), and the lookup reads that folder before `game` beside the exe
//! (game_dir.rs `choose`); BF_GAME_DIR still stands for both. A run without a saves folder (a test run
//! without BF_SAVES_DIR) keeps the choice for itself only. bf_level and bf_viewer don't read it.
//!
//! **OPTIONS' Game Folder** (#801, play_settings_menu.rs's GAME FILES tab; `open_change`, `Came::Change`):
//! the game's files in use (`current_copy`: a player's copy, the chosen folder or `game` beside the exe)
//! copied from the disc into another folder, over the menu. It opens on the folder page, the folder in use
//! named, with the disc they came from chosen when its import manifest names one that is still there (else
//! on the disc page, whose Back goes back to OPTIONS; and on the disc page when that disc's check refuses
//! it, #829); the folder in use is refused, and so are a folder in
//! it (the old folder may be deleted after, the new copy with it) and one that holds it (`nesting`, #825:
//! by the paths' names in any form, and through links); the copy, movies and launcher as above. The new
//! folder takes over once its copy is whole (`remember` on the last page, not as the copy starts: the menu
//! reads the files in use as the copy goes), and the old one is left as it is (the last page names it, with
//! no tick box: the setting is on OPTIONS' same tab). "Back to OPTIONS" closes it: play_menu.rs runs it
//! each frame while it is up.
//!
//! **Input**: the keyboard (Tab and Shift+Tab, the arrows: the focus; Enter or Space: the button in focus;
//! Esc or Backspace: back, Cancel on the copy page and Keep copying on its question, quit on the first,
//! Back to OPTIONS on OPTIONS' Game Folder's last page; nothing on a page without those, the first run's
//! last, whose legend then leaves Esc and B out: `backs`), a
//! pad (the d-pad, A, B, START: the page's way on, never Cancel) and the mouse (Bevy's `Interaction` on
//! each button: a click acts when the button is let go of over it, `look::heard`, and a hover moves the
//! focus to it; a Browse dialog's close forgets the mouse's state, as the dialog took it while it was up).
//! No system of its own as the game starts: play_game_files.rs `wait` runs `run` from play_menu.rs
//! `finish_boot` each frame, so every schedule's order is the one Reloaded had without it; over the menu,
//! play_menu.rs `change_folder` runs it.
//!
//! **Test hooks** (viewer/docs/setup.md): a test run (play_settings.rs `private_run`) opens no dialog and
//! runs no winget, and without `BF_TEST_SETUP` the setup goes on by itself (`auto`): Next on each page
//! once it has checked, the copy, then Play, as #763's screen went on with a dropped image (BF_TEST_DROP:
//! `DROP_FRAME`), a refusal or a stop ending the run with 1.
//!  * `BF_TEST_SETUP=<step>[;<step>...]` (`SETUP_HOOK`, `Script`): the pages driven as a player would, a
//!    step at a time, each once the setup is idle (no check, survey or dialog under way) and `STEP_GAP`
//!    frames after the last: keys (`enter`, `space`, `esc`, `backspace`, `tab`, `shift+tab`, `up`, `down`,
//!    `left`, `right`), the pad (`pad:a`, `pad:b`, `pad:start`, `pad:up` ...), the mouse (`click:<button>`,
//!    `hover:<button>`: its `Interaction` set as the cursor sets it, a click let go of the next frame;
//!    the buttons are `IDS`', `stop` and `keep` the copy's question's), `shot:<name>` (the window saved into
//!    BF_IMPORT_SHOTS' folder), `drop:<path>`, `quit`; `<step>@<n>` waits for the setup's frame n, and
//!    `<step>@<moment>` for a page (`welcome`, `disc`, `folder`, `ffmpeg`, `copy`, `done`) or an event
//!    (`checked`, `surveyed`, `found`, `no-ffmpeg`, `copy-25` ... `demos-50`, `refused`, `stopped`,
//!    `failed`, `booting`, `still-looking`, `missed`), and fires on the copy page while it copies.
//!  * `BF_TEST_PICK=<path>[|<path>...]` (`PICK_HOOK`): what each Browse picks in place of Windows' dialog,
//!    in turn; an empty one is the dialog cancelled.
//!  * `BF_TEST_WINGET=<program>` (`WINGET_HOOK`): run in winget's place by "Install with winget", with
//!    winget's arguments and no window (a script that puts an ffmpeg in a scratch `%LOCALAPPDATA%`'s winget
//!    Links folder plays winget's part). Run itself, not through `winget_line`'s `start /wait`: winget's
//!    window is seen only with the real button and winget (#825).
//!  * `BF_IMPORT_SHOTS=<folder>` (`SHOTS_HOOK`, #763's, now the setup's): the setup saved into that folder,
//!    `NN-<moment>.png`: by itself as each page comes up and as the copy goes (`copy-25`, `copy-50`,
//!    `copy-75`, `movies`, `movies-50`, `demos`, `demos-50`, `done`, `refused`, `stopped`, `failed`) when the
//!    setup goes on by itself, or at BF_TEST_SETUP's `shot:` steps.
//!  * `BF_TEST_IMPORT_WAIT=<frames>` (`WAIT_HOOK`, #764's): a setup going on by itself waits that many
//!    frames on its last page before Play.
//!  * `BF_TEST_FREE=<bytes>` (bf_viewer::import `FREE_HOOK`): the free bytes every room check sees.
//!  * `BF_TEST_SETUP_FAIL=<part>[:<times>]` (`FAIL_HOOK`): `check`, `survey`, `copy`, `convert`, `browse`,
//!    `boot-look` or `boot-read` (the boot's thread, #1027) panics on its thread, as a bug would, every time
//!    or its first `<times>` times, so a test sees what the pages say then, and after (#833, #829, #840).
//!  * `BF_MISSING_SHOT` (play_game_files.rs) saves the first page, and quits unless a disc was given.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use bevy::ecs::event::EventCursor;
use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};
use bevy::window::{FileDragAndDrop, PrimaryWindow};
use bf_viewer::game_dir::{self, Kind, Trouble, DATA, GAME_HOOK, KEY};
use bf_viewer::import::{self as disc, Failure, Plan, Report};
use bf_viewer::{demos, movies};

use super::game_files::{self, Screen};
use super::import::{self, End, Running, Status};
use super::saves::{GameFiles, Saves, INSTALL};
use super::settings;
use super::setup_look::{self as look, Button, Content, Drawn, Live, Look};

/// `BF_TEST_SETUP=<step>[;<step>...]`: the setup's pages driven a step at a time, as a player would (the
/// module notes, `Script`). A `BF_TEST_` hook, so a test run's marker (play_settings.rs `TEST_PREFIXES`).
pub const SETUP_HOOK: &str = "BF_TEST_SETUP";
/// `BF_TEST_PICK=<path>[|<path>...]`: what each Browse picks, in turn, in place of Windows' dialog; an
/// empty one is the dialog cancelled.
pub const PICK_HOOK: &str = "BF_TEST_PICK";
/// `BF_TEST_DESKTOP=<folder>` (#849): where the setup's "Create a desktop shortcut" puts
/// `Brute Force Reloaded.lnk` instead of the player's desktop, so a test run makes the shortcut
/// in a scratch folder and never on the real desktop. Without it a test run makes no shortcut.
pub const DESKTOP_HOOK: &str = "BF_TEST_DESKTOP";
/// `BF_TEST_REPLACE=yes|no` (#849): answers the "replace the existing desktop shortcut?" question in a
/// test run (with `BF_TEST_DESKTOP` set), so both answers can be checked without a message box.
pub const REPLACE_HOOK: &str = "BF_TEST_REPLACE";
/// `BF_TEST_WINGET=<program>`: run in winget's place, with winget's arguments, by "Install with winget".
/// The program is run itself, without a window: not through `winget_line`'s cmd.exe and `start /wait`,
/// whose console window would open on the screen of whoever is at the PC during an agent's run, and wait
/// there for a key when the program fails (#825). So the hook checks the page around winget (its
/// running, its exit code, the look for ffmpeg after it), not winget's window: that one is seen only by
/// pressing the button by hand, with winget itself.
pub const WINGET_HOOK: &str = "BF_TEST_WINGET";
/// `BF_IMPORT_SHOTS=<folder>` (#763's): the folder the setup is saved into (the module notes).
pub const SHOTS_HOOK: &str = "BF_IMPORT_SHOTS";
/// `BF_TEST_SETUP_FAIL=<part>[:<times>]`: that part of the setup's work panics on its thread, as a bug in
/// it would, so a test sees what the pages say then (#833, #829; play_testworld.rs's BF_TEST_LEVEL_FAIL
/// does the same for a level): one of `FAIL_PARTS`, every time, or its first `<times>` times only, so a test
/// sees the page after it too (the folder chosen again after a survey that panicked: #833's review). A
/// `BF_TEST_` hook, so a test run's marker.
pub const FAIL_HOOK: &str = "BF_TEST_SETUP_FAIL";
/// FAIL_HOOK's parts: `check` the disc's check (`choose_disc`), `survey` the folder's (`start_work`), `copy`
/// the import's thread before it copies, `convert` that thread once the files are in, before the movies
/// (play_import.rs `Running::start`), `browse` a Browse's (`browse`: with it, a BF_TEST_PICK pick goes
/// through a thread, as the dialog's does), `boot-look` and `boot-read` the boot's thread, before its
/// look for the files answers and after it, as it reads them (play_menu.rs `boot_thread`, #1027: the page
/// that says the start failed).
const FAIL_PARTS: [&str; 7] = ["check", "survey", "copy", "convert", "browse", "boot-look", "boot-read"];
/// How many times FAIL_HOOK's part has panicked in the run, for its `<times>` (`fail_if_asked`).
static FAILED: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// FAIL_HOOK's value read: the part of `FAIL_PARTS` it names and how many times it panics (`<part>:<times>`;
/// the part alone, every time). None for an empty value (unset), a part that isn't one, or `<times>` that
/// isn't a whole number.
fn fail_asked(value: &str) -> Option<(&'static str, Option<u32>)> {
    let (part, times) = match value.split_once(':') {
        Some((part, times)) => (part.trim(), Some(times.trim().parse::<u32>().ok()?)),
        None => (value.trim(), None),
    };
    FAIL_PARTS.iter().copied().find(|p| p.eq_ignore_ascii_case(part)).map(|p| (p, times))
}

/// Panics when FAIL_HOOK names `part` (one of `FAIL_PARTS`), and hasn't panicked its `<times>` yet: called
/// first in that part's work, on its own thread, whose catch takes it as it would a bug's (`Job`,
/// play_import.rs `Running::start`).
pub fn fail_if_asked(part: &str) {
    let Ok(value) = std::env::var(FAIL_HOOK) else { return };
    let Some((asked, times)) = fail_asked(&value) else { return };
    if asked != part || times.is_some_and(|n| FAILED.fetch_add(1, std::sync::atomic::Ordering::Relaxed) >= n) {
        return;
    }
    panic!("{FAIL_HOOK}={}: a panic on purpose, for a test", value.trim());
}
/// `BF_TEST_IMPORT_WAIT=<frames>` (#764's): a setup going on by itself waits that many frames on its last
/// page before Play, so the page is seen with what it says.
const WAIT_HOOK: &str = "BF_TEST_IMPORT_WAIT";
/// The setup's frame `BF_TEST_DROP` drops its image on (play_import.rs `DROP_HOOK`; Reloaded's own): 10
/// after the first page's shot (`SHOT_FRAME`), so that shot shows the page as a player finds it.
const DROP_FRAME: u32 = game_files::SHOT_FRAME + 10;
/// The frames from a moment to its shot, and between two shots (#763's, Reloaded's own: a page drawn
/// again is laid out and on the window by then).
const SHOTS_GAP: u32 = 4;
/// The frames after the last shot a run that ends with a refusal quits at (#763's: for the shot's
/// read-back).
const SHOTS_QUIT: u32 = 20;
/// The frames between two of BF_TEST_SETUP's steps, and from a page drawn to the next step (Reloaded's own:
/// longer than `SHOTS_GAP`, so a `shot:` after a step shows the step's page).
const STEP_GAP: u32 = 6;
/// The folder made in one the player picks that holds other things (`game_folder_in`): Reloaded's own
/// name, the game's.
const SUBFOLDER: &str = "Brute Force";
/// How often the ffmpeg page looks for ffmpeg again while it isn't there (Reloaded's own: a winget install
/// takes longer, and a look is a few file checks when there's nothing to find).
const RECHECK: Duration = Duration::from_secs(3);
/// How often the missing folder is checked (#830, Reloaded's choice: a look can take several file checks).
const GONE_RECHECK: Duration = Duration::from_secs(1);
/// How long Look again's look has the page to itself before the page says the folder hasn't answered, and Next
/// may set the files up again without waiting for it (#873; Reloaded's own: a folder on a disk answers in
/// milliseconds, one on a network share that can't be reached after some 21 s).
const LOOK_GRACE: Duration = Duration::from_secs(1);
/// How long the window's thread waits for a look at a folder the setup already knows (`within`, #1026;
/// Reloaded's own): one on a disk answers in milliseconds, and a page goes on without one that doesn't.
const LOOK_SOON: Duration = Duration::from_millis(250);
/// The copy's rate before it has been timed, in bytes a second (a fit: the slowest seen, #763's first
/// import from the PAL image here, 63 MB/s: import.md).
const COPY_RATE: f64 = 60e6;
/// ffmpeg's rate before it has been timed, in frames a second (a fit: the slowest seen, #764's movies on
/// the screen, 59,432 frames in 2 min 38 s: import.md).
const FRAME_RATE: f64 = 380.0;
/// ffmpeg's rate on the launcher's videos before they have been timed, in frames a second (a fit: #801's
/// setup here made the launcher's 19,731 files, nearly all its five videos' frames, in 1 min 5 s, against
/// 468 frames a second for the movies the same run: setup.md). Slower than the movies' rate, so the movies'
/// alone made the time left run short.
const DEMO_RATE: f64 = 300.0;
/// The launcher's parts that need no ffmpeg (its pictures, sounds, font and previews), in seconds (a fit:
/// under 0.1 s each, 24 parts: import.md).
const PARTS_TIME: f64 = 3.0;
/// How long a step is timed before its rate gives the time left (Reloaded's own).
const TIMED_AFTER: f64 = 3.0;
/// The room the PAL disc's movies are planned to take, for the first page's (import.md's console: "40
/// movies to convert (33 min of film, about 1.60 GB)", movies.rs `Plan::need`; they come to 1.45 GB), so the
/// first page says what the third page's survey says.
const MOVIES_BYTES: u64 = 1_600_000_000;
/// The room the PAL disc's Game Demos launcher is planned to take, for the first page's (import.md's
/// console: "24 parts to make (5 videos, 11 min; about 0.64 GB)", demos.rs `Plan::need`; it comes to 0.47 GB).
const DEMOS_BYTES: u64 = 640_000_000;
/// A size in decimal gigabytes to a tenth ("3.4 GB"), for the first page's estimates: it is said before the
/// disc is read, so its sums are about, and at a hundredth they read as differing from the third page's
/// (3.41 against 3.40 GB, the plans' own rounding).
fn tenths(bytes: u64) -> String {
    format!("{:.1} GB", bytes as f64 / 1e9)
}
/// What "Install with winget" runs (movies.rs `WINGET_ID`: Gyan Doshi's full build; `--source winget`, so
/// the Store's source and its own agreement aren't asked of the player too). No `--accept-*-agreements`:
/// the player answers winget's questions in its window.
const WINGET_ARGS: [&str; 6] = ["install", "--id", movies::WINGET_ID, "--exact", "--source", "winget"];
/// The title of winget's window (`winget_line`; Reloaded's own words).
const WINGET_TITLE: &str = "Installing ffmpeg for Brute Force Reloaded";
/// The exit code cmd.exe gives a command it can't find (9009, "is not recognized as an internal or
/// external command"): winget isn't on the PC.
const NOT_FOUND_CODE: i32 = 9009;
/// `CREATE_NO_WINDOW`: a program run without a window (movies.rs's flag for ffmpeg): BF_TEST_WINGET's, and
/// the cmd.exe that starts winget's window (`winget_line`).
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// The command line "Install with winget" gives cmd.exe (#801's review): `start /wait` opens winget in a
/// console window of its own, with its own input and output (Rust's `Command` hands a child this process's
/// handles, so a console made for winget itself stayed blank, and the release's output goes to its log,
/// #765), and waits for it; a second cmd.exe in that window runs winget, and when winget fails says its
/// exit code and waits for a key, so the window stays up with what winget said. The window's exit code is
/// winget's (`start /wait` hands it on). Delayed expansion (`/v:on`, the `!rc!`) reads the code after
/// winget ran, not as the line is read, and the outer cmd.exe has it off (`/v:off`, should the player's
/// registry turn it on), so the `!` are left for the inner one; `/d` leaves out the player's cmd.exe AutoRun.
fn winget_line() -> String {
    format!("/d /v:off /c start \"{WINGET_TITLE}\" /wait cmd.exe /d /v:on /c \"winget {} & set \"rc=!errorlevel!\" & if not \"!rc!\"==\"0\" \
             (echo. & echo winget ended with exit code !rc!. Reloaded's setup page says what to do next. & echo. & pause) & exit !rc!\"",
            WINGET_ARGS.join(" "))
}
/// A stop for ffmpeg's questions that is never given: the setup waits for its look to end.
static NEVER: AtomicBool = AtomicBool::new(false);

/// The buttons' ids (`look::Button::id`, BF_TEST_SETUP's `click:<id>`).
const QUIT: &str = "quit";
/// see `QUIT`
const BACK: &str = "back";
/// see `QUIT`
const NEXT: &str = "next";
/// see `QUIT`
const PLAY: &str = "play";
/// see `QUIT`
const BROWSE_IMAGE: &str = "browse-image";
/// see `QUIT`
const BROWSE_DISC: &str = "browse-folder";
/// see `QUIT`
const BROWSE: &str = "browse";
/// see `QUIT`
const DEFAULT: &str = "default";
/// see `QUIT`
const INSTALL_ID: &str = "install";
/// see `QUIT`
const LOOK_AGAIN: &str = "look-again";
/// see `QUIT`
const CANCEL: &str = "cancel";
/// see `QUIT`: "Cancel the copy" under the copy page's question (`Setup::asking`)
const STOP: &str = "stop";
/// see `QUIT`: "Keep copying" under the copy page's question
const KEEP: &str = "keep";
/// see `QUIT`
const AGAIN: &str = "again";
/// see `QUIT`: the last page's tick box, Check for new releases when Reloaded starts (#770, `Setup::updates`)
const UPDATES: &str = "updates";
/// The last page's tick box, Create a desktop shortcut (#849, `Setup::shortcut`): ticked at
/// first; on Play it makes `Brute Force Reloaded.lnk` on the desktop (`finish_extras`).
const SHORTCUT: &str = "shortcut";
/// Every button's id, for BF_TEST_SETUP's check of its steps.
const IDS: [&str; 16] = [QUIT, BACK, NEXT, PLAY, BROWSE_IMAGE, BROWSE_DISC, BROWSE, DEFAULT, INSTALL_ID, LOOK_AGAIN, CANCEL, STOP, KEEP, AGAIN, UPDATES, SHORTCUT];
/// The buttons Esc, Backspace and the pad's B press (`Setup::act`), the first of them the page has that is on:
/// Keep copying on the copy's question, Cancel on the copy (which asks), Back, Quit on the first page; and, on
/// OPTIONS' Game Folder's last page, its Back to OPTIONS (`Setup::backs`, #841). A page with none of them, on
/// or off, has a legend without those keys (`Setup::content`, play_setup_look.rs `LEGEND_NO_BACK`): the first
/// run's last page, its Play the only way on, and the first with the files there, whose Play now stands where
/// Quit was (#833's review).
const BACKS: [&str; 4] = [KEEP, CANCEL, BACK, QUIT];
/// The moments a BF_TEST_SETUP step may wait for, besides the pages' names (the module notes).
const MOMENTS: [&str; 17] = ["checked", "surveyed", "found", "no-ffmpeg", "copy-25", "copy-50", "copy-75", "movies", "movies-50", "demos", "demos-50",
                             "refused", "stopped", "failed", "booting", "still-looking", "missed"];

/// The setup's pages, in order (the module notes).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Page {
    /// what Reloaded needs, and what the setup does
    Welcome,
    /// the disc: Browse, or a drop, and its check
    Disc,
    /// where the game's files go
    Folder,
    /// ffmpeg, for the movies and demos
    Ffmpeg,
    /// the copy, the movies' and the launcher's conversions
    Copy,
    /// what was done, and Play
    Done,
}

impl Page {
    /// The pages in order.
    const ALL: [Page; 6] = [Page::Welcome, Page::Disc, Page::Folder, Page::Ffmpeg, Page::Copy, Page::Done];

    /// Its name: its shot's and BF_TEST_SETUP's.
    fn name(self) -> &'static str {
        match self {
            Page::Welcome => "welcome",
            Page::Disc => "disc",
            Page::Folder => "folder",
            Page::Ffmpeg => "ffmpeg",
            Page::Copy => "copy",
            Page::Done => "done",
        }
    }

    /// Its place, from 1.
    fn step(self) -> usize {
        Page::ALL.iter().position(|p| *p == self).unwrap_or(0) + 1
    }
}

/// Work on a thread of its own, and its answer once there is one: what the work gave, or, when it
/// panicked, a line that says so (`unexpected`: the panic said its own where the run's lines go).
struct Job<T>(Arc<Mutex<Option<Result<T, String>>>>);

/// What a page says of work that panicked on its thread (`Job`), with where the panic's own words are
/// (`said`, play_release.rs `said_where`): "(said on the console)" in a debug build, "(said in
/// logs\latest.log beside bf_play.exe)" in a release build, which has no console (#833); nothing more when
/// a release build has no log. Reloaded's own words.
fn unexpected(said: Option<String>) -> String {
    match said {
        Some(w) => format!("Reloaded met an error it didn't expect (said {w})"),
        None => "Reloaded met an error it didn't expect".into(),
    }
}

impl<T: Send + 'static> Job<T> {
    /// Starts `work` on a thread.
    fn start(work: impl FnOnce() -> T + Send + 'static) -> Job<T> {
        let slot = Arc::new(Mutex::new(None));
        let answer = slot.clone();
        std::thread::spawn(move || {
            let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)).map_err(|_| unexpected(super::release::said_where()));
            *answer.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(got);
        });
        Job(slot)
    }

    /// The answer, once, when it is there.
    fn take(&self) -> Option<Result<T, String>> {
        self.0.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).take()
    }

    /// The answer (`take`'s) when it comes within `wait`, looked for every few milliseconds; None when it
    /// takes longer, and `take` gives it once it is there (#1026).
    fn wait(&self, wait: Duration) -> Option<Result<T, String>> {
        let until = Instant::now() + wait;
        loop {
            match self.take() {
                None if Instant::now() < until => std::thread::sleep(Duration::from_millis(5)),
                answer => return answer,
            }
        }
    }
}

/// `work`'s answer, done on a thread of its own (`Job`), or None when it takes longer than `wait` (#873,
/// #1026: a look at a folder on a network share that can't be reached holds its thread some 21 s, and the
/// window's thread waits for none that long). A thread that takes long is left to end by itself.
fn within<T: Send + 'static>(wait: Duration, work: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    Job::start(work).wait(wait)?.ok()
}

/// Why the setup came up.
#[derive(Clone, Debug, PartialEq)]
enum Came {
    /// the boot found no game files
    Missing,
    /// the boot found no game files, and the saves' install file names the folder a setup put them in
    /// (#801's review: a returning player whose drive is unplugged): that folder
    Gone { folder: PathBuf },
    /// the boot found them, and they didn't read: the data folder and `Game::load`'s error
    Unreadable { data: PathBuf, error: String },
    /// an image was named on the command line: with the game's folder when the files are there already
    Named { present: Option<PathBuf> },
    /// OPTIONS' Game Folder (#801, play_settings_menu.rs): the game's files, in `current`, copied from the
    /// disc into another folder while the menu is up (`open_change`)
    Change { current: PathBuf },
    /// the boot's thread stopped without an answer (#1027, `stopped`), with an error in `why`'s words: the
    /// page says so, and has Quit alone
    Stopped { why: String },
}

/// How the folder on the third page was chosen, which the page says under it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum How {
    /// `game` beside the exe (game_dir.rs `default_home`)
    Default,
    /// picked with Browse; `made`: a `SUBFOLDER` in the folder picked (`game_folder_in`), and `there`: that
    /// `SUBFOLDER` was there already when it was picked, so the page doesn't call it new (#828)
    Picked { made: bool, there: bool },
    /// BF_GAME_DIR names it: Browse is off, as the run reads that folder whatever is chosen
    Hook,
    /// the folder an earlier setup chose (the install file's `GameFiles`)
    Remembered,
}

/// What a Browse is for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Pick {
    /// the disc's image (an .iso)
    Image,
    /// a folder the disc was copied into
    DiscFolder,
    /// the folder the game's files go in
    Folder,
}

/// Sizes of what a conversion is to make in a folder (`survey`): how many, the frames ffmpeg writes, the
/// bytes (about), and how many are there already.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
struct Sizes {
    /// the movies or parts to make
    count: usize,
    /// their frames (the videos')
    frames: u64,
    /// their bytes, about
    bytes: u64,
    /// the ones there already
    kept: usize,
}

/// Why the third page refuses a folder (`survey`), each with its words (`lines`).
#[derive(Clone, Debug, PartialEq)]
enum Refusal {
    /// in a cargo build's folder or kept with the builds (play_import.rs `with_builds`)
    Builds,
    /// Windows doesn't let Reloaded write there: its words, and whether the folder is one of Windows' own
    /// (Program Files, the Windows folder: `system_folder`)
    CantWrite { why: String, system: bool },
    /// nothing of the path is there: a drive that isn't
    NoDrive,
    /// a file where the folder, or a folder on the way to it, would be
    File { at: PathBuf },
    /// the folder the disc was copied into, or the image's own (bf_viewer::import `Failure::IntoItself`)
    IntoItself,
    /// the drive hasn't the room for the game's files: the bytes needed (with the import's margin) and free
    NoSpace { need: u64, free: u64 },
    /// OPTIONS' Game Folder: the folder the game's files are in now, a folder in it or one that holds it
    /// (`nesting`, #825)
    InUse(Nest),
    /// another of the import's refusals, in its words
    Other(Vec<(Kind, String)>),
    /// the look itself met an error it didn't expect (its thread panicked: `Job`'s line, `unexpected`), so
    /// whether the folder will do isn't known (#829: the page waited on it without end)
    Failed(String),
}

impl Refusal {
    /// What the page says: what is wrong, then what to do (Reloaded's own words).
    fn lines(&self) -> Vec<(Look, String)> {
        // (#801's review: not Documents, which OneDrive may hold)
        let choose = "Choose another folder: C:\\Games, say, or a folder on another drive.";
        match self {
            Refusal::Builds => vec![
                (Look::Bad, "That folder is kept with Reloaded's builds".into()),
                (Look::Text, "It is in a folder cargo builds Reloaded into, so every build would read the game's files from it. Choose another folder.".into()),
            ],
            Refusal::CantWrite { why, system: true } => vec![
                (Look::Bad, "Windows keeps that folder for installed programs".into()),
                (Look::Text, format!("Programs can't write under Program Files or the Windows folder without an administrator's rights. {choose}")),
                (Look::Note, format!("Windows said: {why}")),
            ],
            Refusal::CantWrite { why, system: false } => vec![
                (Look::Bad, "Reloaded can't write in that folder".into()),
                (Look::Text, format!("Windows didn't let it write a file there. {choose}")),
                (Look::Note, format!("Windows said: {why}")),
            ],
            Refusal::NoDrive => vec![
                (Look::Bad, "That drive isn't there".into()),
                (Look::Text, "No part of that folder's path is there: a drive that isn't plugged in, or a letter no drive has. Choose another folder.".into()),
            ],
            Refusal::File { at } => vec![
                (Look::Bad, "A file is in the way".into()),
                (Look::Text, "There is a file where the folder would be:".into()),
                (Look::Path, game_dir::shown(at)),
            ],
            Refusal::IntoItself => vec![
                (Look::Bad, "That is where your copy of the disc is".into()),
                (Look::Text, "The game's files can't go into the folder the disc was copied into, where the copy would write over what it reads. Choose another folder.".into()),
            ],
            Refusal::NoSpace { need, free } => vec![
                (Look::Bad, "Not enough room on that drive".into()),
                (Look::Text, format!("The game's files need {} free on the drive (with a little to spare), and it has {}. Free some room, or choose a \
                                      folder on another drive.", disc::gb(*need), disc::gb(*free))),
            ],
            Refusal::InUse(Nest::Same) => vec![
                (Look::Bad, "That is the folder the game's files are in now".into()),
                (Look::Text, "Choose another folder for them.".into()),
            ],
            Refusal::InUse(Nest::Inside) => vec![
                (Look::Bad, "That folder is in the one the game's files are in now".into()),
                (Look::Text, "The folder they are in now is left as it is after the copy, and deleting it to free its space would delete the new \
                              copy with it. Choose a folder outside it.".into()),
            ],
            Refusal::InUse(Nest::Holds) => vec![
                (Look::Bad, "That folder holds the one the game's files are in now".into()),
                (Look::Text, "The new copy would be made around the old one, and the two would mix. Choose a folder that doesn't hold it.".into()),
            ],
            Refusal::Other(lines) => from_kinds(lines, Look::Bad),
            Refusal::Failed(why) => vec![
                (Look::Bad, "Reloaded couldn't look at that folder".into()),
                (Look::Note, why.clone()),
                (Look::Text, "Choose another folder, or choose this one again to look again.".into()),
            ],
        }
    }
}

/// What the third page found of a folder (`survey`, on a thread): for the disc it was made with, whether
/// it is refused, and the import's plan there with the conversions' sizes.
#[derive(Clone, Debug)]
struct Survey {
    /// the disc it was made for, as it was chosen (`Setup::source`, which `surveyed` matches it by; `poll`
    /// puts it in): not always the check's `Report::source`, which names a copy's root for its `data`
    /// folder (bf_viewer::import `open_folder`, #829)
    source: PathBuf,
    /// the folder
    folder: PathBuf,
    /// why it can't be used
    refused: Option<Refusal>,
    /// the import's plan there: the files to copy and the ones there, the room (bf_viewer::import `survey`)
    plan: Option<Plan>,
    /// the movies to convert there (movies.rs `plan`)
    movies: Sizes,
    /// the launcher's parts to make there (demos.rs `plan`)
    demos: Sizes,
    /// the disc as chosen has neither the disc's movies nor its launcher, as a copy Reloaded made hasn't
    /// (bf_viewer::import `Report`), so there is nothing to convert, whatever the folder holds (#840: the
    /// ffmpeg page said they were all in the folder already)
    nothing_to_convert: bool,
    /// whether the folder is in OneDrive (`cloud`)
    cloud: bool,
}

/// Looks at `folder` for the disc of `report` (the third page's check, on a thread; the module notes): for
/// OPTIONS' Game Folder, the folder the game's files are in now (`current`), one in it or one that holds
/// it (`nesting`, #825); kept with the builds; not writable (bf_viewer::import `can_write`: a probe file
/// written in the folder and taken away; when the folder isn't there yet, the folders missing from its
/// path made under the nearest that is, the probe written in the last, then the probe and only the
/// folders it made taken away, so nothing is left before the copy: #801's review); then the import's own
/// look (its `survey`: the disc's own folder, the room for the files, what an earlier copy left), then
/// what the movies and the launcher would make there (their plans, from the disc opened again: their
/// headers only).
fn survey(report: &Report, folder: &Path, fresh: bool, current: Option<&Path>) -> Survey {
    let mut s = Survey { source: report.source.clone(), folder: folder.to_path_buf(), refused: None, plan: None, movies: Sizes::default(),
                         demos: Sizes::default(), nothing_to_convert: report.movies == 0 && !report.launcher, cloud: cloud(folder) };
    if let Some(nest) = current.and_then(|c| nesting(folder, c)) {
        s.refused = Some(Refusal::InUse(nest));
        return s;
    }
    if import::with_builds(folder) {
        s.refused = Some(Refusal::Builds);
        return s;
    }
    if let Err((at, e)) = disc::can_write(folder) {
        s.refused = Some(match e.kind() {
            std::io::ErrorKind::NotADirectory => Refusal::File { at },
            std::io::ErrorKind::NotFound => Refusal::NoDrive,
            _ => Refusal::CantWrite { why: e.to_string(), system: system_folder(folder) },
        });
        return s;
    }
    match disc::survey(report, folder, fresh) {
        Ok(plan) => s.plan = Some(plan),
        Err(Failure::IntoItself { .. }) => s.refused = Some(Refusal::IntoItself),
        Err(Failure::NoSpace { need, free, .. }) => s.refused = Some(Refusal::NoSpace { need, free }),
        Err(other) => s.refused = Some(Refusal::Other(other.lines())),
    }
    if s.refused.is_some() {
        return s;
    }
    let names = movies::names(&folder.join(DATA)).unwrap_or_default();
    if let Ok(mut d) = disc::open(&report.source) {
        let m = movies::plan(&mut d, folder, &names);
        s.movies = Sizes { count: m.convert.len(), frames: m.convert.iter().fold(0, |sum, x| sum.saturating_add(x.frames)), bytes: m.need, kept: m.kept.len() };
        if let Ok(Some(p)) = demos::plan(&mut d, folder) {
            s.demos = Sizes { count: p.make.len() + usize::from(p.config.is_some()), frames: p.make.iter().fold(0, |sum, x| sum.saturating_add(x.frames())),
                              bytes: p.need(true), kept: p.kept.len() };
        }
    }
    s
}

/// A path as the names it is made of, for comparing two (`under`, `nesting`; #825): absolute
/// (`std::path::absolute`: from the working folder, `.` and `..` worked out, `/` read as `\` on Windows),
/// its drive or share without a `\\?\` prefix's difference (`\\?\C:\x` is `C:\x`, `\\?\UNC\server\share`
/// is `\\server\share`: `fs::canonicalize` gives the long forms), a trailing separator making none
/// (`Path::components`), and each name in one case (`fold`). Nothing read from the disk. Reloaded's own.
fn names(path: &Path) -> Vec<String> {
    use std::path::{Component, Prefix};
    let path = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    let mut out = Vec::new();
    // (the names a `..` may take away: not the drive's)
    let mut base = 0;
    for part in path.components() {
        match part {
            Component::Prefix(p) => {
                out.push(match p.kind() {
                    Prefix::Disk(d) | Prefix::VerbatimDisk(d) => format!("{}:", char::from(d).to_ascii_uppercase()),
                    Prefix::UNC(server, share) | Prefix::VerbatimUNC(server, share) => format!(r"\\{}\{}", fold(server), fold(share)),
                    Prefix::Verbatim(name) => format!(r"\\?\{}", fold(name)),
                    Prefix::DeviceNS(name) => format!(r"\\.\{}", fold(name)),
                });
                base = out.len();
            }
            Component::RootDir | Component::CurDir => {}
            Component::ParentDir => {
                if out.len() > base {
                    out.pop();
                }
            }
            Component::Normal(name) => out.push(fold(name)),
        }
    }
    out
}

/// A name in the one case Windows compares names in: upper case, as NTFS compares them (its upcase
/// table), so `Games` and `GAMES` are one folder. On every system: Reloaded's first release is Windows
/// only (#763), and where names differ only in case this takes them for one, which at worst refuses a
/// folder (`nesting`).
fn fold(name: &std::ffi::OsStr) -> String {
    name.to_string_lossy().chars().flat_map(char::to_uppercase).collect()
}

/// `path` as the system finds it (#825): `fs::canonicalize` of the nearest folder of it that is there,
/// which follows a symbolic link, a junction, a `subst` drive or a short name to the folder it leads to,
/// then the rest of the path (not there yet) after it. The path as it is when none of it is there. A
/// share stays a share: a path through one (`\\server\share\...`, or a drive mapped to one) comes back
/// as `\\?\UNC\server\share\...`, never as the folder the share is of. So a path to a folder of this PC
/// through a share (`\\localhost\C$\Games\...`, or a share of `C:\Games`) isn't taken for that folder,
/// and one in or around the folder in use that way isn't caught (#825's review). Reads the disk, so a
/// page doesn't ask it as it is drawn: the survey's thread does, and `start_copy` once (`nesting`).
fn real(path: &Path) -> PathBuf {
    let path = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    let mut rest = Vec::new();
    let mut at = path.as_path();
    loop {
        if let Ok(found) = std::fs::canonicalize(at) {
            return rest.iter().rev().fold(found, |p, name| p.join(name));
        }
        match (at.parent(), at.file_name()) {
            (Some(up), Some(name)) => {
                rest.push(name.to_os_string());
                at = up;
            }
            _ => return path,
        }
    }
}

/// How a folder lies to the folder the game's files are in now (OPTIONS' Game Folder, #825: `nesting`,
/// `Refusal::InUse`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Nest {
    /// it is that folder
    Same,
    /// it is in that folder (`<old>\data` picked gives `<old>\data\Brute Force`): the last page says the
    /// old folder may be deleted, which would delete the new copy with it
    Inside,
    /// it holds that folder: the new copy would be made around the old one
    Holds,
}

/// How the path of names `folder` lies to `current` (`names`): the same, in it, holding it, or apart
/// (None). Name by name, so `...\Brute Force Two` isn't in `...\Brute Force`; an empty path is in nothing.
fn nest_of(folder: &[String], current: &[String]) -> Option<Nest> {
    if folder.is_empty() || current.is_empty() {
        return None;
    }
    match (folder.starts_with(current), current.starts_with(folder)) {
        (true, true) => Some(Nest::Same),
        (true, false) => Some(Nest::Inside),
        (false, true) => Some(Nest::Holds),
        (false, false) => None,
    }
}

/// How `folder` lies to `current`, the folder the game's files are in now (#825): by the paths' names
/// (`names`: any case, `/` or `\`, a trailing separator, a `\\?\` prefix), then as the system finds them
/// (`real`), so a path that looks apart but leads into it through a link or a `subst` drive is caught,
/// and so is one that looks inside it but leads out (refused too: the player sees it in the old folder).
/// None when both find them apart (a path through a share to this PC's folder too: `real`). Reads the
/// disk: the survey's thread asks it, and `start_copy` once as the copy starts (`nesting_soon`).
fn nesting(folder: &Path, current: &Path) -> Option<Nest> {
    nest_of(&names(folder), &names(current)).or_else(|| nest_of(&names(&real(folder)), &names(&real(current))))
}

/// `nesting` for the window's thread (#1026): by the system's view of the folders, or by their names alone
/// when that look takes longer than `LOOK_SOON` (a network share that can't be reached; the survey's thread
/// looked at both before Next could be pressed).
fn nesting_soon(folder: &Path, current: &Path) -> Option<Nest> {
    let (f, c) = (folder.to_path_buf(), current.to_path_buf());
    within(LOOK_SOON, move || nesting(&f, &c)).unwrap_or_else(|| nest_of(&names(folder), &names(current)))
}

/// Whether `path` is `dir` or in it, by their names (`names`: in any case, `/` or `\`, a trailing
/// separator or a `\\?\` prefix making no difference). Nothing read from the disk: the pages ask it as
/// they are drawn.
fn under(path: &Path, dir: &Path) -> bool {
    matches!(nest_of(&names(path), &names(dir)), Some(Nest::Same | Nest::Inside))
}

/// Whether two paths name one folder, by their names (`under` both ways).
fn same_folder(a: &Path, b: &Path) -> bool {
    under(a, b) && under(b, a)
}

/// Whether the folder page offers "Use the usual place" (`usual`, game_dir.rs `default_home`): not when it
/// is the folder chosen already, nor, for OPTIONS' Game Folder, when it is the folder in use (`current`),
/// holds it or is in it, which the survey always refuses (`Refusal::InUse`; #825's review: with the files
/// in `game\Brute Force`, `game` was offered and refused as holding them). By the names alone (`nest_of`),
/// as the page asks it each time it is drawn: a link into the folder in use is the survey's to refuse.
fn offers_usual(usual: &Path, chosen: Option<&Path>, current: Option<&Path>) -> bool {
    chosen.is_none_or(|f| !same_folder(f, usual)) && current.is_none_or(|c| nest_of(&names(usual), &names(c)).is_none())
}

/// Whether `folder` is one of Windows' own (Program Files, the Windows folder: the environment's
/// `ProgramFiles`, `ProgramFiles(x86)`, `ProgramW6432` and `SystemRoot`), where a program can't write
/// without an administrator's rights: the refusal says so.
fn system_folder(folder: &Path) -> bool {
    ["ProgramFiles", "ProgramFiles(x86)", "ProgramW6432", "SystemRoot"].iter()
        .filter_map(|v| std::env::var_os(v).filter(|d| !d.is_empty())).any(|d| under(folder, Path::new(&d)))
}

/// Whether `folder` is in OneDrive (the environment's `OneDrive`, `OneDriveConsumer`,
/// `OneDriveCommercial`): the page warns that its files would be uploaded, and read back from the cloud
/// when OneDrive keeps them online only.
fn cloud(folder: &Path) -> bool {
    ["OneDrive", "OneDriveConsumer", "OneDriveCommercial"].iter()
        .filter_map(|v| std::env::var_os(v).filter(|d| !d.is_empty())).any(|d| under(folder, Path::new(&d)))
}

/// The game's folder for a folder the player picked (Reloaded's own rule): the folder itself when it is
/// empty (or can't be listed: the survey says why), or holds a copy already (`data\common.tgz`,
/// `default.xbe` or the import's manifest); else a new folder `SUBFOLDER` in it, so the copy doesn't mix
/// with what it holds. With whether it is the new folder.
fn game_folder_in(picked: &Path) -> (PathBuf, bool) {
    let copy = picked.join(DATA).join(KEY).is_file() || picked.join("default.xbe").is_file() || picked.join(disc::MANIFEST).is_file();
    let empty = std::fs::read_dir(picked).map_or(true, |mut d| d.next().is_none());
    if copy || empty { (picked.to_path_buf(), false) } else { (picked.join(SUBFOLDER), true) }
}

/// A message's lines (game_dir.rs `Kind`) as a page's: its title as `title` (a refusal's `Bad`), a sentence
/// a sentence, a path a path, a note a note, a warning a warning; the console's own lines left out.
fn from_kinds(lines: &[(Kind, String)], title: Look) -> Vec<(Look, String)> {
    lines.iter().filter(|(k, _)| k.on_screen()).map(|(k, t)| (match k {
        Kind::Title => title,
        Kind::Path | Kind::Place => Look::Path,
        Kind::Note | Kind::Console => Look::Note,
        Kind::Warn => Look::Warn,
        Kind::Text | Kind::Drop => Look::Text,
    }, t.clone())).collect()
}

/// The copy's steps, in the order the import's thread takes them (play_import.rs `Running`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Stage {
    /// the game's files
    Files,
    /// the movies (#764)
    Movies,
    /// the Game Demos launcher (#790)
    Demos,
}

/// What the copy is to do, for its bar and its time left (`pace`): the bytes to copy, the movies' frames,
/// the launcher's videos' frames, and whether the launcher has parts to make.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
struct Work {
    /// the bytes to copy
    bytes: u64,
    /// the movies' frames (0 without ffmpeg)
    movie_frames: u64,
    /// the launcher's videos' frames (0 without ffmpeg)
    demo_frames: u64,
    /// whether the launcher has parts to make
    parts: bool,
}

/// Where the copy is in its step (`now_of`): the step, how far through it (0 to 1), its units done and in
/// all (bytes, or frames), and the seconds it has run.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Now {
    /// the step
    stage: Stage,
    /// how far through it
    share: f32,
    /// its units done (bytes or frames)
    done: u64,
    /// its units in all
    total: u64,
    /// the seconds it has run
    elapsed: f64,
}

/// The bar's share of the whole copy and the seconds left, for `work` and where it is (`now`): each step
/// weighs what it is guessed to take at the fits (`COPY_RATE`, `FRAME_RATE`, `DEMO_RATE`, `PARTS_TIME`), so
/// the bar moves at one pace through the three; the time left is the step's units left at the rate it has
/// gone (once it has run `TIMED_AFTER`), the later steps' at their fits: the movies at `frames`' rate when
/// they have timed ffmpeg, the launcher's videos at the slower of that and `DEMO_RATE` (they convert slower
/// than the movies). None while the step hasn't been timed.
fn pace(work: &Work, now: &Now, frames: Option<f64>) -> (f32, Option<f64>) {
    let parts = if work.parts { PARTS_TIME } else { 0.0 };
    let weight = [work.bytes as f64 / COPY_RATE, work.movie_frames as f64 / FRAME_RATE, work.demo_frames as f64 / DEMO_RATE + parts];
    let total: f64 = weight.iter().sum();
    let at = now.stage as usize;
    let share = if total <= 0.0 { now.share } else { ((weight[..at].iter().sum::<f64>() + weight[at] * now.share as f64) / total) as f32 };
    let timed = (now.elapsed >= TIMED_AFTER && now.done > 0).then(|| now.done as f64 / now.elapsed);
    let left = match (now.stage, timed) {
        // (the launcher's parts without a video: a few seconds, timed or not)
        (Stage::Demos, _) if now.total == 0 => Some(parts * (1.0 - now.share as f64)),
        (_, None) => None,
        (stage, Some(rate)) => {
            let here = now.total.saturating_sub(now.done) as f64 / rate;
            let movies = if stage == Stage::Files { frames.unwrap_or(FRAME_RATE) } else { rate };
            let videos = work.demo_frames as f64 / movies.min(DEMO_RATE) + parts;
            Some(here + match stage {
                Stage::Files => work.movie_frames as f64 / movies + videos,
                Stage::Movies => videos,
                Stage::Demos => 0.0,
            })
        }
    };
    (share.clamp(0.0, 1.0), left)
}

/// The time left in words: "Working out the time left..." before it is known, then about how many
/// minutes (Reloaded's own words).
fn time_left(seconds: Option<f64>) -> String {
    match seconds {
        None => "Working out the time left...".into(),
        Some(s) if s < 45.0 => "Less than a minute left".into(),
        Some(s) if s < 90.0 => "About a minute left".into(),
        Some(s) => format!("About {:.0} minutes left", s / 60.0),
    }
}

/// Where the import's thread is (its `Status`): the step, `Now` but for its seconds, and the line under
/// the bar (the file, movie or part at hand, or the step's plan before its first).
fn now_of(status: &Status) -> (Stage, f32, u64, u64, String) {
    if status.converting_demos() {
        let line = status.demo.as_ref().map(|d| d.line()).or_else(|| status.demos.clone()).unwrap_or_default();
        return match &status.demo {
            Some(d) => (Stage::Demos, d.share(), d.done + d.frame.min(d.frames), d.total, line),
            None => (Stage::Demos, 0.0, 0, status.demo_frames.unwrap_or(0), line),
        };
    }
    if status.converting() {
        let line = status.movie.as_ref().map(|m| m.line()).or_else(|| status.movies.clone()).unwrap_or_else(|| "Looking for ffmpeg...".into());
        return match &status.movie {
            Some(m) => (Stage::Movies, m.share(), m.done + m.frame.min(m.frames), m.total, line),
            None => (Stage::Movies, 0.0, 0, status.movie_frames.unwrap_or(0), line),
        };
    }
    let line = status.progress.as_ref().map(|p| p.line()).or_else(|| status.plan.clone()).unwrap_or_else(|| "Checking the disc...".into());
    match &status.progress {
        Some(p) => (Stage::Files, p.share(), p.done, p.total, line),
        None => (Stage::Files, 0.0, 0, status.copy_bytes.unwrap_or(0), line),
    }
}

/// The copy's pace as it goes: the work, the step seen last and since when, ffmpeg's rate once the movies
/// have timed it, and the bar's share so far (it never goes back: a step's estimate may grow as it is
/// planned).
#[derive(Clone, Debug)]
struct Pace {
    /// what the copy is to do
    work: Work,
    /// the step seen last, and when it began
    stage: (Stage, Instant),
    /// ffmpeg's frames a second, as the movies went
    frames: Option<f64>,
    /// the bar's share so far
    best: f32,
}

impl Pace {
    /// A copy that is starting, to do `work`.
    fn new(work: Work) -> Pace {
        Pace { work, stage: (Stage::Files, Instant::now()), frames: None, best: 0.0 }
    }

    /// The copy page's live lines for the thread's `status` (`Live`).
    fn live(&mut self, status: &Status) -> Live {
        // (the thread's plans, once made, over the survey's guesses)
        if let Some(bytes) = status.copy_bytes {
            self.work.bytes = bytes;
        }
        if let Some(frames) = status.movie_frames {
            self.work.movie_frames = frames;
        }
        if let Some(frames) = status.demo_frames {
            self.work.demo_frames = frames;
        }
        let (stage, share, done, total, detail) = now_of(status);
        if stage != self.stage.0 {
            self.stage = (stage, Instant::now());
        }
        let elapsed = self.stage.1.elapsed().as_secs_f64();
        let now = Now { stage, share, done, total, elapsed };
        if stage == Stage::Movies && elapsed >= TIMED_AFTER && done > 0 {
            self.frames = Some(done as f64 / elapsed);
        }
        let (bar, left) = pace(&self.work, &now, self.frames);
        self.best = self.best.max(bar);
        let step = match stage {
            Stage::Files => "Step 1 of 3: copying the game's files",
            Stage::Movies => "Step 2 of 3: converting the movies",
            Stage::Demos => "Step 3 of 3: converting the Game Demos launcher",
        };
        Live { step: step.into(), share: self.best, detail, left: time_left(left) }
    }
}

/// A BF_TEST_SETUP step's act (`parse_step`).
#[derive(Clone, Debug, PartialEq)]
enum Do {
    /// a key pressed, with Shift held or not
    Key(KeyCode, bool),
    /// a pad's button pressed
    Pad(GamepadButton),
    /// a button pressed with the mouse
    Click(&'static str),
    /// the mouse come onto a button
    Hover(&'static str),
    /// the window saved, under this name
    Shot(String),
    /// a file or folder dropped on the window
    Drop(PathBuf),
    /// the run ended
    Quit,
}

/// When a BF_TEST_SETUP step fires (`parse_step`), besides the setup being idle and `STEP_GAP` frames on.
#[derive(Clone, Debug, PartialEq)]
enum When {
    /// once the setup is idle and not copying
    Ready,
    /// at or after the setup's frame
    Frame(u32),
    /// once this page is up, or this event has been seen (while it copies too)
    Moment(&'static str),
}

/// A BF_TEST_SETUP step: `<act>[@<when>]` (the module notes), or what is wrong with it.
fn parse_step(text: &str) -> Result<(Do, When), String> {
    let text = text.trim();
    let (act, when) = match text.rsplit_once('@') {
        Some((act, when)) if !when.is_empty() && when.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') => {
            let when = when.to_ascii_lowercase();
            let when = match when.parse::<u32>() {
                Ok(n) => When::Frame(n),
                Err(_) => When::Moment(Page::ALL.iter().map(|p| p.name()).chain(MOMENTS).find(|m| *m == when)
                    .ok_or_else(|| format!("`{text}`: no moment `{when}` (a frame, a page: {}; or one of {})",
                                           Page::ALL.map(|p| p.name()).join(", "), MOMENTS.join(", ")))?),
            };
            (act.trim(), when)
        }
        _ => (text, When::Ready),
    };
    let lower = act.to_ascii_lowercase();
    let button = |id: &str| IDS.iter().copied().find(|i| *i == id).ok_or_else(|| format!("`{text}`: no button `{id}` (one of {})", IDS.join(", ")));
    let done = match lower.as_str() {
        "enter" => Do::Key(KeyCode::Enter, false),
        "space" => Do::Key(KeyCode::Space, false),
        "esc" | "escape" => Do::Key(KeyCode::Escape, false),
        "backspace" => Do::Key(KeyCode::Backspace, false),
        "tab" => Do::Key(KeyCode::Tab, false),
        "shift+tab" => Do::Key(KeyCode::Tab, true),
        "up" => Do::Key(KeyCode::ArrowUp, false),
        "down" => Do::Key(KeyCode::ArrowDown, false),
        "left" => Do::Key(KeyCode::ArrowLeft, false),
        "right" => Do::Key(KeyCode::ArrowRight, false),
        "pad:a" => Do::Pad(GamepadButton::South),
        "pad:b" => Do::Pad(GamepadButton::East),
        "pad:start" => Do::Pad(GamepadButton::Start),
        "pad:up" => Do::Pad(GamepadButton::DPadUp),
        "pad:down" => Do::Pad(GamepadButton::DPadDown),
        "pad:left" => Do::Pad(GamepadButton::DPadLeft),
        "pad:right" => Do::Pad(GamepadButton::DPadRight),
        "quit" => Do::Quit,
        _ => {
            if let Some(id) = lower.strip_prefix("click:") {
                Do::Click(button(id.trim())?)
            } else if let Some(id) = lower.strip_prefix("hover:") {
                Do::Hover(button(id.trim())?)
            } else if let Some(name) = act.strip_prefix("shot:").or_else(|| act.strip_prefix("SHOT:")) {
                let name: String = name.trim().chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).collect();
                if name.is_empty() {
                    return Err(format!("`{text}`: a shot needs a name"));
                }
                Do::Shot(name)
            } else if lower.starts_with("drop:") {
                Do::Drop(PathBuf::from(act[5..].trim()))
            } else {
                return Err(format!("`{text}`: not a step (a key, pad:<button>, click:<button>, hover:<button>, shot:<name>, drop:<path> or quit)"));
            }
        }
    };
    Ok((done, when))
}

/// BF_TEST_SETUP's steps (`parse_step`, separated by `;`), or the first wrong one's error.
fn parse_script(text: &str) -> Result<VecDeque<(Do, When)>, String> {
    text.split(';').filter(|s| !s.trim().is_empty()).map(parse_step).collect()
}

/// What the keyboard and the pads ask of a page.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Act {
    /// the focus up a row
    Up,
    /// down a row
    Down,
    /// left in its row
    Left,
    /// right in its row
    Right,
    /// to the next button (Tab)
    Tab,
    /// to the one before (Shift+Tab)
    BackTab,
    /// press the button in focus (Enter, Space, A)
    Choose,
    /// back, or cancel, or quit on the first page (Esc, Backspace, B)
    Back,
    /// the page's way on (START)
    Primary,
}

/// What the keys pressed this frame (`keys`) and the pads' buttons (`pads`) ask (the menus' keys,
/// play_menu.rs `read_from`: the arrows, Enter and Space, Esc and Backspace; the d-pad, A, B and START;
/// Tab and Shift+Tab, the focus's own).
fn acts(keys: Option<&ButtonInput<KeyCode>>, pads: &[&Gamepad]) -> Vec<Act> {
    let key = |k: &[KeyCode]| keys.is_some_and(|keys| keys.any_just_pressed(k.iter().copied()));
    let pad = |b: GamepadButton| pads.iter().any(|p| p.just_pressed(b));
    let shift = keys.is_some_and(|k| k.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]));
    let mut out = Vec::new();
    for (asked, act) in [
        (key(&[KeyCode::Tab]) && !shift, Act::Tab),
        (key(&[KeyCode::Tab]) && shift, Act::BackTab),
        (key(&[KeyCode::ArrowUp]) || pad(GamepadButton::DPadUp), Act::Up),
        (key(&[KeyCode::ArrowDown]) || pad(GamepadButton::DPadDown), Act::Down),
        (key(&[KeyCode::ArrowLeft]) || pad(GamepadButton::DPadLeft), Act::Left),
        (key(&[KeyCode::ArrowRight]) || pad(GamepadButton::DPadRight), Act::Right),
        (key(&[KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Space]) || pad(GamepadButton::South), Act::Choose),
        (key(&[KeyCode::Escape, KeyCode::Backspace]) || pad(GamepadButton::East), Act::Back),
        (pad(GamepadButton::Start), Act::Primary),
    ] {
        if asked {
            out.push(act);
        }
    }
    out
}

/// The button the focus moves to from `at` for `act`, of buttons in `rows` (each one's row, 0 the body's
/// and 1 the bottom's, and whether it can be pressed): Tab and Shift+Tab through them all, round; Left and
/// Right within the row; Up and Down to the button at the same place in the other row, or within the row
/// when the other has none. A button that can't be pressed is passed by; with none to go to, it stays.
fn moved(rows: &[(u8, bool)], at: usize, act: Act) -> usize {
    let n = rows.len();
    if n == 0 {
        return at;
    }
    let at = at.min(n - 1);
    let ok = |i: usize| rows[i].1;
    let row = rows[at].0;
    let left = || (0..at).rev().find(|&i| rows[i].0 == row && ok(i)).unwrap_or(at);
    let right = || (at + 1..n).find(|&i| rows[i].0 == row && ok(i)).unwrap_or(at);
    match act {
        Act::Tab => (1..=n).map(|k| (at + k) % n).find(|&i| ok(i)).unwrap_or(at),
        Act::BackTab => (1..=n).map(|k| (at + n - k) % n).find(|&i| ok(i)).unwrap_or(at),
        Act::Left => left(),
        Act::Right => right(),
        Act::Up | Act::Down => {
            let target = if act == Act::Up { row.checked_sub(1) } else { row.checked_add(1) };
            let in_row: Vec<usize> = target.map(|t| (0..n).filter(|&i| rows[i].0 == t && ok(i)).collect()).unwrap_or_default();
            if in_row.is_empty() {
                return if act == Act::Up { left() } else { right() };
            }
            let place = (0..at).filter(|&i| rows[i].0 == row).count();
            in_row[place.min(in_row.len() - 1)]
        }
        Act::Choose | Act::Back | Act::Primary => at,
    }
}

/// The button START presses (`Act::Primary`), of a page's bottom row: the right-most that can be pressed, the
/// page's way on, but never Cancel or Cancel the copy (#801's review: START pressed during the copy, whose
/// only right-hand button is Cancel, stopped it).
fn way_on(nav: &[Button]) -> Option<&'static str> {
    nav.iter().rev().find(|b| b.enabled && b.right && !matches!(b.id, CANCEL | STOP)).map(|b| b.id)
}

/// "Install with winget" (`Setup::install`): winget running in its window, how it ended, or why it didn't
/// run.
enum Winget {
    /// running
    Running(std::process::Child),
    /// ended, with its exit code (None: killed) or the error of waiting for it
    Ended(Result<Option<i32>, String>),
    /// it didn't run: why
    NotRun(String),
}

/// Where the first page's Look again is (`Came::Gone`, `Setup::again`; #825: it gave no sign of working
/// when the boot came back at once).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Again {
    /// the boot it started is looking: the page says "Looking for the game's files...", Look again says
    /// "Looking...", and its buttons are off, as the last page's are while its Play's boot runs; after
    /// `LOOK_GRACE`, Next and Quit are on, to set the files up again without the answer (#873)
    Looking,
    /// the look found the files after `LOOK_GRACE`, so after the page had offered Next: the boot reads them,
    /// the page saying "Starting the game..." (a quicker one stays `Looking` while the boot reads, as before)
    Found,
    /// the boot came back without the files: the page says so under what is wrong
    Missed,
}

/// What the missing-folder page last found on the disk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GoneLook {
    /// no part of the folder's path is there
    NoDrive,
    /// some parent is there, but the folder isn't
    NoFolder,
    /// the folder is there without the key file
    NoFiles,
    /// the key file is there (the boot still has to read it)
    Files,
}

/// Looks for the folder and its key file (#830, the lookup's own test of a copy: its key file, game_dir.rs).
fn look_gone(folder: &Path) -> GoneLook {
    if folder.join(DATA).join(KEY).is_file() {
        GoneLook::Files
    } else if folder.is_dir() {
        GoneLook::NoFiles
    } else if folder.ancestors().skip(1).filter(|a| !a.as_os_str().is_empty()).any(|a| a.is_dir()) {
        GoneLook::NoFolder
    } else {
        GoneLook::NoDrive
    }
}

/// The missing-folder page's last answer and its next look, if under way (#830).
#[derive(Default)]
struct GoneCheck {
    /// the last answer, absent until the first look ends
    answer: Option<GoneLook>,
    /// the look under way, even if the disk never answers
    job: Option<Job<GoneLook>>,
    /// when the last look started
    started: Option<Instant>,
}

impl GoneCheck {
    /// Starts at most one look at a time, and no more often than GONE_RECHECK.
    fn start(&mut self, now: Instant, work: impl FnOnce() -> GoneLook + Send + 'static) {
        if self.job.is_none() && self.started.is_none_or(|t| now.duration_since(t) >= GONE_RECHECK) {
            self.started = Some(now);
            self.job = Some(Job::start(work));
        }
    }

    /// Keeps the last answer while a look is under way, and retries after a panic.
    fn poll(&mut self) {
        if let Some(answer) = self.job.as_ref().and_then(Job::take) {
            self.job = None;
            match answer {
                Ok(look) => {
                    if self.answer != Some(look) {
                        println!("setup: the missing game folder: {look:?}");
                    }
                    self.answer = Some(look);
                }
                Err(why) => println!("setup: the missing-folder check failed: {why}"),
            }
        }
    }
}

/// Whether the choice of a folder was kept for the next start (`remember`), for the last page.
#[derive(Clone, Debug, PartialEq)]
enum Remembered {
    /// written into this install file
    Saved(PathBuf),
    /// the folder is `game` beside the exe, which the lookup finds by itself
    Default,
    /// BF_GAME_DIR names it: nothing is written
    Hook,
    /// the run has no saves folder (a test run without BF_SAVES_DIR)
    NoSaves,
    /// the install file's save was refused: why
    Failed(String),
}

/// BF_IMPORT_SHOTS' shots: where they go, the ones waiting, the frame the next may be saved at, the last
/// one's, and the frame a run that ends with a refusal quits at.
struct Shots {
    /// the folder
    dir: PathBuf,
    /// how many have been saved (the next's number is one more)
    count: u32,
    /// the ones waiting, by name
    waiting: VecDeque<String>,
    /// the frame the next may be saved at
    next: u32,
    /// the frame the last was saved at
    last: Option<u32>,
    /// the frame a run that ends with a refusal quits at
    quit: Option<u32>,
}

impl Shots {
    /// A shot to save, `SHOTS_GAP` frames from `frame` at the soonest.
    fn note(&mut self, name: &str, frame: u32) {
        self.waiting.push_back(name.to_string());
        self.next = self.next.max(frame + SHOTS_GAP);
    }

    /// Whether every shot is saved and read back (`SHOTS_QUIT` frames after the last).
    fn settled(&self, frame: u32) -> bool {
        self.waiting.is_empty() && self.last.is_none_or(|l| frame >= l + SHOTS_QUIT)
    }
}

/// The setup, while it is up (a resource; play_game_files.rs `wait` runs it each frame, `run`).
#[derive(Resource)]
pub struct Setup {
    /// the frames it has been up for
    frames: u32,
    /// the front end's screen it is drawn on (play_menu.rs `Ui::screen`)
    screen: Entity,
    /// the page up
    page: Page,
    /// why it came up
    came: Came,
    /// the disc chosen: its image or folder
    source: Option<PathBuf>,
    /// its check, under way
    check: Option<Job<Result<Report, Failure>>>,
    /// its check's answer
    report: Option<Result<Report, Failure>>,
    /// the folder the game's files go in, and how it was chosen
    folder: Option<(PathBuf, How)>,
    /// its survey, under way: the disc's source and the folder it looks at, which a survey that panicked
    /// is kept for (`poll`, #829)
    surveying: Option<(PathBuf, PathBuf, Job<Survey>)>,
    /// its survey's answer (for the disc and folder it names)
    survey: Option<Survey>,
    /// the last look for ffmpeg's answer
    ffmpeg: Option<Result<movies::Ffmpeg, movies::NoFfmpeg>>,
    /// a look for ffmpeg under way
    looking: Option<Job<Result<movies::Ffmpeg, movies::NoFfmpeg>>>,
    /// when the last look began
    looked: Option<Instant>,
    /// "Install with winget"
    winget: Option<Winget>,
    /// a Browse dialog under way
    picking: Option<(Pick, Job<Option<PathBuf>>)>,
    /// the game's folder for the folder picked, being looked at (`picked`, #1026): the folder, whether it is
    /// a new `SUBFOLDER` and whether that is there already (`How::Picked`)
    looking_at: Option<Job<(PathBuf, bool, bool)>>,
    /// OPTIONS' Game Folder's disc, named by the import manifest, when it took longer than `LOOK_SOON` to
    /// answer (`open_change`, #1026): filled in when it does, unless a disc was chosen meanwhile
    finding_disc: Option<Job<Option<PathBuf>>>,
    /// a Browse whose window couldn't be used, its thread having panicked: what it was for and `Job`'s
    /// line (#840: the panic was taken as a cancelled pick, without a word), said on that page until the
    /// next Browse, choice or page
    pick_failed: Option<(Pick, String)>,
    /// BF_TEST_PICK's picks to come
    picks: Option<VecDeque<String>>,
    /// the copy, once started (kept when it ends: the pages read its end)
    copy: Option<Running>,
    /// the thread's status, read this frame
    status: Option<Status>,
    /// a copy on this setup has put the files in
    copied: bool,
    /// the copy was cancelled ("Cancel the copy" under the question Cancel asks)
    cancelled: bool,
    /// the copy page asks "Cancel the copy?" (Cancel, Esc, B on it; #801's review: no one press stops it)
    asking: bool,
    /// whether the folder was kept for the next start
    remembered: Option<Remembered>,
    /// the copy's pace
    pace: Pace,
    /// the page as drawn, and what it shows
    drawn: Option<(Content, Drawn)>,
    /// the page `drawn` is (`press` takes a button of the page up only)
    drawn_page: Option<Page>,
    /// the frame it was drawn at
    drawn_at: u32,
    /// the button in focus, by id (None: the page's own, `default_focus`)
    focus: Option<&'static str>,
    /// a button BF_TEST_SETUP's `click:` set `Pressed`, let go of over it at the start of the next frame
    clicked: Option<Entity>,
    /// the window's drops read so far
    drops: EventCursor<FileDragAndDrop>,
    /// a test run (play_settings.rs `private_run`): no dialog, no winget
    private: bool,
    /// a test run without BF_TEST_SETUP: the setup goes on by itself (the module notes)
    auto: bool,
    /// BF_TEST_SETUP's steps to come
    script: VecDeque<(Do, When)>,
    /// the frame of the last step (BF_TEST_SETUP's, or the setup's own going on)
    stepped: u32,
    /// the moments seen (pages and events: the module notes)
    seen: Vec<&'static str>,
    /// BF_IMPORT_SHOTS'
    shots: Option<Shots>,
    /// BF_TEST_IMPORT_WAIT's frames
    press: Option<u32>,
    /// the frame the last page came up at
    done_at: Option<u32>,
    /// a run going on by itself has pressed Browse on the folder's page (BF_TEST_PICK's pick, `auto_step`)
    browsed: bool,
    /// Play was pressed (on the last page, on the first with the files there, or on the copy's once they
    /// are in), or Look again: the boot runs again behind the page
    booting: bool,
    /// the first page's Look again (`Came::Gone`): its boot under way, or come back without the files
    again: Option<Again>,
    /// when Look again was pressed, while its look has not answered (`Again::Looking`: `LOOK_GRACE`)
    asked_at: Option<Instant>,
    /// the missing-folder page's last disk check and any check under way
    gone_check: GoneCheck,
    /// what `run` hands play_menu.rs this frame (the boot, or the start with the files there)
    leaving: Option<Screen>,
    /// the last page's tick box, Check for new releases when Reloaded starts (#770; not on OPTIONS' Game
    /// Folder's): ticked as the settings' `game_files.check_updates` is when the setup opens (on, unless
    /// the player's settings say off), and kept in them by Play (`keep_updates`). The check for a newer
    /// release waits until the setup is done (play_update.rs `step`), so it follows the tick
    updates: bool,
    /// the last page's tick box, Create a desktop shortcut (#849; not on OPTIONS' Game Folder's):
    /// ticked at first; on Play (`finish_extras`) it makes `Brute Force Reloaded.lnk` on the
    /// desktop pointing at the exe with the `.ico` the setup writes into the game folder
    shortcut: bool,
    /// BF_DATA_DIR is set and names a folder without the game's files, or with files that didn't read: the
    /// setup can't fill it (the copy goes into the game's folder, which that run doesn't read), so the
    /// first page says the trouble's own words (`message_of`), and Quit
    message: Option<(String, Vec<(Look, String)>)>,
}

/// The first page's words when BF_DATA_DIR is set (`Setup::message`): the trouble's message as #762 has
/// it for a run that names a folder (game_dir.rs `Trouble::lines`, which then offers no import), its title
/// apart. None without the hook, or without trouble (an image named first).
fn message_of(trouble: Option<&Trouble>) -> Option<(String, Vec<(Look, String)>)> {
    let trouble = trouble.filter(|_| game_dir::Lookup::current().hook.is_some())?;
    let lines = trouble.lines(None);
    let title = lines.iter().find(|(k, _)| *k == Kind::Title).map_or_else(String::new, |(_, t)| t.clone());
    let rest: Vec<(Kind, String)> = lines.into_iter().filter(|(k, _)| *k != Kind::Title).collect();
    Some((title, from_kinds(&rest, Look::Bad)))
}

/// Whether the setup is up.
pub fn up(world: &World) -> bool {
    world.contains_resource::<Setup>()
}

/// Whether a copy on the setup has put the game's files in (play_game_files.rs `files_read`).
pub fn copied(world: &World) -> bool {
    world.get_resource::<Setup>().is_some_and(|s| s.copied)
}

/// Puts the setup up on `screen` (play_menu.rs `Ui::screen`; the boot screen's pictures taken off it): for
/// the boot's `trouble`, or for an image `named` on the command line (its check started at once), with the
/// game's folder when the files are there (looked at by the boot's thread, play_menu.rs `boot_thread`: a
/// folder on a network share that can't be reached held the window some 21 s, #872). Up
/// already (the boot after a copy, or Look again, found trouble again: the files didn't read, or still
/// aren't there), it goes back to its first page with the trouble, and a test run going on by itself ends
/// with 1 (`game_files::fail`). No files where the install file says a setup put them is `Came::Gone`.
pub fn open(world: &mut World, screen: Entity, trouble: Option<&Trouble>, named: Option<(PathBuf, Option<PathBuf>)>) {
    let (source, present) = named.map_or((None, None), |(source, present)| (Some(source), present));
    let came = match trouble {
        Some(Trouble::Missing(_)) => match game_dir::chosen().filter(|_| game_dir::Lookup::current().game.is_none()) {
            Some(folder) => Came::Gone { folder },
            None => Came::Missing,
        },
        Some(Trouble::Unreadable { data, error }) => Came::Unreadable { data: data.clone(), error: error.clone() },
        None => Came::Named { present },
    };
    if let Some(mut setup) = world.remove_resource::<Setup>() {
        if let (true, Some(t)) = (setup.auto, trouble) {
            game_files::fail(t);
        }
        println!("setup: the boot found trouble again: back to the first page");
        // (the boot is over, so its moment may come again; Look again's, come back without the files: the
        // page says it looked, #825)
        setup.seen.retain(|m| !matches!(*m, "booting" | "still-looking"));
        setup.asked_at = None;
        if setup.again.is_some() {
            setup.again = matches!(came, Came::Gone { .. }).then_some(Again::Missed);
            if setup.again.is_some() {
                setup.moment("missed");
            }
        }
        if matches!((&setup.came, &came), (Came::Gone { folder: a }, Came::Gone { folder: b }) if a == b) {
            // (the boot contradicted a key file that looked present; keep any look still under way, #830)
            if setup.gone_check.answer == Some(GoneLook::Files) {
                setup.gone_check.answer = None;
            }
            setup.gone_check.started = None;
        } else {
            setup.gone_check = GoneCheck::default();
        }
        setup.came = came;
        setup.message = message_of(trouble);
        setup.copy = None;
        setup.status = None;
        setup.booting = false;
        setup.go(Page::Welcome);
        world.insert_resource(setup);
        return;
    }
    let lookup = game_dir::Lookup::current();
    let folder = match (&lookup.game, game_dir::chosen()) {
        (Some(hook), _) => Some((hook.clone(), How::Hook)),
        (None, Some(chosen)) => Some((chosen, How::Remembered)),
        (None, None) => lookup.default_home().map(|d| (d, How::Default)),
    };
    let mut setup = Setup::new(screen, came, folder, message_of(trouble));
    // (the last page's tick box as the settings have it: #770)
    setup.updates = world.get_resource::<super::Settings>().is_none_or(|s| s.check_updates);
    setup.go(Page::Welcome);
    if let Some(source) = source {
        setup.choose_disc(source);
    }
    setup.look_for_ffmpeg();
    world.insert_resource(ClearColor(look::BACKDROP));
    world.insert_resource(setup);
}

/// The game's folder in use, which OPTIONS' Game Folder may change (#801, `open_change`): the folder of
/// the data folder the lookup reads when it is a player's copy, the setup's chosen folder or `game`
/// beside the exe (game_dir.rs `Source::Chosen`, `Source::Exe`). Else why not, in Reloaded's own words: the
/// run reads only BF_DATA_DIR's folder, BF_GAME_DIR names the folder (both test hooks), or the files are
/// the developers' (`Brute Force\data` beside the source or the working folder), which the setup didn't
/// make. The folder is the one the boot found (game_dir.rs `found`): OPTIONS asks it each time it draws the
/// tab, on the window's thread, where a look at a network folder that can't be reached would hold the
/// window some 21 s (#1026).
pub fn current_copy() -> Result<PathBuf, String> {
    let lookup = game_dir::Lookup::current();
    if lookup.hook.is_some() {
        return Err(format!("{} names the folder this run reads (a test hook).", game_dir::DATA_HOOK));
    }
    if lookup.game.is_some() {
        return Err(format!("{GAME_HOOK} names the game's folder (a test hook)."));
    }
    match game_dir::found() {
        Ok(found) if matches!(found.source, game_dir::Source::Chosen | game_dir::Source::Exe) => {
            Ok(found.data.parent().map_or_else(|| found.data.clone(), Path::to_path_buf))
        }
        Ok(found) => Err(format!("Reloaded reads the developers' copy of the game's files ({}), which the setup doesn't move.",
                                 game_dir::shown(&found.data))),
        Err(_) => Err("Reloaded can't find the game's files.".into()),
    }
}

/// The boot's thread has looked for the game's files (play_menu.rs `heard_look`): when Look again's look
/// found them, the page offers no more to set them up again (#873), and after a long one, whose page had
/// offered Next, it goes on to "Starting the game..." (a folder on a disk answers at once, and the page says
/// "Looking..." until the boot has read the files, as before).
pub fn looked(world: &mut World, found: bool) {
    if let Some(mut setup) = world.get_resource_mut::<Setup>() {
        if found && setup.again == Some(Again::Looking) {
            if setup.looking_long() {
                setup.again = Some(Again::Found);
            }
            setup.asked_at = None;
        }
    }
}

/// Puts up the page of a start that failed (#1027: the boot's thread stopped without an answer, `why` its
/// error's words, play_game_files.rs `stopped`), on `screen` or in the place of the setup's page when it is up
/// (the boot after a copy, or Look again). It has Quit alone: nothing goes on without that thread.
pub fn stopped(world: &mut World, screen: Entity, why: &str) {
    let came = Came::Stopped { why: why.to_string() };
    let mut setup = world.remove_resource::<Setup>().unwrap_or_else(|| {
        world.insert_resource(ClearColor(look::BACKDROP));
        Setup::new(screen, came.clone(), None, None)
    });
    setup.came = came;
    // (what the page that was up waited on goes with it)
    setup.booting = false;
    setup.again = None;
    setup.asked_at = None;
    setup.copy = None;
    setup.status = None;
    setup.picking = None;
    setup.looking_at = None;
    setup.finding_disc = None;
    setup.go(Page::Welcome);
    world.insert_resource(setup);
}

/// Puts the setup up for OPTIONS' Game Folder over the menu (#801; play_menu.rs runs it then, `ChangeFolder`):
/// the game's files in use (`current_copy`) copied from the disc into another folder. It opens on its
/// folder page when the disc they were copied from is still there (the folder's import manifest names it,
/// bf_viewer::import `Manifest::source`: chosen and checked at once), else on its disc page. The folder in
/// use stays the lookup's until the copy is whole (`remember` at its end), and is left as it is. False,
/// with nothing put up, when the files in use can't be changed. The disc is looked for on a thread
/// (#1026): one that doesn't answer in `LOOK_SOON` leaves the disc page up, which fills it in when it does.
pub fn open_change(world: &mut World, screen: Entity) -> bool {
    let current = match current_copy() {
        Ok(folder) => folder,
        Err(why) => {
            println!("setup: Game Folder: {why}");
            return false;
        }
    };
    // (the disc may have been on a disk that is slow to start, or on a network share that can't be reached)
    let at = current.clone();
    let job = Job::start(move || disc::read_manifest(&at).and_then(|m| m.source).map(PathBuf::from).filter(|s| s.exists()));
    let (source, later) = match job.wait(LOOK_SOON) {
        Some(answer) => (answer.ok().flatten(), None),
        None => (None, Some(job)),
    };
    println!("setup: OPTIONS' Game Folder: the game's files in {}, {}", game_dir::shown(&current), match (&source, &later) {
        (Some(s), _) => format!("copied from {}", game_dir::shown(s)),
        (None, Some(_)) => "their disc still looked for".to_string(),
        (None, None) => "their disc not known".to_string(),
    });
    let mut setup = Setup::new(screen, Came::Change { current }, None, None);
    setup.go(if source.is_some() { Page::Folder } else { Page::Disc });
    if let Some(source) = source {
        setup.choose_disc(source);
    }
    // (after `choose_disc`, which gives one up)
    setup.finding_disc = later;
    setup.look_for_ffmpeg();
    world.insert_resource(ClearColor(look::BACKDROP));
    world.insert_resource(setup);
    true
}

/// Takes the setup down (the boot has read the files: play_menu.rs `finish_boot`, as the menu comes in; or
/// the files were there, `Screen::Start`): its page off the screen, the window black again. A copy, ended,
/// goes with it.
pub fn close(world: &mut World) {
    if let Some(mut setup) = world.remove_resource::<Setup>() {
        if let Some((_, drawn)) = setup.drawn.take() {
            look::remove(world, drawn);
        }
    }
    world.insert_resource(ClearColor(Color::BLACK));
}

/// The setup's frame (play_game_files.rs `wait`, from play_menu.rs `finish_boot`): what play_menu.rs is to
/// do. The page stays up while the boot reads the files, "Starting the game..." on it, until play_menu.rs
/// takes it down (`close`).
pub fn run(world: &mut World) -> Screen {
    let Some(mut setup) = world.remove_resource::<Setup>() else { return Screen::Off };
    let screen = setup.frame(world);
    world.insert_resource(setup);
    screen
}

impl Setup {
    /// A setup on `screen` that came up for `came`, the folder on its third page `folder`, and BF_DATA_DIR's
    /// words, if set (`message_of`), on its first: its test hooks read (a wrong BF_TEST_SETUP step ends the
    /// run with 1, as does a `shot:` without BF_IMPORT_SHOTS), on no page yet.
    fn new(screen: Entity, came: Came, folder: Option<(PathBuf, How)>, message: Option<(String, Vec<(Look, String)>)>) -> Setup {
        let env = settings::Env::current();
        let private = settings::private_run(&env).is_some();
        let script = match std::env::var(SETUP_HOOK) {
            Ok(text) => parse_script(&text).unwrap_or_else(|why| {
                eprintln!("{SETUP_HOOK}: {why}");
                std::process::exit(1)
            }),
            Err(_) => VecDeque::new(),
        };
        if script.iter().any(|(d, _)| matches!(d, Do::Shot(_))) && std::env::var_os(SHOTS_HOOK).is_none() {
            eprintln!("{SETUP_HOOK}: its shot: steps need {SHOTS_HOOK}=<folder> to save into");
            std::process::exit(1);
        }
        // (an empty one is unset, as the other hooks')
        if let Some(value) = std::env::var(FAIL_HOOK).ok().filter(|v| !v.trim().is_empty() && fail_asked(v).is_none()) {
            eprintln!("{FAIL_HOOK}: no part `{value}` (one of {}, each with `:<times>` to panic only that many times)", FAIL_PARTS.join(", "));
            std::process::exit(1);
        }
        let setup = Setup {
            frames: 0, screen, page: Page::Welcome, came, source: None, check: None, report: None, folder, surveying: None, survey: None, ffmpeg: None,
            looking: None, looked: None, winget: None, picking: None, looking_at: None, finding_disc: None, pick_failed: None,
            picks: std::env::var(PICK_HOOK).ok().map(|v| v.split('|').map(|p| p.trim().to_string()).collect()),
            copy: None, status: None, copied: false, cancelled: false, asking: false, remembered: None, pace: Pace::new(Work::default()), drawn: None,
            drawn_page: None, drawn_at: 0, focus: None, clicked: None, drops: EventCursor::default(), private,
            auto: private && std::env::var_os(SETUP_HOOK).is_none(), script,
            // (the first step and the first shot once the page is on the window: #762's frame for its shot)
            stepped: game_files::SHOT_FRAME, seen: Vec::new(),
            shots: std::env::var_os(SHOTS_HOOK).map(|dir| Shots { dir: PathBuf::from(dir), count: 0, waiting: VecDeque::new(), next: game_files::SHOT_FRAME,
                                                                   last: None, quit: None }),
            press: std::env::var(WAIT_HOOK).ok().and_then(|v| v.trim().parse().ok()), done_at: None, browsed: false, booting: false, again: None, asked_at: None,
            gone_check: GoneCheck::default(),
            leaving: None, updates: true, shortcut: true, message,
        };
        println!("setup: up ({}){}", match &setup.came {
            Came::Missing => "no game files".to_string(),
            Came::Gone { folder } => format!("no game files in {}, where the install file says they are", game_dir::shown(folder)),
            Came::Unreadable { data, .. } => format!("the game's files in {} didn't read", game_dir::shown(data)),
            Came::Named { present: Some(home) } => format!("an image named, the game's files in {}", game_dir::shown(home)),
            Came::Named { present: None } => "an image named".to_string(),
            Came::Change { current } => format!("their folder changed from {}", game_dir::shown(current)),
            Came::Stopped { .. } => "the start failed".to_string(),
        }, if setup.auto { ": a test run, which goes on by itself" } else { "" });
        setup
    }

    /// Goes to `page`: the moment seen, the focus the page's own, no question up.
    fn go(&mut self, page: Page) {
        if self.page != page || !self.seen.contains(&page.name()) {
            println!("setup: page {} ({})", page.step(), page.name());
        }
        self.page = page;
        self.focus = None;
        self.asking = false;
        self.pick_failed = None;
        self.moment(page.name());
        if page == Page::Done {
            self.done_at = Some(self.frames);
        }
    }

    /// A moment seen (a page, an event): the first time, BF_IMPORT_SHOTS' shot of it when the setup goes
    /// on by itself.
    fn moment(&mut self, moment: &'static str) {
        if self.seen.contains(&moment) {
            return;
        }
        self.seen.push(moment);
        if let (true, Some(shots)) = (self.auto, &mut self.shots) {
            shots.note(moment, self.frames);
        }
    }

    /// The disc chosen (Browse, a drop, the command line): its check started on a thread, and the folder
    /// looked at again once it has checked.
    fn choose_disc(&mut self, source: PathBuf) {
        let source = std::path::absolute(&source).unwrap_or(source);
        println!("setup: the disc: {}", game_dir::shown(&source));
        let s = source.clone();
        self.check = Some(Job::start(move || {
            fail_if_asked("check");
            disc::open(&s).and_then(|mut d| disc::check(&mut d))
        }));
        self.report = None;
        self.source = Some(source);
        self.pick_failed = None;
        // (Game Folder's disc that answers late doesn't undo this choice)
        self.finding_disc = None;
        // (the folder's survey goes with the disc's choice, as with the folder's (`choose_folder`): the same
        // disc chosen again kept the last one, a refusal for a survey that panicked, or one from before a copy
        // into that folder, whose space needed the copy had made stale: #833's review)
        self.survey = None;
        self.seen.retain(|m| !matches!(*m, "checked" | "surveyed" | "refused"));
    }

    /// The folder the game's files go in, chosen (`how`): its survey starts once the disc has checked.
    fn choose_folder(&mut self, folder: PathBuf, how: How) {
        let folder = std::path::absolute(&folder).unwrap_or(folder);
        println!("setup: the folder: {}", game_dir::shown(&folder));
        self.folder = Some((folder, how));
        self.survey = None;
        self.looking_at = None;
        self.pick_failed = None;
        self.seen.retain(|m| !matches!(*m, "surveyed" | "refused"));
    }

    /// Whether a copy into `folder` copies every file again (bf_viewer::import `plan`'s `fresh`): the
    /// repair of a copy that is there and didn't read, when it is that folder's, until a copy on this
    /// setup has put the files in (#764's review: no later copy repeats it).
    fn fresh_for(&self, folder: &Path) -> bool {
        !self.copied && matches!(&self.came, Came::Unreadable { data, .. } if same_folder(data, &folder.join(DATA)))
    }

    /// Starts a look for ffmpeg on a thread (movies.rs `find`), unless one is under way.
    fn look_for_ffmpeg(&mut self) {
        if self.looking.is_none() {
            self.looking = Some(Job::start(|| movies::find(&NEVER)));
            self.looked = Some(Instant::now());
        }
    }

    /// Whether nothing is under way that a page waits on: a check, a survey, a dialog, the look at a folder
    /// picked, the look for Game Folder's disc, the first look for ffmpeg, winget. The missing-folder look
    /// never holds up input or scripted steps (#830).
    fn idle(&self) -> bool {
        self.check.is_none() && self.surveying.is_none() && self.picking.is_none() && self.looking_at.is_none()
            && self.finding_disc.is_none() && (self.ffmpeg.is_some() || self.looking.is_none())
            && !matches!(self.winget, Some(Winget::Running(_)))
    }

    /// Whether the copy is under way (started and not ended).
    fn copying(&self) -> bool {
        self.copy.is_some() && self.status.as_ref().is_none_or(|s| s.end.is_none())
    }

    /// The disc's report, when it checked well.
    fn checked(&self) -> Option<&Report> {
        self.report.as_ref().and_then(|r| r.as_ref().ok())
    }

    /// The folder's survey, when it is the one for the disc and folder chosen now.
    fn surveyed(&self) -> Option<&Survey> {
        let (source, (folder, _)) = (self.source.as_ref()?, self.folder.as_ref()?);
        self.survey.as_ref().filter(|s| s.source == *source && s.folder == *folder)
    }

    /// OPTIONS' Game Folder's folder in use (`Came::Change`), which the new folder must be apart from
    /// (`nesting`, #825); None for the first-run setup.
    fn in_use(&self) -> Option<&Path> {
        match &self.came {
            Came::Change { current } => Some(current),
            _ => None,
        }
    }

    /// The setup's frame (`run`), its resource out of the world.
    fn frame(&mut self, world: &mut World) -> Screen {
        self.frames += 1;
        // (BF_TEST_SETUP's click let go of over its button, as Bevy's UI sets it, on the page it began on,
        // before anything this frame draws it again: `look::mouse` hears the click)
        if let Some(node) = self.clicked.take() {
            if let Some(mut i) = world.get_mut::<Interaction>(node) {
                *i = Interaction::Hovered;
            }
            let mouse = self.drawn.as_mut().map(|(_, drawn)| look::mouse(world, drawn));
            if let Some((Some(id), _)) = mouse {
                self.press(world, id);
            }
        }
        let dialog = self.picking.is_some();
        self.poll();
        // (a Browse dialog closed: it took the mouse while it was up, so a release Bevy didn't see leaves
        // nothing held, #801's review)
        if dialog && self.picking.is_none() {
            if let Some(mut buttons) = world.get_resource_mut::<ButtonInput<MouseButton>>() {
                buttons.reset(MouseButton::Left);
            }
            if let Some((_, drawn)) = self.drawn.as_mut() {
                look::forget_mouse(world, drawn);
            }
        }
        if self.frames == DROP_FRAME {
            if let Some(path) = std::env::var_os(import::DROP_HOOK) {
                let window = world.query_filtered::<Entity, With<PrimaryWindow>>().iter(world).next().unwrap_or(Entity::PLACEHOLDER);
                world.send_event(FileDragAndDrop::DroppedFile { window, path_buf: PathBuf::from(path) });
            }
        }
        let dropped: Vec<PathBuf> = world.get_resource::<Events<FileDragAndDrop>>().map(|events| self.drops.read(events).filter_map(|e| match e {
            FileDragAndDrop::DroppedFile { path_buf, .. } => Some(path_buf.clone()),
            _ => None,
        }).collect()).unwrap_or_default();
        if let Some(source) = dropped.into_iter().next() {
            self.take_drop(source);
        }
        self.start_work();
        if self.looking_long() && !self.seen.contains(&"still-looking") {
            println!("setup: Look again: no answer from the folder after {} s", LOOK_GRACE.as_secs());
            self.moment("still-looking");
        }
        // (OPTIONS' Game Folder: the new folder in use once its copy is whole, on the last page)
        if matches!(self.came, Came::Change { .. }) && self.page == Page::Done && self.remembered.is_none() {
            if let (Some(copy), Some((_, how))) = (&self.copy, &self.folder) {
                let (target, how) = (copy.target.clone(), *how);
                self.remembered = Some(remember(world, &target, how));
            }
        }
        let content = self.content();
        self.draw(world, content);
        self.input(world);
        self.step(world);
        self.auto_step(world);
        if let Some((content, drawn)) = &self.drawn {
            let focus = self.focus.or_else(|| self.default_focus(content));
            look::paint(world, drawn, content, focus);
            if content.live {
                if let Some(status) = &self.status {
                    let live = self.pace.live(status);
                    look::show_live(world, drawn, &live);
                }
            }
        }
        self.missing_shot(world);
        self.shoot(world);
        if let Some(screen) = self.leaving.take() {
            return screen;
        }
        if self.booting { Screen::Booting } else { Screen::Up }
    }

    /// The answers that have come: the disc's check, the folder's survey, the look for ffmpeg, a dialog, the
    /// look at a folder picked, the look for Game Folder's disc, winget, the missing-folder look (#830), and the
    /// copy's status, with its moments, the last page once it is done.
    fn poll(&mut self) {
        self.gone_check.poll();
        // (OPTIONS' Game Folder's disc that took long to answer, filled in as if chosen, #1026)
        if let Some(answer) = self.finding_disc.as_ref().and_then(Job::take) {
            self.finding_disc = None;
            if let Ok(Some(source)) = answer {
                self.choose_disc(source);
            }
        }
        if let Some(answer) = self.looking_at.as_ref().and_then(Job::take) {
            self.looking_at = None;
            match answer {
                Ok((folder, made, there)) => self.choose_folder(folder, How::Picked { made, there }),
                Err(why) => self.pick_failed = Some((Pick::Folder, why)),
            }
        }
        if let Some(answer) = self.check.as_ref().and_then(Job::take) {
            self.check = None;
            let source = self.source.clone().unwrap_or_default();
            let report = answer.unwrap_or_else(|why| Err(Failure::CantRead(source, why)));
            match &report {
                Ok(r) => println!("setup: the disc checked: {}", r.disc()),
                Err(f) => println!("setup: the disc is refused: {}", f.lines().first().map_or("", |l| l.1.as_str())),
            }
            if report.is_err() {
                self.moment("refused");
                // (OPTIONS' Game Folder opens on the folder page with the disc its files came from, checked as
                // it opens, `open_change`: refused, no survey could come, and the page said "Checking the
                // folder..." without end once a folder was chosen (#829). The disc page says why, and has Back
                // to OPTIONS)
                if self.page == Page::Folder {
                    println!("setup: the disc chosen is refused: to the disc page, which says why");
                    self.go(Page::Disc);
                }
            } else if self.page == Page::Disc {
                // (the focus to the way on, Next, from the Browse that chose it)
                self.focus = None;
            }
            self.report = Some(report);
            self.moment("checked");
        }
        if let Some(answer) = self.surveying.as_ref().and_then(|(_, _, job)| job.take()) {
            if let Some((source, folder, _)) = self.surveying.take() {
                // (kept for the disc as it was chosen: a copy's `data` folder checks as the copy's root,
                // bf_viewer::import `open_folder`, and a survey kept for the root never matched the disc
                // chosen, so the page looked again as each look ended and said "Checking the folder..."
                // without end. A survey that panicked is kept as a refusal, saying so: it was dropped, with
                // the same end. #829)
                let s = match answer {
                    Ok(s) => Survey { source, ..s },
                    Err(why) => {
                        println!("setup: the folder's survey failed: {why}");
                        Survey { source, folder, refused: Some(Refusal::Failed(why)), plan: None, movies: Sizes::default(),
                                 demos: Sizes::default(), nothing_to_convert: false, cloud: false }
                    }
                };
                match &s.refused {
                    Some(r) => println!("setup: the folder {} is refused: {}", game_dir::shown(&s.folder), r.lines()[0].1),
                    None => println!("setup: the folder {}: {}", game_dir::shown(&s.folder), s.plan.as_ref().map(Plan::line).unwrap_or_default()),
                }
                let refused = s.refused.is_some();
                self.survey = Some(s);
                // (the moments of the disc and folder chosen now: one chosen while it looked is looked at next)
                if self.surveyed().is_some() {
                    if refused {
                        self.moment("refused");
                    } else if self.page == Page::Folder {
                        self.focus = None;
                    }
                    self.moment("surveyed");
                }
            }
        }
        if let Some(answer) = self.looking.as_ref().and_then(Job::take) {
            self.looking = None;
            let found = answer.unwrap_or_else(|why| Err(movies::NoFfmpeg::Broken { path: PathBuf::new(), error: why }));
            let was = self.ffmpeg.as_ref().map(Result::is_ok);
            match &found {
                Ok(f) if was != Some(true) => println!("setup: ffmpeg {} found ({}, {})", f.version, game_dir::shown(&f.path), f.found.says()),
                Err(no) if was.is_none() => println!("setup: no ffmpeg: {no:?}"),
                _ => {}
            }
            if found.is_ok() && was != Some(true) && self.page == Page::Ffmpeg {
                self.focus = None;
            }
            self.moment(if found.is_ok() { "found" } else { "no-ffmpeg" });
            self.ffmpeg = Some(found);
        }
        if let Some(Winget::Running(child)) = &mut self.winget {
            match child.try_wait() {
                Ok(None) => {}
                Ok(Some(status)) => {
                    println!("setup: winget ended ({status})");
                    self.winget = Some(Winget::Ended(Ok(status.code())));
                    self.look_for_ffmpeg();
                }
                Err(e) => {
                    self.winget = Some(Winget::Ended(Err(e.to_string())));
                    self.look_for_ffmpeg();
                }
            }
        }
        if let Some(answer) = self.picking.as_ref().and_then(|(_, job)| job.take()) {
            if let Some((what, _)) = self.picking.take() {
                match answer {
                    Ok(path) => self.picked(what, path),
                    Err(why) => {
                        eprintln!("setup: Browse ({what:?}): {why}");
                        self.pick_failed = Some((what, why));
                    }
                }
            }
        }
        self.status = self.copy.as_ref().map(Running::status);
        if let Some(status) = self.status.clone() {
            // (the files are in once the copy is done, whatever comes of the conversions: a copy again then
            // copies nothing, and Play reads them)
            self.copied |= status.copied.is_some();
            if let Some(p) = &status.progress {
                for (at, moment) in [(0.25, "copy-25"), (0.5, "copy-50"), (0.75, "copy-75")] {
                    if p.share() >= at && status.end.is_none() {
                        self.moment(moment);
                    }
                }
            }
            if let Some(m) = status.movie.as_ref().filter(|_| status.converting()) {
                self.moment("movies");
                if m.share() >= 0.5 {
                    self.moment("movies-50");
                }
            }
            if let Some(d) = status.demo.as_ref().filter(|_| status.converting_demos()) {
                self.moment("demos");
                if d.share() >= 0.5 {
                    self.moment("demos-50");
                }
            }
            if status.end.is_some() {
                self.asking = false;
            }
            match &status.end {
                Some(End::Done(..)) if self.page == Page::Copy => self.go(Page::Done),
                Some(End::Failed { refused, .. }) => self.moment(if self.cancelled { "stopped" } else if *refused { "refused" } else { "failed" }),
                _ => {}
            }
        }
    }

    /// The work a page needs that isn't under way: the folder's survey once the disc has checked (for the
    /// disc and folder chosen now), and a look for ffmpeg again every `RECHECK` while the ffmpeg page waits
    /// for one. The missing-folder page looks again at most once per second (#830).
    fn start_work(&mut self) {
        if let Came::Gone { folder } = &self.came {
            if self.page == Page::Welcome && !self.booting {
                let folder = folder.clone();
                self.gone_check.start(Instant::now(), move || look_gone(&folder));
            }
        }
        if self.surveyed().is_none() && self.surveying.is_none() && !self.copying() {
            if let (Some(report), Some(source), Some((folder, _))) = (self.checked(), &self.source, &self.folder) {
                let (report, folder) = (report.clone(), folder.clone());
                let fresh = self.fresh_for(&folder);
                let current = self.in_use().map(Path::to_path_buf);
                // (the disc as chosen, which `surveyed` matches the survey by)
                let (source, at) = (source.clone(), folder.clone());
                self.surveying = Some((source, at, Job::start(move || {
                    fail_if_asked("survey");
                    survey(&report, &folder, fresh, current.as_deref())
                })));
            }
        }
        let waiting = self.page == Page::Ffmpeg && matches!(self.ffmpeg, Some(Err(_))) && !matches!(self.winget, Some(Winget::Running(_)));
        if waiting && self.looked.is_none_or(|t| t.elapsed() >= RECHECK) {
            self.look_for_ffmpeg();
        }
    }

    /// A file or folder dropped on the window (or BF_TEST_SETUP's `drop:`): the disc, checked at once, and
    /// its page, on any page (on the last too: an image dropped again after ffmpeg is installed converts
    /// what is missing, as #764's screen took it); not while the copy runs or the boot reads the files (but Look
    /// again's look, once it has taken long, is given up for it, #873), nor when BF_DATA_DIR is set
    /// (`message`: that run reads only the folder it names).
    fn take_drop(&mut self, source: PathBuf) {
        if self.copying() || (self.booting && !self.looking_long()) {
            println!("setup: {} dropped while the copy runs or the game starts: not taken", game_dir::shown(&source));
            return;
        }
        if matches!(self.came, Came::Stopped { .. }) {
            println!("setup: {} dropped, but the start failed: not taken", game_dir::shown(&source));
            return;
        }
        if self.message.is_some() {
            println!("setup: {} dropped, but {} is set: this run reads only the folder it names, so nothing is copied", game_dir::shown(&source),
                     game_dir::DATA_HOOK);
            return;
        }
        if self.booting {
            self.abandon_look();
        }
        println!("setup: {} dropped on the window", game_dir::shown(&source));
        self.copy = None;
        self.status = None;
        self.choose_disc(source);
        self.go(Page::Disc);
    }

    /// What a Browse picked (None: the dialog was cancelled): the disc, or the folder, looked at on a thread
    /// before it is chosen (`poll`).
    fn picked(&mut self, what: Pick, path: Option<PathBuf>) {
        let Some(path) = path.filter(|p| !p.as_os_str().is_empty()) else {
            println!("setup: Browse: nothing picked");
            return;
        };
        match what {
            Pick::Image | Pick::DiscFolder => self.choose_disc(path),
            // (the look at it on a thread: a folder on a network share that can't be reached holds one some 21 s,
            // #1026)
            Pick::Folder => self.looking_at = Some(Job::start(move || {
                let (folder, made) = game_folder_in(&path);
                // (a `Brute Force` there already is used as it is, and said to be: #828)
                let there = made && folder.is_dir();
                (folder, made, there)
            })),
        }
    }

    /// Browse: BF_TEST_PICK's next pick, none in a test run without it, else Windows' dialog on a thread,
    /// owned by Reloaded's window (so it stays in front of it), starting in the folder of what is chosen.
    fn browse(&mut self, world: &mut World, what: Pick) {
        if self.picking.is_some() {
            return;
        }
        self.pick_failed = None;
        if let Some(picks) = &mut self.picks {
            let next = picks.pop_front().unwrap_or_default();
            println!("setup: Browse ({what:?}): {PICK_HOOK} picks {}", if next.is_empty() { "nothing (the dialog cancelled)".into() } else { next.clone() });
            // (BF_TEST_SETUP_FAIL=browse: the pick goes through a thread as the dialog's does, which panics
            // on it; a test run opens no dialog to break)
            if std::env::var(FAIL_HOOK).ok().and_then(|v| fail_asked(&v)).is_some_and(|(part, _)| part == "browse") {
                self.picking = Some((what, Job::start(move || {
                    fail_if_asked("browse");
                    Some(PathBuf::from(next))
                })));
                return;
            }
            self.picked(what, Some(PathBuf::from(next)));
            return;
        }
        if self.private {
            println!("setup: Browse ({what:?}): a test run opens no dialog ({PICK_HOOK} names what to pick)");
            return;
        }
        // (where the dialog starts: the folder of what is chosen, or for the game's folder the nearest one above
        // it that is there, which the dialog's thread looks for: a network folder that can't be reached held the
        // window, #873)
        let start: Vec<PathBuf> = match what {
            Pick::Image | Pick::DiscFolder => self.source.as_ref().and_then(|s| s.parent().map(Path::to_path_buf)).into_iter().collect(),
            Pick::Folder => self.folder.as_ref().map_or_else(Vec::new, |(f, _)| f.ancestors().skip(1).map(Path::to_path_buf).collect()),
        };
        match dialog::start(world, what, start) {
            Some(job) => self.picking = Some((what, job)),
            None => println!("setup: Browse: no dialog on this system"),
        }
    }

    /// "Install with winget": winget in a console window of its own, through cmd.exe's `start /wait`
    /// (`winget_line`), BF_TEST_WINGET's program without a window in its place (with winget's arguments);
    /// a test run without it runs nothing (the setup never installs anything by itself on an agent's run).
    /// The cmd.exe that starts the window has none of its own, and nothing of Reloaded's output (the
    /// release's goes to its log, #765).
    fn install(&mut self) {
        if matches!(self.winget, Some(Winget::Running(_))) {
            return;
        }
        let hook = std::env::var_os(WINGET_HOOK).filter(|v| !v.is_empty());
        if hook.is_none() && self.private {
            println!("setup: Install with winget: a test run installs nothing ({WINGET_HOOK} names a program to run in winget's place)");
            self.winget = Some(Winget::NotRun(format!("A test run installs nothing: {WINGET_HOOK} names a program to run in winget's place.")));
            return;
        }
        let mut command = match &hook {
            Some(program) => {
                let mut c = std::process::Command::new(program);
                c.args(WINGET_ARGS);
                println!("setup: running {} {}", program.to_string_lossy(), WINGET_ARGS.join(" "));
                c
            }
            None => {
                let mut c = std::process::Command::new("cmd.exe");
                #[cfg(windows)]
                {
                    use std::os::windows::process::CommandExt;
                    c.raw_arg(winget_line());
                }
                println!("setup: running cmd.exe {}", winget_line());
                c
            }
        };
        command.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        self.winget = Some(match command.spawn() {
            Ok(child) => Winget::Running(child),
            Err(e) => Winget::NotRun(format!("winget didn't start: {e}")),
        });
    }

    /// Starts the copy (the ffmpeg page's Next, Copy again): the folder kept for the next start
    /// (`remember`), then the import's thread (play_import.rs `Running`), and the copy page.
    fn start_copy(&mut self, world: &mut World) {
        let (Some(source), Some((folder, how))) = (self.source.clone(), self.folder.clone()) else { return };
        if self.checked().is_none() {
            return;
        }
        // (#825: never into the folder in use, one in it or one around it, whatever led here; the survey
        // refused it first, and Next stayed off. Refused here (a link made since the survey, say), the
        // folder's page comes back and looks at the folder again, so the page says why, not a press that
        // does nothing: #825's review)
        if let Some(nest) = self.in_use().and_then(|current| nesting_soon(&folder, current)) {
            println!("setup: no copy into {}: it is the folder in use, in it or around it ({nest:?}): back to the folder's page",
                     game_dir::shown(&folder));
            self.survey = None;
            self.seen.retain(|m| !matches!(*m, "surveyed" | "refused"));
            self.copy = None;
            self.status = None;
            self.go(Page::Folder);
            return;
        }
        let work = self.surveyed().map_or_else(Work::default, |s| {
            let ffmpeg = matches!(self.ffmpeg, Some(Ok(_)));
            Work { bytes: s.plan.as_ref().map_or(0, |p| p.need), movie_frames: if ffmpeg { s.movies.frames } else { 0 },
                   demo_frames: if ffmpeg { s.demos.frames } else { 0 }, parts: s.demos.count > 0 }
        });
        // (OPTIONS' Game Folder keeps the folder in use until the new one is whole: `frame`, on the last page)
        self.remembered = if matches!(self.came, Came::Change { .. }) { None } else { Some(remember(world, &folder, how)) };
        let fresh = self.fresh_for(&folder);
        if fresh {
            println!("setup: the copy in {} didn't read, so every file is copied again", game_dir::shown(&folder));
        }
        self.cancelled = false;
        self.asking = false;
        self.status = None;
        self.pace = Pace::new(work);
        for m in ["copy-25", "copy-50", "copy-75", "movies", "movies-50", "demos", "demos-50", "stopped", "failed"] {
            self.seen.retain(|s| *s != m);
        }
        self.copy = Some(Running::start(source, folder, fresh));
        self.go(Page::Copy);
    }

    /// Presses the button `id` of the page drawn (a click, Enter on the focus, BF_TEST_SETUP), if it has one
    /// that can be pressed.
    fn press(&mut self, world: &mut World, id: &'static str) {
        // (the page drawn is the page up: a second key in the frame that changed the page waits for it)
        let enabled = self.drawn_page == Some(self.page) && self.drawn.as_ref().is_some_and(|(c, _)| c.buttons().any(|b| b.id == id && b.enabled));
        if !enabled || self.leaving.is_some() {
            return;
        }
        println!("setup: {id} on page {}", self.page.name());
        self.focus = Some(id);
        let change = matches!(self.came, Came::Change { .. });
        match (self.page, id) {
            (_, QUIT) => {
                world.send_event(AppExit::Success);
            }
            // (the files are there, and the player plays with them: the boot reads them behind the page)
            (Page::Welcome, PLAY) => {
                self.booting = true;
                self.moment("booting");
                self.leaving = Some(Screen::Start);
            }
            // (OPTIONS' Game Folder: back to OPTIONS, the new folder in use from here on: play_menu.rs takes
            // the setup down)
            (Page::Done, PLAY) if change => self.leaving = Some(Screen::Off),
            // (the files are in and their conversion was cancelled or stopped: "Play without them", or
            // Game Folder's "Use it without them", goes on to the last page, which says what is missing and,
            // in the first-run setup, has the tick box: #770's review, where Play without them booted at once)
            (Page::Copy, PLAY) => self.go(Page::Done),
            (Page::Done, PLAY) => {
                // (the last page's tick box in the settings as the setup finishes, #770: there since its last
                // press, #834, and as it opened when it wasn't pressed)
                self.keep_updates(world);
                // (the icon file and the desktop shortcut of the first-run setup, #849)
                self.finish_extras(world);
                self.booting = true;
                self.moment("booting");
                self.leaving = Some(Screen::Boot);
            }
            // (the last page's tick box: ticked or cleared, #770, and kept in the settings at once, so the choice
            // holds however the page is left: Play, or the window closed, whose exit writes the settings file
            // (play_settings.rs `save`). It was kept by Play alone, and a box cleared then the window closed
            // asked GitHub at the next start: #834. Esc and B leave nothing on this page)
            (Page::Done, UPDATES) if !change => {
                self.updates = !self.updates;
                println!("setup: Check for new releases when Reloaded starts: {}", if self.updates { "ticked" } else { "cleared" });
                self.keep_updates(world);
            }
            // (the last page's second tick box, #849: ticked or cleared; it is kept in the setup until
            // Play, and Play makes the shortcut when it is ticked. Esc and B leave nothing on this page)
            (Page::Done, SHORTCUT) if !change => {
                self.shortcut = !self.shortcut;
                println!("setup: Create a desktop shortcut: {}", if self.shortcut { "ticked" } else { "cleared" });
            }
            // (a folder that went missing, looked for again: the boot runs again, the page saying so with its
            // buttons off (`content`), and the setup comes back with the same page, and that it looked, if
            // the files still aren't there: #825)
            (Page::Welcome, LOOK_AGAIN) => {
                self.booting = true;
                self.again = Some(Again::Looking);
                self.asked_at = Some(Instant::now());
                self.seen.retain(|m| !matches!(*m, "missed" | "still-looking"));
                self.moment("booting");
                self.leaving = Some(Screen::Boot);
            }
            // (OPTIONS' Game Folder, before its copy: back to OPTIONS, nothing changed)
            (Page::Disc, BACK) if change => self.leaving = Some(Screen::Off),
            // (Next, on while Look again's folder hasn't answered: on without the answer, #873)
            (Page::Welcome, NEXT) => {
                if self.booting {
                    self.abandon_look();
                }
                self.go(Page::Disc);
            }
            (Page::Disc, NEXT) => self.go(Page::Folder),
            (Page::Folder, NEXT) => self.go(Page::Ffmpeg),
            (Page::Ffmpeg, NEXT) => self.start_copy(world),
            (Page::Copy, AGAIN) => self.start_copy(world),
            (Page::Disc, BACK) => self.go(Page::Welcome),
            (Page::Folder, BACK) => self.go(Page::Disc),
            (Page::Ffmpeg, BACK) => self.go(Page::Folder),
            (Page::Copy, BACK) => {
                self.copy = None;
                self.status = None;
                self.go(Page::Folder);
            }
            // (Cancel asks first, the focus on Keep copying: #801's review, so no one press of Enter, A or
            // START stops a copy)
            (Page::Copy, CANCEL) => {
                if self.copying() {
                    self.asking = true;
                    self.focus = None;
                }
            }
            (Page::Copy, KEEP) => {
                self.asking = false;
                self.focus = None;
            }
            (_, BROWSE_IMAGE) => self.browse(world, Pick::Image),
            (_, BROWSE_DISC) => self.browse(world, Pick::DiscFolder),
            (_, BROWSE) => self.browse(world, Pick::Folder),
            (_, DEFAULT) => {
                if let Some(home) = game_dir::default_home() {
                    self.choose_folder(home, How::Default);
                }
            }
            (_, INSTALL_ID) => self.install(),
            (_, LOOK_AGAIN) => {
                self.looked = None;
                self.look_for_ffmpeg();
            }
            (Page::Copy, STOP) => {
                self.asking = false;
                if let Some(copy) = self.copy.as_ref().filter(|_| self.copying()) {
                    println!("setup: Cancel the copy: stopping it");
                    copy.stop();
                    self.cancelled = true;
                }
            }
            _ => {}
        }
    }

    /// The last page's tick box (`updates`) into the settings, as it is pressed (#834) and as Play finishes the
    /// setup (#770): their `game_files.check_updates`, which the settings file keeps (play_settings.rs `save`,
    /// in a run that has one: at once, and again as Reloaded ends, the window closed too) and the check for a
    /// newer release follows once the setup is done (play_update.rs `step`: it asks nothing while the setup is
    /// up, whatever the box says).
    fn keep_updates(&self, world: &mut World) {
        let Some(mut settings) = world.get_resource_mut::<super::Settings>() else { return };
        if settings.check_updates != self.updates {
            settings.check_updates = self.updates;
        }
        println!("setup: Check for new releases when Reloaded starts {}: the settings' game_files.check_updates = {}",
                 if self.updates { "ticked" } else { "cleared" }, self.updates);
    }

    /// The first-run setup's last page, on Play (#849): writes the game's icon picture as
    /// `BruteForceReloaded.ico` into the game folder (`super::icon::write_ico`) and, when the
    /// "Create a desktop shortcut" box (`shortcut`) is ticked, makes `Brute Force Reloaded.lnk`
    /// on the desktop pointing at the exe, starting in its folder, with that `.ico` as its icon.
    /// It never stops Play: what couldn't be done is said on the console. A test run (`private`)
    /// makes no desktop shortcut on the player's desktop (`BF_TEST_DESKTOP` names a scratch
    /// folder for one) and leaves an existing shortcut of that name as it is unless
    /// `BF_TEST_REPLACE=yes` answers the question; a player's run asks first (message box,
    /// `super::icon::ask_replace`).
    fn finish_extras(&self, world: &mut World) {
        let Some((folder, _)) = &self.folder else { return };
        let ico = match super::icon::write_ico(folder) {
            Ok(path) => {
                println!("setup: wrote {} (the icon picture h_10198036, six sizes or those it holds)", game_dir::shown(&path));
                Some(path)
            }
            Err(why) => {
                println!("setup: no icon file: {why}");
                None
            }
        };
        if !self.shortcut {
            println!("setup: Create a desktop shortcut: cleared, no shortcut made");
            return;
        }
        let desktop = match std::env::var_os(DESKTOP_HOOK) {
            Some(dir) if !dir.is_empty() => Some(PathBuf::from(dir)),
            _ if self.private => None,
            _ => super::icon::desktop_folder(),
        };
        let Some(desktop) = desktop else {
            println!("setup: no desktop shortcut (a test run without {DESKTOP_HOOK}, or Windows named no desktop folder)");
            return;
        };
        let exe = match std::env::current_exe() {
            Ok(exe) => exe,
            Err(e) => {
                println!("setup: no desktop shortcut: the exe's path: {e}");
                return;
            }
        };
        // (a test run opens no dialog: an existing shortcut there is kept, or BF_TEST_REPLACE answers;
        // a player's run asks in a box owned by Reloaded's window)
        let replace = match std::env::var(REPLACE_HOOK).ok().as_deref().map(str::trim) {
            Some("yes") => Some(true),
            Some("no") => Some(false),
            _ => None,
        };
        let owner = super::icon::window_owner(world);
        let ask = || {
            if let Some(yes) = replace {
                println!("setup: replace the desktop shortcut: {} ({REPLACE_HOOK})", if yes { "yes" } else { "no" });
                return yes;
            }
            !self.private && super::icon::ask_replace(owner)
        };
        match super::icon::create_shortcut(&desktop, &exe, ico.as_deref(), ask) {
            Ok(Some(lnk)) => println!("setup: desktop shortcut {}", game_dir::shown(&lnk)),
            Ok(None) => println!("setup: a desktop shortcut of that name is already there: left as it is"),
            Err(why) => println!("setup: no desktop shortcut: {why}"),
        }
    }

    /// The keyboard's and the pads' asks this frame (`acts`), and the mouse's (`look::mouse`).
    fn input(&mut self, world: &mut World) {
        let asked = {
            let mut pads = world.query::<&Gamepad>();
            let pads: Vec<&Gamepad> = pads.iter(world).collect();
            acts(world.get_resource::<ButtonInput<KeyCode>>(), &pads)
        };
        for act in asked {
            self.act(world, act);
        }
        let mouse = self.drawn.as_mut().map(|(_, drawn)| look::mouse(world, drawn));
        if let Some((pressed, hovered)) = mouse {
            if let Some(id) = hovered {
                self.focus = Some(id);
            }
            if let Some(id) = pressed {
                self.press(world, id);
            }
        }
    }

    /// Does what `act` asks of the page drawn.
    fn act(&mut self, world: &mut World, act: Act) {
        let Some((content, _)) = &self.drawn else { return };
        let buttons: Vec<(&'static str, u8, bool)> = content.actions.iter().map(|b| (b.id, 0, b.enabled)).chain(content.nav.iter().map(|b| (b.id, 1, b.enabled))).collect();
        let focus = self.focus.or_else(|| self.default_focus(content));
        match act {
            Act::Choose => {
                if let Some(id) = focus {
                    self.press(world, id);
                }
            }
            Act::Back => {
                // (on the copy's question, Keep copying; on the copy, Cancel, which asks)
                let back = self.backs().find(|id| buttons.iter().any(|(b, _, on)| b == id && *on));
                if let Some(id) = back {
                    self.press(world, id);
                }
            }
            Act::Primary => {
                if let Some(id) = way_on(&content.nav) {
                    self.press(world, id);
                }
            }
            _ => {
                let rows: Vec<(u8, bool)> = buttons.iter().map(|(_, r, on)| (*r, *on)).collect();
                let at = focus.and_then(|f| buttons.iter().position(|(b, _, _)| *b == f)).unwrap_or(0);
                if let Some((id, _, _)) = buttons.get(moved(&rows, at, act)) {
                    self.focus = Some(id);
                }
            }
        }
    }

    /// Whether Look again's look has been out for `LOOK_GRACE` without an answer: the page then says the folder
    /// hasn't answered, and Next sets the files up again without waiting (#873).
    fn looking_long(&self) -> bool {
        self.booting && self.again == Some(Again::Looking) && self.asked_at.is_some_and(|at| at.elapsed() >= LOOK_GRACE)
    }

    /// Gives up Look again's look (Next, or a disc dropped, once it has taken long): the setup is no longer
    /// booting, so play_menu.rs `finish_boot` drops the thread's channel, and its late answer can't undo what
    /// is chosen from here (#873). The thread goes on until the folder answers, then finds nobody listening.
    fn abandon_look(&mut self) {
        self.booting = false;
        self.again = None;
        self.asked_at = None;
        self.seen.retain(|m| !matches!(*m, "booting" | "still-looking"));
        println!("setup: Look again: given up with no answer from the folder");
    }

    /// The button a page's focus starts on: the right-most of the bottom row that can be pressed (the way
    /// on; on the copy page Cancel, which asks first, and on its question Keep copying), unless the page
    /// asks for something first (Look again when the install file's folder has gone, Browse for a disc,
    /// Browse for a folder that is refused, Install when there's no ffmpeg); else the first that can be
    /// pressed.
    fn default_focus(&self, content: &Content) -> Option<&'static str> {
        // (Look again's folder hasn't answered: no button has the focus, so that a second Enter or A doesn't give
        // the look up by chance, as the copy's question keeps the focus off Cancel: #801's review)
        if self.looking_long() {
            return None;
        }
        let can = |id: &str| content.buttons().any(|b| b.id == id && b.enabled);
        let first = match self.page {
            Page::Welcome if matches!(self.came, Came::Gone { .. }) => Some(LOOK_AGAIN),
            Page::Disc if self.source.is_none() => Some(BROWSE_IMAGE),
            Page::Folder if !can(NEXT) && self.idle() => Some(BROWSE),
            Page::Ffmpeg if matches!(self.ffmpeg, Some(Err(_))) && self.winget.is_none() => Some(INSTALL_ID),
            _ => None,
        };
        first.filter(|id| can(id))
            .or_else(|| content.nav.iter().rev().find(|b| b.enabled && b.right).map(|b| b.id))
            .or_else(|| content.buttons().find(|b| b.enabled).map(|b| b.id))
    }

    /// Draws the page when what it shows has changed (`Content`), and keeps the focus on a button it has.
    fn draw(&mut self, world: &mut World, content: Content) {
        if self.drawn.as_ref().is_some_and(|(c, _)| *c == content) {
            return;
        }
        if let Some((_, drawn)) = self.drawn.take() {
            look::remove(world, drawn);
        }
        if let Some(f) = self.focus {
            if !content.buttons().any(|b| b.id == f && b.enabled) {
                self.focus = None;
            }
        }
        let drawn = look::draw(world, self.screen, &content);
        self.drawn = Some((content, drawn));
        self.drawn_page = Some(self.page);
        self.drawn_at = self.frames;
    }

    /// BF_TEST_SETUP's next step, when it is due (the module notes): `STEP_GAP` frames after the last step
    /// and after the page was drawn, the setup idle, no shot waiting (`quit`: every shot saved, `SHOTS_QUIT`
    /// frames after the last, as a shot is written a few frames after it is taken), and its `When`.
    fn step(&mut self, world: &mut World) {
        let Some((act, when)) = self.script.front() else { return };
        let gap = self.frames >= self.stepped + STEP_GAP && self.frames >= self.drawn_at + STEP_GAP;
        let shots = self.shots.as_ref().is_none_or(|s| match act {
            Do::Quit => s.settled(self.frames),
            _ => s.waiting.is_empty(),
        });
        let due = gap && shots && self.idle() && match when {
            When::Ready => !self.copying(),
            When::Frame(n) => self.frames >= *n,
            When::Moment(m) => self.seen.contains(m) && (!Page::ALL.iter().any(|p| p.name() == *m) || self.page.name() == *m),
        };
        if !due {
            return;
        }
        let Some((act, _)) = self.script.pop_front() else { return };
        self.stepped = self.frames;
        println!("setup: {SETUP_HOOK}: frame {}: {act:?}", self.frames);
        match act {
            Do::Key(key, shift) => {
                let mut keys = ButtonInput::<KeyCode>::default();
                if shift {
                    keys.press(KeyCode::ShiftLeft);
                }
                keys.press(key);
                for act in acts(Some(&keys), &[]) {
                    self.act(world, act);
                }
            }
            Do::Pad(button) => {
                let mut pad = Gamepad::default();
                pad.digital_mut().press(button);
                for act in acts(None, &[&pad]) {
                    self.act(world, act);
                }
            }
            Do::Click(id) | Do::Hover(id) => {
                let node = self.drawn.as_ref().and_then(|(_, d)| look::node_of(d, id));
                let Some(node) = node else {
                    eprintln!("{SETUP_HOOK}: the page {} has no button {id}", self.page.name());
                    std::process::exit(1);
                };
                let pressed = matches!(act, Do::Click(_));
                if let Some(mut i) = world.get_mut::<Interaction>(node) {
                    *i = if pressed { Interaction::Pressed } else { Interaction::Hovered };
                }
                if pressed {
                    self.clicked = Some(node);
                }
                // (read as the mouse's: `look::mouse` sees the press or the hover begin; the press is a click
                // once it is let go of, next frame)
                let mouse = self.drawn.as_mut().map(|(_, drawn)| look::mouse(world, drawn));
                if let Some((pressed, hovered)) = mouse {
                    if let Some(id) = hovered {
                        self.focus = Some(id);
                    }
                    if let Some(id) = pressed {
                        self.press(world, id);
                    }
                }
            }
            Do::Shot(name) => {
                if let Some(shots) = &mut self.shots {
                    shots.note(&name, self.frames.saturating_sub(SHOTS_GAP));
                }
            }
            Do::Drop(path) => {
                let window = world.query_filtered::<Entity, With<PrimaryWindow>>().iter(world).next().unwrap_or(Entity::PLACEHOLDER);
                world.send_event(FileDragAndDrop::DroppedFile { window, path_buf: path });
            }
            Do::Quit => {
                println!("setup: {SETUP_HOOK}: quit");
                world.send_event(AppExit::Success);
            }
        }
    }

    /// The setup going on by itself (`auto`: a test run without BF_TEST_SETUP), once idle, its shots taken,
    /// `STEP_GAP` frames after its last step: Next on each page once it has checked, Play on the last
    /// (`WAIT_HOOK`'s frames into it, if set). A refusal or a stop ends the run with 1 (after its shot,
    /// with BF_IMPORT_SHOTS), or starts the game with the files there (an image named first, #763's
    /// review).
    fn auto_step(&mut self, world: &mut World) {
        if !self.auto || self.booting || self.leaving.is_some() {
            return;
        }
        let settled = self.shots.as_ref().is_none_or(|s| s.waiting.is_empty());
        if !settled || !self.idle() || self.frames < self.stepped + STEP_GAP || self.frames < self.drawn_at + STEP_GAP {
            return;
        }
        // (BF_DATA_DIR names a folder without the files: nothing to copy into, as #762's run said it; with
        // BF_MISSING_SHOT the page is saved first, `missing_shot`)
        if self.message.is_some() {
            if std::env::var_os(game_files::SHOT_HOOK).is_none() {
                eprintln!("setup: {} is set and names a folder without the game's files: this run copies nothing, so it ends here", game_dir::DATA_HOOK);
                std::process::exit(1);
            }
            return;
        }
        // (a start that failed has only Quit, #1027: with BF_MISSING_SHOT the page is saved first)
        if matches!(self.came, Came::Stopped { .. }) {
            if std::env::var_os(game_files::SHOT_HOOK).is_none() {
                eprintln!("setup: the start failed, so this run ends here");
                std::process::exit(1);
            }
            return;
        }
        // (BF_TEST_PICK's picks: Browse for the disc on its page with none chosen, and once for the folder)
        let pick = self.picks.as_ref().is_some_and(|p| !p.is_empty());
        let browse = match self.page {
            Page::Disc if pick && self.source.is_none() => Some(BROWSE_IMAGE),
            Page::Folder if pick && !self.browsed => Some(BROWSE),
            _ => None,
        };
        if let Some(id) = browse {
            self.browsed |= id == BROWSE;
            self.stepped = self.frames;
            self.press(world, id);
            return;
        }
        let refused = match self.page {
            Page::Disc => matches!(self.report, Some(Err(_))),
            Page::Folder => self.surveyed().is_some_and(|s| s.refused.is_some()),
            Page::Copy => matches!(self.status.as_ref().and_then(|s| s.end.as_ref()), Some(End::Failed { .. })),
            _ => false,
        };
        if refused {
            if let Came::Named { present: Some(home) } = &self.came {
                println!("setup: the image named first wasn't imported; the game's files in {} are there, so Reloaded starts with them", game_dir::shown(home));
                self.booting = true;
                self.leaving = Some(Screen::Start);
                return;
            }
            match &mut self.shots {
                Some(shots) => {
                    if shots.quit.is_none() {
                        shots.quit = Some(self.frames + SHOTS_QUIT);
                    }
                }
                None => {
                    eprintln!("setup: a test run with no {SHOTS_HOOK}: nobody to read the page, so it ends here");
                    std::process::exit(1);
                }
            }
            return;
        }
        let next = match self.page {
            Page::Welcome => (self.source.is_some() || pick).then_some(NEXT),
            Page::Disc => matches!(self.report, Some(Ok(_))).then_some(NEXT),
            Page::Folder => self.surveyed().is_some().then_some(NEXT),
            Page::Ffmpeg => self.ffmpeg.is_some().then_some(NEXT),
            Page::Copy => None,
            Page::Done => {
                let waited = self.press.is_none_or(|n| self.done_at.is_some_and(|at| self.frames >= at + n));
                let shots = self.shots.as_ref().is_none_or(|s| s.settled(self.frames));
                (waited && shots).then_some(PLAY)
            }
        };
        if let Some(id) = next {
            self.stepped = self.frames;
            self.press(world, id);
        }
    }

    /// BF_MISSING_SHOT (play_game_files.rs `SHOT_HOOK`): the first page saved at `SHOT_FRAME`, and the run
    /// quit at `SHOT_QUIT` unless a disc was given (a drop, BF_TEST_DROP).
    fn missing_shot(&mut self, world: &mut World) {
        let Some(file) = std::env::var_os(game_files::SHOT_HOOK) else { return };
        if self.frames == game_files::SHOT_FRAME {
            world.spawn(Screenshot::primary_window()).observe(save_to_disk(PathBuf::from(file)));
            // (BF_IMPORT_SHOTS' next a few frames on: Bevy takes one screenshot of a window a frame, and
            // skips the second)
            if let Some(shots) = &mut self.shots {
                shots.next = shots.next.max(self.frames + SHOTS_GAP);
            }
        } else if self.frames >= game_files::SHOT_QUIT && self.source.is_none() {
            world.send_event(AppExit::Success);
        }
    }

    /// BF_IMPORT_SHOTS' frame: a waiting shot saved when it is due, and the quit of a run that ended with a
    /// refusal.
    fn shoot(&mut self, world: &mut World) {
        let frames = self.frames;
        let Some(shots) = &mut self.shots else { return };
        if frames >= shots.next {
            if let Some(name) = shots.waiting.pop_front() {
                shots.count += 1;
                let file = shots.dir.join(format!("{:02}-{name}.png", shots.count));
                let _ = std::fs::create_dir_all(&shots.dir);
                println!("{SHOTS_HOOK}: frame {frames}: {}", file.display());
                world.spawn(Screenshot::primary_window()).observe(save_to_disk(file));
                shots.next = frames + SHOTS_GAP;
                shots.last = Some(frames);
            }
        }
        if shots.quit.is_some_and(|q| frames >= q) && shots.waiting.is_empty() {
            println!("{SHOTS_HOOK}: the setup didn't put the files in: the run ends with 1");
            std::process::exit(1);
        }
    }

    /// The buttons Esc and B press on the page up, in the order they are looked for: `BACKS`, and on OPTIONS'
    /// Game Folder's last page its one button, "Back to OPTIONS", which is Play under another name (#841: they
    /// did nothing there, where the disc page's button of the same words is a real Back).
    fn backs(&self) -> impl Iterator<Item = &'static str> {
        let last = self.page == Page::Done && matches!(self.came, Came::Change { .. });
        BACKS.into_iter().chain(last.then_some(PLAY))
    }

    /// What the page up shows (`Content`), from where the setup is (`page_content`), and whether its legend
    /// names Esc and B: where the page has a button they press, on or off (`backs`: a Cancel that is off while
    /// the copy stops keeps the legend as it was).
    fn content(&self) -> Content {
        let mut c = self.page_content();
        let back = c.buttons().any(|b| self.backs().any(|id| id == b.id));
        c.back = back;
        c
    }

    /// The page's title, lines and buttons (`content`). While the boot reads the files behind it, its buttons
    /// are off and it says so.
    fn page_content(&self) -> Content {
        let mut c = Content { step: self.page.step(), ..Default::default() };
        if let Came::Stopped { why } = &self.came {
            stopped_page(why, super::release::said_where(), &mut c);
            return c;
        }
        if let Some((title, lines)) = &self.message {
            // (BF_DATA_DIR's: the trouble's words, no step, and Quit)
            c.step = 0;
            c.title = title.clone();
            c.lines = lines.clone();
            c.after.push((Look::Note, format!("This run reads only the folder {} names, so the setup can't copy the game's files into it. Unset \
                                               {} to use the setup.", game_dir::DATA_HOOK, game_dir::DATA_HOOK)));
            c.nav.push(Button::new(QUIT, "Quit").right());
            return c;
        }
        match self.page {
            Page::Welcome => self.welcome(&mut c),
            Page::Disc => self.disc_page(&mut c),
            Page::Folder => self.folder_page(&mut c),
            Page::Ffmpeg => self.ffmpeg_page(&mut c),
            Page::Copy => self.copy_page(&mut c),
            Page::Done => self.done_page(&mut c),
        }
        if self.booting && self.page != Page::Done {
            // (Look again's boot looks for the files, and starts the game when they are there: #825, as the
            // last page's Play says "Starting...")
            let looking = self.again == Some(Again::Looking);
            // (a folder that hasn't answered for a while, a network one that can't be reached: the page says so,
            // and Next sets the files up again without it, #873)
            let long = self.looking_long();
            c.after.push((Look::Note, match (looking, long) {
                (true, true) => "Still looking: that folder hasn't answered yet. Next sets them up again without waiting.",
                (true, false) => "Looking for the game's files...",
                _ => "Starting the game...",
            }.into()));
            for b in c.actions.iter_mut().chain(c.nav.iter_mut()) {
                b.enabled = long && matches!(b.id, NEXT | QUIT);
                if looking && b.id == LOOK_AGAIN {
                    b.label = "Looking...".into();
                }
            }
        }
        c
    }

    /// The first page: what Reloaded needs and what the setup does; files that didn't read said first; with
    /// the files there (an image named), Play. A folder the files went missing from (`Came::Gone`: an
    /// unplugged drive) has a page of its own (`gone`).
    fn welcome(&self, c: &mut Content) {
        if let Came::Gone { folder } = &self.came {
            return gone(folder, self.gone_check.answer, self.again == Some(Again::Missed), c);
        }
        let files = disc::KNOWN[0].bytes;
        let made = MOVIES_BYTES + DEMOS_BYTES;
        match &self.came {
            Came::Unreadable { data, error } => {
                c.title = "The game's files need copying again".into();
                c.lines.push((Look::Warn, "Reloaded found the game's files, but they didn't read:".into()));
                c.lines.push((Look::Path, game_dir::shown(data)));
                c.lines.push((Look::Note, error.clone()));
                c.lines.push((Look::Text, "This setup copies them again from your Brute Force disc.".into()));
            }
            Came::Named { present: Some(home) } => {
                c.title = "Brute Force Reloaded".into();
                c.lines.push((Look::Text, "The game's files are in this folder already:".into()));
                c.lines.push((Look::Path, game_dir::shown(home)));
                c.lines.push((Look::Text, "You gave Reloaded a disc image: this setup copies what is missing from it, and makes the movies and demos \
                                           that aren't there yet. Or play with what is there.".into()));
            }
            _ => {
                c.title = "Welcome to Brute Force Reloaded".into();
                c.lines.push((Look::Text, "Brute Force Reloaded plays the original Brute Force (Xbox, 2003) from your own copy of the disc. This setup \
                                           copies what it needs from the disc, once, into a folder on this PC: you won't need the disc again.".into()));
            }
        }
        c.lines.push((Look::Text, "You need:".into()));
        c.lines.push((Look::Bullet, "an image of your Brute Force disc (an .iso file), or a folder you copied the disc into;".into()));
        c.lines.push((Look::Bullet, "the European (PAL) disc: Reloaded is made and tested with it, and other discs aren't supported yet;".into()));
        c.lines.push((Look::Bullet, format!("about {} free on a drive: {} of the game's files, and about {} of movies and demos made from the \
                                             disc's;", tenths(files + made), disc::gb(files), tenths(made))));
        c.lines.push((Look::Bullet, "ffmpeg, a free program, to make the movies and demos: the setup helps you get it.".into()));
        c.after.push((Look::Note, "Press Next to choose your disc. You can also drop it on this window at any time.".into()));
        c.nav.push(match &self.came {
            Came::Named { present: Some(_) } => Button::new(PLAY, "Play now"),
            _ => Button::new(QUIT, "Quit"),
        });
        c.nav.push(Button::new(NEXT, "Next").right());
    }

    /// The second page: the disc, Browse, and its check.
    fn disc_page(&self, c: &mut Content) {
        c.title = "Your Brute Force disc".into();
        if matches!(self.came, Came::Change { .. }) {
            c.lines.push((Look::Text, "To put the game's files in another folder, Reloaded copies them there from your disc again. Choose its \
                                       image (an .iso file), or the folder you copied the disc into. You can drop it on this window too.".into()));
        } else {
            c.lines.push((Look::Text, "Choose the image of your disc (an .iso file), or the folder you copied the disc into. You can drop it on \
                                       this window too.".into()));
        }
        c.lines.push(match &self.source {
            Some(s) => (Look::Field, game_dir::shown(s)),
            None => (Look::Empty, "No disc chosen yet".into()),
        });
        let browsing = self.picking.is_some();
        c.actions.push(Button::new(BROWSE_IMAGE, "Browse for an image...").enabled(!browsing));
        c.actions.push(Button::new(BROWSE_DISC, "Browse for a folder...").enabled(!browsing));
        let mut next = "Next";
        if browsing {
            c.after.push((Look::Note, "Choose it in the window that opened.".into()));
        }
        // (OPTIONS' Game Folder: the disc the files were copied from, still looked for, #1026)
        if self.finding_disc.is_some() {
            c.after.push((Look::Note, "Looking for the disc they were copied from...".into()));
        }
        if let Some((Pick::Image | Pick::DiscFolder, why)) = &self.pick_failed {
            c.after.push((Look::Warn, "The window to choose it in didn't work".into()));
            c.after.push((Look::Note, format!("{why}. Try Browse again, or drop the image on this window.")));
        }
        match (&self.source, &self.report) {
            (None, _) => {}
            (Some(_), None) => c.after.push((Look::Note, "Checking the disc...".into())),
            (Some(_), Some(Ok(r))) if r.known.is_some_and(|k| k.tested) => {
                c.after.push((Look::Good, format!("{}, version {}, {}: the disc Reloaded is made with.", r.cert.title, r.cert.version, r.region.says())));
                let from = if r.reloaded_copy { "A copy Reloaded made of it. " } else if r.region_free() { "A region-free copy of it. " } else { "" };
                let then = if lacks(r).is_some() { "." } else { ", then the disc's movies and its Game Demos launcher to convert." };
                c.after.push((Look::Note, format!("{from}{} files to copy ({}){then}", r.files.len(), disc::gb(r.bytes))));
                c.after.extend(lacks(r).map(|t| (Look::Note, t)));
            }
            (Some(_), Some(Ok(r))) => {
                c.after.push((Look::Text, format!("{}.", r.disc())));
                c.after.extend(r.lines().into_iter().filter(|(k, _)| *k == Kind::Warn).map(|(_, t)| (Look::Warn, t)));
                if r.reloaded_copy {
                    c.after.push((Look::Note, "A copy Reloaded made of it.".into()));
                }
                c.after.extend(lacks(r).map(|t| (Look::Note, t)));
                c.after.push((Look::Note, "Reloaded is made with the European disc. You can go on with this one: \"Use it anyway\".".into()));
                next = "Use it anyway";
            }
            (Some(_), Some(Err(f))) => {
                c.after.extend(from_kinds(&f.lines(), Look::Bad));
                c.after.push((Look::Note, "Choose another image or folder.".into()));
            }
        }
        // (OPTIONS' Game Folder: this page's Back leaves the setup, `press`)
        c.nav.push(Button::new(BACK, if matches!(self.came, Came::Change { .. }) { "Back to OPTIONS" } else { "Back" }));
        c.nav.push(Button::new(NEXT, next).right().enabled(matches!(self.report, Some(Ok(_))) && !browsing));
    }

    /// The third page: the folder, Browse, the space, and its check.
    fn folder_page(&self, c: &mut Content) {
        c.title = "Where the game's files go".into();
        let current = match &self.came {
            Came::Change { current } => Some(current),
            _ => None,
        };
        match current {
            Some(current) => {
                c.lines.push((Look::Text, "The game's files are in this folder now:".into()));
                c.lines.push((Look::Path, game_dir::shown(current)));
                c.lines.push((Look::Text, "Choose the folder they go in instead. Reloaded copies them there from your disc, with the movies and \
                                           demos it makes, and reads them from there once the copy is whole. The folder they are in now is left \
                                           as it is.".into()));
            }
            None => c.lines.push((Look::Text, "Reloaded keeps the game's files here, with the movies and demos it makes from them, and reads them \
                                               from here each time it starts.".into())),
        }
        let hook = matches!(self.folder, Some((_, How::Hook)));
        match &self.folder {
            Some((folder, how)) => {
                c.lines.push((Look::Field, game_dir::shown(folder)));
                let said = match how {
                    How::Default => "The usual place: a folder named game beside Reloaded.".to_string(),
                    How::Picked { made: true, there: false } => format!("A new folder, {SUBFOLDER}, in the one you chose, which holds other things."),
                    // (#828: it said "A new folder" of one that was there. The copy writes the disc's files in it, an
                    // earlier copy's whole ones kept, the survey's lines say, and touches nothing else:
                    // bf_viewer::import `survey`)
                    How::Picked { made: true, there: true } => format!("The {SUBFOLDER} folder in the one you chose is there already: the game's \
                                                                         files go into it, and the rest of what it holds is left as it is."),
                    How::Picked { made: false, .. } => String::new(),
                    How::Hook => format!("{GAME_HOOK} names this folder (a test hook), so Browse is off."),
                    How::Remembered => "Where an earlier setup put them.".to_string(),
                };
                if !said.is_empty() {
                    c.lines.push((Look::Note, said));
                }
            }
            None => c.lines.push((Look::Empty, "No folder chosen yet: Browse for one.".into())),
        }
        let browsing = self.picking.is_some();
        c.actions.push(Button::new(BROWSE, "Browse...").enabled(!hook && !browsing));
        let default = game_dir::default_home();
        let chosen = self.folder.as_ref().map(|(f, _)| f.as_path());
        if !hook && default.as_ref().is_some_and(|d| offers_usual(d, chosen, current.map(PathBuf::as_path))) {
            c.actions.push(Button::new(DEFAULT, "Use the usual place").enabled(!browsing));
        }
        if browsing {
            c.after.push((Look::Note, "Choose it in the window that opened.".into()));
        }
        if let Some((Pick::Folder, why)) = &self.pick_failed {
            c.after.push((Look::Warn, "The window to choose it in didn't work".into()));
            c.after.push((Look::Note, format!("{why}. Try Browse again.")));
        }
        // (OPTIONS' Game Folder: the folder in use, one in it or one around it, is the survey's refusal,
        // `Refusal::InUse`: #825)
        let ok = match (&self.folder, self.surveyed()) {
            // (the folder picked isn't chosen until the look at it answers, which may take long: #1026)
            _ if self.looking_at.is_some() => {
                c.after.push((Look::Note, "Looking at the folder you chose...".into()));
                false
            }
            (None, _) => false,
            (Some(_), None) => {
                c.after.push((Look::Note, "Checking the folder...".into()));
                false
            }
            (Some(_), Some(s)) => match (&s.refused, &s.plan) {
                (Some(r), _) => {
                    c.after.extend(r.lines());
                    false
                }
                (None, Some(plan)) => {
                    c.after.extend(space_lines(s, plan));
                    true
                }
                (None, None) => false,
            },
        };
        c.nav.push(Button::new(BACK, "Back"));
        c.nav.push(Button::new(NEXT, "Next").right().enabled(ok && !browsing));
    }

    /// The fourth page: ffmpeg found or not, winget, the way on with or without it.
    fn ffmpeg_page(&self, c: &mut Content) {
        c.title = "Movies and demos".into();
        let (movies, demos) = self.surveyed().map_or((Sizes::default(), Sizes::default()), |s| (s.movies, s.demos));
        let minutes = ((movies.frames + demos.frames) as f64 / FRAME_RATE / 60.0).ceil();
        c.lines.push((Look::Text, "The disc's movies and the Game Demos launcher's videos are in formats Reloaded can't play. ffmpeg, a free \
                                   program, converts them after the game's files are copied.".into()));
        // (a source with neither, a copy Reloaded made: nothing for ffmpeg to do, so the page says why and
        // leaves ffmpeg out, #840)
        let nothing = self.surveyed().is_some_and(|s| s.nothing_to_convert);
        if nothing {
            c.lines.push((Look::Note, "What you chose has none of them, so there's nothing to convert. For them, go back and choose your disc or \
                                       its image.".into()));
        } else if movies.count + demos.count == 0 && self.surveyed().is_some() {
            c.lines.push((Look::Note, "They are all in this folder already: there's nothing to convert.".into()));
        } else if minutes > 0.0 {
            c.lines.push((Look::Note, format!("That takes about {minutes:.0} more {} ({} movies, {} parts of the launcher).",
                                              if minutes == 1.0 { "minute" } else { "minutes" }, movies.count, demos.count)));
        }
        let mut next = "Next";
        match (&self.ffmpeg, &self.winget) {
            _ if nothing => {}
            (None, _) => c.after.push((Look::Note, "Looking for ffmpeg...".into())),
            (Some(Ok(f)), _) => {
                c.after.push((Look::Good, format!("ffmpeg {} is ready ({}):", f.version, f.found.says())));
                c.after.push((Look::Path, game_dir::shown(&f.path)));
            }
            (Some(Err(_)), Some(Winget::Running(_))) => {
                c.after.push((Look::Text, "winget is installing ffmpeg in a window of its own: answer its questions there. This page sees ffmpeg \
                                           as soon as it is in.".into()));
            }
            (Some(Err(no)), winget) => {
                let (problem, path) = match no {
                    movies::NoFfmpeg::NotFound(_) => ("ffmpeg isn't on this PC".to_string(), None),
                    movies::NoFfmpeg::Named(p) => ("BF_FFMPEG names an ffmpeg that isn't there".to_string(), Some(p.clone())),
                    movies::NoFfmpeg::Broken { path, error } => (format!("The ffmpeg found didn't run ({error})"), Some(path.clone()).filter(|p| !p.as_os_str().is_empty())),
                    movies::NoFfmpeg::TooOld { path, version, lack } => (format!("The ffmpeg found ({version}) is too old: it has no {lack}"), Some(path.clone())),
                };
                c.after.push((Look::Warn, format!("{problem}: without it the menu plays on black, and the opening movies, the credits, the briefings \
                                                   and the title's DEMOS are left out.")));
                if let Some(p) = path {
                    c.after.push((Look::Path, game_dir::shown(&p)));
                }
                match winget {
                    Some(Winget::Ended(Ok(Some(0)))) => c.after.push((Look::Warn, "winget ended, and ffmpeg still isn't there: Look again in a moment, \
                                                                                    or start Reloaded again.".into())),
                    Some(Winget::Ended(Ok(Some(NOT_FOUND_CODE)))) => c.after.push((Look::Warn, "winget isn't on this PC (Windows 10 and 11 have it with \
                        the Microsoft Store's App Installer). Download ffmpeg from ffmpeg.org instead.".into())),
                    Some(Winget::Ended(Ok(code))) => c.after.push((Look::Warn, format!("winget ended without installing it ({}): its window says why, \
                                                                                        until a key is pressed there.",
                                                                                        code.map_or("stopped".to_string(), |c| format!("exit code {c}"))))),
                    Some(Winget::Ended(Err(why))) => c.after.push((Look::Warn, format!("winget couldn't be followed: {why}"))),
                    Some(Winget::NotRun(why)) => c.after.push((Look::Warn, why.clone())),
                    _ => {}
                }
                c.after.push((Look::Text, "Windows can install it with winget, the Windows Package Manager, which runs this:".into()));
                c.after.push((Look::Path, format!("winget {}", WINGET_ARGS.join(" "))));
                c.after.push((Look::Text, "Or download a Windows build from ffmpeg.org and put its ffmpeg.exe beside Reloaded, in:".into()));
                if let Some(exe) = std::env::current_exe().ok().and_then(|e| e.parent().map(game_dir::shown)) {
                    c.after.push((Look::Path, exe));
                }
                c.after.push((Look::Note, "This page looks for ffmpeg again every few seconds: once it is there, the page says so.".into()));
                c.actions.push(Button::new(INSTALL_ID, "Install with winget").enabled(!matches!(winget, Some(Winget::Running(_)))));
                c.actions.push(Button::new(LOOK_AGAIN, "Look again").enabled(self.looking.is_none()));
                next = "Continue without";
            }
        }
        c.nav.push(Button::new(BACK, "Back"));
        c.nav.push(Button::new(NEXT, next).right().enabled(self.ffmpeg.is_some()));
    }

    /// The fifth page: the copy's bar (`Live`) and Cancel; once it stopped, why, and the ways on.
    fn copy_page(&self, c: &mut Content) {
        let end = self.status.as_ref().and_then(|s| s.end.clone());
        // (the copy's own disc and folder: the ones it was started with)
        let (source, folder) = match &self.copy {
            Some(copy) => (game_dir::shown(&copy.source), game_dir::shown(&copy.target)),
            None => (String::new(), String::new()),
        };
        match end {
            None | Some(End::Done(..)) => {
                c.title = "Copying".into();
                c.lines.push((Look::Note, format!("From {source}")));
                c.lines.push((Look::Note, format!("Into {folder}")));
                c.live = true;
                if self.asking && !self.cancelled {
                    // (the question Cancel asks: Keep copying at the right, where the focus starts)
                    c.after.push((Look::Warn, "Cancel the copy?".into()));
                    c.after.push((Look::Note, "What is copied so far is kept, and Copy again goes on from where it stopped. Reloaded doesn't play \
                                               from the game's files until they are all in.".into()));
                    c.nav.push(Button::new(STOP, "Cancel the copy"));
                    c.nav.push(Button::new(KEEP, "Keep copying").right());
                } else {
                    c.after.push((Look::Note, "Cancel stops it: what is copied so far is kept, and copying again goes on from where it stopped. \
                                               Reloaded doesn't play from the game's files until they are all in.".into()));
                    c.nav.push(Button::new(CANCEL, "Cancel").right().enabled(!self.cancelled));
                }
            }
            Some(End::Failed { lines, .. }) => {
                let files_in = self.status.as_ref().is_some_and(|s| s.copied.is_some());
                if self.cancelled {
                    c.title = "The copy was cancelled".into();
                    c.lines.push((Look::Warn, if files_in {
                        "The game's files are in. What was converted so far is kept: Copy again converts the rest.".into()
                    } else {
                        "What was copied so far is kept, and Reloaded doesn't play from it until the copy is whole: Copy again goes on from where it \
                         stopped.".to_string()
                    }));
                } else {
                    c.title = "The copy stopped".into();
                    c.lines.extend(from_kinds(&lines, Look::Bad));
                }
                c.lines.push((Look::Note, format!("Into {folder}")));
                c.nav.push(Button::new(BACK, "Back"));
                c.nav.push(Button::new(AGAIN, "Copy again").right());
                // (the way on, last: the files are in, and the movies or the launcher wait; OPTIONS' Game
                // Folder then takes the new folder as it is)
                if files_in {
                    let change = matches!(self.came, Came::Change { .. });
                    c.nav.push(Button::new(PLAY, if change { "Use it without them" } else { "Play without them" }).right());
                }
            }
        }
    }

    /// The last page: what was copied and converted, what is missing and how to add it later (also after the
    /// copy page's "Play without them", the conversion cancelled or stopped), where the files are and whether
    /// that is remembered, and Play.
    fn done_page(&self, c: &mut Content) {
        let current = match &self.came {
            Came::Change { current } => Some(current),
            _ => None,
        };
        c.title = if current.is_some() { "The new folder is ready" } else { "Ready to play" }.into();
        let folder = self.copy.as_ref().map(|copy| copy.target.clone()).or_else(|| self.folder.as_ref().map(|(f, _)| f.clone())).unwrap_or_default();
        c.lines.push((Look::Good, "The game's files are in:".into()));
        c.lines.push((Look::Path, game_dir::shown(&folder)));
        let status = self.status.as_ref();
        // (a summary's sentences as details, its warnings and lists as they are)
        let quiet = |lines: Vec<(Look, String)>| lines.into_iter().map(|(l, t)| (if l == Look::Text { Look::Note } else { l }, t));
        // (the movies' part: what ffmpeg converted, or why they weren't; true when they wait for ffmpeg)
        let movie_lines = |c: &mut Content, outcome: &movies::Outcome| match outcome {
            movies::Outcome::Converted(s) => {
                c.lines.extend(quiet(from_kinds(&s.lines(), Look::Warn)));
                false
            }
            movies::Outcome::NoFfmpeg(..) => true,
            movies::Outcome::Failed(f) => {
                c.lines.extend(from_kinds(&f.lines(), Look::Warn));
                false
            }
        };
        let (mut movies_wait, mut demos_wait) = (false, false);
        // (the conversion cancelled or stopped before its end: the page says how to convert the rest)
        let mut cut_short = false;
        match status.and_then(|s| s.end.as_ref()) {
            Some(End::Done(summary, converted)) => {
                c.lines.push((Look::Note, summary.line()));
                movies_wait = movie_lines(c, &converted.movies);
                match &converted.demos {
                    demos::Outcome::Absent => {}
                    demos::Outcome::Converted(s) => c.lines.extend(quiet(from_kinds(&s.lines(), Look::Warn))),
                    demos::Outcome::NoFfmpeg(_, s) => {
                        demos_wait = true;
                        c.lines.extend(from_kinds(&s.problems(), Look::Warn));
                    }
                    demos::Outcome::Failed(f) => c.lines.extend(from_kinds(&f.lines(), Look::Warn)),
                }
                if converted.complete() {
                    c.lines.push((Look::Good, "The movies and the Game Demos launcher are in too.".into()));
                }
            }
            // (the copy page's "Play without them", or Game Folder's "Use it without them": the files are in,
            // and their conversion was cancelled or stopped on an error. What was copied, the movies if they
            // were done, what that leaves out and how to convert the rest later: #770's review, where the
            // first-run setup's went straight to the game)
            Some(End::Failed { .. }) => {
                if let Some(summary) = status.and_then(|s| s.copied.as_ref()) {
                    c.lines.push((Look::Note, summary.line()));
                }
                if let Some(outcome) = status.and_then(|s| s.converted.as_ref()) {
                    movies_wait = movie_lines(c, outcome);
                }
                // (an error's own words are where the run's lines go: the console, or a release build's log
                // file, play_release.rs `said_where`; #833: a release build has no console)
                let stopped = if self.cancelled {
                    "The conversion was cancelled".to_string()
                } else {
                    format!("The conversion stopped on an error{}", super::release::said_where().map_or_else(String::new, |w| format!(" (said {w})")))
                };
                c.lines.push((Look::Warn, format!("{stopped}: what was converted so far is kept, and the game goes on without the rest.")));
                cut_short = true;
            }
            None => {}
        }
        // (how to add what is missing later, in one line: #833, where a conversion cut short without ffmpeg had
        // both, each saying to drop the disc image. Without ffmpeg, install it first; the same drop converts
        // the rest of a conversion cut short)
        if movies_wait || demos_wait {
            let what = match (movies_wait, demos_wait) {
                (true, true) => "The movies and the Game Demos launcher weren't converted",
                (true, false) => "The movies weren't converted",
                _ => "The Game Demos launcher wasn't converted",
            };
            c.lines.push((Look::Warn, format!("{what}: there was no ffmpeg. Without {} the menu plays on black, and the opening movies, the \
                                               credits, the briefings and the title's DEMOS are left out.", if movies_wait && demos_wait { "them" } else { "it" })));
            c.lines.push((Look::Text, format!("To add them later, install ffmpeg (winget {}), then drop your disc image on {}: Reloaded copies \
                                               nothing it has already, and converts {}.", WINGET_ARGS.join(" "), game_dir::exe_name(),
                                              if cut_short { "what is missing" } else { "them" })));
        } else if cut_short {
            // (without ffmpeg a drop makes only the launcher's parts that need none, so the line says to install it
            // first, as the one above does: #833's review, where a conversion stopped before its movies' part had
            // said there was no ffmpeg, a panic's (BF_TEST_SETUP_FAIL=convert) or a cancel's, said the drop alone.
            // One the conversion ran with counts too: installed during the copy, after the setup looked, #841)
            let found = matches!(self.ffmpeg, Some(Ok(_))) || status.is_some_and(|s| s.ffmpeg);
            let install = if found { String::new() } else { format!("install ffmpeg (winget {}), then ", WINGET_ARGS.join(" ")) };
            c.lines.push((Look::Text, format!("To convert the rest later, {install}drop your disc image on {}: Reloaded copies nothing it has \
                                               already, and converts what is missing.", game_dir::exe_name())));
        }
        if let Some(current) = current {
            c.lines.push((Look::Text, "Reloaded reads them from there from now on. The folder they were in is left as it was: delete it when you \
                                       like, to free its space.".into()));
            c.lines.push((Look::Path, game_dir::shown(current)));
        }
        match &self.remembered {
            Some(Remembered::Saved(file)) => c.lines.push((Look::Note, format!("Reloaded notes this folder in {}, and looks there each time it starts.",
                                                                               game_dir::shown(file)))),
            Some(Remembered::NoSaves) => c.lines.push((Look::Note, "This run keeps no saves (a test run), so the next start won't know this \
                                                                    folder unless it is the usual place.".into())),
            Some(Remembered::Failed(why)) => c.lines.push((Look::Warn, format!("Reloaded couldn't note this folder for the next start ({why}): it \
                                                                                will ask for the game's files again."))),
            Some(Remembered::Default | Remembered::Hook) | None => {}
        }
        // (the first-run setup's tick box, the product owner's of 2026-12-19, #770: whether Reloaded checks for a
        // newer release, what that sends, and where it changes later; not OPTIONS' Game Folder's, opened from
        // the setting's own tab)
        if current.is_none() {
            c.actions.push(Button::new(UPDATES, "Check for new releases when Reloaded starts").tick_box(self.updates).enabled(!self.booting));
            c.after.push((Look::Note, "\"Check for new releases when Reloaded starts\" asks GitHub once each start, and sends it only \
                                       Reloaded's version. You can change it later in OPTIONS, GAME FILES.".into()));
            // (#849: the second tick box of the first-run setup's last page, ticked at first)
            c.actions.push(Button::new(SHORTCUT, "Create a desktop shortcut").tick_box(self.shortcut).enabled(!self.booting));
        }
        if self.booting {
            c.after.push((Look::Note, "Starting the game...".into()));
        }
        if current.is_some() {
            c.nav.push(Button::new(PLAY, "Back to OPTIONS").right());
            return;
        }
        c.nav.push(Button::new(PLAY, if self.booting { "Starting..." } else { "Play" }).right().enabled(!self.booting));
    }
}

/// The page of a start that failed (#1027, `Came::Stopped`): that Reloaded met an error it didn't expect while
/// it read the game's files, the error's words (the first 300 characters of a long one), where they are said
/// too (`said`, play_release.rs `said_where`), and Quit. Reloaded's own words.
fn stopped_page(why: &str, said: Option<String>, c: &mut Content) {
    c.step = 0;
    c.title = "Reloaded couldn't start".into();
    c.lines.push((Look::Warn, "It met an error it didn't expect while reading the game's files, and it can't go on.".into()));
    let start: String = why.chars().take(300).collect();
    c.lines.push((Look::Note, if start.len() < why.len() { format!("{start}...") } else { start }));
    c.lines.push((Look::Text, "Quit, then start Reloaded again.".into()));
    if let Some(said) = said {
        c.after.push((Look::Note, format!("The error is said {said} too.")));
    }
    c.nav.push(Button::new(QUIT, "Quit").right());
}

/// The first page when the files aren't in the folder the install file names (`Came::Gone`, #801's review:
/// a returning player whose drive is unplugged): that folder, what is wrong with it (its drive isn't there,
/// it isn't there, or it is there without the files; or, the page being drawn again as things change, that
/// the files look to be there again: #825, where it said they weren't. `look` is the last background answer
/// (#830), or None while the first look waits ("Checking the folder..."). "Look to be": the page sees only
/// their key file, which may not read, #825's review; Look again's boot reads it), Look again (the boot
/// reads again, the page saying so with its buttons off while it does, `Setup::content`, and this page
/// comes back if they still aren't there, `missed` then saying that it looked: #825; the focus starts on
/// it, `default_focus`, as the page says to press it), and Next to set them up again. Reloaded's own words.
fn gone(folder: &Path, look: Option<GoneLook>, missed: bool, c: &mut Content) {
    // (the lookup's key file may be there without reading correctly)
    let back = look == Some(GoneLook::Files);
    c.title = if back { "The game's files look to be back" } else { "The game's files aren't there" }.into();
    let reads = if back { "Reloaded reads them from this folder:" } else { "Reloaded reads them from this folder, and can't find them there now:" };
    c.lines.push((Look::Text, reads.into()));
    c.lines.push((Look::Path, game_dir::shown(folder)));
    c.lines.push(match look {
        None => (Look::Note, "Checking the folder...".into()),
        Some(GoneLook::NoDrive) => (Look::Warn, "Its drive isn't there. If it is a drive you unplugged, plug it in, then press Look again.".into()),
        Some(GoneLook::NoFolder) => (Look::Warn, "That folder isn't there now: it was moved, renamed or deleted. If you moved it back, press Look again.".into()),
        Some(GoneLook::Files) => (Look::Good, "The game's files look to be in it again: press Look again.".into()),
        Some(GoneLook::NoFiles) => (Look::Warn, "The folder is there, but the game's files aren't in it now. If you put them back, press Look again.".into()),
    });
    if missed && !back {
        c.lines.push((Look::Note, "Reloaded looked again: they still aren't there.".into()));
    }
    c.lines.push((Look::Text, "Or set them up again: Next takes you through choosing your Brute Force disc (an .iso image, or a folder you \
                               copied it into) and where the files go.".into()));
    c.after.push((Look::Note, "You can also drop your disc image on this window at any time.".into()));
    c.nav.push(Button::new(QUIT, "Quit"));
    c.nav.push(Button::new(LOOK_AGAIN, "Look again").right());
    c.nav.push(Button::new(NEXT, "Next").right());
}

/// What the disc or folder chosen can't give a copy of the movies and the launcher, if anything (the disc
/// page's note; #840: a copy Reloaded made has neither, and a folder copied by hand may lack one).
/// Reloaded's own words.
fn lacks(r: &Report) -> Option<String> {
    let what = match (r.movies > 0, r.launcher) {
        (true, true) => return None,
        (true, false) => "its Game Demos launcher",
        (false, true) => "the disc's movies",
        (false, false) => "the disc's movies or its Game Demos launcher",
    };
    Some(format!("It has none of {what} to convert: for them, choose your disc or its image."))
}

/// The third page's lines for a folder that will do (`survey`'s): the space needed (what is left to copy and
/// to make there) and free, an earlier copy there, then that it will do, or a warning when the drive has
/// room for the files but not for all the movies and demos, and one for OneDrive.
fn space_lines(s: &Survey, plan: &Plan) -> Vec<(Look, String)> {
    let mut out = Vec::new();
    let made = s.movies.bytes + s.demos.bytes;
    let free = plan.free.map_or(String::new(), |f| format!(" Free on the drive: {}.", disc::gb(f)));
    if plan.copy.is_empty() && s.movies.count + s.demos.count == 0 {
        let what = if s.nothing_to_convert { "The game's files are all in this folder already" } else {
            "The game's files, the movies and the launcher are all in this folder already"
        };
        out.push((Look::Text, format!("{what}: nothing to copy.{free}")));
    } else if s.nothing_to_convert {
        out.push((Look::Text, format!("Space needed: about {} (the game's files: what you chose has no movies or launcher to convert).{free}",
                                      disc::gb(plan.need))));
    } else {
        out.push((Look::Text, format!("Space needed: about {} (the game's files {}, the movies {}, the Game Demos launcher {}).{free}",
                                      disc::gb(plan.need + made), disc::gb(plan.need), disc::gb(s.movies.bytes), disc::gb(s.demos.bytes))));
    }
    if !plan.kept.is_empty() && !plan.copy.is_empty() {
        out.push((Look::Note, format!("An earlier copy of this disc is here: its {} files are kept, and the other {} copied.", plan.kept.len(), plan.copy.len())));
    }
    match plan.free {
        Some(free) => {
            if free < plan.need + made + disc::MARGIN {
                out.push((Look::Warn, format!("That's room for the game's files, but not for all the movies and demos (about {} more): free some \
                                               room, or choose another drive.", disc::gb((plan.need + made + disc::MARGIN).saturating_sub(free)))));
            } else {
                out.push((Look::Good, "Reloaded can write here, and the drive has the room.".into()));
            }
        }
        None => out.push((Look::Good, "Reloaded can write here.".into())),
    }
    if s.cloud {
        out.push((Look::Warn, "This folder is in OneDrive, which would upload the gigabytes, and fetch those it keeps online only as Reloaded \
                               reads them. A folder outside OneDrive is better.".into()));
    }
    out
}

/// Keeps the folder for the next start (the copy's start, `Setup::start_copy`): for this run at once
/// (game_dir.rs `choose`: the boot after the copy reads it), and in the saves' install file (play_saves.rs
/// `GameFiles`) when it isn't `game` beside the exe, or when it is and an earlier setup's folder is
/// written there (cleared). Nothing with BF_GAME_DIR (it names the folder whatever is kept), nor without a
/// saves folder.
fn remember(world: &mut World, folder: &Path, how: How) -> Remembered {
    if how == How::Hook {
        return Remembered::Hook;
    }
    let chosen = (!game_dir::default_home().is_some_and(|d| same_folder(&d, folder))).then(|| folder.to_path_buf());
    let before = game_dir::chosen();
    game_dir::choose(chosen.clone());
    let Some(mut saves) = world.get_resource_mut::<Saves>() else { return Remembered::NoSaves };
    let Some(file) = saves.folder().map(|d| d.join(format!("{INSTALL}.toml"))) else { return Remembered::NoSaves };
    if chosen.is_none() && before.is_none() {
        return Remembered::Default;
    }
    match saves.save(&GameFiles { folder: chosen.clone() }, &()) {
        Ok(()) if chosen.is_some() => {
            println!("setup: the folder is noted in {}", game_dir::shown(&file));
            Remembered::Saved(file)
        }
        Ok(()) => Remembered::Default,
        Err(why) => {
            eprintln!("setup: the folder couldn't be noted: {why}");
            Remembered::Failed(why)
        }
    }
}

/// Windows' own dialogs for Browse (#801: the `rfd` crate's, IFileOpenDialog), on a thread, owned by
/// Reloaded's window.
#[cfg(windows)]
mod dialog {
    use super::{within, Job, Pick};
    use bevy::prelude::*;
    use bevy::window::{PrimaryWindow, RawHandleWrapper};
    use raw_window_handle::{DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, RawDisplayHandle, RawWindowHandle, WindowHandle};
    use std::path::PathBuf;
    use std::time::Duration;

    /// Reloaded's window as a dialog's owner: its handles, as bevy keeps them.
    struct Owner(RawWindowHandle, RawDisplayHandle);

    impl HasWindowHandle for Owner {
        /// The window's handle.
        fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
            // SAFETY: Reloaded's own window, which bevy keeps while the app runs; the dialog only takes it as
            // its owner (a modal dialog's owner may be another thread's window)
            Ok(unsafe { WindowHandle::borrow_raw(self.0) })
        }
    }

    impl HasDisplayHandle for Owner {
        /// The display's handle (Windows': nothing to it).
        fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
            // SAFETY: as `window_handle`'s
            Ok(unsafe { DisplayHandle::borrow_raw(self.1) })
        }
    }

    /// Opens the dialog for `what` on a thread, starting in the first of `start` that is there (`first_dir`):
    /// its job, whose answer is the path picked (None: cancelled).
    pub fn start(world: &mut World, what: Pick, start: Vec<PathBuf>) -> Option<Job<Option<PathBuf>>> {
        let owner = world.query_filtered::<&RawHandleWrapper, With<PrimaryWindow>>().iter(world).next()
            .map(|h| Owner(h.get_window_handle(), h.get_display_handle()));
        let title = match what {
            Pick::Image => "Your Brute Force disc image",
            Pick::DiscFolder => "The folder you copied the Brute Force disc into",
            Pick::Folder => "Where the game's files go",
        };
        let mut dialog = rfd::FileDialog::new().set_title(title);
        if what == Pick::Image {
            dialog = dialog.add_filter("Xbox disc image (.iso)", &["iso"]).add_filter("All files", &["*"]);
        }
        if let Some(owner) = &owner {
            dialog = dialog.set_parent(owner);
        }
        Some(Job::start(move || {
            let dialog = match first_dir(start) {
                Some(dir) => dialog.set_directory(dir),
                None => dialog,
            };
            match what {
                Pick::Image => dialog.pick_file(),
                Pick::DiscFolder | Pick::Folder => dialog.pick_folder(),
            }
        }))
    }

    /// How long a dialog waits to find the folder it starts in (#873; Reloaded's own): a network folder that
    /// can't be reached answers after some 21 s, and the dialog then opens where it likes instead.
    const START_WAIT: Duration = Duration::from_secs(1);

    /// The first of `candidates` that is a folder, or None when the answer takes longer than `START_WAIT`
    /// (`within`).
    pub(super) fn first_dir(candidates: Vec<PathBuf>) -> Option<PathBuf> {
        within(START_WAIT, move || candidates.into_iter().find(|d| d.is_dir())).flatten()
    }
}

/// No dialog elsewhere (Reloaded's first release is Windows only, #763).
#[cfg(not(windows))]
mod dialog {
    use super::{Job, Pick};
    use bevy::prelude::*;
    use std::path::PathBuf;

    /// None: no dialog.
    pub fn start(_world: &mut World, _what: Pick, _start: Vec<PathBuf>) -> Option<Job<Option<PathBuf>>> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// BF_TEST_SETUP's steps: keys, the pad, buttons, shots, drops, the frame or the moment they wait for;
    /// a wrong one says what is wrong.
    #[test]
    fn the_steps() {
        let steps = parse_script("enter; shift+tab ;pad:a@40;click:browse-image@disc;hover:next;shot:disc page@checked;drop:D:\\ISO\\Brute Force.iso;esc@copy-25;quit").unwrap();
        let steps: Vec<(Do, When)> = steps.into_iter().collect();
        assert_eq!(steps[0], (Do::Key(KeyCode::Enter, false), When::Ready));
        assert_eq!(steps[1], (Do::Key(KeyCode::Tab, true), When::Ready));
        assert_eq!(steps[2], (Do::Pad(GamepadButton::South), When::Frame(40)));
        assert_eq!(steps[3], (Do::Click(BROWSE_IMAGE), When::Moment("disc")));
        assert_eq!(steps[4], (Do::Hover(NEXT), When::Ready));
        assert_eq!(steps[5], (Do::Shot("disc_page".into()), When::Moment("checked")));
        assert_eq!(steps[6], (Do::Drop(PathBuf::from("D:\\ISO\\Brute Force.iso")), When::Ready));
        assert_eq!(steps[7], (Do::Key(KeyCode::Escape, false), When::Moment("copy-25")));
        assert_eq!(steps[8], (Do::Quit, When::Ready));
        assert!(parse_script("click:nope").unwrap_err().contains("no button"));
        assert!(parse_script("enter@nowhere").unwrap_err().contains("no moment"));
        assert!(parse_script("jump").unwrap_err().contains("not a step"));
        assert!(parse_script("shot:").unwrap_err().contains("a name"));
        // (a drop's path may hold an @ that isn't a moment)
        assert_eq!(parse_step("drop:D:\\a@b\\x.iso").unwrap().0, Do::Drop(PathBuf::from("D:\\a@b\\x.iso")));
        // (the copy's question, #801's review: its buttons, at a moment of the copy)
        assert_eq!(parse_step("click:stop@copy").unwrap(), (Do::Click(STOP), When::Moment("copy")));
        assert_eq!(parse_step("click:keep").unwrap().0, Do::Click(KEEP));
        assert_eq!(parse_step("pad:start@copy-25").unwrap(), (Do::Pad(GamepadButton::Start), When::Moment("copy-25")));
    }

    /// START presses the page's way on, never a way to stop the copy (#801's review): the copy page's Cancel
    /// alone at the right, or its question's two, give it nothing to press but Keep copying.
    #[test]
    fn start_never_cancels() {
        let nav = |b: &[(&'static str, bool)]| -> Vec<Button> {
            b.iter().map(|(id, right)| if *right { Button::new(*id, *id).right() } else { Button::new(*id, *id) }).collect()
        };
        assert_eq!(way_on(&nav(&[(QUIT, false), (BACK, false), (NEXT, true)])), Some(NEXT));
        assert_eq!(way_on(&nav(&[(CANCEL, true)])), None, "the copy: Cancel alone");
        assert_eq!(way_on(&nav(&[(STOP, false), (KEEP, true)])), Some(KEEP), "the question: Keep copying");
        assert_eq!(way_on(&nav(&[(STOP, true)])), None);
        let mut off = nav(&[(BACK, true), (NEXT, true)]);
        off[1].enabled = false;
        assert_eq!(way_on(&off), Some(BACK), "Next can't be pressed: the next one along");
        assert_eq!(way_on(&nav(&[(QUIT, false)])), None, "none at the right");
    }

    /// The mouse (#801's review): a button let go of over it is a click, the cursor coming onto it a hover;
    /// a press beginning, and a press let go of elsewhere, are nothing.
    #[test]
    fn a_click_is_the_release() {
        use bevy::ui::Interaction as I;
        assert_eq!(look::heard(I::Pressed, I::Hovered), Some(look::Heard::Clicked));
        assert_eq!(look::heard(I::None, I::Hovered), Some(look::Heard::Hovered));
        assert_eq!(look::heard(I::Hovered, I::Pressed), None, "the press beginning");
        assert_eq!(look::heard(I::None, I::Pressed), None);
        assert_eq!(look::heard(I::Pressed, I::None), None, "let go of elsewhere");
        assert_eq!(look::heard(I::Hovered, I::Hovered), None);
    }

    /// "Install with winget"'s line (#801's review): `start /wait` opens winget's own console window, with
    /// winget's arguments, a pause when it fails and its exit code handed back; the outer cmd.exe's delayed
    /// expansion off and the inner one's on.
    #[test]
    fn the_winget_line() {
        let line = winget_line();
        let head = format!("/d /v:off /c start \"{WINGET_TITLE}\" /wait cmd.exe /d /v:on /c \"winget {} & ", WINGET_ARGS.join(" "));
        assert!(line.starts_with(&head), "{line}");
        assert!(line.contains("set \"rc=!errorlevel!\"") && line.contains("if not \"!rc!\"==\"0\" (") && line.contains("& pause)"), "{line}");
        assert!(line.ends_with("& exit !rc!\""), "{line}");
        assert!(!line.contains('%'), "no % for cmd.exe to expand as it reads the line");
        // (the quotes pair up, so cmd.exe reads every & inside them as text until the inner one runs)
        assert_eq!(line.matches('"').count() % 2, 0);
    }

    /// The first page when the install file's folder has gone (#801's review): it names the folder and says
    /// what is wrong (a drive that isn't there, a folder that isn't, a folder without the files), with Look
    /// again and Next; after a look that found nothing, that it looked (#825).
    #[test]
    fn the_folder_gone() {
        let dir = std::env::temp_dir().join(format!("bf_setup_gone_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("empty")).unwrap();
        let page = |folder: &Path, missed: bool| {
            let mut c = Content::default();
            gone(folder, Some(look_gone(folder)), missed, &mut c);
            c
        };
        let empty = page(&dir.join("empty"), false);
        assert_eq!(empty.lines[1], (Look::Path, game_dir::shown(&dir.join("empty"))));
        assert!(empty.lines[2].1.contains("files aren't in it"), "{:?}", empty.lines[2]);
        assert!(!empty.lines.iter().any(|(_, t)| t.contains("looked again")), "no look yet");
        assert!(page(&dir.join("moved"), false).lines[2].1.contains("moved, renamed or deleted"));
        if cfg!(windows) && !Path::new("Q:\\").exists() {
            assert!(page(Path::new("Q:\\Games\\Brute Force"), false).lines[2].1.contains("plug it in"));
        }
        assert_eq!(empty.nav.iter().map(|b| b.id).collect::<Vec<_>>(), [QUIT, LOOK_AGAIN, NEXT]);
        assert_eq!(way_on(&empty.nav), Some(NEXT));
        let missed = page(&dir.join("empty"), true);
        assert_eq!(missed.lines[3], (Look::Note, "Reloaded looked again: they still aren't there.".to_string()), "under what is wrong");
        // (the files put back while the page is up: it says they look to be, and not that they aren't there,
        // #825; "look to be", as a key file that doesn't read, as this one, says so too: #825's review)
        std::fs::create_dir_all(dir.join("back").join(DATA)).unwrap();
        std::fs::write(dir.join("back").join(DATA).join(KEY), "x").unwrap();
        let back = page(&dir.join("back"), true);
        assert_eq!(back.title, "The game's files look to be back");
        assert_eq!(back.lines[2], (Look::Good, "The game's files look to be in it again: press Look again.".to_string()));
        assert!(!back.lines.iter().any(|(_, t)| t.contains("still aren't") || t.contains("can't find")), "{:?}", back.lines);
        assert_eq!(back.nav.iter().map(|b| b.id).collect::<Vec<_>>(), [QUIT, LOOK_AGAIN, NEXT]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// `within` gives a quick look's answer, and None for one that takes longer than the wait, without waiting
    /// for it (#1026: OPTIONS' Game Folder and the copy's start look at folders on the window's thread so).
    #[test]
    fn a_slow_look_is_given_up() {
        assert_eq!(within(Duration::from_secs(10), || 7), Some(7));
        let (go, held) = std::sync::mpsc::channel::<()>();
        let started = Instant::now();
        // (held for 10 s at most, so that a wait without its limit fails here and doesn't hang)
        assert_eq!(within(Duration::from_millis(20), move || held.recv_timeout(Duration::from_secs(10)).is_err()), None);
        assert!(started.elapsed() < Duration::from_secs(10), "waited for it");
        drop(go);
    }

    /// OPTIONS' Game Folder's disc, when the manifest that names it takes longer than `LOOK_SOON` to answer
    /// (#1026): the disc page says it is looked for and fills it in when it comes, and a disc chosen meanwhile
    /// stays.
    #[test]
    fn a_late_disc_is_filled_in() {
        let late = || {
            let (go, held) = std::sync::mpsc::channel::<()>();
            // (held for 10 s at most, as above)
            let job = Job::start(move || {
                let _ = held.recv_timeout(Duration::from_secs(10));
                Some(PathBuf::from("late.iso"))
            });
            (go, job)
        };
        let mut setup = Setup::new(Entity::PLACEHOLDER, Came::Change { current: PathBuf::from("game") }, None, None);
        setup.go(Page::Disc);
        let (go, job) = late();
        assert!(job.wait(Duration::from_millis(20)).is_none(), "not waited for");
        setup.finding_disc = Some(job);
        assert!(setup.content().after.iter().any(|(_, t)| t == "Looking for the disc they were copied from...") && !setup.idle());
        drop(go);
        let started = Instant::now();
        while setup.finding_disc.is_some() {
            assert!(started.elapsed() < Duration::from_secs(10), "the answer never came");
            setup.poll();
            std::thread::yield_now();
        }
        assert!(setup.source.as_ref().is_some_and(|s| s.ends_with("late.iso")), "{:?}", setup.source);
        // (a disc chosen while it is looked for stays: the late answer is given up)
        let (go, job) = late();
        setup.finding_disc = Some(job);
        setup.choose_disc(PathBuf::from("mine.iso"));
        assert!(setup.finding_disc.is_none());
        drop(go);
        setup.poll();
        assert!(setup.source.as_ref().is_some_and(|s| s.ends_with("mine.iso")), "{:?}", setup.source);
    }

    /// A slow disk look leaves the page responsive and keeps its last answer until the worker replies.
    #[test]
    fn a_slow_missing_folder_does_not_block_the_page() {
        let (entered_tx, entered_rx) = std::sync::mpsc::channel();
        let (release_tx, release_rx) = std::sync::mpsc::channel();
        let mut check = GoneCheck { answer: Some(GoneLook::NoFolder), ..Default::default() };
        let now = Instant::now();
        check.start(now, move || {
            entered_tx.send(()).unwrap();
            release_rx.recv_timeout(Duration::from_secs(10)).unwrap();
            GoneLook::Files
        });
        entered_rx.recv_timeout(Duration::from_secs(10)).unwrap();
        let mut setup = Setup::new(Entity::PLACEHOLDER, Came::Gone { folder: PathBuf::from("missing") }, None, None);
        for _ in 0..1000 {
            check.poll();
            check.start(now + GONE_RECHECK, || GoneLook::NoDrive);
            assert_eq!(check.started, Some(now), "no second look started");
            setup.gone_check.answer = check.answer;
            assert_eq!(setup.content().title, "The game's files aren't there");
        }
        assert!(check.job.is_some());
        release_tx.send(()).unwrap();
        let deadline = Instant::now() + Duration::from_secs(10);
        while check.job.is_some() && Instant::now() < deadline {
            check.poll();
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(check.answer, Some(GoneLook::Files));
        check.start(now, || GoneLook::NoDrive);
        assert!(check.job.is_none());
        setup.gone_check.answer = check.answer;
        assert_eq!(setup.content().title, "The game's files look to be back");
    }

    /// The page starts and receives a look only on Welcome, even when the first answer is pending (#830).
    #[test]
    fn the_missing_folder_is_looked_at_on_welcome() {
        let dir = std::env::temp_dir().join(format!("bf_setup_look_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut setup = Setup::new(Entity::PLACEHOLDER, Came::Gone { folder: dir.join("moved") }, None, None);
        setup.go(Page::Welcome);
        let pending = setup.content();
        assert!(pending.lines.iter().any(|(_, t)| t == "Checking the folder..."));
        setup.again = Some(Again::Missed);
        assert!(setup.content().lines.iter().any(|(_, t)| t == "Reloaded looked again: they still aren't there."));
        setup.start_work();
        assert!(setup.gone_check.job.is_some(), "Welcome starts the look");
        let deadline = Instant::now() + Duration::from_secs(10);
        while setup.gone_check.answer.is_none() && Instant::now() < deadline {
            setup.poll();
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(setup.gone_check.answer, Some(GoneLook::NoFolder));
        setup.gone_check = GoneCheck::default();
        setup.go(Page::Disc);
        setup.start_work();
        assert!(setup.gone_check.job.is_none(), "Disc does not start a look");
        setup.go(Page::Welcome);
        setup.booting = true;
        setup.start_work();
        assert!(setup.gone_check.job.is_none(), "a boot does not start a look");
        let _ = std::fs::remove_dir(&dir);
    }

    /// Look again's busy state (#825): while its boot runs the page says it is looking, Look again says
    /// "Looking..." and no button can be pressed (so a second press can't start a second boot, nor Next
    /// a page the boot's answer would undo), as the last page's Play while its boot runs; then, when the
    /// boot came back without the files, the buttons again and the line that says it looked. The boot of a
    /// Play says "Starting the game..." as before.
    #[test]
    fn a_browse_that_panicked_says_so() {
        for what in [Pick::Image, Pick::Folder] {
            let mut setup = Setup::new(Entity::PLACEHOLDER, Came::Missing, None, None);
            setup.go(if what == Pick::Folder { Page::Folder } else { Page::Disc });
            setup.picking = Some((what, Job::start(|| -> Option<PathBuf> { panic!("a panic on purpose, for a test") })));
            let started = Instant::now();
            while setup.picking.is_some() {
                assert!(started.elapsed() < Duration::from_secs(10), "the job never answered");
                setup.poll();
                std::thread::yield_now();
            }
            let c = setup.content();
            assert!(c.after.iter().any(|(look, t)| *look == Look::Warn && t.contains("didn't work")), "{what:?}: {:?}", c.after);
            assert!(c.after.iter().any(|(_, t)| t.contains("didn't expect") && t.contains("Try Browse again")), "{what:?}: {:?}", c.after);
            // (the next Browse, a choice and another page each take the line away)
            setup.go(Page::Welcome);
            assert!(setup.pick_failed.is_none());
        }
    }

    /// A start that failed (#1027): a page that says so with the error's words and has Quit alone, which ends
    /// the run; a drop changes nothing; it takes the place of a page that was up (the boot after a copy), and a
    /// long error's words are cut.
    #[test]
    fn a_start_that_failed_says_so_and_quits() {
        let mut world = World::new();
        world.init_resource::<Assets<Font>>();
        world.init_resource::<Events<AppExit>>();
        let screen = world.spawn_empty().id();
        stopped(&mut world, screen, "the boot's thread met a bug");
        let mut setup = world.remove_resource::<Setup>().expect("the page is up");
        let c = setup.content();
        assert_eq!(c.title, "Reloaded couldn't start");
        assert!(c.lines.iter().any(|(l, t)| *l == Look::Warn && t.contains("didn't expect")), "{:?}", c.lines);
        assert!(c.lines.iter().any(|(_, t)| t == "the boot's thread met a bug"), "{:?}", c.lines);
        assert_eq!(c.buttons().map(|b| (b.id, b.enabled)).collect::<Vec<_>>(), vec![(QUIT, true)]);
        assert!(c.back, "Esc and B quit");
        assert_eq!(setup.default_focus(&c), Some(QUIT));
        setup.take_drop(PathBuf::from("disc.iso"));
        assert!(setup.source.is_none() && setup.check.is_none() && setup.page == Page::Welcome);
        setup.draw(&mut world, c);
        setup.press(&mut world, QUIT);
        assert_eq!(world.resource::<Events<AppExit>>().len(), 1, "Quit ends the run");
        // (in the place of the page that was up, whose own waits end)
        let mut setup = Setup::new(screen, Came::Missing, None, None);
        setup.go(Page::Done);
        setup.booting = true;
        world.insert_resource(setup);
        stopped(&mut world, screen, &"x".repeat(1000));
        let setup = world.resource::<Setup>();
        assert!(!setup.booting && setup.page == Page::Welcome && matches!(setup.came, Came::Stopped { .. }));
        let c = setup.content();
        assert!(c.lines.iter().any(|(_, t)| *t == format!("{}...", "x".repeat(300))), "{:?}", c.lines);
        assert_eq!(c.title, "Reloaded couldn't start");
    }

    #[test]
    fn look_again_is_busy() {
        let folder = std::env::temp_dir().join(format!("bf_setup_again_{}", std::process::id())).join("not there");
        let mut setup = Setup::new(Entity::PLACEHOLDER, Came::Gone { folder }, None, None);
        setup.go(Page::Welcome);
        setup.gone_check.answer = Some(GoneLook::NoFolder);
        let before = setup.content();
        assert!(before.buttons().all(|b| b.enabled), "{:?}", before.nav);
        setup.booting = true;
        setup.again = Some(Again::Looking);
        setup.asked_at = Some(Instant::now());
        let busy = setup.content();
        assert!(busy.buttons().all(|b| !b.enabled), "{:?}", busy.nav);
        assert_eq!(busy.nav.iter().find(|b| b.id == LOOK_AGAIN).map(|b| b.label.as_str()), Some("Looking..."));
        assert!(busy.after.contains(&(Look::Note, "Looking for the game's files...".into())), "{:?}", busy.after);
        assert_eq!(way_on(&busy.nav), None, "START has nothing to press");
        setup.booting = false;
        setup.again = Some(Again::Missed);
        let missed = setup.content();
        assert!(missed.buttons().all(|b| b.enabled));
        assert!(missed.lines.iter().any(|(_, t)| t == "Reloaded looked again: they still aren't there."));
        assert!(!missed.after.iter().any(|(_, t)| t.starts_with("Looking")));
        setup.booting = true;
        setup.again = None;
        assert!(setup.content().after.contains(&(Look::Note, "Starting the game...".into())), "a Play's boot");
    }

    /// #873: once Look again's folder hasn't answered for `LOOK_GRACE`, the page says so and Next and Quit are
    /// on, with no focus (so a second Enter does nothing). Next, or a disc dropped on the window, gives the
    /// look up; before then a drop isn't taken. The boot's thread then answers to nobody (play_menu.rs
    /// `finish_boot` drops its channel while the setup is up), so a late answer changes nothing. A look that
    /// found the files goes on to "Starting the game...", with nothing to press.
    #[test]
    fn look_again_can_be_given_up() {
        let mut world = World::new();
        world.init_resource::<Assets<Font>>();
        let screen = world.spawn_empty().id();
        let folder = std::env::temp_dir().join(format!("bf_setup_give_up_{}", std::process::id())).join("not there");
        // Look again pressed, and no answer for `LOOK_GRACE`
        let asked = |world: &mut World| {
            let mut setup = Setup::new(screen, Came::Gone { folder: folder.clone() }, None, None);
            setup.go(Page::Welcome);
            setup.gone_check.answer = Some(GoneLook::NoDrive);
            setup.draw(world, setup.content());
            setup.press(world, LOOK_AGAIN);
            assert!(setup.booting && matches!(setup.leaving.take(), Some(Screen::Boot)));
            setup.take_drop(PathBuf::from("too-soon.iso"));
            assert!(setup.booting && setup.source.is_none(), "not taken while the look is new");
            setup.asked_at = Instant::now().checked_sub(LOOK_GRACE);
            setup
        };
        let mut setup = asked(&mut world);
        let long = setup.content();
        assert!(long.after.iter().any(|(_, t)| t.starts_with("Still looking")), "{:?}", long.after);
        assert_eq!(long.nav.iter().filter(|b| b.enabled).map(|b| b.id).collect::<Vec<_>>(), [QUIT, NEXT]);
        assert_eq!(setup.default_focus(&long), None, "a second Enter gives nothing up");
        assert_eq!(way_on(&long.nav), Some(NEXT), "START goes on");
        setup.draw(&mut world, long);
        setup.act(&mut world, Act::Choose);
        assert!(setup.booting && setup.page == Page::Welcome, "Enter with nothing in focus");
        setup.press(&mut world, NEXT);
        assert!(!setup.booting && setup.again.is_none() && setup.page == Page::Disc, "Next gives it up");
        // (a disc dropped on the window does too)
        let mut setup = asked(&mut world);
        setup.take_drop(PathBuf::from("disc.iso"));
        assert!(!setup.booting && setup.again.is_none() && setup.page == Page::Disc);
        assert!(setup.source.as_deref().is_some_and(|p| p.ends_with("disc.iso")), "{:?}", setup.source);
        // the look that found the files: the boot reads them, no way out of it offered
        let setup = asked(&mut world);
        world.insert_resource(setup);
        looked(&mut world, false);
        assert_eq!(world.resource::<Setup>().again, Some(Again::Looking), "no files: the boot says so itself");
        looked(&mut world, true);
        let found = world.resource::<Setup>().content();
        assert!(found.buttons().all(|b| !b.enabled), "{:?}", found.nav);
        assert!(found.after.contains(&(Look::Note, "Starting the game...".into())), "{:?}", found.after);
        // a quick one, as a folder on a disk gives: "Looking..." until the boot has read them, and no Next
        let mut setup = asked(&mut world);
        setup.asked_at = Some(Instant::now());
        world.insert_resource(setup);
        looked(&mut world, true);
        let quick = world.resource::<Setup>().content();
        assert!(quick.buttons().all(|b| !b.enabled), "{:?}", quick.nav);
        assert!(quick.after.contains(&(Look::Note, "Looking for the game's files...".into())), "{:?}", quick.after);
    }

    /// The first-run setup's last page has the tick box Check for new releases (#770), as `updates` is, with
    /// what it sends and where it changes later, off while Play's boot runs; Play's `keep_updates` puts it in
    /// the settings. OPTIONS' Game Folder's last page has none.
    #[test]
    fn the_tick_box() {
        let mut setup = Setup::new(Entity::PLACEHOLDER, Came::Missing, None, None);
        setup.go(Page::Done);
        let tick = |c: &Content| c.actions.iter().find(|b| b.id == UPDATES).map(|b| (b.tick, b.enabled));
        // (#849: the second tick box, Create a desktop shortcut, ticked at first too)
        let page = setup.content();
        assert_eq!(page.actions.iter().find(|b| b.id == SHORTCUT).map(|b| (b.label.as_str(), b.tick, b.enabled)),
                   Some(("Create a desktop shortcut", Some(true), true)), "{:?}", page.actions);
        assert_eq!(tick(&page), Some((Some(true), true)), "{:?}", page.actions);
        assert!(page.after.iter().any(|(l, t)| *l == Look::Note && t.contains("only Reloaded's version") && t.contains("OPTIONS, GAME FILES") && t.contains("Check for new releases")), "{:?}", page.after);
        assert_eq!(way_on(&page.nav), Some(PLAY), "START still plays");
        assert_eq!(setup.default_focus(&page), Some(PLAY), "Enter still plays");
        setup.updates = false;
        assert_eq!(tick(&setup.content()), Some((Some(false), true)));
        let mut world = World::new();
        world.insert_resource(super::super::Settings::default());
        setup.keep_updates(&mut world);
        assert!(!world.resource::<super::super::Settings>().check_updates, "cleared: the setting off");
        setup.updates = true;
        setup.keep_updates(&mut world);
        assert!(world.resource::<super::super::Settings>().check_updates, "ticked: the setting on");
        setup.booting = true;
        let booting = setup.content();
        assert_eq!(tick(&booting), Some((Some(true), false)), "off while the boot runs");
        assert_eq!(booting.actions.iter().find(|b| b.id == SHORTCUT).map(|b| (b.tick, b.enabled)),
                   Some((Some(true), false)), "off while the boot runs too");
        assert!(booting.after.last().is_some_and(|(_, t)| t == "Starting the game..."), "{:?}", booting.after);
        let folder = std::env::temp_dir().join(format!("bf_setup_tick_{}", std::process::id()));
        let mut change = Setup::new(Entity::PLACEHOLDER, Came::Change { current: folder }, None, None);
        change.go(Page::Done);
        let last = change.content();
        assert_eq!(tick(&last), None, "OPTIONS' Game Folder: no tick box");
        assert_eq!(last.actions.iter().find(|b| b.id == SHORTCUT).map(|b| (b.tick, b.enabled)), None,
                   "OPTIONS' Game Folder: no shortcut box either");
        assert!(!last.after.iter().any(|(_, t)| t.contains("GitHub")), "{:?}", last.after);
    }

    /// "Play without them" (the files in, their conversion cancelled) goes on to the last page and its tick
    /// box, which Play then keeps (#770's review: it booted at once, past the box); that page says what was
    /// copied, that the conversion was cancelled and how to convert the rest. OPTIONS' Game Folder's "Use it
    /// without them" goes the same way, to a last page with no box. Pressed as a player's Enter or click is,
    /// on the page drawn (`press`).
    #[test]
    fn play_without_them_reaches_the_tick_box() {
        let mut world = World::new();
        world.init_resource::<Assets<Font>>();
        world.insert_resource(super::super::Settings::default());
        let screen = world.spawn_empty().id();
        let tick = |c: &Content| c.actions.iter().find(|b| b.id == UPDATES).map(|b| (b.tick, b.enabled));
        // (the import's last word on a copy cancelled as it converted the movies: play_import.rs `Running`)
        let copied = disc::Summary { target: PathBuf::from("C:/R/game"), copied: 173, kept: 0, removed: 0, bytes: 1_169_186_390, seconds: 37.1 };
        let stopped = Status { copied: Some(copied.clone()), end: Some(End::Failed { lines: movies::Failure::Stopped.lines(), refused: false }),
                               ..Default::default() };
        let mut setup = Setup::new(screen, Came::Missing, None, None);
        setup.status = Some(stopped.clone());
        setup.cancelled = true;
        setup.ffmpeg = Some(Ok(movies::Ffmpeg { path: PathBuf::from("C:/ffmpeg/bin/ffmpeg.exe"), found: movies::Found::OnPath, version: "7.1".into(),
                                                subfile: true }));
        setup.go(Page::Copy);
        let copy = setup.content();
        assert_eq!(copy.title, "The copy was cancelled");
        assert!(copy.nav.iter().any(|b| b.id == PLAY && b.enabled && b.label == "Play without them"), "{:?}", copy.nav);
        assert_eq!(setup.default_focus(&copy), Some(PLAY), "Enter on it goes on");
        setup.draw(&mut world, copy);
        setup.press(&mut world, PLAY);
        assert_eq!(setup.page, Page::Done, "on to the last page");
        assert!(!setup.booting && setup.leaving.is_none(), "not into the game yet");
        let done = setup.content();
        assert_eq!(tick(&done), Some((Some(true), true)), "{:?}", done.actions);
        assert!(done.lines.contains(&(Look::Note, copied.line())), "{:?}", done.lines);
        assert!(done.lines.iter().any(|(l, t)| *l == Look::Warn && t.starts_with("The conversion was cancelled")), "{:?}", done.lines);
        assert!(done.lines.iter().any(|(l, t)| *l == Look::Text && t.starts_with("To convert the rest later, drop your disc image")), "{:?}", done.lines);
        assert!(!done.lines.iter().any(|(_, t)| t.contains("no ffmpeg")), "ffmpeg was there: {:?}", done.lines);
        setup.draw(&mut world, done);
        setup.press(&mut world, UPDATES);
        assert!(!setup.updates, "cleared");
        setup.draw(&mut world, setup.content());
        setup.press(&mut world, PLAY);
        assert!(setup.booting && matches!(setup.leaving, Some(Screen::Boot)), "Play starts the game");
        assert!(!world.resource::<super::super::Settings>().check_updates, "the cleared box kept");
        // (OPTIONS' Game Folder: its last page, without the box)
        let folder = std::env::temp_dir().join(format!("bf_setup_without_{}", std::process::id()));
        let mut change = Setup::new(screen, Came::Change { current: folder }, None, None);
        change.status = Some(stopped);
        change.cancelled = true;
        change.go(Page::Copy);
        let copy = change.content();
        assert!(copy.nav.iter().any(|b| b.id == PLAY && b.label == "Use it without them"), "{:?}", copy.nav);
        change.draw(&mut world, copy);
        change.press(&mut world, PLAY);
        assert_eq!(change.page, Page::Done);
        let last = change.content();
        assert_eq!(tick(&last), None, "no tick box");
        assert!(last.lines.iter().any(|(l, t)| *l == Look::Warn && t.starts_with("The conversion was cancelled")), "{:?}", last.lines);
    }

    /// The tick box is kept in the settings as it is pressed, not by Play alone (#834: a box cleared, then the
    /// window closed, asked GitHub at the next start): each press, pressed as a player's click is on the page
    /// drawn, sets the settings' `check_updates` at once, the page staying up; from settings that said off
    /// too. Esc and B leave the page as it is, the box with it.
    #[test]
    fn the_tick_box_is_kept_at_once() {
        let mut world = World::new();
        world.init_resource::<Assets<Font>>();
        world.insert_resource(super::super::Settings::default());
        let screen = world.spawn_empty().id();
        let checks = |world: &World| world.resource::<super::super::Settings>().check_updates;
        let mut setup = Setup::new(screen, Came::Missing, None, None);
        setup.go(Page::Done);
        setup.draw(&mut world, setup.content());
        setup.press(&mut world, UPDATES);
        assert!(!setup.updates && !checks(&world), "cleared: the setting off at once");
        assert!(setup.page == Page::Done && !setup.booting && setup.leaving.is_none(), "the page stays up");
        let mut esc = ButtonInput::<KeyCode>::default();
        esc.press(KeyCode::Escape);
        let mut pad = Gamepad::default();
        pad.digital_mut().press(GamepadButton::East);
        for act in acts(Some(&esc), &[]).into_iter().chain(acts(None, &[&pad])) {
            assert_eq!(act, Act::Back);
            setup.draw(&mut world, setup.content());
            setup.act(&mut world, act);
        }
        assert!(setup.page == Page::Done && setup.leaving.is_none() && !checks(&world), "Esc and B: nothing left, nothing changed");
        setup.draw(&mut world, setup.content());
        setup.press(&mut world, UPDATES);
        assert!(setup.updates && checks(&world), "ticked again: on again");
        // (settings that said off: the box opens cleared, `open`, and a tick turns them on)
        world.resource_mut::<super::super::Settings>().check_updates = false;
        let mut off = Setup::new(screen, Came::Missing, None, None);
        off.updates = false;
        off.go(Page::Done);
        off.draw(&mut world, off.content());
        off.press(&mut world, UPDATES);
        assert!(off.updates && checks(&world));
    }

    /// Work that panicked on its thread says where its error's words are (#833): the console in a debug build,
    /// a release build's log file by its name (play_release.rs `said_where`), nothing when there is none.
    #[test]
    fn an_error_says_where_it_is_said() {
        assert_eq!(unexpected(Some("on the console".into())), "Reloaded met an error it didn't expect (said on the console)", "a debug build's, as before");
        assert_eq!(unexpected(Some(r"in logs\latest.log beside bf_play.exe".into())),
                   r"Reloaded met an error it didn't expect (said in logs\latest.log beside bf_play.exe)");
        assert_eq!(unexpected(None), "Reloaded met an error it didn't expect");
        // (a Job that panicked answers with the line for this run: a test's is a debug build's)
        let job = Job::<u32>::start(|| panic!("on purpose, for the test"));
        let answer = loop {
            if let Some(a) = job.take() {
                break a;
            }
            std::thread::sleep(Duration::from_millis(5));
        };
        assert_eq!(answer, Err(unexpected(super::super::release::said_where())));
    }

    /// The legend names Esc and B where the page has a button they press (`backs`), and not where it hasn't:
    /// the first run's last page, and the first page with the files there, Play now in Quit's place (#833's
    /// review: "Esc or (B): back" on the last page, where they did nothing). OPTIONS' Game Folder's last page
    /// has one, "Back to OPTIONS" (#841). The panel drawn says it (play_setup_look.rs `LEGEND_NO_BACK`).
    #[test]
    fn the_legend_says_esc_where_it_presses() {
        let mut world = World::new();
        world.init_resource::<Assets<Font>>();
        let screen = world.spawn_empty().id();
        let back = |came: Came, page: Page| {
            let mut setup = Setup::new(screen, came, None, None);
            setup.go(page);
            setup.content().back
        };
        assert!(back(Came::Missing, Page::Welcome), "Quit");
        assert!(!back(Came::Named { present: Some(PathBuf::from("C:/R/game")) }, Page::Welcome), "Play now in Quit's place");
        assert!(back(Came::Missing, Page::Disc) && back(Came::Missing, Page::Folder) && back(Came::Missing, Page::Ffmpeg), "Back");
        assert!(back(Came::Missing, Page::Copy), "Cancel");
        assert!(!back(Came::Missing, Page::Done), "Play alone");
        assert!(back(Came::Change { current: PathBuf::from("C:/R/game") }, Page::Done), "Back to OPTIONS is its Play, which Esc and B press (#841)");
        // (and they do press it there, and nothing on the first run's last page, whose Play starts the game)
        let pressed = |came: Came| {
            let mut world = World::new();
            world.init_resource::<Assets<Font>>();
            let screen = world.spawn_empty().id();
            let mut setup = Setup::new(screen, came, None, None);
            setup.go(Page::Done);
            setup.draw(&mut world, setup.content());
            setup.act(&mut world, Act::Back);
            setup.leaving
        };
        assert_eq!(pressed(Came::Change { current: PathBuf::from("C:/R/game") }), Some(Screen::Off));
        assert_eq!(pressed(Came::Missing), None);
        // (the panel drawn: its legend, the last page's and then the disc page's)
        let legend = |world: &mut World| world.query::<&Text>().iter(world).map(|t| t.0.clone()).find(|t| t.starts_with("Enter or (A)"));
        let mut setup = Setup::new(screen, Came::Missing, None, None);
        setup.go(Page::Done);
        setup.draw(&mut world, setup.content());
        assert_eq!(legend(&mut world).as_deref(), Some("Enter or (A): choose      Tab, the arrows or the d-pad: move"));
        setup.go(Page::Disc);
        setup.draw(&mut world, setup.content());
        assert_eq!(legend(&mut world).as_deref(), Some("Enter or (A): choose      Esc or (B): back      Tab, the arrows or the d-pad: move"));
    }

    /// The last page after a conversion cut short: a cancel without ffmpeg (the launcher's parts that need none
    /// being made) says "drop your disc image" once, in the ffmpeg line, which then converts what is missing
    /// (#833: the line on converting the rest said it too); with ffmpeg there, the line on the rest alone, as
    /// before; one stopped on an error says where the error is said (a test's: the console, as a debug build's).
    /// One stopped before the movies' part could say there was no ffmpeg (the convert's panic, a cancel) says to
    /// install it before the drop when the setup found none (#833's review: it said the drop alone).
    #[test]
    fn the_rest_said_once() {
        let copied = disc::Summary { target: PathBuf::from("C:/R/game"), copied: 173, kept: 0, removed: 0, bytes: 1_169_186_390, seconds: 6.2 };
        let no = movies::Outcome::NoFfmpeg(movies::NoFfmpeg::NotFound(None), movies::Missing { missing: 40, movies: 40, launcher: false });
        let stopped = |converted: Option<movies::Outcome>| Status { copied: Some(copied.clone()), converted,
                                                                     end: Some(End::Failed { lines: demos::Failure::Stopped.lines(), refused: false }),
                                                                     ..Default::default() };
        // (`ffmpeg`: whether the setup's look found it, as its ffmpeg page does: `Setup::ffmpeg`)
        let page = |status: Status, cancelled: bool, ffmpeg: bool| {
            let mut setup = Setup::new(Entity::PLACEHOLDER, Came::Missing, None, None);
            setup.status = Some(status);
            setup.cancelled = cancelled;
            setup.ffmpeg = Some(if ffmpeg {
                Ok(movies::Ffmpeg { path: PathBuf::from("C:/ffmpeg/bin/ffmpeg.exe"), found: movies::Found::OnPath, version: "7.1".into(), subfile: true })
            } else {
                Err(movies::NoFfmpeg::NotFound(None))
            });
            setup.go(Page::Done);
            setup.content()
        };
        let drops = |c: &Content| c.lines.iter().filter(|(_, t)| t.contains("drop your disc image")).count();
        let without = page(stopped(Some(no)), true, false);
        assert_eq!(drops(&without), 1, "{:?}", without.lines);
        assert!(without.lines.iter().any(|(l, t)| *l == Look::Warn && t.starts_with("The conversion was cancelled")), "{:?}", without.lines);
        assert!(without.lines.iter().any(|(l, t)| *l == Look::Warn && t.starts_with("The movies weren't converted: there was no ffmpeg")));
        let later = without.lines.iter().find(|(_, t)| t.contains("drop your disc image")).unwrap();
        assert!(later.1.starts_with("To add them later, install ffmpeg") && later.1.ends_with("and converts what is missing."), "{later:?}");
        // (an ffmpeg installed during the copy, after the setup's look found none, converted the movies: the line
        // on the rest doesn't say to install one, #841)
        let late = page(Status { ffmpeg: true, ..stopped(Some(movies::Outcome::Converted(movies::Summary::default()))) }, true, false);
        assert!(late.lines.iter().any(|(_, t)| t.starts_with("To convert the rest later, drop your disc image")), "{:?}", late.lines);
        let with = page(stopped(None), true, true);
        assert_eq!(drops(&with), 1);
        assert!(with.lines.iter().any(|(_, t)| t.starts_with("To convert the rest later, drop your disc image")), "as before: {:?}", with.lines);
        let error = page(stopped(None), false, true);
        assert!(error.lines.iter().any(|(_, t)| t.starts_with("The conversion stopped on an error (said on the console): ")), "{:?}", error.lines);
        // (stopped before the movies' part, the setup having found no ffmpeg: a panic, then a cancel)
        let install = format!("To convert the rest later, install ffmpeg (winget {}), then drop your disc image on ", WINGET_ARGS.join(" "));
        for cancelled in [false, true] {
            let none = page(stopped(None), cancelled, false);
            assert_eq!(drops(&none), 1, "{:?}", none.lines);
            assert!(none.lines.iter().any(|(l, t)| *l == Look::Text && t.starts_with(&install) && t.ends_with("and converts what is missing.")),
                    "{install:?}: {:?}", none.lines);
        }
        // (a whole copy without ffmpeg: its line as before)
        let whole = Status { copied: Some(copied.clone()), end: Some(End::Done(copied.clone(), import::Converted {
            movies: movies::Outcome::NoFfmpeg(movies::NoFfmpeg::NotFound(None), movies::Missing { missing: 40, movies: 40, launcher: true }),
            demos: demos::Outcome::Absent })), ..Default::default() };
        let done = page(whole, false, false);
        assert_eq!(drops(&done), 1);
        assert!(done.lines.iter().any(|(_, t)| t.starts_with("To add them later, install ffmpeg") && t.ends_with("and converts them.")), "{:?}", done.lines);
    }

    /// The folder page on a folder picked that holds other things: "A new folder, Brute Force" when that one
    /// isn't there, and, when it is, that it is there already and what the copy does with it (#828: it was
    /// called new). The folder picked itself, empty, says neither.
    #[test]
    fn the_brute_force_folder_there() {
        let dir = std::env::temp_dir().join(format!("bf_setup_there_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (new, there, empty) = (dir.join("new"), dir.join("there"), dir.join("empty"));
        for d in [&new, &there.join(SUBFOLDER), &empty] {
            std::fs::create_dir_all(d).unwrap();
        }
        std::fs::write(new.join("notes.txt"), "x").unwrap();
        let note = |picked: &Path| {
            let mut setup = Setup::new(Entity::PLACEHOLDER, Came::Missing, None, None);
            setup.picked(Pick::Folder, Some(picked.to_path_buf()));
            setup.go(Page::Folder);
            // (looked at on a thread, #1026: Next off and the page saying so till it answers)
            assert!(setup.content().after.iter().any(|(_, t)| t == "Looking at the folder you chose...") && !setup.idle());
            assert!(setup.content().nav.iter().any(|b| b.id == NEXT && !b.enabled));
            let started = Instant::now();
            while setup.looking_at.is_some() {
                assert!(started.elapsed() < Duration::from_secs(10), "the look never answered");
                setup.poll();
                std::thread::yield_now();
            }
            let page = setup.content();
            let field = page.lines.iter().position(|(l, _)| *l == Look::Field).expect("the folder's box");
            (setup.folder.clone().map(|(_, how)| how), page.lines.get(field + 1).filter(|(l, _)| *l == Look::Note).map(|(_, t)| t.clone()))
        };
        assert_eq!(note(&new), (Some(How::Picked { made: true, there: false }),
                                Some(format!("A new folder, {SUBFOLDER}, in the one you chose, which holds other things."))));
        let (how, said) = note(&there);
        assert_eq!(how, Some(How::Picked { made: true, there: true }));
        let said = said.expect("a note");
        assert!(said.starts_with(&format!("The {SUBFOLDER} folder in the one you chose is there already")) && !said.contains("new folder"), "{said}");
        assert!(said.contains("the rest of what it holds is left as it is"), "{said}");
        assert_eq!(note(&empty), (Some(How::Picked { made: false, there: false }), None));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// OPTIONS' Game Folder opened on the folder page with a disc whose check is refused (#829: the page said
    /// "Checking the folder..." without end once a folder was chosen): the disc page then, saying why, its Back
    /// back to OPTIONS. A survey that panicked is kept as a refusal that says so, for its disc and folder, and
    /// isn't started again each frame. A copy's `data` folder chosen as the disc, whose check names the copy's
    /// root, gets the survey it was looked at for, once (it was looked at again as each look ended, without end).
    #[test]
    fn the_folder_page_never_waits_for_nothing() {
        let dir = std::env::temp_dir().join(format!("bf_setup_waits_{}", std::process::id()));
        let source = dir.join("Blinx.iso");
        let mut setup = Setup::new(Entity::PLACEHOLDER, Came::Change { current: dir.join("game") }, None, None);
        setup.go(Page::Folder);
        setup.source = Some(source.clone());
        setup.check = Some(Job(Arc::new(Mutex::new(Some(Ok(Err(Failure::NotThere(source.clone()))))))));
        setup.choose_folder(dir.join("new"), How::Picked { made: false, there: false });
        assert!(setup.content().after.contains(&(Look::Note, "Checking the folder...".into())), "while the disc is checked");
        setup.poll();
        assert_eq!(setup.page, Page::Disc, "the disc's refusal said on its page");
        let disc = setup.content();
        assert!(disc.after.iter().any(|(l, t)| *l == Look::Bad && t == "There is no such file"), "{:?}", disc.after);
        assert!(disc.nav.iter().any(|b| b.id == BACK && b.label == "Back to OPTIONS"), "{:?}", disc.nav);
        assert!(disc.nav.iter().any(|b| b.id == NEXT && !b.enabled));
        setup.start_work();
        assert!(setup.surveying.is_none(), "no survey for a disc refused");
        // (a survey that panicked: its refusal, Next off, and no survey again)
        setup.report = Some(Ok(bare_report(source.clone())));
        setup.go(Page::Folder);
        let why = unexpected(Some("on the console".into()));
        setup.surveying = Some((source.clone(), dir.join("new"), Job(Arc::new(Mutex::new(Some(Err(why.clone())))))));
        setup.poll();
        let folder = setup.content();
        assert_eq!(folder.after.first(), Some(&(Look::Bad, "Reloaded couldn't look at that folder".to_string())), "{:?}", folder.after);
        assert!(folder.after.contains(&(Look::Note, why)) && !folder.after.iter().any(|(_, t)| t.starts_with("Checking")), "{:?}", folder.after);
        assert!(folder.nav.iter().any(|b| b.id == NEXT && !b.enabled));
        assert!(setup.seen.contains(&"surveyed") && setup.seen.contains(&"refused"));
        setup.start_work();
        assert!(setup.surveying.is_none(), "not looked at again each frame");
        // (chosen again: looked at again)
        setup.choose_folder(dir.join("new"), How::Picked { made: false, there: false });
        setup.start_work();
        assert!(setup.surveying.is_some());
        // (a copy's `data` folder chosen as the disc: its check names the copy's root, bf_viewer::import
        // `open_folder`; the survey, a real one on its thread, is kept for the disc as chosen)
        let answered = |setup: &mut Setup| {
            let started = Instant::now();
            while setup.surveying.is_some() && started.elapsed() < Duration::from_secs(30) {
                setup.poll();
                std::thread::sleep(Duration::from_millis(5));
            }
        };
        answered(&mut setup);
        let copy = dir.join("copy");
        let data = copy.join(DATA);
        setup.source = Some(data.clone());
        setup.report = Some(Ok(bare_report(copy.clone())));
        setup.choose_folder(dir.join("other"), How::Picked { made: false, there: false });
        setup.start_work();
        let other = std::path::absolute(dir.join("other")).unwrap();
        assert_eq!(setup.surveying.as_ref().map(|(s, f, _)| (s.clone(), f.clone())), Some((data.clone(), other)));
        answered(&mut setup);
        assert!(setup.surveyed().is_some(), "the page's survey: {:?}", setup.survey.as_ref().map(|s| &s.source));
        assert!(!setup.content().after.iter().any(|(_, t)| t.starts_with("Checking")), "{:?}", setup.content().after);
        setup.start_work();
        assert!(setup.surveying.is_none(), "not looked at again");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The same disc chosen again (a drop, Browse) is checked again and the folder looked at again (#833's
    /// review): the survey kept from before, a refusal for one that panicked or one from before a copy into
    /// that folder, isn't the page's any more. The survey here is a real one, on its thread.
    #[test]
    fn the_disc_chosen_again_is_looked_at_again() {
        let dir = std::env::temp_dir().join(format!("bf_setup_again_{}", std::process::id()));
        let source = dir.join("Brute Force.iso");
        let folder = std::path::absolute(dir.join("game")).unwrap();
        let mut setup = Setup::new(Entity::PLACEHOLDER, Came::Missing, None, None);
        setup.go(Page::Folder);
        setup.source = Some(source.clone());
        setup.report = Some(Ok(bare_report(source.clone())));
        setup.choose_folder(folder.clone(), How::Picked { made: false, there: false });
        let why = unexpected(Some("on the console".into()));
        setup.survey = Some(Survey { source: source.clone(), folder: folder.clone(), refused: Some(Refusal::Failed(why)), plan: None,
                                     movies: Sizes::default(), demos: Sizes::default(), nothing_to_convert: false, cloud: false });
        assert_eq!(setup.content().after.first(), Some(&(Look::Bad, "Reloaded couldn't look at that folder".to_string())));
        setup.start_work();
        assert!(setup.surveying.is_none(), "kept, as long as nothing is chosen again");
        setup.choose_disc(source.clone());
        assert!(setup.survey.is_none() && setup.surveyed().is_none(), "the survey goes with the disc's choice");
        assert!(setup.content().after.contains(&(Look::Note, "Checking the folder...".into())), "{:?}", setup.content().after);
        // (the check's answer: the disc that checked before, the folder looked at again)
        setup.check = Some(Job(Arc::new(Mutex::new(Some(Ok(Ok(bare_report(source.clone()))))))));
        setup.poll();
        assert_eq!(setup.page, Page::Folder);
        setup.start_work();
        assert_eq!(setup.surveying.as_ref().map(|(s, f, _)| (s.clone(), f.clone())), Some((source.clone(), folder.clone())));
        let started = Instant::now();
        while setup.surveying.is_some() && started.elapsed() < Duration::from_secs(30) {
            setup.poll();
            std::thread::sleep(Duration::from_millis(5));
        }
        let s = setup.surveyed().expect("looked at again");
        assert_eq!(s.refused, None, "a fresh look: {:?}", s.refused);
        assert!(!setup.content().after.iter().any(|(_, t)| t.starts_with("Reloaded couldn't") || t.starts_with("Checking")), "{:?}",
                setup.content().after);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// BF_TEST_SETUP_FAIL's value: a part, any case, with a count of the times it panics after a colon; an
    /// empty value, another word or a count that isn't a whole number names none (#833's review).
    #[test]
    fn the_fail_hook_reads() {
        assert_eq!(fail_asked("check"), Some(("check", None)));
        assert_eq!(fail_asked(" Survey "), Some(("survey", None)));
        assert_eq!(fail_asked("survey:1"), Some(("survey", Some(1))));
        assert_eq!(fail_asked("COPY : 2"), Some(("copy", Some(2))));
        assert_eq!(fail_asked("convert:0"), Some(("convert", Some(0))));
        for none in ["", " ", "boot", "survey:", "survey:x", "survey:-1", "survey:1:2"] {
            assert_eq!(fail_asked(none), None, "{none:?}");
        }
    }

    /// The keys and the pad's buttons a page reads.
    #[test]
    fn the_keys_and_the_pad() {
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::Tab);
        assert_eq!(acts(Some(&keys), &[]), [Act::Tab]);
        keys.press(KeyCode::ShiftRight);
        assert_eq!(acts(Some(&keys), &[]), [Act::BackTab]);
        let mut keys = ButtonInput::<KeyCode>::default();
        keys.press(KeyCode::Space);
        keys.press(KeyCode::Backspace);
        assert_eq!(acts(Some(&keys), &[]), [Act::Choose, Act::Back]);
        let mut pad = Gamepad::default();
        pad.digital_mut().press(GamepadButton::Start);
        pad.digital_mut().press(GamepadButton::DPadLeft);
        assert_eq!(acts(None, &[&pad]), [Act::Left, Act::Primary]);
        assert!(acts(None, &[]).is_empty());
    }

    /// The focus: Tab round all, Left and Right in the row, Up and Down between the rows (or in the row
    /// when the other has none), a button that can't be pressed passed by.
    #[test]
    fn the_focus_moves() {
        // (Browse image, Browse folder | Back, Next: Next can't be pressed)
        let rows = [(0, true), (0, true), (1, true), (1, false)];
        assert_eq!(moved(&rows, 0, Act::Tab), 1);
        assert_eq!(moved(&rows, 2, Act::Tab), 0, "Next is passed by, round to the first");
        assert_eq!(moved(&rows, 0, Act::BackTab), 2);
        assert_eq!(moved(&rows, 0, Act::Right), 1);
        assert_eq!(moved(&rows, 1, Act::Right), 1, "the row's end");
        assert_eq!(moved(&rows, 1, Act::Down), 2, "the bottom row's at its place, Next passed by");
        assert_eq!(moved(&rows, 2, Act::Up), 0);
        assert_eq!(moved(&rows, 2, Act::Right), 2, "Next can't be pressed");
        let nav = [(1, true), (1, true)];
        assert_eq!(moved(&nav, 0, Act::Down), 1, "no other row: in the row");
        assert_eq!(moved(&nav, 1, Act::Up), 0);
        assert_eq!(moved(&[], 0, Act::Tab), 0);
    }

    /// The bar weighs the three steps by the time each is guessed to take, and the time left comes once the
    /// step has been timed.
    #[test]
    fn the_pace() {
        // (the PAL disc's: 1.17 GB, 59,432 movie frames, 19,800 video frames)
        let work = Work { bytes: 1_169_186_390, movie_frames: 59_432, demo_frames: 19_800, parts: true };
        let start = Now { stage: Stage::Files, share: 0.0, done: 0, total: work.bytes, elapsed: 0.0 };
        assert_eq!(pace(&work, &start, None), (0.0, None));
        let half = Now { share: 0.5, done: work.bytes / 2, elapsed: 5.0, ..start };
        let (share, left) = pace(&work, &half, None);
        let weights = [work.bytes as f64 / COPY_RATE, 59_432.0 / FRAME_RATE, 19_800.0 / DEMO_RATE + PARTS_TIME];
        let total: f64 = weights.iter().sum();
        assert!((share as f64 - weights[0] * 0.5 / total).abs() < 1e-4, "{share}");
        let left = left.unwrap();
        assert!((left - (5.0 + 59_432.0 / FRAME_RATE + 19_800.0 / DEMO_RATE + PARTS_TIME)).abs() < 1e-6,
                "the copy's half left at its rate, the rest at the fits: {left}");
        let movies = Now { stage: Stage::Movies, share: 0.25, done: 14_858, total: 59_432, elapsed: 10.0 };
        let (share, left) = pace(&work, &movies, None);
        assert!((share as f64 - (weights[0] + weights[1] * 0.25) / total).abs() < 1e-4);
        assert!((left.unwrap() - ((59_432.0 - 14_858.0) / 1485.8 + 19_800.0 / DEMO_RATE + PARTS_TIME)).abs() < 1e-3,
                "the launcher at its own fit, slower than the movies' 1,485.8 a second");
        let slow = Now { done: 2_000, ..movies };
        assert!((pace(&work, &slow, None).1.unwrap() - ((59_432.0 - 2_000.0) / 200.0 + 19_800.0 / 200.0 + PARTS_TIME)).abs() < 1e-3,
                "the launcher at the movies' rate when that is the slower");
        let parts = Now { stage: Stage::Demos, share: 0.5, done: 0, total: 0, elapsed: 1.0 };
        assert_eq!(pace(&Work { parts: true, ..Work::default() }, &parts, None), (0.5, Some(PARTS_TIME * 0.5)));
        assert_eq!(pace(&Work::default(), &Now { share: 1.0, ..start }, None).0, 1.0, "nothing to do: the step's own share");
        assert_eq!(time_left(None), "Working out the time left...");
        assert_eq!(time_left(Some(30.0)), "Less than a minute left");
        assert_eq!(time_left(Some(75.0)), "About a minute left");
        assert_eq!(time_left(Some(200.0)), "About 3 minutes left");
    }

    /// A folder the player picks: itself when empty or a copy already, else a new `Brute Force` in it.
    #[test]
    fn the_folder_picked() {
        let dir = std::env::temp_dir().join(format!("bf_setup_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (empty, full, copy) = (dir.join("empty"), dir.join("full"), dir.join("copy"));
        for d in [&empty, &full, &copy.join(DATA)] {
            std::fs::create_dir_all(d).unwrap();
        }
        std::fs::write(full.join("notes.txt"), "x").unwrap();
        std::fs::write(copy.join(DATA).join(KEY), "x").unwrap();
        assert_eq!(game_folder_in(&empty), (empty.clone(), false));
        assert_eq!(game_folder_in(&full), (full.join(SUBFOLDER), true));
        assert_eq!(game_folder_in(&copy), (copy.clone(), false));
        assert_eq!(game_folder_in(&dir.join("not there")), (dir.join("not there"), false));
        assert!(under(&full.join("a"), &full) && under(&full, &full) && !under(&dir.join("fuller"), &full));
        assert!(same_folder(&full, &dir.join("FULL")) && !same_folder(&full, &empty));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A disc's report with no files, from `source` (the surveys' tests: what is looked at is the folder).
    fn bare_report(source: PathBuf) -> Report {
        let cert = bf_viewer::bf::xbe::Certificate { title_id: disc::BRUTE_FORCE, title: disc::TITLE.into(), media: 2, region: 4, disk: 0, version: 7,
                                                     built: 0 };
        Report { source, media: disc::Media::Folder, date: None, cert, original: None, region: disc::Region::Europe, from: disc::RegionFrom::Certificate,
                 version_bin: None, known: None, files: vec![], bytes: 0, xbe_sha1: String::new(), common_sha1: String::new(), reloaded_copy: false,
                 movies: 1, launcher: true }
    }

    /// A path's names, for comparing two (#825): the forms Windows takes for one folder are one (a `\\?\`
    /// prefix, a trailing separator, `/` for `\`, `.` and `..`, any case), a share is the same with or
    /// without `\\?\UNC\`, and a `..` never takes the drive away.
    #[test]
    fn the_names() {
        if !cfg!(windows) {
            return;
        }
        let n = |p: &str| names(Path::new(p));
        let games = n(r"C:\Games\Brute Force");
        assert_eq!(games, ["C:", "GAMES", "BRUTE FORCE"]);
        for same in [r"C:\Games\Brute Force\", "c:/games/brute force", r"\\?\C:\Games\Brute Force", r"\\?\c:\GAMES\Brute Force\",
                     r"C:\Games\.\x\..\Brute Force", r"C:\GAMES\BRUTE FORCE\\"] {
            assert_eq!(n(same), games, "{same}");
        }
        assert_eq!(n(r"\\Server\Share\Games"), n(r"\\?\UNC\server\share\games\"));
        assert_eq!(n(r"\\Server\Share\Games")[0], r"\\SERVER\SHARE");
        assert_eq!(n(r"C:\..\..\Games"), n(r"C:\Games"), "a .. above the root stays at the root");
        assert_eq!(n(r"\\?\C:\..\Games"), n(r"C:\Games"), "in a \\\\?\\ path too");
        assert_ne!(n(r"D:\Games\Brute Force"), games);
    }

    /// OPTIONS' Game Folder's new folder against the folder in use (#825): the same in any form, a folder in
    /// it (`<old>\data` picked gives `<old>\data\Brute Force`), one that holds it, and folders apart, name by
    /// name (`Brute Force Two` isn't in `Brute Force`); then on the disk, through a junction that only the
    /// system's own path shows to lead into the folder in use (`real`); and the survey's refusal, first and
    /// with nothing made.
    #[test]
    fn the_folder_in_use() {
        let dir = std::env::temp_dir().join(format!("bf_setup_in_use_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let old = dir.join("Games").join("Brute Force");
        std::fs::create_dir_all(old.join(DATA)).unwrap();
        // (by the names alone)
        let at = |p: &Path| nest_of(&names(p), &names(&old));
        assert_eq!(at(&old), Some(Nest::Same));
        assert_eq!(at(&dir.join("GAMES").join("brute force")), Some(Nest::Same));
        assert_eq!(at(&old.join(DATA).join(SUBFOLDER)), Some(Nest::Inside), "the ticket's case");
        assert_eq!(at(&old.join(DATA)), Some(Nest::Inside));
        assert_eq!(at(&dir.join("Games")), Some(Nest::Holds));
        assert_eq!(at(&dir), Some(Nest::Holds));
        assert_eq!(at(&dir.join("Games").join("Brute Force Two")), None, "a name that starts the same");
        assert_eq!(at(&dir.join("Games").join("Brute")), None);
        assert_eq!(at(&dir.join("Other").join(SUBFOLDER)), None);
        assert_eq!(nest_of(&[], &names(&old)), None, "an empty path is in nothing");
        if cfg!(windows) {
            let text = old.display().to_string();
            assert_eq!(at(Path::new(&format!(r"\\?\{text}\"))), Some(Nest::Same), "a \\\\?\\ prefix and a trailing separator");
            assert_eq!(at(Path::new(&format!("{}/DATA/x/", text.replace('\\', "/")))), Some(Nest::Inside));
        }
        // (on the disk)
        assert_eq!(real(&old.join("x").join("y")), std::fs::canonicalize(&old).unwrap().join("x").join("y"), "the part not there kept");
        assert_eq!(nesting(&old.join(DATA).join(SUBFOLDER), &old), Some(Nest::Inside));
        assert_eq!(nesting(&dir.join("Other").join(SUBFOLDER), &old), None);
        let link = dir.join("link");
        let made = cfg!(windows) && std::process::Command::new("cmd").args(["/d", "/c", "mklink", "/J"]).arg(&link).arg(old.join(DATA))
            .stdout(std::process::Stdio::null()).status().is_ok_and(|s| s.success());
        if made {
            assert_eq!(at(&link.join(SUBFOLDER)), None, "apart by its names");
            assert_eq!(nesting(&link.join(SUBFOLDER), &old), Some(Nest::Inside), "in it, through the junction");
            assert_eq!(nesting(&link, &old.join(DATA)), Some(Nest::Same));
            assert_eq!(nesting(&old, &link.join(SUBFOLDER)), Some(Nest::Holds));
        } else {
            println!("the_folder_in_use: no junction made here (mklink /J), so that part is left out");
        }
        // (the survey's refusal comes first, and the look makes nothing)
        let report = bare_report(dir.join("Brute Force.iso"));
        let s = survey(&report, &old.join(DATA).join(SUBFOLDER), false, Some(&old));
        assert_eq!(s.refused, Some(Refusal::InUse(Nest::Inside)));
        assert!(!old.join(DATA).join(SUBFOLDER).exists(), "nothing made");
        assert_eq!(survey(&report, &old, false, Some(&old)).refused, Some(Refusal::InUse(Nest::Same)));
        assert_eq!(survey(&report, &dir.join("Games"), false, Some(&old)).refused, Some(Refusal::InUse(Nest::Holds)));
        assert_eq!(survey(&report, &dir.join("Other"), false, Some(&old)).refused, None, "apart");
        assert_eq!(survey(&report, &old.join(DATA).join(SUBFOLDER), false, None).refused, None, "the first-run setup has no folder in use");
        if made {
            assert_eq!(survey(&report, &link.join(SUBFOLDER), false, Some(&old)).refused, Some(Refusal::InUse(Nest::Inside)));
            std::fs::remove_dir(&link).unwrap();
        }
        assert!(old.join(DATA).is_dir(), "the junction's folder kept");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A copy `start_copy` refuses though the survey let it through (#825's review: a link made since the
    /// survey, say, that leads the folder into the one in use): no copy and nothing made, and the folder's
    /// page again with its survey dropped, so the page looks again and says why.
    #[test]
    fn a_copy_refused_at_its_start() {
        let dir = std::env::temp_dir().join(format!("bf_setup_late_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let old = dir.join("old");
        std::fs::create_dir_all(old.join(DATA)).unwrap();
        let source = dir.join("Brute Force.iso");
        let folder = old.join(DATA).join(SUBFOLDER);
        let picked = Some((folder.clone(), How::Picked { made: true, there: false }));
        let mut setup = Setup::new(Entity::PLACEHOLDER, Came::Change { current: old.clone() }, picked, None);
        setup.source = Some(source.clone());
        setup.report = Some(Ok(bare_report(source.clone())));
        // (the survey as it was while the folder looked apart from the one in use)
        setup.survey = Some(Survey { source, folder: folder.clone(), refused: None, plan: None, movies: Sizes::default(), demos: Sizes::default(),
                                     nothing_to_convert: false, cloud: false });
        setup.seen.push("surveyed");
        setup.go(Page::Ffmpeg);
        setup.start_copy(&mut World::new());
        assert_eq!(setup.page, Page::Folder);
        assert!(setup.copy.is_none() && setup.survey.is_none(), "no copy, and the survey dropped");
        assert!(!setup.seen.contains(&"surveyed"), "the page's look may come again");
        assert!(!folder.exists(), "nothing made");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// "Use the usual place" only where it can be used (#825's review): not the folder chosen already; for
    /// OPTIONS' Game Folder, not the folder in use, one holding it (the files in `game\Brute Force`: `game`
    /// would be refused as holding them) or one in it; a folder whose name only starts the same is apart.
    #[test]
    fn the_usual_place_offered() {
        let exe = std::env::temp_dir().join("bf_setup_usual").join("Reloaded");
        let usual = exe.join("game");
        assert!(offers_usual(&usual, None, None), "the first-run setup, nothing chosen");
        assert!(!offers_usual(&usual, Some(&usual), None), "chosen already");
        assert!(offers_usual(&usual, Some(&exe.join("other")), None));
        assert!(!offers_usual(&usual, None, Some(&usual)), "the folder in use");
        assert!(!offers_usual(&usual, None, Some(&usual.join(SUBFOLDER))), "the files in game\\Brute Force");
        assert!(!offers_usual(&usual, None, Some(&exe)), "the usual place in the folder in use");
        assert!(offers_usual(&usual, None, Some(&exe.join("game2"))), "a name that starts the same");
        assert!(offers_usual(&usual, Some(&exe.join("other")), Some(&exe.join("Games").join(SUBFOLDER))), "apart");
    }

    /// The third page's refusals and room: a folder in the way, a drive that isn't there, a folder with
    /// files; and each refusal says what to do.
    #[test]
    fn the_folders_refused() {
        let dir = std::env::temp_dir().join(format!("bf_setup_refused_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("a file"), "x").unwrap();
        let report = bare_report(dir.join("Brute Force.iso"));
        let s = survey(&report, &dir.join("a file").join("game"), false, None);
        assert_eq!(s.refused, Some(Refusal::File { at: dir.join("a file") }));
        if cfg!(windows) {
            let none = survey(&report, Path::new("Q:\\no such drive\\game"), false, None);
            if !Path::new("Q:\\").exists() {
                assert_eq!(none.refused, Some(Refusal::NoDrive));
            }
        }
        let ok = survey(&report, &dir.join("game"), false, None);
        assert_eq!(ok.refused, None, "{:?}", ok.refused);
        assert!(ok.plan.is_some() && !dir.join("game").exists(), "nothing made by the look");
        for r in [Refusal::Builds, Refusal::CantWrite { why: "Access is denied. (os error 5)".into(), system: true },
                  Refusal::CantWrite { why: "x".into(), system: false }, Refusal::NoDrive, Refusal::IntoItself,
                  Refusal::NoSpace { need: 1_300_000_000, free: 200_000_000 }, Refusal::InUse(Nest::Same), Refusal::InUse(Nest::Inside),
                  Refusal::InUse(Nest::Holds), Refusal::Failed("x".into())] {
            let lines = r.lines();
            assert_eq!(lines[0].0, Look::Bad, "{r:?}");
            assert!(lines.iter().any(|(_, t)| t.contains("Choose") || t.contains("choose")), "{r:?}: says what to do");
        }
        assert!(Refusal::CantWrite { why: "x".into(), system: true }.lines()[1].1.contains("Program Files"));
        assert!(Refusal::NoSpace { need: 1_300_000_000, free: 200_000_000 }.lines()[1].1.contains("1.30 GB"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
