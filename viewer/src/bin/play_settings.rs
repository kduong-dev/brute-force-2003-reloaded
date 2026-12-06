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
//! the demo says so once, naming the line, on its console. It never stops the demo.** A key is found by
//! its name wherever it stands (`-` and `_` alike), so moving a key to another section in a later
//! build loses nothing. A key this build doesn't have is warned about and dropped at the next save.
//!
//! **No file** gives the defaults and writes nothing until a value changes.
//!
//! **Test runs never touch the player's file** (#240: a capture must repeat, and an agent's run
//! mustn't read, or change, what the product owner plays with). A run is a test run when it sets
//! `BF_CAPTURE` or `BF_BACKGROUND` (anything but `0`), `BF_AUTOPILOT` or `BF_SCREENSHOT`, or any
//! `BF_TEST_*`, `BF_MENU_*` or `BF_END_*` variable (the hooks that press buttons and steer the player:
//! `test_run`). A test run has no file, and the defaults are the same on every machine (the system's
//! language isn't asked), unless **`BF_SETTINGS=<file>`** names one (read, and written when a value
//! changes); **`BF_SETTINGS=none`** gives the defaults and writes nothing in any run. A BF_SETTINGS
//! file is how a test sets any key.
//!
//! **Saving** (`SettingsFile`): a change is noticed in the frame it is made (`Res<Settings>` changes
//! and the values differ from the last frame's), the file is written at once if the last write was
//! 1 s or more ago, else when that second is up (so at most once a second, and the last change is
//! never lost), and when the demo ends. The text goes to a temporary file in the same folder, is
//! flushed to disk and renamed over the old one, so a crash in the middle leaves the old file whole.
//! **A hook's value is never saved** unless the key is changed in the run: the file keeps what the
//! file said (`SettingsFile::saved`), so running once with `BF_MUSIC_VOLUME=0.1` doesn't change the
//! next run.
//!
//! **Adding a setting** (the epic's later tickets): one entry in the `settings!` list below, in its
//! section, with its doc comment: the field, its type, its default, its range if it is a number and
//! its hook if the demo has one. The file, the defaults, the log, the hooks and the saving come
//! from that line. A new kind of value is a `Value` (how the file shows it and reads it back).
//!
//! **Test hooks** (environment variables; viewer/docs/settings.md):
//!  * `BF_SETTINGS=<file>|none`: the file to read and write instead, or none.
//!  * `BF_SETTINGS_LOG=1`: prints each key's value and where it came from (`default`, `file line n`,
//!    `hook BF_...`) as the demo starts, then each change and each write with the run's time.
//!  * `BF_TEST_SETTINGS=<key>=<value>@<s>[;...]`: those values set that many seconds into the run (the
//!    run's clock since the LOADING cover went: `RunClock`, the one `BF_TEST_PAUSE` uses), through
//!    `ResMut<Settings>` as a screen would: the way to try a key's change, the notification and the
//!    saving before a screen exists. A test hook, so a run with it is a test run.
//!  * the keys' own hooks: `BF_MUSIC_VOLUME`, `BF_WINDOW_MONITOR`, `BF_AIM_INVERT` (`Key::hook`).

use std::io::Write;
use std::path::{Path, PathBuf};

use bevy::prelude::*;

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
/// The variables, besides every `BF_TEST_*`, `BF_MENU_*` and `BF_END_*`, that make a run a test run
/// (`test_run`): a screenshot, and the autopilot that steers the player. `BF_CAPTURE` and
/// `BF_BACKGROUND` are read by name there.
const TEST_HOOKS: [&str; 2] = ["BF_AUTOPILOT", "BF_SCREENSHOT"];
/// The prefixes of the hooks that press buttons, steer the player or drive a menu, which make a run a
/// test run (`test_run`): the test hooks (`BF_TEST_GOTO`, `BF_TEST_PAUSE`, ...), the front end's
/// (`BF_MENU_PRESS`, `BF_MENU_GO`, ...) and the end screen's (`BF_END_PRESS`).
const TEST_PREFIXES: [&str; 3] = ["BF_TEST_", "BF_MENU_", "BF_END_"];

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

