//! The settings file (#506, the first ticket of the settings epic #8; viewer/docs/settings.md): the
//! values a player can change, kept in one `Settings` resource, read once at the start and written
//! when one changes. The screens that change them are the epic's next tickets; what each value does
//! is theirs too. This module is the store, the file, the hooks that override it and the
//! notification (`Res<Settings>::is_changed`).
//!
//! **Where the demo takes a value from**, first that has one: a `BF_*` hook (`Key::hook`), the file,
//! the default (`Settings::default`, each field's doc says where its default comes from).
//!
//! **The file** is `settings.toml` in `%APPDATA%\BruteForceReloaded` (the product owner's choice,
//! #506's decision 12: it survives a clean build, which a file beside `bf_play.exe` wouldn't). It is
//! the part of TOML the settings need, read by this module and not by a TOML crate: `[section]` lines
//! (the settings screen's tabs), `key = value` lines, `#` comments, numbers, `true` / `false`, quoted
//! words. A parser of the whole of TOML fails on its first bad line; here one line is one key's
//! affair: **a line that doesn't parse keeps its key's default (or what an earlier line gave it), and
//! the demo says so once, naming the line, on its console (the first `MAX_WARNINGS` of them, then "and
//! N more"). It never stops the demo.** A key is found by its name wherever it stands (`-` and `_`
//! alike), so moving a key to another section in a later build loses nothing. **A key this build
//! doesn't have** (a newer build's) is warned about once, and its line is **kept**: it is written back
//! as it was, after the known keys of its section (`Extra`), so an older build doesn't wipe a newer
//! build's keys from the player's file. At most `MAX_FILE` (1 MiB) of a file is read; a UTF-16 file
//! (Notepad's "Unicode", marked FF FE or FE FF) is decoded and written back as UTF-8 (`decode`). **A
//! file that is there but can't be read** (a folder in its place, no permission, another program
//! holding it open: os error 32) is said, in the first line of the log and as a warning, and the
//! defaults are used; **and that run never writes the file** (`Place::unreadable`): it knows nothing of
//! what the file holds, so its first change would replace the player's file with only that key.
//!
//! **No file** gives the defaults and writes nothing until a value changes. **What is written** is only
//! the keys that differ from their defaults; the rest are comments (`# music = 1.0`), so a default that
//! changes later (a new build's, or the system's language: #506's decision 6) still reaches a player who
//! never changed it. A run's defaults are `SettingsFile::defaults`: the system's language for the two
//! language keys in a player's run, English in a test run.
//!
//! **Test runs never touch the player's file** (#240: a capture must repeat, and an agent's run
//! mustn't read, or change, what the product owner plays with). A run is a test run when it sets
//! `BF_CAPTURE`, `BF_AUTOPILOT`, `BF_SCREENSHOT`, `BF_STATE_LOG`, `BF_MISSING_SHOT`, `BF_IMPORT_SHOTS` or
//! `BF_PROMPT_SHEET` (set at all, to anything), `BF_BACKGROUND` or `BF_DETERMINISTIC` (anything but `0`: their own
//! rules), or any `BF_TEST_*`, `BF_MENU_*`, `BF_END_*` or `BF_RESULTS_*` variable (the hooks that
//! press buttons and steer the player: `test_run`).
//! A test run has no file, and its defaults are the same on every machine (`Env::current` asks the
//! system for its language, a test run ignores the answer), unless **`BF_SETTINGS=<file>`** names one
//! (read, and written when a value changes); **`BF_SETTINGS=none`** gives the same plain defaults and
//! writes nothing in any run. A BF_SETTINGS file is how a test sets any key (a fresh copy of it for
//! each run: a run writes it when a value changes). **An agent's run with none of the markers must set
//! `BF_SETTINGS=none`**, or it reads the player's file.
//!
//! **Saving** (`SettingsFile`): a change is noticed in the frame it is made (`Res<Settings>` changes
//! and the values differ from the last frame's), the file is written at once if the last write was
//! 1 s or more ago, else when that second is up (so at most once a second, and the last change is
//! never lost on a normal exit; a crash or a kill loses what waited, at most the last second's), and
//! when the demo ends. The text goes to a temporary file in the same folder, is flushed to disk and
//! renamed over the old one, so a crash in the middle leaves the old file whole; the start removes the
//! temporary files such a crash left (`remove_stale_temps`).
//! **A hook's value is never saved** unless the key is changed in the run: the file keeps what the
//! file said (`SettingsFile::saved`), so running once with `BF_MUSIC_VOLUME=0.1` doesn't change the
//! next run.
//!
//! **Adding a setting** (the epic's later tickets): one entry in the `settings!` list below, in its
//! section, with its doc comment: the field, its type, its default, its range if it is a number, its
//! own check if a value can be wrong in a way a range doesn't say (`valid`) and its hook if the demo has one. The file, the defaults, the log, the hooks and the saving come
//! from that line. A new kind of value is a `Value` (how the file shows it and reads it back).
//!
//! **Test hooks** (environment variables; viewer/docs/settings.md):
//!  * `BF_SETTINGS=<file>|none`: the file to read and write instead, or none.
//!  * `BF_SETTINGS_LOG=1`: prints each key's value and where it came from (`default`, `file line n`,
//!    `hook BF_...`) as the demo starts, then each change and each write with the run's time.
//!  * `BF_TEST_SETTINGS=<key>=<value>@<s>[;...]`: those values set that many seconds into the run
//!    (`RunClock`: `BF_TEST_PAUSE`'s clock, which runs in a level, a `BF_MAP` run or a capture of one,
//!    and **stands at 0 while a capture is in the front end**: only a level counts down the capture's
//!    warm-up, so a front-end capture that goes on through a briefing into a level has it running
//!    from there), through `ResMut<Settings>` as a screen would: the way to try a key's change, the
//!    notification and the saving before a screen exists. A test hook, so a run with it is a test
//!    run. (The OPTIONS screen, #507, didn't need one that runs there: its front-end captures drive it
//!    with play_menu.rs's `BF_MENU_PRESS`, and the log gives its changes at t 0.00.)
//!  * the keys' own hooks: `BF_MUSIC_VOLUME`, `BF_WINDOW_MONITOR`, and the Video tab's `BF_WINDOW_SIZE`,
//!    `BF_FRAME_CAP` and `BF_BRIGHTNESS` (#509) (`Key::hook`). `BF_AIM_INVERT` was AIMING's until #744 made
//!    AIMING a profile's option: it is play_profiles.rs's now, over the profile in force.
//!
//! **The profile's options aren't keys** (#744, the product owner's decision 2 of 2026-12-13): AIMING, Look
//! Sensitivity, Trigger Setup, Thumbstick Setup and Controller Vibration are a player profile's
//! (play_saves.rs `ProfileOptions`, in the profile's own file), and `Settings::profile` holds the ones in
//! force (play_profiles.rs puts them in). A file of an older build with their five keys (`MOVED`) has those
//! lines read for the profiles (`Moved`: AIMING INVERTED becomes the last profile, INVERTED, where there is
//! none yet) and said, and **keeps them** (`Extra`, written back as they are) until the profiles' start has
//! what they said: then it drops them (`drop_moved`: the file is due, and its next write leaves them out).
//! A run that can't keep INVERTED as the last profile (an install file that can't be read, no saves folder,
//! a write that fails) leaves them for a later run (#744's review).

use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use bevy::prelude::*;

use super::saves::ProfileOptions;

/// The folder the player's file is in, under the system's settings folder (`user_folder`).
pub const FOLDER: &str = "BruteForceReloaded";
/// The player's file's name.
pub const FILE: &str = "settings.toml";
/// `BF_SETTINGS`: the file to use instead of the player's, or `none`.
pub const FILE_HOOK: &str = "BF_SETTINGS";
/// `BF_SETTINGS_LOG`: print where each value came from, and each change and write.
pub const LOG_HOOK: &str = "BF_SETTINGS_LOG";
/// `BF_TEST_SETTINGS`: values set at times of the run, as a screen would set them.
pub const CHANGE_HOOK: &str = "BF_TEST_SETTINGS";
/// The least time, in seconds, between two writes of the file (#506's acceptance: at most once a
/// second).
pub const WRITE_EVERY: f64 = 1.0;
/// The most of a file that is read, in bytes (the review's: a settings file is a few hundred bytes, and
/// a wrong file, or a binary one, mustn't be read whole).
pub const MAX_FILE: usize = 1 << 20;
/// The most warnings one file's reading says; the rest are counted ("and 7 more"), so a file of bad
/// lines doesn't fill the console. 20 is the review's choice (#506's second round: "about 20"), not a
/// number from the game.
pub const MAX_WARNINGS: usize = 20;
/// How old a temporary file an earlier run left must be for the start to remove it (`remove_stale_temps`).
/// The demo's own margin, **a guess**: a write takes milliseconds, so a file a minute old is a crashed
/// write's and a younger one could be another demo's write in progress.
const STALE_TEMP: std::time::Duration = std::time::Duration::from_secs(60);
/// The variables, besides every `TEST_PREFIXES` one, that make a run a test run
/// (`test_run`) when they are set at all: a screenshot, the autopilot that steers the player, the
/// state log of the determinism checks (`digest::enabled` reads it the same way), the missing-data
/// screen's screenshot (play_game_files.rs `SHOT_HOOK`, #762) and the import's screenshots, now the
/// first-run setup's (play_setup.rs `SHOTS_HOOK`, #763, #801; the setup's other hooks are `BF_TEST_*`
/// ones), and the prompt sheet's picture (play_prompt_sheet.rs, #459: a tool's run, which #801's review
/// keeps out of the player's saves, as the saves are read before it starts). `BF_CAPTURE`,
/// `BF_BACKGROUND` and `BF_DETERMINISTIC` are read by name there, each by its own module's rule.
const TEST_HOOKS: [&str; 6] = ["BF_AUTOPILOT", "BF_SCREENSHOT", "BF_STATE_LOG", "BF_MISSING_SHOT", "BF_IMPORT_SHOTS", "BF_PROMPT_SHEET"];
/// The prefixes of the hooks that press buttons, steer the player or drive a menu, which make a run a
/// test run (`test_run`): the test hooks (`BF_TEST_GOTO`, `BF_TEST_PAUSE`, ...), the front end's
/// (`BF_MENU_PRESS`, `BF_MENU_GO`, ...), the end screen's (`BF_END_PRESS`) and a match's results
/// screen's (`BF_RESULTS_PRESS`, #217).
const TEST_PREFIXES: [&str; 4] = ["BF_TEST_", "BF_MENU_", "BF_END_", "BF_RESULTS_"];

// ---------------------------------------------------------------------------------------------
// Values: what a setting is made of and how the file writes it.
// ---------------------------------------------------------------------------------------------

/// A kind of value the file can hold: how it is written after `key = `, and read back. Every
/// `Settings` field is one, and what `show` makes `parse` reads back as the same value (a test
/// checks it for every key's default).
pub trait Value: Sized {
    /// The text the file holds for it (a number, `true` / `false`, or a quoted word).
    fn show(&self) -> String;
    /// The value the text (the part after `=`, without a comment or the spaces round it) means, or
    /// what is wrong with it.
    fn parse(text: &str) -> Result<Self, String>;
}

/// The text without its double quotes, if it has a pair: a word may be written quoted or not.
fn unquote(text: &str) -> &str {
    let text = text.trim();
    text.strip_prefix('"').and_then(|t| t.strip_suffix('"')).unwrap_or(text).trim()
}

/// `true` / `false`; `on` / `off`, `yes` / `no` and `1` / `0` are read as well (the game's own words
/// for its switches are ON and OFF).
impl Value for bool {
    fn show(&self) -> String {
        self.to_string()
    }

    fn parse(text: &str) -> Result<Self, String> {
        match unquote(text).to_ascii_lowercase().as_str() {
            "true" | "on" | "yes" | "1" => Ok(true),
            "false" | "off" | "no" | "0" => Ok(false),
            _ => Err("not true or false".into()),
        }
    }
}

/// A finite number, written with its decimal point (`1.0`, so that TOML reads it as a float).
impl Value for f32 {
    fn show(&self) -> String {
        let text = self.to_string();
        if text.contains(['.', 'e', 'E', 'N', 'i']) { text } else { text + ".0" }
    }

    fn parse(text: &str) -> Result<Self, String> {
        unquote(text).parse::<f32>().ok().filter(|v| v.is_finite()).ok_or_else(|| "not a number".into())
    }
}

/// A whole number, 0 or more.
impl Value for u32 {
    fn show(&self) -> String {
        self.to_string()
    }

    fn parse(text: &str) -> Result<Self, String> {
        unquote(text).parse::<u32>().map_err(|_| "not a whole number, 0 or more".into())
    }
}

/// A number, or `"auto"` for none (the monitor: where the system puts the window).
impl Value for Option<u32> {
    fn show(&self) -> String {
        self.map_or_else(|| "\"auto\"".into(), |n| n.to_string())
    }

    fn parse(text: &str) -> Result<Self, String> {
        let text = unquote(text);
        if text.eq_ignore_ascii_case("auto") {
            return Ok(None);
        }
        text.parse::<u32>().map(Some).map_err(|_| "not \"auto\" or a whole number".into())
    }
}

/// A place on the desktop, `"2700,100"` (the top left of the window, physical pixels, which a monitor to the
/// left of or above the main one makes negative), or `"auto"` for none (the system puts the window).
impl Value for Option<(i32, i32)> {
    fn show(&self) -> String {
        self.map_or_else(|| "\"auto\"".into(), |(x, y)| format!("\"{x},{y}\""))
    }

    fn parse(text: &str) -> Result<Self, String> {
        let text = unquote(text);
        if text.eq_ignore_ascii_case("auto") {
            return Ok(None);
        }
        let wrong = || "not \"auto\" or a place like \"2700,100\"".to_string();
        let (x, y) = text.split_once(',').ok_or_else(wrong)?;
        match (x.trim().parse::<i32>(), y.trim().parse::<i32>()) {
            (Ok(x), Ok(y)) => Ok(Some((x, y))),
            _ => Err(wrong()),
        }
    }
}

/// A size in pixels, `"1280x720"`: both 1 or more.
impl Value for (u32, u32) {
    fn show(&self) -> String {
        format!("\"{}x{}\"", self.0, self.1)
    }

    fn parse(text: &str) -> Result<Self, String> {
        let text = unquote(text).to_ascii_lowercase();
        let wrong = || "not a size like \"1280x720\"".to_string();
        let (w, h) = text.split_once('x').ok_or_else(wrong)?;
        match (w.trim().parse::<u32>(), h.trim().parse::<u32>()) {
            (Ok(w), Ok(h)) if w > 0 && h > 0 => Ok((w, h)),
            _ => Err(wrong()),
        }
    }
}

/// Keeps a number inside `lo..=hi` (a setting's range: a guard against a typo in a file, the
/// screens' sliders stay inside it by themselves); says what it did if it had to.
fn bound(value: &mut f32, lo: f32, hi: f32) -> Option<String> {
    let kept = value.clamp(lo, hi);
    if kept == *value {
        return None;
    }
    let note = format!("outside {} to {}, kept at {}", lo.show(), hi.show(), kept.show());
    *value = kept;
    Some(note)
}

/// The smallest frame cap the Video tab offers (play_video.rs `CAPS`' first, the console's own 30 frames
/// a second: the frame rate FUN_00068340 sets, [0x3ffc10]); a file's or a hook's cap between 0 (none) and
/// this is refused (`frame_cap_ok`). The demo's own rule: at 2 a second the menus can't be used to put
/// it back. **The game's PAL 25** (FUN_00068340 sets [0x3ffc10] to 25 on a PAL console without the 60 Hz
/// flag, code map: front-end-movies-and-text.md) **is deliberately not offered**: it is a refresh rate
/// the console's television asked for, not a pace a player on a monitor picks, so the floor is the NTSC
/// 30 (the product owner's decision of 2026-12-07).
pub const MIN_FRAME_CAP: u32 = 30;

/// The smallest size a window or a video mode has: the console's own 640 x 480 (the present parameters
/// of the device it makes, FUN_0006a750, which FUN_00068340 calls); a file's or a hook's smaller size is
/// raised to it (`window_ok`). The demo's own floor: a hand-edited `100x50` is a window the player can't
/// use.
pub const MIN_WINDOW: (u32, u32) = (640, 480);

/// `frame_cap`'s check: 0 (no cap) or `MIN_FRAME_CAP` and up; a smaller number is refused, so the key
/// keeps its earlier value (the default, none), with the reason for the warning.
fn frame_cap_ok(cap: &mut u32) -> Result<Option<String>, String> {
    if *cap != 0 && *cap < MIN_FRAME_CAP {
        return Err(format!("{cap} frames a second is below {MIN_FRAME_CAP}, the lowest cap the Video tab offers (the demo's choice: the menus would crawl)"));
    }
    Ok(None)
}

/// The farthest a remembered window place (`window_position`) may be from the desktop's origin, in pixels each way:
/// no desktop is a tenth of this wide, so a place beyond it is a typo in a hand-edited file or hook (`2147483647,0`), and
/// the sums made with a place (a title bar's point, the window's centre) stay far from the end of an `i32`. The demo's own
/// bound (#509's re-review).
pub const MAX_PLACE: i32 = 1_000_000;

/// `window_position`'s check: each side inside `MAX_PLACE`; a place beyond it is refused, so the key keeps its earlier
/// value (the default, none), with the reason for the warning.
fn place_ok(place: &mut Option<(i32, i32)>) -> Result<Option<String>, String> {
    match *place {
        Some((x, y)) if x.unsigned_abs() > MAX_PLACE as u32 || y.unsigned_abs() > MAX_PLACE as u32 => {
            Err(format!("{x},{y} is more than {MAX_PLACE} pixels from the desktop's origin: no desktop is that big (the demo's choice)"))
        }
        _ => Ok(None),
    }
}