/// Makes `Settings` and `KEYS` from the list of settings: each entry is
/// `name: Type = default` (the default's source in its doc comment), then optionally
/// `, range LO..=HI` (a number, kept inside it) and `, hook "BF_NAME"`, and ends in `;`.
macro_rules! settings {
    ($($section:literal { $($(#[$doc:meta])* $field:ident: $ty:ty = $default:expr $(, range $lo:literal ..= $hi:literal)? $(, hook $hook:literal)?;)* })*) => {
        /// Every value the player can change, in one resource: the demo's systems read it
        /// (`Res<Settings>`, `is_changed` for a change made while it runs) and the settings screens
        /// write it. Each field's doc says where its default comes from (the game's data, cited, or
        /// the demo's own) and which ticket reads it.
        #[derive(Resource, Clone, PartialEq, Debug)]
        pub struct Settings {
            $($($(#[$doc])* pub $field: $ty,)*)*
        }

        impl Default for Settings {
            /// The defaults: the same on every machine (`Language`'s are English here; a player's run
            /// starts from the system's, `build`).
            fn default() -> Self {
                Self { $($($field: $default,)*)* }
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
                    let note: Option<String> = key_bound!(value $($lo $hi)?);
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
        /// straight, FUN_0007b710). Default 1 (#506's decision 3). Read by Settings 3 (#508).
        master: f32 = 1.0, range 0.0..=1.0;
        /// The game's Sound FX Volume, `soundfx-volume` of the console's global data
        /// (default-global-bfdata.xmb h_f1bc02da, FUN_001a48e0): 1. In the game it sets the sfx,
        /// speech and ambient classes together; here speech has its own (below, decision 3). Read by
        /// Settings 3 (#508).
        sound_effects: f32 = 1.0, range 0.0..=1.0;
        /// The game's Music Volume, `music-volume` of the global data (0x05376a1b): 1, the music
        /// class's volume; the demo plays a music track at the sound's own volume times this. Read
        /// now: the level's music (play.rs `spawn_music`, the sound-triggers' music voices) and the
        /// menu's, when they start; live changes are Settings 3's. Hook `BF_MUSIC_VOLUME`.
        music: f32 = 1.0, range 0.0..=1.0, hook "BF_MUSIC_VOLUME";
        /// Speech's own volume, the demo's (taken out of the game's Sound FX, #506's decision 3):
        /// 1. Read by Settings 3 (#508).
        speech: f32 = 1.0, range 0.0..=1.0;
    }
    "video" {
        /// How the window is shown: the demo's own; today's is a window. Read by Settings 4 (#509).
        window_mode: WindowMode = WindowMode::Windowed;
        /// The window's size in pixels: the demo's own; bevy's default window, which the demo opens
        /// at today. Read by Settings 4 (#509).
        resolution: (u32, u32) = (1280, 720);
        /// The monitor the window opens on (0 is the first the system lists), `"auto"` for where the
        /// system puts it: the demo's own; today's default. Read now by the window's creation
        /// (play_background.rs `window`, before the app runs). Hook `BF_WINDOW_MONITOR`.
        monitor: Option<u32> = None, hook "BF_WINDOW_MONITOR";
        /// Whether a frame waits for the screen's refresh: the demo's own; bevy's default
        /// (`PresentMode::AutoVsync`). Read by Settings 4 (#509).
        vsync: bool = true;
        /// The most frames a second, 0 for no limit: the demo's own; today's is none. Read by
        /// Settings 4 (#509).
        frame_cap: u32 = 0;
        /// How bright the 3D view is, 1 for as drawn: the demo's own (the game's gamma ramp is the
        /// identity, FUN_00067d90 with 1.0). Settings 4 (#509) reads it and settles the range.
        brightness: f32 = 1.0, range 0.0..=2.0;
    }
    "gameplay" {
        /// AIMING: INVERTED turns the vertical look the other way: the game's `aim-invert-enabled`
        /// of the profile (profile-default.xmb h_e33245af, FUN_001a3030): false (true in
        /// profile-inverted.xmb). Read now: the mouse's look (play.rs `read_input`) and the turret
        /// gun's; written by the pause menu's AIMING. Hook `BF_AIM_INVERT`.
        aim_invert: bool = false, hook "BF_AIM_INVERT";
        /// Look Sensitivity, the game's slider, 0 to 1: the profile's `aim-sensitivity`
        /// (h_097a1c2e): 0.5. The pad's look factor is this plus 0.5 (FUN_001e7a40). Read by
        /// Settings 5 (#510) and the pad's play (#154).
        look_sensitivity: f32 = 0.5, range 0.0..=1.0;
        /// The mouse's own sensitivity, the demo's (#506's decision 4): a factor on the mouse look's
        /// 0.004 radians a pixel (play.rs `read_input`), 1 for today's. Read by Settings 5 (#510).
        mouse_sensitivity: f32 = 1.0, range 0.05..=10.0;
        /// Whether a level starts in the first-person view: the demo's own (#268: P toggles the view,
        /// which starts off). Read by Settings 5 (#510).
        first_person: bool = false;
        /// Whether the HUD is drawn: the demo's own; it is, unless `BF_NO_HUD`. Read by Settings 5
        /// (#510).
        hud: bool = true;
        /// Whether the help line shows at the start: the demo's own (H toggles it, hidden at the
        /// start: `Player::show_help`). Read by Settings 5 (#510).
        help_line: bool = false;
        /// Whether the in-game subtitles show: the demo's own, off (#382's acceptance; the movies'
        /// subtitles are always on, the game's). Read by Settings 5 (#510).
        subtitles: bool = false;
    }
    "controls" {
        /// Trigger Setup, PROFILE OPTIONS' (h_e760c6e6): DEFAULT, the profile's `trigger-invert-enabled`
        /// false (h_0f3499e2). Read by Settings 6 (#511) and the pad's play (#154).
        trigger_setup: TriggerSetup = TriggerSetup::Default;
        /// Thumbstick Setup, PROFILE OPTIONS' (h_e8e32532): DEFAULT, the profile's
        /// `stick-invert-enabled` (h_160d7ccc) and `legacy-stick-enabled` (h_e4cd4901) both false.
        /// Read by Settings 6 (#511) and the pad's play (#154).
        thumbstick_setup: ThumbstickSetup = ThumbstickSetup::Default;
        /// Controller Vibration, PROFILE OPTIONS' (h_17cb3b5a): ON, the profile's `vibration-enabled`
        /// true (h_f189231f). Shown by Settings 6 (#511); rumble itself is #149's.
        vibration: bool = true;
    }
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

    /// A variable's value, by its capitals name.
    fn get(&self, name: &str) -> Option<&str> {
        self.vars.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
    }

    /// Whether a switch variable is on: set, to anything but `0`.
    fn on(&self, name: &str) -> bool {
        self.get(name).is_some_and(|v| v.trim() != "0")
    }
}

/// The folder a program's settings go in, the player's own: `%APPDATA%` on Windows (`Roaming`),
/// elsewhere `$XDG_CONFIG_HOME` or `~/.config`, with the demo's folder under it. None if the
/// system doesn't say, or says something that isn't an absolute path (the file must never end up
/// in whatever folder the demo happened to start in).
fn user_folder() -> Option<PathBuf> {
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

    /// What `BF_SETTINGS_LOG` says of it.
    fn describe(&self, found: bool) -> String {
        let state = if found { "found" } else { "not there yet: the defaults, and it is made when a value changes" };
        match self {
            Place::User(p) => format!("the player's file {} ({state})", p.display()),
            Place::Named(p) => format!("the file BF_SETTINGS names, {} ({state})", p.display()),
            Place::Nothing(why) => format!("no file ({why}): the defaults, and nothing is written"),
        }
    }
}

/// Why this run is a test run, if it is one (the module notes list them): a capture, a background
/// run, a screenshot, the autopilot, or any hook that presses buttons, steers the player or drives a
/// menu. The variable's name, as the log says it.
pub fn test_run(env: &Env) -> Option<String> {
    if env.get("BF_CAPTURE").is_some() {
        return Some("BF_CAPTURE".into());
    }
    // (as play_background.rs `on`: anything but 0)
    if env.on("BF_BACKGROUND") {
        return Some("BF_BACKGROUND".into());
    }
    env.vars.iter().map(|(k, _)| k.as_str()).find(|k| TEST_HOOKS.contains(k) || TEST_PREFIXES.iter().any(|p| k.starts_with(p))).map(str::to_string)
}

/// Where this run's settings are, and whether it is a test run: `BF_SETTINGS=none` no file,
/// `BF_SETTINGS=<file>` that file (in any run), else the player's file, but not in a test run.
pub fn place(env: &Env) -> (Place, Option<String>) {
    let test = test_run(env);
    let named = env.get(FILE_HOOK).map(str::trim).filter(|v| !v.is_empty());
    let place = match (named, &test, &env.folder) {
        (Some(v), ..) if v.eq_ignore_ascii_case("none") => Place::Nothing("BF_SETTINGS=none".into()),
        (Some(path), ..) => Place::Named(PathBuf::from(path)),
        (None, Some(why), _) => Place::Nothing(format!("a test run: {why} is set, so the player's file is left alone")),
        (None, None, Some(dir)) => Place::User(dir.join(FILE)),
        (None, None, None) => Place::Nothing("the system names no settings folder".into()),
    };
    (place, test)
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

/// Reads the file's text into `settings`: each `key = value` line sets its key, and `sources` says
/// which line. A line that doesn't parse, a key this build doesn't have or a value outside its range
/// is a warning naming the line, in `warnings`, and the key keeps what it had. `label` names the file
/// in them. (Section lines are only for the reader: a key is found by its name.)
fn read_text(text: &str, label: &str, settings: &mut Settings, sources: &mut [Source], warnings: &mut Vec<String>) {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    for (at, raw) in text.lines().enumerate() {
        let n = at + 1;
        let line = strip_comment(raw).trim();
        if line.is_empty() {
            continue;
        }
        let mut warn = |why: &str| warnings.push(format!("settings: {label}, line {n}: `{}`: {why}", raw.trim()));
        if let Some(rest) = line.strip_prefix('[') {
            if !rest.ends_with(']') {
                warn("a section line needs its closing ]; ignored");
            }
            continue;
        }
        let Some((name, value)) = line.split_once('=') else {
            warn("not `key = value`; ignored");
            continue;
        };
        let Some(i) = find(name) else {
            warn(&format!("no setting named `{}`; ignored", name.trim()));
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
        if let Err(why) = (KEYS[key].set)(&mut Settings::default(), value.trim()) {
            warnings.push(format!("settings: {CHANGE_HOOK} `{part}`: {why}; ignored"));
            continue;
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
const HEADER: &str = "# Brute Force Reloaded settings. The demo writes this file when a setting changes, and reads it
# when it starts; edit it while the demo is closed. One `key = value` a line, `#` starts a comment.
# A line the demo can't read is ignored (the setting keeps its default) and the demo says so on its
# console; the next save replaces it. Delete the file to go back to the defaults.
";

/// The file's text for these values: the header, then each section's keys in `KEYS` order.
pub fn render(settings: &Settings) -> String {
    let mut out = String::from(HEADER);
    let mut section = "";
    for key in KEYS {
        if key.section != section {
            out.push_str(&format!("\n[{}]\n", key.section));
            section = key.section;
        }
        out.push_str(&format!("{} = {}\n", key.name, (key.get)(settings)));
    }
    out
}

/// Writes the text so that a crash in the middle leaves the old file whole: to a temporary file in
/// the same folder (the folder is made if it isn't there; the process's number in the name keeps two
/// demos' from meeting), flushed to the disk, then renamed over the file (which replaces it in one
/// step). The temporary file doesn't stay if anything fails.
fn write_atomically(path: &Path, text: &str) -> std::io::Result<()> {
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
    /// what the file holds: the values the file and the defaults gave, and each change made since.
    /// **Not what the demo runs with** where a hook overrode a key: that key keeps the file's value
    /// here until the run changes it, so a hook's value never reaches the file
    saved: Settings,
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

    /// Writes the file if a change is waiting and the last write was `WRITE_EVERY` or more ago (or
    /// the demo is `leaving`). A failed write is tried again a second later, and said once.
    fn flush(&mut self, at: f64, leaving: bool) {
        let Some(path) = self.place.path().map(Path::to_path_buf) else {
            self.dirty = false;
            return;
        };
        if !self.dirty || (!leaving && self.wrote.is_some_and(|t| at - t < WRITE_EVERY)) {
            return;
        }
        self.wrote = Some(at);
        match write_atomically(&path, &render(&self.saved)) {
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
    let mut saved = Settings::default();
    if let (None, Some(language)) = (&test, env.language) {
        (saved.text_language, saved.voice_language) = (language, language);
    }
    let mut sources = vec![Source::Default; KEYS.len()];
    if let (Some(text), Some(path)) = (text, place.path()) {
        read_text(text, &path.display().to_string(), &mut saved, &mut sources, &mut warnings);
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
    let file = SettingsFile { place, saved, seen, dirty: false, wrote: None, failed: None, log: env.on(LOG_HOOK) };
    Loaded { settings, file, changes, warnings, table }
}

/// Reads the settings for this run, before the window is made (`main`): finds the file (`place`),
/// reads it, prints its warnings to the console and, with `BF_SETTINGS_LOG`, the table of values.
pub fn load() -> Loaded {
    let env = Env::current();
    let (place, test) = place(&env);
    let mut trouble = None;
    let text = place.path().and_then(|path| match std::fs::read(path) {
        Ok(bytes) => Some(String::from_utf8_lossy(&bytes).into_owned()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => {
            trouble = Some(format!("settings: couldn't read {}: {e}; the defaults are used", path.display()));
            None
        }
    });
    let mut loaded = build(place, test, text.as_deref(), &env);
    loaded.warnings.splice(0..0, trouble);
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
/// real time (a frame's, at most 0.1 s), the capture's step while capturing, and nothing while the
/// LOADING cover is up or a capture warms up, whose number of frames varies from run to run (#240).
/// So a change a hook makes lands in the same captured frame every run, and the logs' times line up
/// with the pause menu's.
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

/// Puts the settings in the app: the `Settings` resource, and (when there is a file to write, or a
/// log to keep) the file's side with the system that watches for changes and writes them, and (when
/// `BF_TEST_SETTINGS` has changes) the one that makes them. A run with none of these, which is every
/// test run unless it names a file or asks for the log, adds no system at all, so its schedule is the
/// one it had without settings.
pub fn install(app: &mut App, loaded: Loaded) {
    let Loaded { settings, file, changes, .. } = loaded;
    app.insert_resource(settings);
    let writes = file.place.path().is_some() || file.log;
    if writes || !changes.is_empty() {
        app.insert_resource(RunClock { now: 0.0, step: super::pause_menu::real_dt }).add_systems(First, tick.after(bevy::time::TimeSystem));
    }
    if writes {
        app.insert_resource(file).add_systems(Last, save);
    }
    if !changes.is_empty() {
        app.insert_resource(TestChanges(changes)).add_systems(PreUpdate, test_changes);
    }
}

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
    /// it, so two test runs don't meet).
    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("bf_settings_test_{}_{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// The settings a file's text and the environment give.
    fn load_text(text: &str, vars: &[(&str, &str)]) -> Loaded {
        let e = env(vars, None, None);
        build(Place::Named("t.toml".into()), None, Some(text), &e)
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
        assert_eq!(KEYS.len(), 22, "a key added or taken away: the docs' table and this count say so");
    }

    /// The defaults are the ones the docs and the doc comments say (the game's data, or the demo's own).
    #[test]
    fn the_defaults() {
        let s = Settings::default();
        assert_eq!((s.master, s.sound_effects, s.music, s.speech), (1.0, 1.0, 1.0, 1.0));
        assert_eq!((s.window_mode, s.resolution, s.monitor, s.vsync, s.frame_cap, s.brightness), (WindowMode::Windowed, (1280, 720), None, true, 0, 1.0));
        assert_eq!((s.aim_invert, s.look_sensitivity, s.mouse_sensitivity), (false, 0.5, 1.0));
        assert_eq!((s.first_person, s.hud, s.help_line, s.subtitles), (false, true, false, false));
        assert_eq!((s.trigger_setup, s.thumbstick_setup, s.vibration), (TriggerSetup::Default, ThumbstickSetup::Default, true));
        assert_eq!((s.text_language, s.voice_language), (Language::English, Language::English));
    }

    /// A file written from changed values reads back as them, whatever kind each value is.
    #[test]
    fn the_file_round_trips() {
        let changed = Settings {
            master: 0.25, sound_effects: 0.5, music: 0.05, speech: 0.0, window_mode: WindowMode::Fullscreen, resolution: (1920, 1080), monitor: Some(1),
            vsync: false, frame_cap: 144, brightness: 1.25, aim_invert: true, look_sensitivity: 0.8, mouse_sensitivity: 2.5, first_person: true, hud: false,
            help_line: true, subtitles: true, trigger_setup: TriggerSetup::Lefty, thumbstick_setup: ThumbstickSetup::LegacyLeft, vibration: false,
            text_language: Language::German, voice_language: Language::Italian,
        };
        let text = render(&changed);
        let loaded = load_text(&text, &[]);
        assert_eq!(loaded.settings, changed);
        assert!(loaded.warnings.is_empty(), "{:?}", loaded.warnings);
        assert!(text.starts_with("# Brute Force Reloaded settings."));
        assert!(text.contains("\n[audio]\nmaster = 0.25\n") && text.contains("\n[video]\nwindow_mode = \"fullscreen\"\nresolution = \"1920x1080\"\nmonitor = 1\n"), "{text}");
        // (the defaults write the floats with a point, so TOML reads them as floats)
        assert!(render(&Settings::default()).contains("music = 1.0\n") && render(&Settings::default()).contains("monitor = \"auto\"\n"));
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
        // a key this build hasn't got is a warning too, and its line is ignored
        let loaded = load_text("future_option = 3\nmusic = 0.5\n", &[]);
        assert_eq!(loaded.settings.music, 0.5);
        assert!(loaded.warnings.len() == 1 && loaded.warnings[0].contains("line 1") && loaded.warnings[0].contains("no setting named `future_option`"));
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
        let text = "[audio]\nmusic = 0.5\nmaster = 0.75\n[gameplay]\naim_invert = true\n";
        let loaded = load_text(text, &[("BF_MUSIC_VOLUME", "0.2"), ("BF_WINDOW_MONITOR", "1")]);
        let s = &loaded.settings;
        assert_eq!((s.music, s.master, s.aim_invert, s.monitor, s.speech), (0.2, 0.75, true, Some(1), 1.0));
        let line = |key: &str| loaded.table.iter().find(|l| l.contains(&format!(".{key} = "))).cloned().unwrap_or_default();
        assert!(line("music").ends_with("music = 0.2 (hook BF_MUSIC_VOLUME)"), "{}", line("music"));
        assert!(line("master").ends_with("master = 0.75 (file line 3)") && line("aim_invert").ends_with("aim_invert = true (file line 5)"));
        assert!(line("speech").ends_with("speech = 1.0 (default)") && line("monitor").ends_with("monitor = 1 (hook BF_WINDOW_MONITOR)"));
        assert_eq!(loaded.table.len(), 1 + KEYS.len());
        // a hook for a setting the file doesn't mention, and the hook that isn't a number
        let loaded = load_text("music = 0.5", &[("BF_AIM_INVERT", "1"), ("BF_MUSIC_VOLUME", "loud"), ("BF_WINDOW_MONITOR", " 0 ")]);
        assert_eq!((loaded.settings.aim_invert, loaded.settings.music, loaded.settings.monitor), (true, 0.5, Some(0)));
        assert_eq!(loaded.warnings.len(), 1);
        assert!(loaded.warnings[0].contains("BF_MUSIC_VOLUME=loud") && loaded.warnings[0].contains("ignored"));
        // out of range: kept inside it
        let loaded = load_text("", &[("BF_MUSIC_VOLUME", "7")]);
        assert_eq!(loaded.settings.music, 1.0);
        assert!(loaded.warnings[0].contains("outside 0.0 to 1.0"));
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
        for var in ["BF_CAPTURE", "BF_BACKGROUND", "BF_TEST_GOTO", "BF_TEST_PAUSE", "BF_MENU_PRESS", "BF_MENU_GO", "BF_END_PRESS", "BF_AUTOPILOT", "BF_SCREENSHOT", "BF_TEST_SETTINGS"] {
            let (p, why) = at(&[(var, "1")]);
            assert!(nothing(&p) && why.as_deref() == Some(var), "{var}: {p:?}");
            let (p, _) = at(&[("BF_MAP", "tutorial"), (var, "x"), ("BF_MUTE", "1")]);
            assert!(nothing(&p), "{var} among others: {p:?}");
        }
        assert!(nothing(&at(&[("BF_CAPTURE", "")]).0), "BF_CAPTURE set to nothing is set");
        assert_eq!(at(&[("BF_BACKGROUND", "0")]).0, user, "BF_BACKGROUND=0 is off");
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
        let loaded = load_text("music = 0.5\naim_invert = true\n", &[("BF_MUSIC_VOLUME", "0.1"), ("BF_AIM_INVERT", "0")]);
        let (mut now, mut file) = (loaded.settings, loaded.file);
        assert_eq!((now.music, now.aim_invert), (0.1, false));
        // a change to another key: the file has it, and the hooked keys as the file had them
        now.master = 0.3;
        file.watch(&now, 1.0);
        assert!(file.dirty);
        let text = render(&file.saved);
        assert!(text.contains("master = 0.3\n") && text.contains("music = 0.5\n") && text.contains("aim_invert = true\n"), "{text}");
        // the run changes the hooked key itself: now that goes to the file
        now.music = 0.9;
        file.watch(&now, 2.0);
        assert!(render(&file.saved).contains("music = 0.9\n"));
        // touching without changing is no change
        file.dirty = false;
        file.watch(&now, 3.0);
        assert!(!file.dirty);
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
        let _ = std::fs::remove_dir_all(&dir);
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
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// `BF_TEST_SETTINGS`' entries: by time, a bad one a warning and left out.
    #[test]
    fn the_test_hook_parses() {
        let mut warnings = vec![];
        let got = read_changes("music=0.3@2; aim_invert=on@1.5;nonsense;master=2@3;frobnicate=1@1;speech=quiet@2; vsync = false", &mut warnings);
        let got: Vec<(f64, &str, &str)> = got.iter().map(|c| (c.at, KEYS[c.key].name, c.text.as_str())).collect();
        assert_eq!(got, [(0.0, "vsync", "false"), (1.5, "aim_invert", "on"), (2.0, "music", "0.3"), (3.0, "master", "2")]);
        assert_eq!(warnings.len(), 3, "{warnings:?}");
        assert!(warnings[0].contains("`nonsense`") && warnings[1].contains("`frobnicate=1@1`") && warnings[2].contains("`speech=quiet@2`") && warnings[2].contains("not a number"));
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
        let hook = "music=0.25@2;music=0.5@2.5;aim_invert=true@3.5";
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
        assert!(app.world().resource::<Settings>().aim_invert, "set at 3.5 s, frame 6");
        // the file: the first change (2.0 s) written at once; the second (2.5 s) waits for 3.0 s; the third (3.5 s) for 4.0 s
        let music = |text: &str| text.lines().find(|l| l.starts_with("music")).map(str::to_string);
        assert_eq!(writes[2], "", "nothing before the first change");
        assert_eq!(music(&writes[3]).as_deref(), Some("music = 0.25"), "written at once, in the frame of the change");
        assert_eq!(music(&writes[4]).as_deref(), Some("music = 0.25"), "the second change, half a second later, waits");
        assert_eq!(music(&writes[5]).as_deref(), Some("music = 0.5"), "and is written when the second is up (3.0 s)");
        assert!(!writes[5].contains("aim_invert = true"));
        assert!(!writes[6].contains("aim_invert = true"), "the third (3.5 s) waits for 4.0 s: {}", writes[6]);
        assert!(writes[7].contains("aim_invert = true") && writes[7].contains("music = 0.5"), "{}", writes[7]);
        let _ = std::fs::remove_dir_all(&dir);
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
        let _ = std::fs::remove_dir_all(&dir);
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
        let mut app = App::new();
        install(&mut app, build(Place::Named("a.toml".into()), None, None, &env(&[], None, None)));
        assert!(app.world().get_resource::<SettingsFile>().is_some());
    }
}