/// `resolution`'s check: each side at least `MIN_WINDOW`'s; a smaller one is raised, with what it did.
fn window_ok(size: &mut (u32, u32)) -> Result<Option<String>, String> {
    let kept = (size.0.max(MIN_WINDOW.0), size.1.max(MIN_WINDOW.1));
    if kept == *size {
        return Ok(None);
    }
    let note = format!("{}x{} is below {}x{}, the game's own size (FUN_0006a750), kept at {}x{}", size.0, size.1, MIN_WINDOW.0, MIN_WINDOW.1, kept.0, kept.1);
    *size = kept;
    Ok(Some(note))
}

/// Makes an enum of words that is a `Value`: each variant is written as its quoted word (`"fullscreen"`)
/// and read back from it in any case, `_` or `-` alike, quoted or not.
macro_rules! text_enum {
    ($(#[$doc:meta])* $name:ident { $($(#[$vdoc:meta])* $variant:ident = $text:literal,)+ }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        pub enum $name { $($(#[$vdoc])* $variant,)+ }

        impl Value for $name {
            fn show(&self) -> String {
                match self { $(Self::$variant => format!("\"{}\"", $text),)+ }
            }

            fn parse(text: &str) -> Result<Self, String> {
                let text = unquote(text).to_ascii_lowercase().replace('_', "-");
                match text.as_str() {
                    $($text => Ok(Self::$variant),)+
                    _ => Err(format!("not one of {}", [$(concat!("\"", $text, "\"")),+].join(", "))),
                }
            }
        }
    };
}

text_enum! {
    /// How the window is shown (Settings 4, #509; the demo's own: the game drew on a TV).
    WindowMode {
        /// an ordinary window (what the demo opens today)
        Windowed = "windowed",
        /// a window the size of the monitor, without its frame
        Borderless = "borderless",
        /// the monitor's own mode
        Fullscreen = "fullscreen",
    }
}

text_enum! {
    /// PROFILE OPTIONS' Trigger Setup (the game's, h_e760c6e6; the profile's `trigger-invert-enabled`).
    TriggerSetup {
        /// DEFAULT h_0a6de845: the right trigger fires (`trigger-invert-enabled` false)
        Default = "default",
        /// LEFTY h_f6af1cdc: the triggers swapped (`trigger-invert-enabled` true)
        Lefty = "lefty",
    }
}

text_enum! {
    /// PROFILE OPTIONS' Thumbstick Setup (the game's, h_e8e32532): the profile's `stick-invert-enabled`
    /// (LEFTY) and `legacy-stick-enabled` (LEGACY) as the four words the page shows.
    ThumbstickSetup {
        /// DEFAULT h_0a6de845: the left stick moves, the right turns and aims
        Default = "default",
        /// LEFTY h_f6af1cdc: the sticks swapped
        Lefty = "lefty",
        /// LEGACY h_e41469ad: the left stick turns and moves forward and back
        Legacy = "legacy",
        /// LEGACY LEFT h_e754636a: legacy with the sticks swapped
        LegacyLeft = "legacy-left",
    }
}

text_enum! {
    /// A language the game ships, for its text and its voices (`fr` is its folder's name and
    /// `-fr` its files' suffix, FUN_001eb060, 0x1eb090; the console's XGetLanguage picked one, FUN_001ea2e0).
    Language {
        /// 1 on the console
        English = "en",
        /// 3
        German = "de",
        /// 5
        Spanish = "es",
        /// 4
        French = "fr",
        /// 6
        Italian = "it",
    }
}

impl Language {
    /// The game's language a Windows language id is (its primary language: the low ten bits, from
    /// winnt.h's LANG_ENGLISH 0x09, LANG_GERMAN 0x07, LANG_SPANISH 0x0a, LANG_FRENCH 0x0c,
    /// LANG_ITALIAN 0x10), if the game has it.
    pub fn from_windows(id: u16) -> Option<Language> {
        match id & 0x3ff {
            0x09 => Some(Language::English),
            0x07 => Some(Language::German),
            0x0a => Some(Language::Spanish),
            0x0c => Some(Language::French),
            0x10 => Some(Language::Italian),
            _ => None,
        }
    }

    /// The game's language a locale name's two first letters are (`de_DE.UTF-8`, `fr`), for the
    /// systems that name theirs that way (not Windows, where nothing calls it but the tests).
    #[cfg_attr(windows, allow(dead_code))]
    pub fn from_locale(name: &str) -> Option<Language> {
        match name.get(..2)?.to_ascii_lowercase().as_str() {
            "en" => Some(Language::English),
            "de" => Some(Language::German),
            "es" => Some(Language::Spanish),
            "fr" => Some(Language::French),
            "it" => Some(Language::Italian),
            _ => None,
        }
    }

    /// The system's language, as the game took the console's (the dashboard's, #506's decision 6),
    /// if it is one the game has: Windows' display language for the user, elsewhere `LC_ALL`,
    /// `LC_MESSAGES` or `LANG`.
    pub fn system() -> Option<Language> {
        #[cfg(windows)]
        {
            // SAFETY: a call with no arguments that only reads the user's settings
            Language::from_windows(unsafe { win32::GetUserDefaultUILanguage() })
        }
        #[cfg(not(windows))]
        {
            ["LC_ALL", "LC_MESSAGES", "LANG"].iter().find_map(|v| std::env::var(v).ok().filter(|v| !v.is_empty())).and_then(|v| Language::from_locale(&v))
        }
    }
}

/// The one kernel32 call `Language::system` needs, declared here rather than pulling in a Windows
/// bindings crate (as play_background.rs does for user32).
#[cfg(windows)]
mod win32 {
    #[link(name = "kernel32")]
    extern "system" {
        /// kernel32's `GetUserDefaultUILanguage`: the language id of the user's display language.
        pub fn GetUserDefaultUILanguage() -> u16;
    }
}

// ---------------------------------------------------------------------------------------------
// The settings.
// ---------------------------------------------------------------------------------------------

/// A setting as the file and the hooks see it, one per `Settings` field (`KEYS`).
pub struct Key {
    /// the file's `[section]` it is written under: the settings screen's tab it belongs to
    pub section: &'static str,
    /// its name in the file, and its field's name
    pub name: &'static str,
    /// the environment variable that overrides it, if the demo has one
    pub hook: Option<&'static str>,
    /// the value as the file writes it
    pub get: fn(&Settings) -> String,
    /// sets the value from the file's (or a hook's) text; the note says what was changed if the
    /// number was outside its range, an error that the text isn't a value (and nothing is set)
    pub set: fn(&mut Settings, &str) -> Result<Option<String>, String>,
}

/// A hook's name, or none, for the `settings!` list.
macro_rules! key_hook {
    () => { None };
    ($name:literal) => { Some($name) };
}

/// Keeps the number (a local variable) inside its range if the `settings!` entry has one, and says
/// what it did.
macro_rules! key_bound {
    ($value:ident) => { None };
    ($value:ident $lo:literal $hi:literal) => { bound(&mut $value, $lo, $hi) };
}

/// Runs the entry's own check on the value (a local variable) if the `settings!` entry has one: a
/// function of `&mut` the value that changes it and says what it did, or refuses it (the error is
/// the reason, and nothing is set).
macro_rules! key_valid {
    ($value:ident) => { Ok::<Option<String>, String>(None) };
    ($value:ident $check:path) => { $check(&mut $value) };
}

/// Makes `Settings` and `KEYS` from the list of settings: each entry is
/// `name: Type = default` (the default's source in its doc comment), then optionally
/// `, range LO..=HI` (a number, kept inside it), `, valid CHECK` (a function: `frame_cap_ok`) and
/// `, hook "BF_NAME"`, and ends in `;`. After the sections, `beside { name: Type = default; }` gives
/// the fields of `Settings` that aren't keys of the file (no `KEYS` entry: the profile's options).
macro_rules! settings {
    ($($section:literal { $($(#[$doc:meta])* $field:ident: $ty:ty = $default:expr $(, range $lo:literal ..= $hi:literal)? $(, valid $check:path)? $(, hook $hook:literal)?;)* })*
     beside { $($(#[$bdoc:meta])* $bfield:ident: $bty:ty = $bdefault:expr;)* }) => {
        /// Every value the player can change, in one resource: the demo's systems read it
        /// (`Res<Settings>`, `is_changed` for a change made while it runs) and the settings screens
        /// write it. Each field's doc says where its default comes from (the game's data, cited, or
        /// the demo's own) and which ticket reads it.
        #[derive(Resource, Clone, PartialEq, Debug)]
        pub struct Settings {
            $($($(#[$doc])* pub $field: $ty,)*)*
            $($(#[$bdoc])* pub $bfield: $bty,)*
        }

        impl Default for Settings {
            /// The defaults: the same on every machine (`Language`'s are English here; a player's run
            /// starts from the system's, `build`).
            fn default() -> Self {
                Self { $($($field: $default,)*)* $($bfield: $bdefault,)* }
            }
        }

        /// Every setting, in the order the file lists them (the sections in the order of the
        /// settings screen's tabs).
        pub static KEYS: &[Key] = &[
            $($(Key {
                section: $section,
                name: stringify!($field),
                hook: key_hook!($($hook)?),
                get: |s| Value::show(&s.$field),
                set: |s, text| {
                    #[allow(unused_mut)]
                    let mut value = <$ty as Value>::parse(text)?;
                    let bounded: Option<String> = key_bound!(value $($lo $hi)?);
                    let checked: Option<String> = key_valid!(value $($check)?)?;
                    let note = match (bounded, checked) {
                        (Some(a), Some(b)) => Some(format!("{a}; {b}")),
                        (a, b) => a.or(b),
                    };
                    s.$field = value;
                    Ok(note)
                },
            },)*)*
        ];
    };
}

settings! {
    "audio" {
        /// The demo's own master volume: the game has none (its sound classes' volumes are set
        /// straight, FUN_0007b710). Default 1 (#506's decision 3). Every voice plays at it times
        /// its own volume and its class's slider, and a change is heard in the voices already
        /// playing (Settings 3, #508: play_sound_classes.rs `revolume`); the menus' sounds and the
        /// movies' follow it alone. Not bevy's `GlobalVolume`, which a sink's volume setter wipes.
        master: f32 = 1.0, range 0.0..=1.0;
        /// The game's Sound FX Volume, `soundfx-volume` of the console's global data
        /// (default-global-bfdata.xmb h_f1bc02da, FUN_001a48e0): 1. In the game it sets the sfx,
        /// speech and ambient classes together; here speech has its own (below, decision 3), so
        /// this one sets the sound-effect class (0) and the ambient one (2, the sound-triggers'
        /// ambience and the levels' ambience beds): a voice plays at its own volume times it,
        /// live (#508).
        sound_effects: f32 = 1.0, range 0.0..=1.0;
        /// The game's Music Volume, `music-volume` of the global data (h_05376a1b): 1, the music
        /// class's volume (class 1): a music track, the level's or the front end's, plays at its
        /// own volume times it, live (#508). The levels' ambience beds are not under it any more:
        /// they are ambience (a `Type` of h_e34c5f66, class 2), under Sound Effects, as in the game
        /// (#508's decision). Hook `BF_MUSIC_VOLUME`.
        music: f32 = 1.0, range 0.0..=1.0, hook "BF_MUSIC_VOLUME";
        /// Speech's own volume, the demo's (taken out of the game's Sound FX, #506's decision 3):
        /// 1. The speech class (3): the chatter and the dialog lines, live (#508).
        speech: f32 = 1.0, range 0.0..=1.0;
    }
    "video" {
        /// How the window is shown: the demo's own; today's is a window. Read by the Video tab (#509):
        /// the window's creation (play_video.rs `window`: a saved fullscreen is made borderless, then
        /// switched to once the monitors are known) and, when the player keeps a change from the Video
        /// tab's A (`Video::keep`), written back. Not applied under `BF_BACKGROUND` or `BF_CAPTURE`.
        window_mode: WindowMode = WindowMode::Windowed;
        /// The window's size in pixels: the demo's own; bevy's default window, which the demo opens
        /// at today. A window's logical size, or the video mode's size in fullscreen (the monitor's
        /// own in borderless, which keeps the last size picked for the window). Read and written by
        /// the Video tab as `window_mode` is. Each side is at least 640 x 480, the game's own size
        /// (`MIN_WINDOW`: a smaller size of a file or a hook is raised, with a warning). Hook
        /// `BF_WINDOW_SIZE` (`1280x720`): the window's size at its creation in any run,
        /// `BF_BACKGROUND` and `BF_CAPTURE` too (#509).
        resolution: (u32, u32) = (1280, 720), valid window_ok, hook "BF_WINDOW_SIZE";
        /// The monitor the window opens on (0 is the first the system lists), `"auto"` for the monitor the
        /// window is on, which at the next start is where it was last (`window_position` says where, and the
        /// system's own choice before there is one): the demo's own; today's default. The Video tab's Monitor
        /// row (#509) shows it first, as AUTO, and a monitor picked on it is saved by number (the row counts
        /// from 1). Read by the window's creation (play_background.rs `window`, before the app runs: a
        /// monitor given here is where a window with no remembered place is centred) and by the start
        /// (play_video.rs `Video::start`). Hook `BF_WINDOW_MONITOR`.
        monitor: Option<u32> = None, hook "BF_WINDOW_MONITOR";
        /// Where the window's top left is on the desktop, physical pixels (negative on a monitor left of or
        /// above the main one), `"auto"` for where the system puts it: the demo's own; today's is the
        /// system's. **Remembered by the demo, not a row** (the product owner's decision of 2026-12-07): a
        /// window the player moves or pulls by hand is saved quietly, once it has been still for a second
        /// or as the demo ends (play_video.rs `remember`; never in a run that is a test run, and only
        /// while the window is windowed); a borderless or fullscreen window on `monitor = "auto"` keeps
        /// here a place on the monitor it was confirmed on. Read at the window's creation, which puts a
        /// windowed window there before it shows (play_video.rs `window`: not a later change, which the
        /// background mode's window mustn't have), and at the first frame, which checks that it is on a
        /// monitor (else the window is centred on the first, with a warning: the file is left as it is) and,
        /// for a borderless or fullscreen window with `monitor` on `"auto"`, opens it on the monitor that
        /// place is on. Not read in a run that never changes its window (`BF_BACKGROUND`, `BF_CAPTURE`)
        /// nor with `BF_WINDOW_MONITOR` set. A place more than `MAX_PLACE` (1,000,000) pixels from the
        /// origin either way is refused with a warning (a typo: no desktop is that big).
        window_position: Option<(i32, i32)> = None, valid place_ok;
        /// Whether a frame waits for the screen's refresh: the demo's own; bevy's default
        /// (`PresentMode::Fifo`, `Window::default`'s, so a run with VSync on presents as it did before
        /// the Video tab; the ticket's "AutoVsync" is not the same: it takes `FifoRelaxed` where the
        /// graphics card has it, which tears when a frame is late). Read by the Video tab (#509): at
        /// the window's creation and at once when the row changes (play_video.rs `present`); never in
        /// a capture.
        vsync: bool = true;
        /// The most frames a second, 0 for no limit: the demo's own; today's is none. Read by the Video
        /// tab (#509): the frame limiter waits at the end of each frame (play_video.rs `limit`), at
        /// once when the row changes; never in a capture. A cap between 1 and 29 is refused with a
        /// warning (`MIN_FRAME_CAP`, the lowest the row offers: the demo's own choice). Hook
        /// `BF_FRAME_CAP`.
        frame_cap: u32 = 0, valid frame_cap_ok, hook "BF_FRAME_CAP";
        /// How bright the 3D view is, 1 for as drawn: the demo's own (the game's gamma ramp is the
        /// identity, FUN_00067d90 with 1.0). 0 to 2: the view's gamma is 1.7 to the power (this - 1)
        /// (play_brightness.rs), so 0 is darker than as drawn, 2 brighter, black and white stay
        /// where they are. The Video tab's slider (#509) shows it as 0% to 200%, in steps of 10%, at
        /// once; the HUD and the menus aren't changed. Hook `BF_BRIGHTNESS`.
        brightness: f32 = 1.0, range 0.0..=2.0, hook "BF_BRIGHTNESS";
    }
    "gameplay" {
        // (AIMING, `aim_invert`, and Look Sensitivity, `look_sensitivity`, were keys here until #744:
        // they are the profile's, `profile` below, `MOVED`)
        /// The mouse's own sensitivity, the demo's (#506's decision 4): a factor on the mouse
        /// look's 0.004 radians a pixel (`MOUSE_TURN`, `Settings::mouse_turn`), 1 for today's.
        /// Read now, every frame: the mouse look of play.rs `read_input` and the turret gun's, so
        /// a change acts at the next mouse move. Written by the OPTIONS screen's Gameplay tab
        /// (#510): a slider of twenty-one steps from x0.1 to x10 (the range here also takes a
        /// file's x0.05).
        mouse_sensitivity: f32 = 1.0, range 0.05..=10.0;
        /// Whether the demo starts in the first-person view: the demo's own (#268: P toggles the
        /// view, which started off). Read at the start (`FirstPerson`'s creation) and **at once
        /// when it changes** (play_first_person.rs `toggle`: the view is set to it, in the first
        /// frame of play after the change); P still toggles the view in play and leaves this
        /// alone, and `BF_FIRST_PERSON` (the test hook of the view's start) decides the start over
        /// it.
        first_person: bool = false;
        /// #1006. Aim flies every aircraft by default. Classic restores the original hover controls.
        classic_flight: bool = false;
        /// #1006. Return pitch to neutral when the pilot releases rifle aim.
        hover_assist: bool = true;
        /// Whether the HUD is drawn: the demo's own; it is, unless `BF_NO_HUD`, which wins (#510).
        /// Read where `BF_NO_HUD` is, once for a level as it starts (`hud::no_hud`; `hud::HudOff` keeps
        /// the answer for what is made or drawn later in the level): the HUD's widgets aren't made
        /// when it is off, so **a change comes with the next level**, not the one in play. The Squad
        /// Command menu and the item list, which pause the game, are still made and drawn (the item
        /// box shows with the list); only `BF_NO_HUD` takes them away.
        hud: bool = true;
        /// Whether the help line (the controls panel) shows at the start: the demo's own (H
        /// toggles it, hidden at the start: `Player::show_help`). Read at each test map's start
        /// (play_testmap.rs `spawn_test_map`) and **at once when it changes** (`read_input`). The
        /// panel is the test map's (`--test`): the main game no longer shows one, so this changes
        /// something there only.
        help_line: bool = false;
        /// Whether the in-game subtitles show: the demo's own, off (#382's acceptance; the movies'
        /// subtitles are always on, the game's). **Nothing reads it yet and it has no row:** #382
        /// reads it, and its row on the Gameplay tab waits until #382 has subtitles to show (#510,
        /// the product owner's decision 5).
        subtitles: bool = false;
    }
    // ("controls": Trigger Setup, Thumbstick Setup and Controller Vibration, `trigger_setup`,
    // `thumbstick_setup` and `vibration`, were its keys until #744: the profile's now, `profile` below)
    "language" {
        /// The language of the menus and the other texts (#506's decision 6: the Windows language,
        /// as the game took the console's, FUN_001ea2e0; English if the system's isn't one the game
        /// has, and always in a test run). `Settings::default` says English; the start
        /// (`build`) puts the system's in. Read by Settings 7 (#512).
        text_language: Language = Language::English;
        /// The language of the voices and the movies' voice tracks: as `text_language`, a setting of
        /// its own (decision 6). Read by Settings 8 (#513).
        voice_language: Language = Language::English;
    }
    // (OPTIONS' GAME FILES tab, #801: its Game Folder is the saves' install file's, not a key)
    "game_files" {
        /// Whether Reloaded asks GitHub once a run for a newer release, which the title then names
        /// (#770, play_update.rs): Reloaded's own, on by default (the ticket's). Read every frame until the
        /// check has started, so turning it on asks at once, and by the title's notice, which turning it
        /// off takes away; never asked in a test run (`private_run`). Written by the OPTIONS screen's Check
        /// for Updates (GAME FILES tab).
        check_updates: bool = true;
    }
    beside {
        /// The controller options in force: the player profile's (#744, the product owner's decision 2 of
        /// 2026-12-13; play_saves.rs `ProfileOptions`: AIMING, Look Sensitivity, Trigger Setup, Thumbstick
        /// Setup, Controller Vibration), **not keys of this file**: a made profile's own file keeps them,
        /// DEFAULT's and INVERTED's are common's (profile-default.xmb, profile-inverted.xmb). DEFAULT's here;
        /// the start puts the last profile's in (play_profiles.rs `plugin`), `BF_AIM_INVERT` over AIMING.
        /// Read: `aim_invert`, every frame, by the mouse look (play.rs `read_input`), the turret gun's and the
        /// vehicles' (play_vehicle_camera.rs, play_vehicle_gunners.rs), so a change acts at the next mouse
        /// move; `look_sensitivity` by `Settings::pad_look`; the other three by nothing yet (the pad's play,
        /// #154; rumble, #149). Written by the profile's screens through play_profiles.rs: SELECT PROFILE's
        /// choice, PROFILE OPTIONS, and the OPTIONS screen's AIMING and Look Sensitivity rows (its Gameplay
        /// tab, the profile's rule: play_profiles.rs `Profiles::options_changed`).
        profile: ProfileOptions = ProfileOptions::default();
    }
}

/// The keys this file had until #744, which are a profile's options now (`Settings::profile`; play_saves.rs
/// `ProfileOptions` keeps them by these names): a file's line of one is read for the profiles' start
/// (`Moved`) and said (`read_text`), and stays in the file until that start drops it (`drop_moved`).
pub const MOVED: [&str; 5] = ["aim_invert", "look_sensitivity", "trigger_setup", "thumbstick_setup", "vibration"];

/// The lines of the keys that moved to the profiles (`MOVED`) that a run's file held: each key's name and
/// its value's text, in the file's order (a key twice: both). A resource as the app is made (`install`),
/// taken by play_profiles.rs's start, which reads AIMING INVERTED into the last profile where there is
/// none yet and says the rest: a built-in can't hold them, and a made profile has its own.
#[derive(Resource, Clone, Default, Debug, PartialEq)]
pub struct Moved(pub Vec<(&'static str, String)>);

/// The mouse look's turn at a sensitivity of 1, in radians a pixel (the scope's zoom divides it
/// further): the demo's own, there being no mouse in the game. It is what play.rs `read_input` and
/// the turret gun (play_turret_gun.rs) turned the view by before there was a Mouse Sensitivity, so
/// the default setting (x1) is today's feel.
pub const MOUSE_TURN: f32 = 0.004;

/// What the pad's Look Sensitivity (0 to 1, default 0.5) has added to it for the pad's look
/// factor: the game's FUN_001e7a40 puts the control set's sensitivity + 0.5 in the input object's
/// +0xc, which the player controller multiplies the right stick's turn and look by (0x133885; the
/// slider's range is x0.5 to x1.5, x1 at the game's default).
const PAD_LOOK_BASE: f32 = 0.5;

/// The pad's look factor for a Look Sensitivity of `sensitivity` (0 to 1): the game's, the value +
/// 0.5 (`PAD_LOOK_BASE`). The OPTIONS screen's slider shows it beside the bar.
pub fn pad_look_factor(sensitivity: f32) -> f32 {
    sensitivity + PAD_LOOK_BASE
}

impl Settings {
    /// The mouse look's radians a pixel: `MOUSE_TURN` times Mouse Sensitivity. At the default
    /// (x1) it is `MOUSE_TURN` to the bit, so a run on the defaults turns the view as before.
    pub fn mouse_turn(&self) -> f32 {
        MOUSE_TURN * self.mouse_sensitivity
    }

    /// The pad's look factor (`pad_look_factor`): x0.5 to x1.5, x1 by default. The pad's play
    /// (#154) multiplies the right stick's turn and look by it; until then only `BF_PAUSE_LOG`'s
    /// look line uses it, to show what the slider gives.
    pub fn pad_look(&self) -> f32 {
        pad_look_factor(self.profile.look_sensitivity)
    }
}

/// Where a value came from, for `BF_SETTINGS_LOG`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Source {
    /// nothing in the file or the environment named it
    Default,
    /// a line of the file (1-based)
    File(usize),
    /// an environment variable
    Hook(&'static str),
}

impl Source {
    /// The words `BF_SETTINGS_LOG` gives it.
    fn describe(&self) -> String {
        match self {
            Source::Default => "default".into(),
            Source::File(line) => format!("file line {line}"),
            Source::Hook(name) => format!("hook {name}"),
        }
    }
}

/// The index in `KEYS` of the key a file's or hook's name means (`-` and `_` alike, any case).
fn find(name: &str) -> Option<usize> {
    let name = name.trim().to_ascii_lowercase().replace('-', "_");
    KEYS.iter().position(|k| k.name == name)
}

// ---------------------------------------------------------------------------------------------
// Where the file is, and whether this run may use it.
// ---------------------------------------------------------------------------------------------

/// What a run's environment says to the settings: its variables, the player's settings folder and
/// the system's language. `Env::current` reads the process's; a test builds one by hand.
pub struct Env {
    /// the variables, names in capitals (Windows' are case-blind), values as set
    vars: Vec<(String, String)>,
    /// the system's folder for a program's settings, if it has one (`user_folder`)
    folder: Option<PathBuf>,
    /// the system's language, if it is one the game has (`Language::system`)
    language: Option<Language>,
}

impl Env {
    /// The process's own.
    pub fn current() -> Env {
        let vars = std::env::vars_os().map(|(k, v)| (k.to_string_lossy().to_ascii_uppercase(), v.to_string_lossy().into_owned())).collect();
        Env { vars, folder: user_folder(), language: Language::system() }
    }

    /// An environment of these variables (names in any case) and this settings folder, with no
    /// language: what another module's test builds (#188's review: play_editor_maps.rs `folder_of`).
    #[cfg(test)]
    pub(super) fn of(vars: &[(&str, &str)], folder: Option<&str>) -> Env {
        let vars = vars.iter().map(|(k, v)| (k.to_ascii_uppercase(), v.to_string())).collect();
        Env { vars, folder: folder.map(PathBuf::from), language: None }
    }

    /// The player's settings folder (`user_folder`), if the system names one: the maps folder is
    /// under it (#188, play_editor_maps.rs `folder_of`).
    pub(super) fn folder(&self) -> Option<&Path> {
        self.folder.as_deref()
    }

    /// A variable's value, by its capitals name (the saves folder's `BF_SAVES_DIR` too, #738:
    /// play_saves.rs `folder_of`).
    pub(super) fn get(&self, name: &str) -> Option<&str> {
        self.vars.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }

    /// Whether a switch variable is on: set, to anything but `0` (`BF_SAVE_LOG` too, #738).
    pub(super) fn on(&self, name: &str) -> bool {
        self.get(name).is_some_and(|v| v.trim() != "0")
    }
}

/// The folder a program's settings go in, the player's own: `%APPDATA%` on Windows (`Roaming`),
/// elsewhere `$XDG_CONFIG_HOME` or `~/.config`, with the demo's folder under it. None if the
/// system doesn't say, or says something that isn't an absolute path (the file must never end up
/// in whatever folder the demo happened to start in). The map editor's saved maps go in a folder
/// under it (#188, play_editor_maps.rs `folder`).
pub(super) fn user_folder() -> Option<PathBuf> {
    let base = if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).filter(|p| p.is_absolute())
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
    };
    base.filter(|p| p.is_absolute()).map(|p| p.join(FOLDER))
}

/// Where a run's settings come from and go back to.
#[derive(Clone, PartialEq, Debug)]
pub enum Place {
    /// the player's file (`user_folder`), read at the start and written when a value changes
    User(PathBuf),
    /// the file `BF_SETTINGS` names, read and written the same way
    Named(PathBuf),
    /// no file: the defaults, nothing written. Why.
    Nothing(String),
}

impl Place {
    /// The file, if there is one.
    pub fn path(&self) -> Option<&Path> {
        match self {
            Place::User(p) | Place::Named(p) => Some(p),
            Place::Nothing(_) => None,
        }
    }

    /// What `BF_SETTINGS_LOG` says of it, `found` or not: the file was read, or wasn't there.
    fn describe(&self, found: bool) -> String {
        let state = if found { "found" } else { "not there yet: the defaults, and it is made when a value changes" };
        match self {
            Place::User(p) => format!("the player's file {} ({state})", p.display()),
            Place::Named(p) => format!("the file BF_SETTINGS names, {} ({state})", p.display()),
            Place::Nothing(why) => format!("no file ({why}): the defaults, and nothing is written"),
        }
    }

    /// What a run has instead of its file when something is there that couldn't be read (a folder in its
    /// place, no permission, another program holding it open: os error 32): **no file**, so the run
    /// writes nothing. It knows none of what the file holds, and writing only what it changed would
    /// replace the player's file with those keys (the review's data loss: a lock that is gone by the
    /// first change). `why` is what the system said; the log's first line gives it.
    fn unreadable(&self, why: &str) -> Place {
        match self {
            Place::User(p) => Place::Nothing(format!("the player's file {} is there but couldn't be read: {why}; it is left as it is", p.display())),
            Place::Named(p) => Place::Nothing(format!("the file BF_SETTINGS names, {}, is there but couldn't be read: {why}; it is left as it is", p.display())),
            Place::Nothing(_) => self.clone(),
        }
    }
}

/// Why this run is a test run, if it is one (the module notes list them): a capture, a background
/// run, a run made to repeat or one that logs its state, a screenshot, the autopilot, or any hook that
/// presses buttons, steers the player or drives a menu. The variable's name, as the log says it.
pub fn test_run(env: &Env) -> Option<String> {
    // (set at all, to anything: every reader of BF_CAPTURE asks `is_ok`, not for a value)
    if env.get("BF_CAPTURE").is_some() {
        return Some("BF_CAPTURE".into());
    }
    // (as play_background.rs `on`: anything but 0)
    if env.on("BF_BACKGROUND") {
        return Some("BF_BACKGROUND".into());
    }
    // (as play_determinism.rs `wanted`: set, to anything but 0, turns it on; the capture that turns it
    // on without it is a marker above)
    if env.on("BF_DETERMINISTIC") {
        return Some("BF_DETERMINISTIC".into());
    }
    env.vars.iter().map(|(k, _)| k.as_str()).find(|k| TEST_HOOKS.contains(k) || TEST_PREFIXES.iter().any(|p| k.starts_with(p))).map(str::to_string)
}

/// Why this run must leave the player's own folders alone, if it must (their settings file aside,
/// which `place` decides): a test run (`test_run`), a run with a BF_EDITOR_ hook (which drives the map
/// editor), or one with BF_SETTINGS set (FILE_HOOK; empty is unset, as `place` reads it): an agent's run
/// with none of the test markers (a sound or an input check) sets BF_SETTINGS=none to leave the
/// player's settings alone, and so leaves the rest of their folders alone too. The thumbnails' disk
/// cache (play_thumbs.rs, #521), the map editor's maps folder (play_editor_maps.rs, #188), the saves
/// folder (play_saves.rs, #738) and the missing-data screen (play_game_files.rs, #762: such a run says
/// what is missing and exits, nobody watching its window) ask it. The variable's name, as a log would
/// say it.
pub fn private_run(env: &Env) -> Option<String> {
    test_run(env).or_else(|| {
        env.vars.iter().find(|(k, v)| (k == FILE_HOOK && !v.trim().is_empty()) || k.starts_with("BF_EDITOR_")).map(|(k, _)| k.clone())
    })
}

/// Where this run's settings are, and why it takes the plain defaults, if it does: `BF_SETTINGS=none`
/// no file, `BF_SETTINGS=<file>` that file (in any run), else the player's file, but not in a test run.
/// The plain defaults are the same on every machine (English: not the system's language): a test
/// run's, and `BF_SETTINGS=none`'s, whose reason is its own name.
pub fn place(env: &Env) -> (Place, Option<String>) {
    let test = test_run(env);
    let named = env.get(FILE_HOOK).map(str::trim).filter(|v| !v.is_empty());
    let none = named.is_some_and(|v| v.eq_ignore_ascii_case("none"));
    let place = match (named, &test, &env.folder) {
        (Some(_), ..) if none => Place::Nothing("BF_SETTINGS=none".into()),
        (Some(path), ..) => Place::Named(PathBuf::from(path)),
        (None, Some(why), _) => Place::Nothing(format!("a test run: {why} is set, so the player's file is left alone")),
        (None, None, Some(dir)) => Place::User(dir.join(FILE)),
        (None, None, None) => Place::Nothing("the system names no settings folder".into()),
    };
    (place, test.or_else(|| none.then(|| FILE_HOOK.to_string() + "=none")))
}

// ---------------------------------------------------------------------------------------------
// Reading the file.
// ---------------------------------------------------------------------------------------------

/// A line without its comment: everything from the first `#` outside double quotes goes.
fn strip_comment(line: &str) -> &str {
    let mut quoted = false;
    for (at, c) in line.char_indices() {
        match c {
            '"' => quoted = !quoted,
            '#' if !quoted => return &line[..at],
            _ => {}
        }
    }
    line
}

/// A `key = value` line of the file that this build has no setting for (a newer build's, say): kept
/// as the file had it, in its section, and written back after the known keys (`render`), so a build
/// that doesn't know a key doesn't take it from the player's file. (A value of one line: a key whose
/// value goes over several lines isn't kept whole, and no setting's does.) A line of a key that moved to
/// the profiles (`MOVED`, #744) is kept so too, until their start drops it (`drop_moved`).
#[derive(Clone, PartialEq, Debug)]
pub struct Extra {
    /// the `[section]` it was read under, its name in lower case; empty before the first section line
    section: String,
    /// that section's line as the file had it (without its comment), for a section this build hasn't
    /// got, which is written back under it; empty before the first section line
    header: String,
    /// the line as written (its comment too), without its line end
    line: String,
    /// a line of a key that moved to the profiles (`MOVED`): `SettingsFile::drop_moved` takes it out
    moved: bool,
}

/// The warnings one file's reading says: the first `MAX_WARNINGS`, then only how many more there were
/// (`finish` adds "and N more"), so a file of bad lines doesn't fill the console.
struct Said<'a> {
    /// where they go (the list may hold others' already: the count starts at its length)
    list: &'a mut Vec<String>,
    /// how many the list held when the reading began
    start: usize,
    /// the ones past the limit
    more: usize,
}

impl Said<'_> {
    /// Says one, unless the limit is reached: then it is only counted.
    fn say(&mut self, text: String) {
        if self.list.len() - self.start < MAX_WARNINGS {
            self.list.push(text);
        } else {
            self.more += 1;
        }
    }

    /// The count of the ones not said, as the last line.
    fn finish(self, label: &str) {
        if self.more > 0 {
            self.list.push(format!("settings: {label}: and {} more", self.more));
        }
    }
}

/// A line for a warning: its first 80 characters (a file of long lines doesn't fill the console either).
/// The saves' warnings cut their lines so too (#738, play_saves.rs `Warnings`).
pub(super) fn clip(line: &str) -> String {
    let mut shown: String = line.chars().take(80).collect();
    if shown.len() < line.len() {
        shown.push_str("...");
    }
    shown
}

/// Reads the file's text into `settings`: each `key = value` line sets its key, and `sources` says
/// which line. A line that doesn't parse or a value outside its range is a warning naming the line, in
/// `warnings`, and the key keeps what it had; a key this build doesn't have is a warning too, and its
/// line goes to `extra`, to be written back (`Extra`); a key that moved to the profiles (`MOVED`) has its
/// value in `moved` too, and its line marked (`Extra::moved`: the file keeps it until the profiles' start
/// drops it, `drop_moved`). `label` names the file in the
/// warnings. (A `[section]` line only says where an unknown key's line belongs: a known key is found by
/// its name.)
fn read_text(text: &str, label: &str, settings: &mut Settings, sources: &mut [Source], warnings: &mut Vec<String>, extra: &mut Vec<Extra>,
             moved: &mut Vec<(&'static str, String)>) {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut said = Said { start: warnings.len(), list: warnings, more: 0 };
    // (the section line the reading is under, and its name)
    let (mut header, mut section) = (String::new(), String::new());
    for (at, raw) in text.lines().enumerate() {
        let n = at + 1;
        let line = strip_comment(raw).trim();
        if line.is_empty() {
            continue;
        }
        let mut warn = |why: &str| said.say(format!("settings: {label}, line {n}: `{}`: {why}", clip(raw.trim())));
        if let Some(rest) = line.strip_prefix('[') {
            match rest.strip_suffix(']').map(|name| name.trim_matches(|c: char| c == '[' || c == ']' || c.is_whitespace())) {
                Some("") => warn("a section line needs a name; ignored"),
                Some(name) => (header, section) = (line.to_string(), name.to_ascii_lowercase()),
                None => warn("a section line needs its closing ]; ignored"),
            }
            continue;
        }
        let Some((name, value)) = line.split_once('=').filter(|(name, _)| !name.trim().is_empty()) else {
            warn("not `key = value`; ignored");
            continue;
        };
        let Some(i) = find(name) else {
            let key = name.trim().to_ascii_lowercase().replace('-', "_");
            let gone = MOVED.iter().find(|m| **m == key).copied();
            extra.push(Extra { section: section.clone(), header: header.clone(), line: raw.trim().to_string(), moved: gone.is_some() });
            if let Some(gone) = gone {
                moved.push((gone, value.trim().to_string()));
                warn(&format!("`{gone}` is a player profile's option since #744, not a setting: the profiles' start reads it, and the file drops its line once they have it"));
                continue;
            }
            warn(&format!("no setting named `{}` in this build (a newer build's?): its line is kept as it is", name.trim()));
            continue;
        };
        match (KEYS[i].set)(settings, value.trim()) {
            Ok(note) => {
                sources[i] = Source::File(n);
                if let Some(note) = note {
                    warn(&note);
                }
            }
            Err(why) => warn(&format!("{why}; the {} stays", if sources[i] == Source::Default { "default" } else { "earlier line's value" })),
        }
    }
    said.finish(label);
}

/// What the file's bytes say as text, and what had to be done to make it text (for the console, each
/// note starting with `label`: `read_file` gives `settings: <path>`, or the saves' `saves: <path>`): a
/// UTF-16 file (Notepad's "Unicode", with its byte-order mark, FF FE little endian or FE FF big) is
/// decoded; anything else is read as UTF-8, a bad byte becoming U+FFFD (UTF-8's own byte-order mark is
/// `read_text`'s); and past `MAX_FILE` bytes what's left is not read and the last line is cut with it.
fn decode(bytes: &[u8], label: &str) -> (String, Vec<String>) {
    /// UTF-16 units of two bytes each, in the byte order `unit` reads them in (an odd last byte goes).
    fn utf16(bytes: &[u8], unit: fn([u8; 2]) -> u16) -> String {
        String::from_utf16_lossy(&bytes.chunks_exact(2).map(|c| unit([c[0], c[1]])).collect::<Vec<u16>>())
    }
    let mut notes = vec![];
    let cut = bytes.len() > MAX_FILE;
    let bytes = &bytes[..bytes.len().min(MAX_FILE)];
    let mut text = match bytes {
        [0xFF, 0xFE, rest @ ..] => {
            notes.push(format!("{label}: saved as UTF-16 (little endian); read as such, and written as UTF-8 when a value changes"));
            utf16(rest, u16::from_le_bytes)
        }
        [0xFE, 0xFF, rest @ ..] => {
            notes.push(format!("{label}: saved as UTF-16 (big endian); read as such, and written as UTF-8 when a value changes"));
            utf16(rest, u16::from_be_bytes)
        }
        _ => String::from_utf8_lossy(bytes).into_owned(),
    };
    if cut {
        text.truncate(text.rfind('\n').map_or(0, |i| i + 1));
        notes.push(format!("{label}: more than 1 MiB; only its first part is read, and the rest is gone at the next save"));
    }
    (text, notes)
}

/// What the start finds where the file should be (and what the saves find where a save file should be,
/// #738: play_saves.rs).
pub(super) enum OnDisk {
    /// nothing there
    Missing,
    /// something there that couldn't be read (a folder in its place, no permission, a sharing
    /// violation): what the system said
    Unreadable(std::io::Error),
    /// the file's text, and what was done to make it one (`decode`'s notes)
    Text(String, Vec<String>),
}

/// Reads the file, at most `MAX_FILE` bytes of it (one more is read, to know it was cut); `who` starts
/// the notes `decode` makes ("settings", or the saves' "saves", #738).
pub(super) fn read_file(path: &Path, who: &str) -> OnDisk {
    let mut bytes = Vec::new();
    let result = std::fs::File::open(path).and_then(|file| file.take(MAX_FILE as u64 + 1).read_to_end(&mut bytes));
    match result {
        Ok(_) => {
            let (text, notes) = decode(&bytes, &format!("{who}: {}", path.display()));
            OnDisk::Text(text, notes)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => OnDisk::Missing,
        Err(e) => OnDisk::Unreadable(e),
    }
}

/// Removes the temporary files an earlier run left beside the file: `write_atomically` makes
/// `<name>.<process number>.tmp` and removes it unless the process dies in between. This process's own
/// number isn't one, and one younger than `STALE_TEMP` could be another Reloaded's write in progress.
/// The saves call it for each of their files before they read it (#738, play_saves.rs).
pub(super) fn remove_stale_temps(path: &Path) {
    let Some(name) = path.file_name().map(|n| n.to_string_lossy().into_owned()) else { return };
    let dir = path.parent().filter(|d| !d.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let ours = std::process::id().to_string();
    for entry in entries.flatten() {
        let file = entry.file_name().to_string_lossy().into_owned();
        let Some(pid) = file.strip_prefix(&format!("{name}.")).and_then(|rest| rest.strip_suffix(".tmp")) else { continue };
        if pid.is_empty() || !pid.bytes().all(|b| b.is_ascii_digit()) || pid == ours {
            continue;
        }
        // (its age, if the file system says: one it doesn't say of is old enough)
        if entry.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|age| age < STALE_TEMP) {
            continue;
        }
        let _ = std::fs::remove_file(entry.path());
    }
}

/// What the environment's `BF_TEST_SETTINGS` says: a value for a key at a time of the run.
#[derive(Clone, PartialEq, Debug)]
struct Change {
    /// seconds into the run, on the run's clock (`RunClock`)
    at: f64,
    /// the key's place in `KEYS`
    key: usize,
    /// the value's text, as the file would hold it
    text: String,
}

/// Reads `BF_TEST_SETTINGS`: `<key>=<value>@<s>`, `;` between them (no `@` is at the start), by
/// time. What isn't one is a warning and left out.
fn read_changes(text: &str, warnings: &mut Vec<String>) -> Vec<Change> {
    let mut changes = vec![];
    for part in text.split(';').map(str::trim).filter(|p| !p.is_empty()) {
        let (setting, at) = part.rsplit_once('@').map_or((part, "0"), |(s, a)| (s, a.trim()));
        let Some((name, value)) = setting.split_once('=') else {
            warnings.push(format!("settings: {CHANGE_HOOK} `{part}`: not `key=value@seconds`; ignored"));
            continue;
        };
        let (Some(key), Ok(at)) = (find(name), at.parse::<f64>()) else {
            warnings.push(format!("settings: {CHANGE_HOOK} `{part}`: no setting by that name, or no time; ignored"));
            continue;
        };
        match (KEYS[key].set)(&mut Settings::default(), value.trim()) {
            Err(why) => {
                warnings.push(format!("settings: {CHANGE_HOOK} `{part}`: {why}; ignored"));
                continue;
            }
            // (a number outside its range, a size below the floor: made inside, as the file's would be, and said)
            Ok(Some(note)) => warnings.push(format!("settings: {CHANGE_HOOK} `{part}`: {note}")),
            Ok(None) => {}
        }
        changes.push(Change { at, key, text: value.trim().to_string() });
    }
    changes.sort_by(|a, b| a.at.total_cmp(&b.at));
    changes
}

// ---------------------------------------------------------------------------------------------
// Writing it.
// ---------------------------------------------------------------------------------------------

/// The comment the file starts with.
const HEADER: &str = "# Brute Force Reloaded settings. The demo reads this file when it starts and writes it when a
# setting changes (all of it: a comment of your own doesn't stay); edit it while the demo is closed.
# One `key = value` a line. A setting at its default is a comment (`# music = 1.0`): take the # off to
# set it. A line the demo can't read is ignored (the setting keeps its default, and the demo says so
# on its console) and the next save drops it, but a key it doesn't know (a newer build's) stays.
# Delete the file to go back to the defaults.
";

/// Adds the lines of the keys this build doesn't know that were read under this section (its name in
/// lower case, empty for before the first section line), as they were.
fn push_extras(out: &mut String, extra: &[Extra], section: &str) {
    for e in extra.iter().filter(|e| e.section == section) {
        out.push_str(&e.line);
        out.push('\n');
    }
}

/// The file's text for these values: the header, then each section's keys in `KEYS` order, a key that
/// still has its default (`defaults`: the run's, `SettingsFile::defaults`) as a comment, so it follows a
/// later default; and the lines of the keys this build doesn't know (`extra`): the ones from before any
/// section first, each section's after its keys, and a section only a newer build has, under its own
/// line, last.
pub fn render(settings: &Settings, defaults: &Settings, extra: &[Extra]) -> String {
    let mut out = String::from(HEADER);
    if extra.iter().any(|e| e.section.is_empty()) {
        out.push('\n');
        push_extras(&mut out, extra, "");
    }
    let mut section = "";
    for key in KEYS {
        if key.section != section {
            // (the section that ends here has its unknown lines; the top ones are written already)
            if !section.is_empty() {
                push_extras(&mut out, extra, section);
            }
            out.push_str(&format!("\n[{}]\n", key.section));
            section = key.section;
        }
        let shown = (key.get)(settings);
        let comment = if shown == (key.get)(defaults) { "# " } else { "" };
        out.push_str(&format!("{comment}{} = {shown}\n", key.name));
    }
    push_extras(&mut out, extra, section);
    let mut done: Vec<&str> = vec![];
    for e in extra.iter().filter(|e| !e.section.is_empty() && KEYS.iter().all(|k| k.section != e.section)) {
        if !done.contains(&e.section.as_str()) {
            done.push(&e.section);
            out.push_str(&format!("\n{}\n", e.header));
            push_extras(&mut out, extra, &e.section);
        }
    }
    out
}

/// Writes the text so that a crash in the middle leaves the old file whole: to a temporary file in
/// the same folder (the folder is made if it isn't there; the process's number in the name keeps two
/// demos' from meeting), flushed to the disk, then renamed over the file (which replaces it in one
/// step). The temporary file doesn't stay if anything fails. The map editor's saved maps are written
/// so too (#188, play_editor_maps.rs `save_map`).
pub(super) fn write_atomically(path: &Path, text: &str) -> std::io::Result<()> {
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir)?;
    }
    let name = path.file_name().map_or_else(|| FILE.to_string(), |n| n.to_string_lossy().into_owned());
    let temp = path.with_file_name(format!("{name}.{}.tmp", std::process::id()));
    let result = (|| {
        let mut file = std::fs::File::create(&temp)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(&temp, path)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&temp);
    }
    result
}

/// The file's side of the settings: what it holds, what has changed since it was written, and when.
/// A resource while the demo has a file to write or a log to keep (`install`).
#[derive(Resource)]
pub struct SettingsFile {
    /// where the file is, if there is one
    place: Place,
    /// this run's defaults: `Settings::default`, and the system's language for the two language keys in
    /// a player's run (`build`). A key that has its default is written as a comment (`render`)
    defaults: Settings,
    /// what the file holds: the values the file and the defaults gave, and each change made since.
    /// **Not what the demo runs with** where a hook overrode a key: that key keeps the file's value
    /// here until the run changes it, so a hook's value never reaches the file
    saved: Settings,
    /// the lines of keys this build doesn't have that the file held, written back with the rest (`Extra`)
    extra: Vec<Extra>,
    /// every key's value as the last frame had it (`KEYS` order), to find what changed
    seen: Vec<String>,
    /// a change the file doesn't have yet
    dirty: bool,
    /// when the file was last tried (the run's clock, `RunClock`, seconds)
    wrote: Option<f64>,
    /// the last write's error, so one that goes on is said once
    failed: Option<String>,
    /// `BF_SETTINGS_LOG`
    log: bool,
}

impl SettingsFile {
    /// Notes what changed in the running values since the last frame: each differing key's new value
    /// goes to the file's copy, and the file is due. Cheap when nothing changed (the caller asks
    /// only when `Res<Settings>` reports a change, and a system that touches it without changing
    /// anything writes nothing).
    fn watch(&mut self, now: &Settings, at: f64) {
        for (i, key) in KEYS.iter().enumerate() {
            let shown = (key.get)(now);
            if shown == self.seen[i] {
                continue;
            }
            if self.log {
                println!("settings: t {at:.2}: {}.{} {} -> {shown}", key.section, key.name, self.seen[i]);
            }
            // (the text is what `show` made: `parse` takes it back)
            let _ = (key.set)(&mut self.saved, &shown);
            self.seen[i] = shown;
            self.dirty = true;
        }
    }

    /// Takes out the lines of the keys that moved to the profiles (`Extra::moved`), and makes the file due if
    /// there were any, so that its next write leaves them out (`drop_moved`).
    fn drop_moved(&mut self) {
        let before = self.extra.len();
        self.extra.retain(|e| !e.moved);
        if self.extra.len() != before {
            self.dirty = true;
            if self.log {
                println!("settings: the lines of the keys that moved to the profiles go at the file's next write");
            }
        }
    }

    /// The file's text as it stands now.
    fn text(&self) -> String {
        render(&self.saved, &self.defaults, &self.extra)
    }

    /// Writes the file if a change is waiting and the last write was `WRITE_EVERY` or more ago (or
    /// the demo is `leaving`). A failed write is tried again a second later, and said once. (Called
    /// every frame: nothing is made until a write is due.)
    fn flush(&mut self, at: f64, leaving: bool) {
        if !self.dirty || (!leaving && self.wrote.is_some_and(|t| at - t < WRITE_EVERY)) {
            return;
        }
        let Some(path) = self.place.path().map(Path::to_path_buf) else {
            // (a run that only logs: nothing to write)
            self.dirty = false;
            return;
        };
        self.wrote = Some(at);
        match write_atomically(&path, &self.text()) {
            Ok(()) => {
                self.dirty = false;
                self.failed = None;
                if self.log {
                    println!("settings: t {at:.2}: wrote {}", path.display());
                }
            }
            Err(e) => {
                let why = e.to_string();
                if self.failed.as_ref() != Some(&why) {
                    eprintln!("settings: couldn't write {}: {why}; trying again every {WRITE_EVERY} s", path.display());
                }
                self.failed = Some(why);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The start: loading, and what it makes.
// ---------------------------------------------------------------------------------------------

/// What `load` makes: the values the demo runs with, the file's side of them (`install` puts both in
/// the app), and the changes `BF_TEST_SETTINGS` asks for.
pub struct Loaded {
    /// the values the demo runs with: the defaults, the file's keys over them, the hooks over those
    pub settings: Settings,
    /// the file's side
    file: SettingsFile,
    /// the test hook's changes, by time
    changes: Vec<Change>,
    /// the file's lines of the keys that moved to the profiles (`Moved`)
    pub moved: Moved,
    /// the warnings the reading made (printed by `load`)
    pub warnings: Vec<String>,
    /// `BF_SETTINGS_LOG`'s lines for the start: where the file is, each key's value and its source
    pub table: Vec<String>,
}

/// Makes the values a run starts with from its place, the file's text (None if there is no file)
/// and the environment: the defaults (a player's run takes the system's language for the two
/// languages, a test run's stay English), the file's lines over them, the hooks over those.
pub fn build(place: Place, test: Option<String>, text: Option<&str>, env: &Env) -> Loaded {
    let mut warnings = vec![];
    let mut defaults = Settings::default();
    if let (None, Some(language)) = (&test, env.language) {
        (defaults.text_language, defaults.voice_language) = (language, language);
    }
    let mut saved = defaults.clone();
    let mut extra = vec![];
    let mut sources = vec![Source::Default; KEYS.len()];
    let mut moved = vec![];
    if let (Some(text), Some(path)) = (text, place.path()) {
        read_text(text, &path.display().to_string(), &mut saved, &mut sources, &mut warnings, &mut extra, &mut moved);
    }
    // (the hooks go over the file's values and stay out of what is saved)
    let mut settings = saved.clone();
    for (i, key) in KEYS.iter().enumerate() {
        let (Some(hook), Some(value)) = (key.hook, key.hook.and_then(|h| env.get(h))) else { continue };
        match (key.set)(&mut settings, value) {
            Ok(note) => {
                sources[i] = Source::Hook(hook);
                if let Some(note) = note {
                    warnings.push(format!("settings: {hook}={value}: {note}"));
                }
            }
            Err(why) => warnings.push(format!("settings: {hook}={value}: {why}; ignored")),
        }
    }
    let changes = env.get(CHANGE_HOOK).map(|t| read_changes(t, &mut warnings)).unwrap_or_default();
    let mut table = vec![format!("settings: {}", place.describe(text.is_some()))];
    table.extend(KEYS.iter().enumerate().map(|(i, k)| format!("settings: {}.{} = {} ({})", k.section, k.name, (k.get)(&settings), sources[i].describe())));
    let seen = KEYS.iter().map(|k| (k.get)(&settings)).collect();
    // (a file with the keys that moved isn't due for them: their lines stay until the profiles' start has
    // what they said, `drop_moved`)
    let file = SettingsFile { place, defaults, saved, extra, seen, dirty: false, wrote: None, failed: None, log: env.on(LOG_HOOK) };
    Loaded { settings, file, changes, moved: Moved(moved), warnings, table }
}

/// Finds, reads and builds the settings of a run in this environment (`load` without the printing):
/// the stale temporary files beside the file go (`remove_stale_temps`), the file is read (`read_file`:
/// UTF-16 and a big file are dealt with, `decode`), and a file that is there but can't be read is said
/// first (the first warning, and the table's first line, instead of "not there yet") and **is never
/// written by this run**: its place becomes "no file" (`Place::unreadable`), so the first change can't
/// replace what the file holds with only that key.
fn load_from(env: &Env) -> Loaded {
    let (mut place, test) = place(env);
    let (mut text, mut notes) = (None, vec![]);
    let mut unreadable = None;
    if let Some(path) = place.path() {
        remove_stale_temps(path);
        match read_file(path, "settings") {
            OnDisk::Missing => {}
            OnDisk::Unreadable(why) => {
                notes.push(format!("settings: couldn't read {}: {why}; the defaults are used, and the file is left as it is (nothing is written this run)", path.display()));
                unreadable = Some(place.unreadable(&why.to_string()));
            }
            OnDisk::Text(read, said) => (text, notes) = (Some(read), said),
        }
    }
    if let Some(instead) = unreadable {
        place = instead;
    }
    let mut loaded = build(place, test, text.as_deref(), env);
    loaded.warnings.splice(0..0, notes);
    loaded
}

/// Reads the settings for this run, before the window is made (`main`): finds the file (`place`),
/// reads it, prints its warnings to the console and, with `BF_SETTINGS_LOG`, the table of values.
pub fn load() -> Loaded {
    let loaded = load_from(&Env::current());
    for warning in &loaded.warnings {
        eprintln!("{warning}");
    }
    if loaded.file.log {
        for line in &loaded.table {
            println!("{line}");
        }
    }
    loaded
}

/// The run's clock, in seconds: what `BF_TEST_SETTINGS`' times, the log's `t` and the once-a-second
/// write are counted on. It is the clock `BF_TEST_PAUSE` and `BF_PAUSE_LOG` use (`pause_menu::real_dt`):
/// real time (a frame's, at most 0.1 s), the capture's step while capturing, and **nothing** while the
/// LOADING cover is up or a capture warms up (the warm-up's number of frames varies from run to run,
/// #240; only a level counts it down: play.rs `WARMUP`). So in a level (a `BF_MAP` run, or a capture of
/// one) a change a hook makes lands in the same captured frame every run and the logs' times line up
/// with the pause menu's. **While a capture is in the front end it stands at 0** (`BF_MENU_PRESS` with
/// `BF_CAPTURE` and no `BF_MAP`: the warm-up isn't counted down until a level does it; checked with
/// `BF_MENU_FRAMES=80`, where `BF_TEST_SETTINGS=master=0.5@0;speech=0.2@1;music=0.3@2` made only the
/// first change): changes timed after 0 don't happen there. A front-end capture that goes on through a
/// briefing into a level has the clock running from the level's warm-up on. The OPTIONS screen (#507)
/// didn't need it to run there: its front-end captures drive it with play_menu.rs's `BF_MENU_PRESS`,
/// on the menu's own clock, and the log gives its changes at t 0.00.
#[derive(Resource)]
struct RunClock {
    /// seconds of the run so far
    now: f64,
    /// a frame's share of it (`pause_menu::real_dt`; the tests give it plain frame times, since that
    /// one reads the demo's statics)
    step: fn(&Time<Real>) -> f32,
}

/// Advances the run's clock by this frame's time, once bevy has updated `Time<Real>`.
fn tick(time: Res<Time<Real>>, mut clock: ResMut<RunClock>) {
    clock.now += (clock.step)(&time) as f64;
}

/// The profiles' start has what an older file's lines of the moved keys said (play_profiles.rs `plugin`,
/// #744: nothing needed carrying, or INVERTED was written as the last profile): the file drops the lines
/// and is due, so its next write leaves them out (`SettingsFile::drop_moved`). Nothing in a run with no
/// file to write.
pub fn drop_moved(world: &mut World) {
    if let Some(mut file) = world.get_resource_mut::<SettingsFile>() {
        file.drop_moved();
    }
}

/// Puts the settings in the app: the `Settings` resource, the file's lines of the keys that moved
/// (`Moved`, for the profiles' start, which takes it out again), and (when there is a file to write, or a
/// log to keep) the file's side with the system that watches for changes and writes them, and (when
/// `BF_TEST_SETTINGS` has changes) the one that makes them. A run with none of these, which is every
/// test run unless it names a file or asks for the log, adds no system at all, so its schedule is the
/// one it had without settings.
pub fn install(app: &mut App, loaded: Loaded) {
    let Loaded { settings, file, changes, moved, .. } = loaded;
    app.insert_resource(settings).insert_resource(moved);
    let writes = file.place.path().is_some() || file.log;
    if writes || !changes.is_empty() {
        app.insert_resource(RunClock { now: 0.0, step: super::pause_menu::real_dt }).add_systems(First, tick.after(bevy::time::TimeSystem));
    }
    if writes {
        app.insert_resource(file).add_systems(Last, save.in_set(SaveSet));
    }
    if !changes.is_empty() {
        app.insert_resource(TestChanges(changes)).add_systems(PreUpdate, test_changes);
    }
}

/// The set `save` is in (`Last`, only in a run that has a file to write): a system that changes the settings as the demo
/// ends, so that the file has it, runs `.before(SaveSet)` (play_video.rs `flush_on_exit`: what the player did to the window).
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct SaveSet;

/// The frame's last step: notes a change of the settings, writes the file when it is due, and once
/// more as the demo ends (an `AppExit` this frame). (`Res<Settings>::is_changed` is the notification
/// every other reader has.)
fn save(settings: Res<Settings>, mut file: ResMut<SettingsFile>, clock: Res<RunClock>, mut exit: EventReader<AppExit>) {
    let at = clock.now;
    if settings.is_changed() {
        file.watch(&settings, at);
    }
    file.flush(at, exit.read().next().is_some());
}

/// The changes `BF_TEST_SETTINGS` still has to make, by time.
#[derive(Resource)]
struct TestChanges(Vec<Change>);

/// Makes the hook's changes as their times come, through `ResMut<Settings>` as a screen would (and
/// only a value that differs touches it, so no other system sees a change that isn't one).
fn test_changes(mut settings: ResMut<Settings>, mut hook: ResMut<TestChanges>, clock: Res<RunClock>) {
    while hook.0.first().is_some_and(|c| c.at <= clock.now) {
        let change = hook.0.remove(0);
        let mut next = settings.clone();
        // (the text was read when the hook was: it parses)
        let _ = (KEYS[change.key].set)(&mut next, &change.text);
        if next != *settings {
            *settings = next;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    /// An environment of these variables, a folder for the player's file and the system's language.
    fn env(vars: &[(&str, &str)], folder: Option<&str>, language: Option<Language>) -> Env {
        Env { vars: vars.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect(), folder: folder.map(PathBuf::from), language }
    }

    /// A fresh folder for a test's files, under the system's temporary one (the process's number in
    /// it, so two test runs don't meet), that goes when the test ends, a failed one too (a panicking
    /// test left its folder behind before: #506's review).
    struct Scratch(PathBuf);

    impl std::ops::Deref for Scratch {
        type Target = PathBuf;

        fn deref(&self) -> &PathBuf {
            &self.0
        }
    }

    impl AsRef<Path> for Scratch {
        fn as_ref(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// Makes the folder (empty) for the test called `name`.
    fn scratch(name: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!("bf_settings_test_{}_{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }

    /// The settings a file's text and the environment give.
    fn load_text(text: &str, vars: &[(&str, &str)]) -> Loaded {
        let e = env(vars, None, None);
        build(Place::Named("t.toml".into()), None, Some(text), &e)
    }

    /// The settings a run with this file path (the file there or not), these variables and this
    /// system language start with, through the whole of `load_from`: its place, its reading of the disk.
    fn load_file(path: &Path, vars: &[(&str, &str)], language: Option<Language>) -> Loaded {
        let path = path.to_str().unwrap();
        let mut all = vec![("BF_SETTINGS", path)];
        all.extend_from_slice(vars);
        load_from(&env(&all, None, language))
    }

    /// A run with BF_SETTINGS set (none or a file) or a BF_EDITOR_ hook keeps out of the player's folders
    /// as a test run does (the thumbnails' cache, the maps folder); BF_SETTINGS empty, and a run with only
    /// the plain switches (BF_MAP, BF_MUTE, BF_THUMB_LOG, BF_MAPS_DIR), don't. (Moved from play_thumbs.rs's
    /// own test when the maps folder came to share the rule, #188's review.)
    #[test]
    fn the_private_runs() {
        let private = |vars: &[(&str, &str)]| private_run(&env(vars, None, None));
        assert_eq!(private(&[("BF_MAP", "flat"), ("BF_SETTINGS", "none")]).as_deref(), Some("BF_SETTINGS"));
        assert!(private(&[("BF_SETTINGS", "C:/tests/settings.toml")]).is_some());
        assert_eq!(private(&[("BF_EDITOR_TOOL", "0.3,scenery")]).as_deref(), Some("BF_EDITOR_TOOL"));
        assert_eq!(private(&[("BF_CAPTURE", "c:/caps"), ("BF_SETTINGS", "none")]).as_deref(), Some("BF_CAPTURE"));
        assert_eq!(private(&[("BF_SETTINGS", "  ")]), None);
        assert_eq!(private(&[("BF_MAP", "flat"), ("BF_MUTE", "1"), ("BF_THUMB_LOG", "1"), ("BF_MAPS_DIR", "c:/maps")]), None);
    }

    /// Every default writes as text that reads back as itself, so a file written from the defaults
    /// is the defaults, and the keys' names are one word each, none twice.
    #[test]
    fn every_default_round_trips() {
        let defaults = Settings::default();
        let mut names = std::collections::HashSet::new();
        for key in KEYS {
            let mut read = Settings { music: 0.123, ..Settings::default() };
            let shown = (key.get)(&defaults);
            assert_eq!((key.set)(&mut read, &shown), Ok(None), "{} = {shown}", key.name);
            assert_eq!((key.get)(&read), shown, "{}", key.name);
            assert!(names.insert(key.name), "{} twice", key.name);
            assert!(key.name.chars().all(|c| c.is_ascii_lowercase() || c == '_'), "{}", key.name);
            assert!(key.hook.is_none_or(|h| h.starts_with("BF_")), "{}", key.name);
        }
        assert_eq!(KEYS.len(), 21, "a key added or taken away: the docs' table and this count say so");
        assert!(MOVED.iter().all(|m| find(m).is_none()), "a key that moved to the profiles isn't a key");
    }

    /// The defaults are the ones the docs and the doc comments say (the game's data, or the demo's own).
    #[test]
    fn the_defaults() {
        let s = Settings::default();
        assert_eq!((s.master, s.sound_effects, s.music, s.speech), (1.0, 1.0, 1.0, 1.0));
        assert_eq!((s.window_mode, s.resolution, s.monitor, s.vsync, s.frame_cap, s.brightness), (WindowMode::Windowed, (1280, 720), None, true, 0, 1.0));
        assert_eq!(s.mouse_sensitivity, 1.0);
        assert!(!s.classic_flight && s.hover_assist);
        assert_eq!((s.first_person, s.hud, s.help_line, s.subtitles), (false, true, false, false));
        // (the profile's options in force: DEFAULT's, the game's common/profiles/profile-default.xmb)
        let p = s.profile;
        assert_eq!((p.aim_invert, p.look_sensitivity, p.trigger_setup, p.thumbstick_setup, p.vibration), (false, 0.5, TriggerSetup::Default, ThumbstickSetup::Default, true));
        assert_eq!((s.text_language, s.voice_language), (Language::English, Language::English));
        // (#770: the check for a newer release is on unless the player turns it off)
        assert!(s.check_updates);
    }

    /// The looks (#510): the mouse turns the view by 0.004 rad a pixel at the default Mouse Sensitivity, to the
    /// bit (so a run on the defaults is today's), and by that times the factor otherwise; the pad's look factor
    /// is Look Sensitivity + 0.5 (the game's FUN_001e7a40), x1 at the game's default 0.5 and x0.5 to x1.5 over
    /// the slider's range.
    #[test]
    fn the_looks_are_the_settings_factors() {
        let s = Settings::default();
        assert_eq!(s.mouse_turn().to_bits(), 0.004f32.to_bits());
        assert_eq!(s.pad_look(), 1.0);
        let fast = Settings { mouse_sensitivity: 2.5, ..Settings::default() };
        assert!((fast.mouse_turn() - 0.01).abs() < 1e-7, "{}", fast.mouse_turn());
        let looking = |look_sensitivity| Settings { profile: ProfileOptions { look_sensitivity, ..ProfileOptions::default() }, ..Settings::default() };
        let (low, high) = (looking(0.0), looking(1.0));
        assert_eq!((low.pad_look(), high.pad_look()), (0.5, 1.5));
        // (the mouse and the pad are separate: the one never moves the other)
        assert_eq!((fast.pad_look(), low.mouse_turn().to_bits()), (1.0, 0.004f32.to_bits()));
    }

    /// The lines of a file's text that set a key (not the comments, the header's included).
    fn set_lines(text: &str) -> Vec<&str> {
        text.lines().filter(|l| l.contains(" = ") && !l.starts_with('#')).collect()
    }

    /// A file written from changed values reads back as them, whatever kind each value is; one written
    /// from the defaults is all comments, and reads back as the defaults.
    #[test]
    fn the_file_round_trips() {
        let changed = Settings {
            master: 0.25, sound_effects: 0.5, music: 0.05, speech: 0.0, window_mode: WindowMode::Fullscreen, resolution: (1920, 1080), monitor: Some(1),
            window_position: Some((2700, -40)),
            vsync: false, frame_cap: 144, brightness: 1.25, mouse_sensitivity: 2.5, first_person: true, classic_flight: true, hover_assist: false, hud: false,
            help_line: true, subtitles: true, text_language: Language::German, voice_language: Language::Italian, check_updates: false,
            // (not a key: the file neither writes nor reads the profile's options)
            profile: ProfileOptions::default(),
        };
        let defaults = Settings::default();
        let text = render(&changed, &defaults, &[]);
        let loaded = load_text(&text, &[]);
        assert_eq!(loaded.settings, changed);
        assert!(loaded.warnings.is_empty(), "{:?}", loaded.warnings);
        assert!(text.starts_with("# Brute Force Reloaded settings."));
        assert!(text.contains("\n[audio]\nmaster = 0.25\n") && text.contains("\n[video]\nwindow_mode = \"fullscreen\"\nresolution = \"1920x1080\"\nmonitor = 1\nwindow_position = \"2700,-40\"\n"), "{text}");
        assert_eq!(set_lines(&text).len(), KEYS.len(), "every key differs here, so every key is a line");
        // the defaults: comments only (written with a point, so TOML reads the floats as floats)
        let plain = render(&defaults, &defaults, &[]);
        assert!(plain.contains("\n# music = 1.0\n") && plain.contains("\n# monitor = \"auto\"\n"), "{plain}");
        assert!(set_lines(&plain).is_empty(), "{plain}");
        let loaded = load_text(&plain, &[]);
        assert_eq!(loaded.settings, defaults);
        assert!(loaded.warnings.is_empty(), "{:?}", loaded.warnings);
        assert!(loaded.table[1..].iter().all(|l| l.ends_with("(default)")), "a comment gives nothing: {:?}", loaded.table);
    }

    /// Only a key that differs from the run's defaults is written as a line and the rest as comments, so
    /// the first save pins nothing: a default that changes later (the system's language, a new build's
    /// value) still reaches a player who never changed that key.
    #[test]
    fn only_what_differs_from_the_runs_defaults_is_written() {
        let dir = scratch("differs");
        // a player's run on a German system: the two languages' defaults are German
        let loaded = load_file(&dir.join("player.toml"), &[], Some(Language::German));
        let (mut now, mut file) = (loaded.settings, loaded.file);
        assert_eq!((now.text_language, now.voice_language), (Language::German, Language::German));
        now.music = 0.5;
        file.watch(&now, 1.0);
        let text = file.text();
        assert_eq!(set_lines(&text), ["music = 0.5"], "{text}");
        assert!(text.contains("\n# text_language = \"de\"\n") && text.contains("\n# voice_language = \"de\"\n"), "the first save doesn't pin the language: {text}");
        // English is a change from German, and is written; the other language still follows the system
        now.text_language = Language::English;
        file.watch(&now, 2.0);
        assert_eq!(set_lines(&file.text()), ["music = 0.5", "text_language = \"en\""]);
        assert!(file.text().contains("\n# voice_language = \"de\"\n"));
        // a test run's defaults are English whatever the system says: nothing differs, so it is a comment
        let loaded = load_file(&dir.join("test.toml"), &[("BF_BACKGROUND", "1")], Some(Language::German));
        let mut file = loaded.file;
        assert_eq!(loaded.settings.text_language, Language::English);
        file.watch(&Settings { music: 0.5, ..loaded.settings }, 1.0);
        assert!(file.text().contains("\n# text_language = \"en\"\n"), "{}", file.text());
        // a value the file gives that is the default is a comment at the next save, and still the value
        let loaded = load_text("[audio]\nmusic = 1.0\nmaster = 0.5\n", &[]);
        let (mut now, mut file) = (loaded.settings, loaded.file);
        now.speech = 0.3;
        file.watch(&now, 1.0);
        assert_eq!(set_lines(&file.text()), ["master = 0.5", "speech = 0.3"]);
        assert!(file.text().contains("\n# music = 1.0\n"));
    }

    /// A key this build doesn't have is warned about and kept: its line comes back at the next save, in
    /// its section after the known keys (from before any section: at the top; a section only a newer build
    /// has: last, under its own line), so an older build doesn't wipe a newer build's keys; a comment of
    /// the player's doesn't stay.
    #[test]
    fn a_key_this_build_doesnt_have_is_kept() {
        let text = "# mine\ntop_level = 1\n[audio]\nmusic = 0.5\nfuture_volume = 3 # newer\n[Future Section]\nx = \"a # b\"\ny = [1, 2]\n[video]\nnewer_video = true\n[audio]\nmore = 1\n";
        let loaded = load_text(text, &[]);
        assert_eq!(loaded.settings.music, 0.5);
        assert_eq!(loaded.warnings.len(), 6, "top_level, future_volume, x, y, newer_video, more: {:?}", loaded.warnings);
        assert!(loaded.warnings.iter().all(|w| w.contains("no setting named") && w.contains("kept as it is")), "{:?}", loaded.warnings);
        assert!(loaded.warnings[1].contains("line 5") && loaded.warnings[1].contains("future_volume = 3 # newer"), "{:?}", loaded.warnings);
        let (mut now, mut file) = (loaded.settings, loaded.file);
        assert_eq!(file.extra.len(), 6);
        now.master = 0.25;
        file.watch(&now, 1.0);
        let out = file.text();
        assert!(out.contains("back to the defaults.\n\ntop_level = 1\n\n[audio]\nmaster = 0.25\n"), "from before the first section: at the top\n{out}");
        assert!(out.contains("# speech = 1.0\nfuture_volume = 3 # newer\nmore = 1\n\n[video]\n"), "in its section, after the known keys, as written\n{out}");
        assert!(out.contains("# brightness = 1.0\nnewer_video = true\n\n[gameplay]\n"), "{out}");
        assert!(out.ends_with("# check_updates = true\n\n[Future Section]\nx = \"a # b\"\ny = [1, 2]\n"), "a section of a newer build, last, its own line\n{out}");
        assert!(!out.contains("# mine"), "the player's own comment goes: {out}");
        // what was written is a fixed point: read and written again it is the same, nothing lost
        let again = load_text(&out, &[]);
        assert_eq!((again.settings.master, again.settings.music), (0.25, 0.5));
        assert_eq!(again.file.text(), out);
        // a key that isn't one (an empty name) isn't kept; a section line without a name or a closing ] changes no section
        let loaded = load_text("[]\n= 1\n[audio\nbogus = 1\n", &[]);
        assert_eq!(loaded.file.extra.len(), 1, "{:?}", loaded.file.extra);
        assert_eq!(loaded.file.extra[0].section, "");
        assert!(loaded.warnings[0].contains("needs a name") && loaded.warnings[1].contains("not `key = value`") && loaded.warnings[2].contains("closing ]"), "{:?}", loaded.warnings);
    }

    /// A file of bad lines makes `MAX_WARNINGS` warnings and the count of the rest, a long line is shown
    /// cut, and the good lines after the limit still count.
    #[test]
    fn warnings_stop_at_twenty_and_say_how_many_more() {
        let text = format!("{}{}\nmusic = 0.5\n", "junk\n".repeat(100), "x".repeat(5000));
        let loaded = load_text(&text, &[]);
        assert_eq!(loaded.settings.music, 0.5);
        assert_eq!(loaded.warnings.len(), MAX_WARNINGS + 1, "{:?}", loaded.warnings);
        assert!(loaded.warnings[MAX_WARNINGS - 1].contains("line 20:"), "the first 20 lines' warnings");
        assert!(loaded.warnings[MAX_WARNINGS].ends_with("and 81 more"), "{}", loaded.warnings[MAX_WARNINGS]);
        // (the bad line of 5000 characters is among the uncounted: a long one that is said is cut)
        let loaded = load_text(&format!("{}\n", "y".repeat(5000)), &[]);
        assert_eq!(loaded.warnings.len(), 1);
        assert!(loaded.warnings[0].len() < 300 && loaded.warnings[0].contains("yyy..."), "{}", loaded.warnings[0]);
        // a file with no more than 20 bad lines says all of them and no count
        let loaded = load_text(&"junk\n".repeat(MAX_WARNINGS), &[]);
        assert_eq!(loaded.warnings.len(), MAX_WARNINGS);
        assert!(loaded.warnings.iter().all(|w| !w.contains("more")), "{:?}", loaded.warnings);
    }

    /// What a file's bytes are as text: UTF-16 of Notepad's "Unicode" with its mark, either way round, is
    /// decoded (and said); UTF-8 is read as it is, a bad byte becoming U+FFFD; past 1 MiB the rest is not
    /// read, and the cut line goes.
    #[test]
    fn a_utf16_file_is_decoded_and_a_big_one_cut() {
        let text = "[audio]\r\nmusic = 0.5\r\nspeech = \"0.25\"\r\n[language]\r\ntext_language = \"fr\"\r\n";
        let le: Vec<u8> = [0xFF, 0xFE].into_iter().chain(text.encode_utf16().flat_map(u16::to_le_bytes)).collect();
        let be: Vec<u8> = [0xFE, 0xFF].into_iter().chain(text.encode_utf16().flat_map(u16::to_be_bytes)).collect();
        for (bytes, order) in [(le.clone(), "little"), (be, "big")] {
            let (read, notes) = decode(&bytes, "t.toml");
            assert_eq!(read, text, "{order} endian");
            assert!(notes.len() == 1 && notes[0].contains("t.toml") && notes[0].contains("UTF-16") && notes[0].contains(order), "{notes:?}");
        }
        // (a last byte on its own is no character)
        let (read, notes) = decode(&[le.as_slice(), &[0x41]].concat(), "t.toml");
        assert_eq!((read.as_str(), notes.len()), (text, 1));
        // UTF-8: as it is, with or without its own mark (`read_text` takes the mark off), a bad byte replaced
        assert_eq!(decode("a = 1\n".as_bytes(), "t"), ("a = 1\n".to_string(), vec![]));
        assert_eq!(decode(b"\xEF\xBB\xBFa = 1\n", "t"), ("\u{feff}a = 1\n".to_string(), vec![]));
        assert_eq!(decode(b"a = \xFF\n", "t").0, "a = \u{fffd}\n");
        // big: only the first MiB, up to its last whole line
        let big = "speech = 0.5\n".repeat(MAX_FILE / 13 + 10);
        let (read, notes) = decode(big.as_bytes(), "t.toml");
        assert!(read.len() <= MAX_FILE && read.len() > MAX_FILE - 13 && read.ends_with('\n'), "{}", read.len());
        assert!(notes.len() == 1 && notes[0].contains("1 MiB"), "{notes:?}");
        assert!(decode(&big.as_bytes()[..MAX_FILE], "t").1.is_empty(), "exactly 1 MiB is not too big");
    }

    /// Lines that don't parse each cost their own key only, with one warning that names the line;
    /// the good lines around them count. Comments, spaces, quotes, a byte-order mark, CRLF line
    /// ends, `-` for `_` and a key under another section's header are all fine.
    #[test]
    fn a_bad_line_costs_its_key_only() {
        let text = "\u{feff}# a comment\r\n[audio]\r\nmusic = loud\r\n  master=0.5  # half\r\nsound-effects = \"0.25\"\r\n\r\n[gameplay]\r\nspeech = 0.4\r\n\
                    window_mode = \"wide\"\r\nnonsense\r\nmouse_sensitivity = 50\r\n[oops\r\nvsync = off\r\nresolution = \"640 x 480\"\r\nhud = true # \"#\"\r\nmonitor = 2\r\nmonitor = x\r\n";
        let loaded = load_text(text, &[]);
        let s = &loaded.settings;
        // good lines
        assert_eq!((s.master, s.sound_effects, s.speech), (0.5, 0.25, 0.4), "a key by any section and by - or _");
        assert_eq!((s.vsync, s.resolution, s.hud), (false, (640, 480), true));
        // bad ones: the default stays (the earlier line's value for a key given twice)
        assert_eq!((s.music, s.window_mode), (1.0, WindowMode::Windowed));
        assert_eq!(s.monitor, Some(2), "a bad second line leaves the first's value");
        assert_eq!(s.mouse_sensitivity, 10.0, "a number outside its range is kept inside it");
        let says = |line: usize, part: &str| loaded.warnings.iter().any(|w| w.contains(&format!("line {line}:")) && w.contains(part));
        assert!(says(3, "music = loud") && says(3, "not a number") && says(3, "the default stays"), "{:?}", loaded.warnings);
        assert!(says(9, "window_mode") && says(9, "not one of \"windowed\""), "{:?}", loaded.warnings);
        assert!(says(10, "nonsense") && says(10, "not `key = value`"), "{:?}", loaded.warnings);
        assert!(says(11, "mouse_sensitivity = 50") && says(11, "outside 0.05 to 10.0, kept at 10.0"), "{:?}", loaded.warnings);
        assert!(says(12, "[oops") && says(12, "closing ]"), "{:?}", loaded.warnings);
        assert!(says(17, "monitor = x") && says(17, "earlier line's value"), "{:?}", loaded.warnings);
        assert_eq!(loaded.warnings.len(), 6, "one warning for each bad line (3, 9, 10, 11, 12, 17), none for the good: {:?}", loaded.warnings);
        // a key this build hasn't got is a warning too, and its line is kept (`a_key_this_build_doesnt_have_is_kept`)
        let loaded = load_text("future_option = 3\nmusic = 0.5\n", &[]);
        assert_eq!(loaded.settings.music, 0.5);
        assert!(loaded.warnings.len() == 1 && loaded.warnings[0].contains("line 1") && loaded.warnings[0].contains("no setting named `future_option`"));
        assert_eq!(loaded.file.extra.len(), 1);
    }

    /// Nothing in a file is a panic: empty, only comments, binary-looking text, a very long line.
    #[test]
    fn nothing_in_a_file_crashes() {
        for text in ["", "#", "=", "= =", "[", "]", "[]", "a = = =", "music =", "= 1", "music = \"", "\"\"\"", "master = nan", "master = inf", "speech = 1e999", "\0\0\0", &"x".repeat(100_000)] {
            let loaded = load_text(text, &[]);
            assert_eq!(loaded.settings, Settings::default(), "{text:?}");
        }
        let loaded = load_text("music = 1e999\nmaster = -1e30", &[]);
        assert_eq!(loaded.settings.master, 0.0);
    }

    /// A hook beats the file, the file beats the default, and each value's source says which; a hook
    /// whose value isn't one is a warning and leaves the file's (or the default) in place.
    #[test]
    fn a_hook_beats_the_file_and_the_file_the_default() {
        let text = "[audio]\nmusic = 0.5\nmaster = 0.75\n[gameplay]\nfirst_person = true\n";
        let loaded = load_text(text, &[("BF_MUSIC_VOLUME", "0.2"), ("BF_WINDOW_MONITOR", "1")]);
        let s = &loaded.settings;
        assert_eq!((s.music, s.master, s.first_person, s.monitor, s.speech), (0.2, 0.75, true, Some(1), 1.0));
        let line = |key: &str| loaded.table.iter().find(|l| l.contains(&format!(".{key} = "))).cloned().unwrap_or_default();
        assert!(line("music").ends_with("music = 0.2 (hook BF_MUSIC_VOLUME)"), "{}", line("music"));
        assert!(line("master").ends_with("master = 0.75 (file line 3)") && line("first_person").ends_with("first_person = true (file line 5)"));
        assert!(line("speech").ends_with("speech = 1.0 (default)") && line("monitor").ends_with("monitor = 1 (hook BF_WINDOW_MONITOR)"));
        assert_eq!(loaded.table.len(), 1 + KEYS.len());
        // a hook for a setting the file doesn't mention, and the hook that isn't a number
        let loaded = load_text("music = 0.5", &[("BF_BRIGHTNESS", "1.5"), ("BF_MUSIC_VOLUME", "loud"), ("BF_WINDOW_MONITOR", " 0 ")]);
        assert_eq!((loaded.settings.brightness, loaded.settings.music, loaded.settings.monitor), (1.5, 0.5, Some(0)));
        assert_eq!(loaded.warnings.len(), 1);
        assert!(loaded.warnings[0].contains("BF_MUSIC_VOLUME=loud") && loaded.warnings[0].contains("ignored"));
        // out of range: kept inside it
        let loaded = load_text("", &[("BF_MUSIC_VOLUME", "7")]);
        assert_eq!(loaded.settings.music, 1.0);
        assert!(loaded.warnings[0].contains("outside 0.0 to 1.0"));
    }

    /// The Video keys' own checks (#509's review): a frame cap between 1 and 29 is refused (the key keeps its
    /// default or the earlier line's value) with the reason, 0 and 30 up are taken; a window smaller than the
    /// game's 640 x 480 is raised to it, a side at a time, with a note; the hooks go through the same checks.
    #[test]
    fn a_frame_cap_below_the_rows_lowest_is_refused_and_a_tiny_window_is_raised() {
        let loaded = load_text("[video]
frame_cap = 2
resolution = \"100x50\"
", &[]);
        let s = &loaded.settings;
        assert_eq!((s.frame_cap, s.resolution), (0, (640, 480)));
        let says = |line: usize, part: &str| loaded.warnings.iter().any(|w| w.contains(&format!("line {line}:")) && w.contains(part));
        assert!(says(2, "frame_cap = 2") && says(2, "below 30") && says(2, "the default stays"), "{:?}", loaded.warnings);
        assert!(says(3, "100x50 is below 640x480") && says(3, "kept at 640x480"), "{:?}", loaded.warnings);
        assert_eq!(loaded.warnings.len(), 2, "{:?}", loaded.warnings);
        // each side on its own; the cap's edges and none
        let loaded = load_text("frame_cap = 29
resolution = \"2000x50\"
", &[]);
        assert_eq!((loaded.settings.frame_cap, loaded.settings.resolution), (0, (2000, 480)));
        for (text, cap) in [("0", 0), ("30", 30), ("31", 31), ("144", 144)] {
            let loaded = load_text(&format!("frame_cap = {text}"), &[]);
            assert_eq!((loaded.settings.frame_cap, loaded.warnings.len()), (cap, 0), "{text}");
        }
        assert_eq!(load_text("resolution = \"640x480\"", &[]).warnings.len(), 0, "the game's own size is no note");
        // a refused second line leaves the first line's value, as a bad line does
        let loaded = load_text("frame_cap = 60
frame_cap = 5
", &[]);
        assert!(loaded.settings.frame_cap == 60 && loaded.warnings.iter().any(|w| w.contains("earlier line's value")), "{:?}", loaded.warnings);
        // the hooks: the same checks, the same words
        let loaded = load_text("frame_cap = 60", &[("BF_FRAME_CAP", "2"), ("BF_WINDOW_SIZE", "100x50")]);
        assert_eq!((loaded.settings.frame_cap, loaded.settings.resolution), (60, (640, 480)));
        assert!(loaded.warnings.iter().any(|w| w.contains("BF_FRAME_CAP=2") && w.contains("below 30") && w.contains("ignored")), "{:?}", loaded.warnings);
        assert!(loaded.warnings.iter().any(|w| w.contains("BF_WINDOW_SIZE=100x50") && w.contains("kept at 640x480")), "{:?}", loaded.warnings);
        // the test hook's changes are read through them too: a refused one is dropped with its warning
        let mut said = vec![];
        let got = read_changes("frame_cap=2@1;frame_cap=60@2;resolution=100x50@3", &mut said);
        assert_eq!(got.iter().map(|c| c.text.as_str()).collect::<Vec<_>>(), ["60", "100x50"], "the size is taken (and raised when it is made)");
        assert!(said.len() == 2 && said[0].contains("frame_cap=2@1") && said[0].contains("below 30"), "{said:?}");
        // (the size that is raised says so too, as a file's does: the hook's note was dropped before the round 2 of #509)
        assert!(said[1].contains("resolution=100x50@3") && said[1].contains("kept at 640x480") && !said[1].contains("ignored"), "{said:?}");
    }

    /// The remembered window place (#509's round 2): a quoted pair "x,y" (negative on a monitor left of or above the main one),
    /// "auto" for none, which is the default and a comment in the file; what isn't a place is refused with the reason, and so
    /// is one more than `MAX_PLACE` from the origin (#509's re-review); a value the check changed (a number outside its range,
    /// a size below the floor) is said by the test hook as a file's is.
    #[test]
    fn the_remembered_window_place_is_a_quoted_pair_or_auto() {
        type Place = Option<(i32, i32)>;
        for (text, place) in [("\"2700,100\"", Some((2700, 100))), ("\"-1920,-40\"", Some((-1920, -40))), ("\" 5 , 6 \"", Some((5, 6))), ("2700,100", Some((2700, 100))),
                              ("auto", None), ("\"AUTO\"", None)] {
            assert_eq!(<Place as Value>::parse(text), Ok(place), "{text}");
        }
        for bad in ["\"12\"", "\"1,2,3\"", "\"a,b\"", "\"1;2\"", "\"\"", "7", "\"1,\"", "\"99999999999,0\""] {
            assert!(<Place as Value>::parse(bad).is_err(), "{bad}");
        }
        assert_eq!((Some((2700, 100)).show(), (Some((-1920, 5)) as Place).show(), (None as Place).show()), ("\"2700,100\"".to_string(), "\"-1920,5\"".to_string(), "\"auto\"".to_string()));
        // the file: read, kept in a bad value's place by the default with the reason, and written as a line of its own when it is a place
        let loaded = load_text("[video]
window_position = \"2700,100\"
", &[]);
        assert_eq!((loaded.settings.window_position, loaded.warnings.len()), (Some((2700, 100)), 0));
        let loaded = load_text("[video]
window_position = \"left\"
", &[]);
        assert!(loaded.settings.window_position.is_none() && loaded.warnings.iter().any(|w| w.contains("not \"auto\" or a place")), "{:?}", loaded.warnings);
        let placed = Settings { window_position: Some((-1920, 40)), ..Settings::default() };
        let text = render(&placed, &Settings::default(), &[]);
        assert!(text.contains("
window_position = \"-1920,40\"
"), "{text}");
        assert!(render(&Settings::default(), &Settings::default(), &[]).contains("
# window_position = \"auto\"
"));
        // the hook's changes: a place goes through, a number outside its range is said (and made inside, as a file's would be)
        let mut said = vec![];
        let got = read_changes("window_position=\"3,4\"@1;music=7@2", &mut said);
        assert_eq!(got.iter().map(|c| (KEYS[c.key].name, c.text.as_str())).collect::<Vec<_>>(), [("window_position", "\"3,4\""), ("music", "7")]);
        assert!(said.len() == 1 && said[0].contains("music=7@2") && said[0].contains("outside 0.0 to 1.0") && !said[0].contains("ignored"), "{said:?}");
        // a place more than `MAX_PLACE` from the origin is refused (a typo: no desktop is that big, and a sum with `2147483647` overflows an `i32`):
        // the edge itself is a place, the default stays for the rest, with the reason, in the file and in the hook's changes
        for (text, kept) in [("1000000,-1000000", Some((1_000_000, -1_000_000))), ("-1000000,1000000", Some((-1_000_000, 1_000_000))), ("1000001,0", None), ("0,-1000001", None),
                             ("2147483647,0", None), ("-2147483648,-2147483648", None)] {
            let loaded = load_text(&format!("window_position = \"{text}\""), &[]);
            assert_eq!(loaded.settings.window_position, kept, "{text}");
            assert_eq!(loaded.warnings.len(), usize::from(kept.is_none()), "{text}: {:?}", loaded.warnings);
            if kept.is_none() {
                assert!(loaded.warnings[0].contains(text) && loaded.warnings[0].contains("1000000 pixels") && loaded.warnings[0].contains("the default stays"), "{:?}", loaded.warnings);
            }
        }
        let mut said = vec![];
        let got = read_changes("window_position=\"2147483647,0\"@1;window_position=\"5,6\"@2", &mut said);
        assert_eq!(got.iter().map(|c| c.text.as_str()).collect::<Vec<_>>(), ["\"5,6\""]);
        assert!(said.len() == 1 && said[0].contains("2147483647,0") && said[0].contains("1000000 pixels") && said[0].contains("ignored"), "{said:?}");
    }

    /// The `place` rule: the player's file only in a player's run; any run's `BF_SETTINGS` file;
    /// `none` no file; a test run (each way there is to be one) no file.
    #[test]
    fn the_file_is_the_players_only_in_a_players_run() {
        let user = Place::User(PathBuf::from("C:/app/BruteForceReloaded").join(FILE));
        let nothing = |p: &Place| matches!(p, Place::Nothing(_));
        let at = |vars: &[(&str, &str)]| place(&env(vars, Some("C:/app/BruteForceReloaded"), None));
        assert_eq!(at(&[]).0, user);
        assert_eq!(at(&[("BF_MAP", "sdm_e34"), ("BF_MUSIC_VOLUME", "0.1"), ("BF_NO_HUD", "1"), ("BF_WINDOW_MONITOR", "1")]), (user.clone(), None), "hooks that aren't test hooks don't hide the file");
        // test runs
        let markers = ["BF_CAPTURE", "BF_BACKGROUND", "BF_DETERMINISTIC", "BF_TEST_GOTO", "BF_TEST_PAUSE", "BF_MENU_PRESS", "BF_MENU_GO", "BF_END_PRESS", "BF_RESULTS_PRESS", "BF_AUTOPILOT",
                       "BF_SCREENSHOT", "BF_STATE_LOG", "BF_MISSING_SHOT", "BF_IMPORT_SHOTS", "BF_TEST_SETTINGS", "BF_TEST_DROP", "BF_PROMPT_SHEET"];
        for var in markers {
            let (p, why) = at(&[(var, "1")]);
            assert!(nothing(&p) && why.as_deref() == Some(var), "{var}: {p:?}");
            let (p, _) = at(&[("BF_MAP", "tutorial"), (var, "x"), ("BF_MUTE", "1")]);
            assert!(nothing(&p), "{var} among others: {p:?}");
        }
        assert!(nothing(&at(&[("BF_CAPTURE", "")]).0), "BF_CAPTURE set to nothing is set");
        assert_eq!(at(&[("BF_BACKGROUND", "0")]).0, user, "BF_BACKGROUND=0 is off");
        assert_eq!(at(&[("BF_DETERMINISTIC", " 0 ")]).0, user, "BF_DETERMINISTIC=0 is off (play_determinism.rs `wanted`)");
        assert!(nothing(&at(&[("BF_DETERMINISTIC", "")]).0), "any other value is on: set to nothing too");
        assert!(nothing(&at(&[("BF_STATE_LOG", "0")]).0), "BF_STATE_LOG is on when set at all (digest.rs `enabled`)");
        assert!(nothing(&at(&[("BF_BACKGROUND", "1"), ("BF_TEST_X", "1")]).0));
        // BF_SETTINGS: a file in any run, `none` in any run
        for vars in [vec![], vec![("BF_BACKGROUND", "1")], vec![("BF_CAPTURE", "o"), ("BF_TEST_GOTO", "0,0,0,0")]] {
            let mut with_file = vars.clone();
            with_file.push(("BF_SETTINGS", " my.toml "));
            assert_eq!(at(&with_file).0, Place::Named(PathBuf::from("my.toml")));
            let mut with_none = vars.clone();
            with_none.push(("BF_SETTINGS", "None"));
            assert_eq!(at(&with_none).0, Place::Nothing("BF_SETTINGS=none".into()));
            let mut empty = vars.clone();
            empty.push(("BF_SETTINGS", "  "));
            assert_eq!(nothing(&at(&empty).0), !vars.is_empty(), "BF_SETTINGS empty is unset");
        }
        // no settings folder (APPDATA unset): no file, never one in the folder the demo started in
        assert!(nothing(&place(&env(&[], None, None)).0));
    }

    /// The system's language is the start's for the two languages in a player's run, English in a test
    /// run even with a file; the file's lines and the language hooks of later tickets come over it;
    /// the Windows ids and locale names the game has map to its five.
    #[test]
    fn the_language_default_is_the_systems_but_not_in_a_test_run() {
        let german = env(&[], None, Some(Language::German));
        let player = build(Place::Nothing("t".into()), None, None, &german);
        assert_eq!((player.settings.text_language, player.settings.voice_language), (Language::German, Language::German));
        let tested = build(Place::Nothing("t".into()), Some("BF_BACKGROUND".into()), None, &german);
        assert_eq!((tested.settings.text_language, tested.settings.voice_language), (Language::English, Language::English));
        let tested = build(Place::Named("t.toml".into()), Some("BF_BACKGROUND".into()), Some("voice_language = \"fr\"\n"), &german);
        assert_eq!((tested.settings.text_language, tested.settings.voice_language), (Language::English, Language::French));
        let player = build(Place::Named("t.toml".into()), None, Some("text_language = \"it\"\n"), &german);
        assert_eq!((player.settings.text_language, player.settings.voice_language), (Language::Italian, Language::German));
        assert_eq!(build(Place::Nothing("t".into()), None, None, &env(&[], None, None)).settings.text_language, Language::English, "a system language the game hasn't");
        // `BF_SETTINGS=none` is the test run's plain defaults in a player's run too (English, not the system's)
        let dir = scratch("language");
        let folder = dir.to_str().unwrap();
        let none = load_from(&env(&[("BF_SETTINGS", "none")], Some(folder), Some(Language::German)));
        assert_eq!((none.settings.text_language, none.settings.voice_language), (Language::English, Language::English));
        assert!(matches!(none.file.place, Place::Nothing(_)));
        // (and without it the same run takes the system's, and its file is the player's)
        let player = load_from(&env(&[], Some(folder), Some(Language::German)));
        assert_eq!((player.settings.text_language, player.settings.voice_language), (Language::German, Language::German));
        assert_eq!(player.file.place, Place::User(dir.join(FILE)));
        // (winnt.h's primary ids; a sublanguage's bits above them don't matter)
        let ids = [(0x0409, Language::English), (0x0c09, Language::English), (0x0407, Language::German), (0x040a, Language::Spanish), (0x0c0a, Language::Spanish),
                   (0x040c, Language::French), (0x0410, Language::Italian)];
        for (id, language) in ids {
            assert_eq!(Language::from_windows(id), Some(language), "{id:#x}");
        }
        assert_eq!(Language::from_windows(0x0411), None, "Japanese: the game has none");
        assert_eq!(Language::from_locale("de_DE.UTF-8"), Some(Language::German));
        assert_eq!((Language::from_locale("FR"), Language::from_locale("pt_BR"), Language::from_locale("")), (Some(Language::French), None, None));
        // the language of a word a file writes any way
        assert_eq!(<Language as Value>::parse(" \"EN\" "), Ok(Language::English));
        assert_eq!(<ThumbstickSetup as Value>::parse("legacy_left"), Ok(ThumbstickSetup::LegacyLeft));
    }

    /// The change a hook's value makes doesn't go to the file: only what the run changes does, and
    /// the file keeps its own value for a hooked key.
    #[test]
    fn a_hooks_value_is_not_saved() {
        let loaded = load_text("music = 0.5\nframe_cap = 144\n", &[("BF_MUSIC_VOLUME", "0.1"), ("BF_FRAME_CAP", "0")]);
        let (mut now, mut file) = (loaded.settings, loaded.file);
        assert_eq!((now.music, now.frame_cap), (0.1, 0));
        // a change to another key: the file has it, and the hooked keys as the file had them
        now.master = 0.3;
        file.watch(&now, 1.0);
        assert!(file.dirty);
        let text = file.text();
        assert!(text.contains("master = 0.3\n") && text.contains("music = 0.5\n") && text.contains("frame_cap = 144\n"), "{text}");
        // the run changes the hooked key itself: now that goes to the file
        now.music = 0.9;
        file.watch(&now, 2.0);
        assert!(file.text().contains("music = 0.9\n"));
        // touching without changing is no change
        file.dirty = false;
        file.watch(&now, 3.0);
        assert!(!file.dirty);
    }

    /// The five keys that moved to the profiles (#744, `MOVED`): an older build's file with them keeps its
    /// other keys, gives their values to the profiles' start (`Moved`, in the file's order, in any spelling of
    /// the name), says each, and isn't due for them: their lines are written back as they were until the
    /// profiles' start drops them (#744's review: a run that can't keep INVERTED mustn't lose the line), and
    /// then the file is due and its write leaves them out, a later build's key kept; a file without them
    /// isn't due, nor made due by the drop.
    #[test]
    fn the_keys_that_moved_to_the_profiles_stay_until_the_profiles_have_them() {
        let text = "[audio]\nmusic = 0.5\n[gameplay]\naim_invert = true\nLook-Sensitivity = 0.7\nhud = false\n[controls]\nvibration = false\nunknown_key = 3\n";
        let loaded = load_text(text, &[]);
        assert_eq!(loaded.moved, Moved(vec![("aim_invert", "true".into()), ("look_sensitivity", "0.7".into()), ("vibration", "false".into())]));
        assert_eq!((loaded.settings.music, loaded.settings.hud, loaded.settings.profile), (0.5, false, ProfileOptions::default()));
        let said: Vec<&String> = loaded.warnings.iter().filter(|w| w.contains("a player profile's option since #744")).collect();
        assert_eq!(said.len(), 3, "{:?}", loaded.warnings);
        let mut file = loaded.file;
        assert!(!file.dirty, "not due for them");
        let kept = file.text();
        assert!(kept.contains("\naim_invert = true\nLook-Sensitivity = 0.7\n"), "kept as they were: {kept}");
        assert!(kept.contains("\n[controls]\nvibration = false\nunknown_key = 3\n"), "{kept}");
        file.drop_moved();
        assert!(file.dirty, "due once dropped");
        let written = file.text();
        assert!(!written.contains("aim_invert") && !written.contains("Look-Sensitivity") && !written.contains("vibration"), "{written}");
        assert!(written.contains("\n[controls]\nunknown_key = 3\n"), "a later build's key keeps its section: {written}");
        assert!(written.contains("music = 0.5\n") && written.contains("hud = false\n"), "{written}");
        let plain = load_text("music = 0.5\n", &[]);
        assert!(!plain.file.dirty && plain.moved.0.is_empty());
        let mut plain = plain.file;
        plain.drop_moved();
        assert!(!plain.dirty, "nothing to drop");
    }

    /// The write: first change at once, later ones no more than one a second apart and the last one
    /// always, the temporary file gone, and a file that can't be made is said once and tried again.
    #[test]
    fn writes_are_once_a_second_whole_and_the_last_wins() {
        let dir = scratch("writes");
        let path = dir.join("BruteForceReloaded").join(FILE);
        let loaded = build(Place::Named(path.clone()), None, None, &env(&[], None, None));
        let (mut now, mut file) = (loaded.settings, loaded.file);
        // no file, no change: nothing written, not even the folder
        file.flush(0.0, false);
        assert!(!dir.join("BruteForceReloaded").exists());
        let read = || std::fs::read_to_string(&path).unwrap_or_default();
        // the first change: written at once (the folder is made)
        now.music = 0.5;
        file.watch(&now, 5.0);
        file.flush(5.0, false);
        assert!(read().contains("music = 0.5\n"), "{}", read());
        assert!(!file.dirty);
        // two more within the second: not yet; at 1 s after the write: the last, both in one write
        now.music = 0.6;
        file.watch(&now, 5.2);
        file.flush(5.2, false);
        now.music = 0.7;
        file.watch(&now, 5.9);
        file.flush(5.9, false);
        assert!(read().contains("music = 0.5\n"), "still the first write's: {}", read());
        file.flush(5.99, false);
        assert!(read().contains("music = 0.5\n") && file.dirty);
        file.flush(6.0, false);
        assert!(read().contains("music = 0.7\n") && !file.dirty, "{}", read());
        // leaving writes at once, inside the second
        now.music = 0.8;
        file.watch(&now, 6.1);
        file.flush(6.1, false);
        assert!(read().contains("music = 0.7\n"));
        file.flush(6.1, true);
        assert!(read().contains("music = 0.8\n"));
        // the folder holds the file and nothing else (no temporary file left)
        let names: Vec<String> = std::fs::read_dir(path.parent().unwrap()).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        assert_eq!(names, [FILE]);
        // what was written is the settings, with the header
        let again = build(Place::Named(path.clone()), None, Some(&read()), &env(&[], None, None));
        assert_eq!(again.settings.music, 0.8);
        assert!(again.warnings.is_empty());
    }

    /// A write that fails leaves the old file whole and no temporary file, and the demo goes on: the
    /// change waits and is tried again after a second.
    #[test]
    fn a_failed_write_leaves_the_old_file_whole() {
        let dir = scratch("fails");
        let path = dir.join(FILE);
        std::fs::write(&path, "[audio]\nmusic = 0.3\n").unwrap();
        // the file's name is also a folder's: the rename onto it can't succeed
        let blocked = dir.join("blocked.toml");
        std::fs::create_dir_all(blocked.join("inner")).unwrap();
        assert!(write_atomically(&blocked, "x").is_err());
        assert!(std::fs::read_dir(&dir).unwrap().all(|e| !e.unwrap().file_name().to_string_lossy().ends_with(".tmp")), "no temporary file left");
        assert!(blocked.join("inner").exists(), "what was there is untouched");
        // through the store: a failed write keeps the change for the next try
        let loaded = build(Place::Named(blocked.clone()), None, None, &env(&[], None, None));
        let (mut now, mut file) = (loaded.settings, loaded.file);
        now.music = 0.2;
        file.watch(&now, 1.0);
        file.flush(1.0, false);
        assert!(file.dirty && file.failed.is_some());
        file.flush(1.5, false);
        assert!(file.dirty, "no second try inside the second");
        // the old, healthy file is read as it was
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "[audio]\nmusic = 0.3\n");
    }

    /// `BF_TEST_SETTINGS`' entries: by time, a bad one a warning and left out, one that is made inside its range a warning too (`master=2`).
    #[test]
    fn the_test_hook_parses() {
        let mut warnings = vec![];
        let got = read_changes("music=0.3@2; first_person=on@1.5;nonsense;master=2@3;frobnicate=1@1;speech=quiet@2; vsync = false", &mut warnings);
        let got: Vec<(f64, &str, &str)> = got.iter().map(|c| (c.at, KEYS[c.key].name, c.text.as_str())).collect();
        assert_eq!(got, [(0.0, "vsync", "false"), (1.5, "first_person", "on"), (2.0, "music", "0.3"), (3.0, "master", "2")]);
        assert_eq!(warnings.len(), 4, "{warnings:?}");
        assert!(warnings[0].contains("`nonsense`") && warnings[2].contains("`frobnicate=1@1`") && warnings[3].contains("`speech=quiet@2`") && warnings[3].contains("not a number"));
        // (the change that is made inside its range is kept, with its note: the key's own check says what it does when the hook's time comes)
        assert!(warnings[1].contains("`master=2@3`") && warnings[1].contains("outside 0.0 to 1.0") && !warnings[1].contains("ignored"), "{warnings:?}");
    }

    /// A change made by one system while the demo runs is seen by the systems that read the
    /// settings in the same frame, without a restart (`is_changed`), and goes to the file; a system
    /// that reads the settings and changes nothing wakes nobody.
    #[test]
    fn a_change_is_seen_and_saved_while_the_demo_runs() {
        #[derive(Resource, Default)]
        struct Seen(Vec<(u32, f32)>);
        #[derive(Resource, Default)]
        struct Frame(u32);
        let dir = scratch("app");
        let path = dir.join(FILE);
        let hook = "music=0.25@2;music=0.5@2.5;first_person=true@3.5";
        let e = env(&[("BF_TEST_SETTINGS", hook), ("BF_SETTINGS_LOG", "1")], None, None);
        let loaded = build(Place::Named(path.clone()), None, None, &e);
        assert!(loaded.warnings.is_empty());
        let mut app = App::new();
        app.insert_resource(Time::<Real>::default()).init_resource::<Seen>().init_resource::<Frame>();
        install(&mut app, loaded);
        // (the run's clock is the frame times the test gives, not the demo's statics)
        app.world_mut().resource_mut::<RunClock>().step = |time| time.delta_secs();
        // a reader that notes each change (and a toucher that reads through `ResMut` without changing anything)
        app.add_systems(Update, |s: Res<Settings>, f: Res<Frame>, mut seen: ResMut<Seen>| {
            if s.is_changed() {
                seen.0.push((f.0, s.music));
            }
        });
        app.add_systems(Update, |s: ResMut<Settings>| {
            let _ = s.music;
        });
        let mut writes = vec![];
        let on_disk = |path: &Path| std::fs::read_to_string(path).unwrap_or_default();
        // 8 frames, half a second each: the clock after the frame's number
        for frame in 0..8u32 {
            app.world_mut().resource_mut::<Time<Real>>().advance_by(Duration::from_millis(500));
            app.world_mut().resource_mut::<Frame>().0 = frame;
            app.update();
            writes.push(on_disk(&path));
        }
        let seen = &app.world().resource::<Seen>().0;
        // the reader: the first frame (the resource is new), then each frame a value was set in (the
        // clock is 0.5 s at frame 0, so 2.0 s at frame 3, 2.5 s at 4 and 3.5 s at 6); the toucher that
        // only read the values through `ResMut` woke it in no other
        assert_eq!(seen, &[(0, 1.0), (3, 0.25), (4, 0.5), (6, 0.5)][..]);
        assert!(app.world().resource::<Settings>().first_person, "set at 3.5 s, frame 6");
        // the file: the first change (2.0 s) written at once; the second (2.5 s) waits for 3.0 s; the third (3.5 s) for 4.0 s
        let music = |text: &str| text.lines().find(|l| l.starts_with("music")).map(str::to_string);
        assert_eq!(writes[2], "", "nothing before the first change");
        assert_eq!(music(&writes[3]).as_deref(), Some("music = 0.25"), "written at once, in the frame of the change");
        assert_eq!(music(&writes[4]).as_deref(), Some("music = 0.25"), "the second change, half a second later, waits");
        assert_eq!(music(&writes[5]).as_deref(), Some("music = 0.5"), "and is written when the second is up (3.0 s)");
        assert!(!writes[5].contains("first_person = true"));
        assert!(!writes[6].contains("first_person = true"), "the third (3.5 s) waits for 4.0 s: {}", writes[6]);
        assert!(writes[7].contains("first_person = true") && writes[7].contains("music = 0.5"), "{}", writes[7]);
    }

    /// The demo's end writes what is waiting, inside the second.
    #[test]
    fn the_demos_end_writes_what_waits() {
        let dir = scratch("exit");
        let path = dir.join(FILE);
        let e = env(&[("BF_TEST_SETTINGS", "master=0.5@1;master=0.4@1.2")], None, None);
        let loaded = build(Place::Named(path.clone()), None, None, &e);
        let mut app = App::new();
        app.insert_resource(Time::<Real>::default());
        install(&mut app, loaded);
        app.world_mut().resource_mut::<RunClock>().step = |time| time.delta_secs();
        for ms in [1000, 200] {
            app.world_mut().resource_mut::<Time<Real>>().advance_by(Duration::from_millis(ms));
            app.update();
        }
        assert!(std::fs::read_to_string(&path).unwrap().contains("master = 0.5\n"), "the first change written at once");
        app.world_mut().send_event(AppExit::Success);
        app.update();
        assert!(std::fs::read_to_string(&path).unwrap().contains("master = 0.4\n"), "the second, waiting, written as the demo ends");
    }

    /// A run with no file and no log adds no system: its schedule is the one it had before settings.
    #[test]
    fn a_run_with_no_file_adds_no_system() {
        let mut app = App::new();
        install(&mut app, build(Place::Nothing("t".into()), Some("BF_BACKGROUND".into()), None, &env(&[], None, None)));
        assert!(app.world().get_resource::<Settings>().is_some());
        assert!(app.world().get_resource::<SettingsFile>().is_none() && app.world().get_resource::<TestChanges>().is_none() && app.world().get_resource::<RunClock>().is_none());
        // the log alone, or a file alone, does add the watcher
        let mut app = App::new();
        install(&mut app, build(Place::Nothing("t".into()), None, None, &env(&[("BF_SETTINGS_LOG", "1")], None, None)));
        assert!(app.world().get_resource::<SettingsFile>().is_some());
        let dir = scratch("nosystem");
        let mut app = App::new();
        install(&mut app, build(Place::Named(dir.join("a.toml")), None, None, &env(&[], None, None)));
        assert!(app.world().get_resource::<SettingsFile>().is_some());
        assert!(!dir.join("a.toml").exists(), "installing writes nothing");
    }

    /// What the start finds where the file should be, through `load_from`: nothing (the defaults, and
    /// "not there yet"), a UTF-16 file (read, said, and left as it is until a value changes, then UTF-8),
    /// a file with a bad byte, a big file, and something that can't be read (a folder in its place: said
    /// as what it is in the table's first line and the first warning, not as "not there yet").
    #[test]
    fn the_start_reads_what_the_disk_has() {
        let dir = scratch("disk");
        let path = dir.join(FILE);
        // nothing there
        let loaded = load_file(&path, &[], None);
        assert!(loaded.table[0].contains("not there yet") && loaded.warnings.is_empty(), "{:?} {:?}", loaded.table[0], loaded.warnings);
        assert!(!path.exists(), "reading makes nothing");
        // UTF-16, as Notepad saves "Unicode": read, said once, and the file is not touched until a value changes
        let text = "[audio]\r\nmusic = 0.5\r\n[language]\r\ntext_language = \"fr\"\r\n";
        let bytes: Vec<u8> = [0xFF, 0xFE].into_iter().chain(text.encode_utf16().flat_map(u16::to_le_bytes)).collect();
        std::fs::write(&path, &bytes).unwrap();
        let loaded = load_file(&path, &[], None);
        assert_eq!((loaded.settings.music, loaded.settings.text_language), (0.5, Language::French));
        assert!(loaded.warnings.len() == 1 && loaded.warnings[0].contains("UTF-16"), "{:?}", loaded.warnings);
        assert!(loaded.table[0].contains("found"), "{}", loaded.table[0]);
        let (mut now, mut file) = (loaded.settings, loaded.file);
        file.watch(&now, 1.0);
        file.flush(1.0, true);
        assert_eq!(std::fs::read(&path).unwrap(), bytes, "no change, no write");
        now.master = 0.5;
        file.watch(&now, 2.0);
        file.flush(2.0, false);
        let written = std::fs::read(&path).unwrap();
        assert!(!written.starts_with(&[0xFF, 0xFE]), "the next save is UTF-8");
        let written = String::from_utf8(written).unwrap();
        assert!(written.contains("\nmaster = 0.5\n") && written.contains("\nmusic = 0.5\n") && written.contains("\ntext_language = \"fr\"\n"), "{written}");
        // a file with a bad byte: the line it is on is a warning, the others count
        std::fs::write(&path, b"music = 0.25\nspeech = 0.\xFF5\nmaster = 0.5\n").unwrap();
        let loaded = load_file(&path, &[], None);
        assert_eq!((loaded.settings.music, loaded.settings.speech, loaded.settings.master), (0.25, 1.0, 0.5));
        assert!(loaded.warnings.len() == 1 && loaded.warnings[0].contains("line 2") && loaded.warnings[0].contains("not a number"), "{:?}", loaded.warnings);
        // a big one: its first part is read, and it is said
        let big = format!("music = 0.5\n{}", "# padding padding padding\n".repeat(MAX_FILE / 25));
        std::fs::write(&path, big).unwrap();
        let loaded = load_file(&path, &[], None);
        assert_eq!(loaded.settings.music, 0.5);
        assert!(loaded.warnings.len() == 1 && loaded.warnings[0].contains("1 MiB"), "{:?}", loaded.warnings);
        // a folder where the file should be: not "not there yet", and the first warning says what happened
        std::fs::remove_file(&path).unwrap();
        std::fs::create_dir(&path).unwrap();
        let loaded = load_file(&path, &[], None);
        assert_eq!(loaded.settings, Settings::default());
        assert!(loaded.table[0].starts_with("settings: no file (the file BF_SETTINGS names, ") && loaded.table[0].contains("is there but couldn't be read: "), "{}", loaded.table[0]);
        assert!(loaded.table[0].contains("it is left as it is") && !loaded.table[0].contains("not there yet"), "{}", loaded.table[0]);
        assert!(loaded.warnings.len() == 1 && loaded.warnings[0].contains("couldn't read") && loaded.warnings[0].contains("nothing is written this run"), "{:?}", loaded.warnings);
        assert_eq!(loaded.table.len(), 1 + KEYS.len());
    }

    /// A file that is there but can't be read is never written by the run that couldn't read it: that
    /// run knows only the defaults, so its first change would replace what the player had with only the
    /// changed key (#506's review). A folder in the file's place stands for it on every system; on
    /// Windows another program holding the file open with no sharing (os error 32) is tried as it
    /// happens, held while the demo starts and gone by the first change.
    #[test]
    fn a_file_that_couldnt_be_read_is_never_written() {
        let dir = scratch("unreadable");
        // the player's file, as the player's run would call it
        let loaded = load_from(&env(&[], dir.to_str(), None));
        assert!(loaded.warnings.is_empty() && loaded.file.place == Place::User(dir.join(FILE)), "no file yet: writable");
        // a folder in its place
        std::fs::create_dir(dir.join(FILE)).unwrap();
        let loaded = load_from(&env(&[], dir.to_str(), None));
        assert!(loaded.file.place.path().is_none(), "{:?}", loaded.file.place);
        assert!(loaded.table[0].starts_with("settings: no file (the player's file ") && loaded.table[0].contains("is there but couldn't be read: "), "{}", loaded.table[0]);
        assert!(loaded.warnings.len() == 1 && loaded.warnings[0].contains("nothing is written this run"), "{:?}", loaded.warnings);
        let (mut now, mut file) = (loaded.settings, loaded.file);
        now.music = 0.5;
        file.watch(&now, 1.0);
        file.flush(1.0, true);
        assert!(file.failed.is_none() && file.wrote.is_none(), "no write was tried");
        assert!(dir.join(FILE).is_dir(), "what was there is as it was");
        assert_eq!(std::fs::read_dir(&*dir).unwrap().count(), 1, "and nothing else was made beside it");
        // through an app, as a test run with `BF_SETTINGS` names the file: no settings file's system at all,
        // the change is made and not kept
        let loaded = load_file(&dir.join(FILE), &[("BF_TEST_SETTINGS", "music=0.25@0")], None);
        assert!(loaded.file.place.path().is_none(), "{:?}", loaded.file.place);
        let mut app = App::new();
        app.insert_resource(Time::<Real>::default());
        install(&mut app, loaded);
        app.world_mut().resource_mut::<RunClock>().step = |time| time.delta_secs();
        app.update();
        assert!(app.world().get_resource::<SettingsFile>().is_none());
        assert_eq!(app.world().resource::<Settings>().music, 0.25);
        assert!(dir.join(FILE).is_dir());
        // the same with a log (which adds the file's side): `flush` has no file to write
        let loaded = load_from(&env(&[("BF_SETTINGS_LOG", "1")], dir.to_str(), None));
        let (mut now, mut file) = (loaded.settings, loaded.file);
        now.music = 0.5;
        file.watch(&now, 1.0);
        file.flush(1.0, true);
        assert!(!file.dirty && file.failed.is_none() && dir.join(FILE).is_dir());
    }

    /// The same data loss as above, as it happens: another program has the player's file open with no
    /// sharing while the demo starts (os error 32), and has let go by the time a value changes. The file
    /// is as the player had it after the run (Windows).
    #[cfg(windows)]
    #[test]
    fn a_file_held_open_while_the_demo_starts_is_not_overwritten() {
        use std::os::windows::fs::OpenOptionsExt;
        let dir = scratch("held");
        let path = dir.join(FILE);
        let held = "[audio]\nmusic = 0.3\n[gameplay]\nfrobnicate = 7\n";
        std::fs::write(&path, held).unwrap();
        let lock = std::fs::OpenOptions::new().read(true).write(true).share_mode(0).open(&path).unwrap();
        let loaded = load_file(&path, &[], None);
        drop(lock);
        assert!(loaded.warnings.len() == 1 && loaded.warnings[0].contains("os error 32"), "{:?}", loaded.warnings);
        assert!(loaded.table[0].contains("is there but couldn't be read: ") && loaded.table[0].contains("os error 32"), "{}", loaded.table[0]);
        assert_eq!(loaded.settings, Settings::default(), "the defaults, not what the file holds");
        let (mut now, mut file) = (loaded.settings, loaded.file);
        now.master = 0.5;
        file.watch(&now, 1.0);
        file.flush(1.0, true);
        file.flush(2.0, true);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), held, "the player's file is as it was");
        assert_eq!(std::fs::read_dir(&*dir).unwrap().count(), 1, "and no temporary file beside it");
        // the next start, with the file free, reads it as it was
        let again = load_file(&path, &[], None);
        assert!(again.warnings.iter().all(|w| !w.contains("couldn't read")), "{:?}", again.warnings);
        assert_eq!(again.settings.music, 0.3);
    }

    /// A test's scratch folder goes when the test ends in a panic too (a failed test left
    /// `bf_settings_test_30680_app` in the temporary folder before: #506's review).
    #[test]
    fn a_scratch_folder_goes_when_its_test_panics() {
        let made = std::sync::Mutex::new(None);
        let result = std::panic::catch_unwind(|| {
            let dir = scratch("panics");
            std::fs::write(dir.join("kept.txt"), "x").unwrap();
            *made.lock().unwrap() = Some(dir.to_path_buf());
            panic!("a failing test");
        });
        assert!(result.is_err());
        let dir = made.lock().unwrap().clone().expect("the closure ran");
        assert!(!dir.exists(), "{} is still there", dir.display());
    }

    /// The start removes the temporary files a crashed write left beside the file (`<name>.<number>.tmp`
    /// of a process that isn't this one, an hour old), and nothing else: not this process's own, not a
    /// young one (another demo's write in progress), not another name's or another shape's.
    #[test]
    fn stale_temporary_files_go_at_the_start() {
        let dir = scratch("stale");
        let path = dir.join(FILE);
        std::fs::write(&path, "[audio]\nmusic = 0.5\n").unwrap();
        let me = std::process::id();
        let make = |name: String, age: u64| {
            let file = std::fs::File::create(dir.join(&name)).unwrap();
            file.set_modified(std::time::SystemTime::now() - Duration::from_secs(age)).unwrap();
            name
        };
        let gone = make(format!("{FILE}.{}.tmp", me + 1), 3600);
        let stays = [
            make(format!("{FILE}.{}.tmp", me + 2), 5),
            make(format!("{FILE}.{me}.tmp"), 3600),
            make(format!("{FILE}.old.tmp"), 3600),
            make(format!("{FILE}.tmp"), 3600),
            make(format!("{FILE}..tmp"), 3600),
            make(format!("other.toml.{}.tmp", me + 1), 3600),
            make(format!("{FILE}.{}.tmpx", me + 1), 3600),
        ];
        let loaded = load_file(&path, &[], None);
        assert_eq!(loaded.settings.music, 0.5);
        assert!(!dir.join(&gone).exists(), "the dead write's file goes");
        for name in stays {
            assert!(dir.join(&name).exists(), "{name} stays");
        }
        assert!(path.exists());
        // a run with no file looks at no folder: nothing goes
        let again = make(format!("{FILE}.{}.tmp", me + 3), 3600);
        load_from(&env(&[("BF_SETTINGS", "none")], dir.to_str(), None));
        assert!(dir.join(&again).exists());
    }
}
