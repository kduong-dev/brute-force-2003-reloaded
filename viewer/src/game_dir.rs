//! Where Reloaded finds the game's files (#762, viewer/docs/game-files.md): the disc's `data` folder
//! and the files converted from the disc once (the movies' frames and sound), for bf_play, bf_level
//! and bf_viewer alike, and what to say when they aren't there (`Trouble`).
//!
//! **Beside the exe** (Reloaded's own layout: a player's copy, the folder #763's import writes and
//! #764's movie conversion fills) is a folder `game` (`GAME`) that holds the disc's files Reloaded
//! reads, in the disc's own layout, and what is made from them:
//!
//! ```text
//! <the exe's folder>\
//!   bf_play.exe
//!   game\
//!     default.xbe                the disc's (the P8 bump maps' normal palette, the boot screen's pictures)
//!     data\common.tgz            and every other data\*.tgz (the levels)
//!     data\sounds\               the *.xwb banks
//!     data\ml-sounds\en\         the English *-en.tgz banks
//!     converted\movies\<name>\   a movie's frames (0001.jpg ...) and its audio.wav
//! ```
//!
//! **The order** (`Lookup::places`): the first data folder with `common.tgz` (`KEY`) in it, of
//! 1. `BF_DATA_DIR` (`DATA_HOOK`), as it is: a run that names a folder means that one, so without
//!    the file in it the run says so and looks no further;
//! 2. the player's copy: the folder the first-run setup put it in when that isn't `game` beside the
//!    exe (`chosen`, #801: bf_play reads it from the saves' install file as it starts, play_saves.rs),
//!    then `game\data` in the exe's folder (`std::env::current_exe`); or, instead of both, the folder
//!    `BF_GAME_DIR` names (`GAME_HOOK`, #763: where a test's import writes, and then reads from);
//! 3. `..\Brute Force\data` beside the crate, by `CARGO_MANIFEST_DIR` (read as the run starts:
//!    `cargo run` sets it, and a release exe, which doesn't have it, carries nothing of the machine
//!    it was built on);
//! 4. `Brute Force\data`, then `..\Brute Force\data`, under the working folder.
//!
//! 3 and 4 are the developers' layout (the disc copied to `Brute Force\` beside the repository's
//! README, what is made from it in `decompiled\`), where Reloaded found the files before #762: the
//! three binaries had a copy each of that lookup, and the front end one for `decompiled\`.
//!
//! A converted file (`converted`: the menu's and the briefings' movies) is looked for in the same
//! order, each file on its own (the first place that has that file): beside BF_DATA_DIR's folder
//! (`..\converted`, then a developer's `..\..\decompiled`), in the setup's folder, in `game\` beside
//! the exe, then in `decompiled\` beside the crate and under the working folder, but not in a place
//! before the one the copy was found in (`Lookup::look`, #1026).
//!
//! **Kept for the run** (#1026): a look at a folder on a network share that can't be reached holds its
//! thread some 21 s (#872), so a run looks (`find`) before its window is up or on a thread of its own, and
//! the window's thread takes the answer kept (`found`, `data_dir`, `converted`). It is kept for the lookup
//! that gave it, and dropped when the setup chooses a folder (`choose`), the one chosen before too: OPTIONS'
//! Game Folder may have just copied the files into the folder the install file names, which had none when
//! the run started. A look that finds no files is not kept and undoes nothing (a slow one may end after one
//! that found them), and #763's import (import.rs), which fills `game\` while Reloaded runs, copies
//! `common.tgz` last, so a folder is found once its copy is whole.

use std::path::{Path, PathBuf};
use std::sync::RwLock;

/// `BF_DATA_DIR`: the game's data folder (the one `common.tgz` is in), over every other place.
pub const DATA_HOOK: &str = "BF_DATA_DIR";
/// `BF_GAME_DIR`: the folder of a player's copy, in place of `GAME` beside the exe (#763): where the
/// import writes and the lookup's second place, so a test imports into a scratch folder and plays from
/// it, and never fills `game` beside a build's exe (#762's review: that would take over every later
/// run of that build). Empty is unset.
pub const GAME_HOOK: &str = "BF_GAME_DIR";
/// The folder beside the exe that holds a player's copy of the game (Reloaded's own name, #762).
pub const GAME: &str = "game";
/// The disc's data folder, under `GAME` as on the disc.
pub const DATA: &str = "data";
/// What is made from the disc once (the movies' frames and sound), under `GAME` (Reloaded's own
/// name, #762; #764's conversion writes `converted\movies\<name>\`).
pub const CONVERTED: &str = "converted";
/// The file that makes a folder the game's data folder: `common.tgz` (the schemas, the common
/// archive, the string tables, the game options and fonts), which every run reads first
/// (bf/character.rs `Game::load`).
pub const KEY: &str = "common.tgz";

/// The folder the first-run setup put the player's copy in, when it isn't `game` beside the exe
/// (#801): bf_play sets it as it starts, from the saves' install file (play_saves.rs `start`), and
/// again when the setup starts a copy elsewhere (play_setup.rs `remember`), so the boot that follows
/// finds it. None in bf_level
/// and bf_viewer, which have no setup, and in a run without a saves folder (a test run) until its own
/// setup sets it.
static CHOSEN: RwLock<Option<PathBuf>> = RwLock::new(None);

/// Sets the setup's folder for this run (`CHOSEN`): the lookup's place before `game` beside the exe,
/// and the folder an import writes (`Lookup::home`). None goes back to `game` beside the exe. The answer
/// kept for the run is dropped (#1026, `choose_in`).
pub fn choose(folder: Option<PathBuf>) {
    choose_in(&CHOSEN, &KEPT, folder);
}

/// `choose` with the setup's folder and the kept answer in `chosen` and `store` (a test's own). The answer
/// is dropped when the folder is the one chosen before, too: OPTIONS' Game Folder may have just copied the
/// files into it, after the run started without them there and took another copy, and the lookup that answer
/// is kept for is the same.
fn choose_in(chosen: &RwLock<Option<PathBuf>>, store: &RwLock<Option<Kept>>, folder: Option<PathBuf>) {
    *chosen.write().unwrap_or_else(|poisoned| poisoned.into_inner()) = folder.filter(|f| !f.as_os_str().is_empty());
    *store.write().unwrap_or_else(|poisoned| poisoned.into_inner()) = None;
}

/// The setup's folder in this run, if one is set (`choose`).
pub fn chosen() -> Option<PathBuf> {
    CHOSEN.read().unwrap_or_else(|poisoned| poisoned.into_inner()).clone()
}

/// Why a folder is one of the places looked in (the lookup's order: see the module notes).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Source {
    /// BF_DATA_DIR names it
    Hook,
    /// the folder the first-run setup put the player's copy in (`chosen`, #801)
    Chosen,
    /// `game` in the exe's folder
    Exe,
    /// the folder BF_GAME_DIR names, in `Chosen`'s and `Exe`'s place
    Game,
    /// beside the crate: CARGO_MANIFEST_DIR (`cargo run`)
    Crate,
    /// under the working folder, or its parent
    WorkingFolder,
}

impl Source {
    /// How the missing-data message says where the place is.
    pub fn says(self) -> &'static str {
        match self {
            Source::Hook => "BF_DATA_DIR",
            Source::Chosen => "chosen at the setup",
            Source::Exe => "beside the exe",
            Source::Game => "BF_GAME_DIR",
            Source::Crate => "beside the source: cargo run",
            Source::WorkingFolder => "under the working folder",
        }
    }
}

/// A place the game's files may be: its data folder and the folders its converted files may be in.
#[derive(Clone, PartialEq, Debug)]
pub struct Place {
    /// why it's looked in
    pub source: Source,
    /// the data folder (the one `common.tgz` would be in)
    pub data: PathBuf,
    /// the folders its converted files may be in, in the order they're looked in
    pub converted: Vec<PathBuf>,
}

/// A look's answer, kept for the run (#1026, the module notes): the data folder, the place it was found in
/// and the folders the converted files are read from.
#[derive(Clone, PartialEq, Debug)]
pub struct Kept {
    /// the lookup it answers: the run's variables and the setup's folder (another's is looked for again)
    lookup: Lookup,
    /// the data folder
    pub data: PathBuf,
    /// why the place it was found in is looked in
    pub source: Source,
    /// the folders converted files are looked for in, in order (`Lookup::look`)
    converted: Vec<PathBuf>,
}

impl Kept {
    /// A file or folder made from the disc (`movies/<name>`), if one of its folders has it: the first that
    /// does.
    pub fn converted(&self, sub: &str) -> Option<PathBuf> {
        self.converted.iter().map(|d| d.join(sub)).find(|f| f.exists())
    }
}

/// What the lookup reads of the process: BF_DATA_DIR, BF_GAME_DIR, the setup's folder, the exe's
/// folder and CARGO_MANIFEST_DIR. `Lookup::current` reads the running process's; a test builds one by
/// hand.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Lookup {
    /// BF_DATA_DIR, if it's set to something (empty is unset)
    pub hook: Option<PathBuf>,
    /// BF_GAME_DIR, if it's set to something: the player's copy's folder in place of the setup's and
    /// `game` beside the exe
    pub game: Option<PathBuf>,
    /// the folder the first-run setup put the player's copy in (`chosen`, #801), if it isn't `game`
    /// beside the exe
    pub chosen: Option<PathBuf>,
    /// the folder the running exe is in
    pub exe_dir: Option<PathBuf>,
    /// CARGO_MANIFEST_DIR, the crate's folder, if it's set (`cargo run`)
    pub manifest: Option<PathBuf>,
    /// the folder the working folder's places are under: None for the process's own working folder
    /// (the places' paths are then relative, as before #762); a test names one
    pub work: Option<PathBuf>,
}

impl Lookup {
    /// The running process's: its variables now, the setup's folder (`chosen`), and its exe's folder.
    pub fn current() -> Lookup {
        let var = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
        Lookup {
            hook: var(DATA_HOOK),
            game: var(GAME_HOOK),
            chosen: chosen(),
            exe_dir: std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)),
            manifest: var("CARGO_MANIFEST_DIR"),
            work: None,
        }
    }

    /// Where a player's copy is (and where an import writes when no folder is named): BF_GAME_DIR's
    /// folder, else the setup's (`chosen`), else `game` in the exe's folder (None if the system didn't
    /// say where the exe is).
    pub fn home(&self) -> Option<PathBuf> {
        self.game.clone().or_else(|| self.chosen.clone()).or_else(|| self.default_home())
    }

    /// Where a player's copy goes when the setup isn't told otherwise (#801: the folder its third page
    /// starts on, and the one it doesn't remember, as the lookup finds it anyway): BF_GAME_DIR's folder,
    /// else `game` in the exe's folder.
    pub fn default_home(&self) -> Option<PathBuf> {
        self.game.clone().or_else(|| self.exe_dir.as_ref().map(|d| d.join(GAME)))
    }

    /// Every place, in the order they're looked in (the module notes). The developers' places are
    /// written as the lookups before #762 wrote them (`<crate>/../Brute Force/data`, `../decompiled`
    /// ...), so a run reads the same folders by the same names.
    pub fn places(&self) -> Vec<Place> {
        let mut out = Vec::new();
        if let Some(d) = &self.hook {
            out.push(Place { source: Source::Hook, data: d.clone(), converted: vec![d.join("../converted"), d.join("../../decompiled")] });
        }
        let player = |source: Source, home: &PathBuf| Place { source, data: home.join(DATA), converted: vec![home.join(CONVERTED)] };
        match &self.game {
            // (BF_GAME_DIR stands for the player's copy, the setup's folder and the exe's alike: a test
            // that names it reads nothing a player's setup remembered, #801)
            Some(game) => out.push(player(Source::Game, game)),
            None => {
                if let Some(chosen) = &self.chosen {
                    out.push(player(Source::Chosen, chosen));
                }
                if let Some(home) = self.default_home() {
                    out.push(player(Source::Exe, &home));
                }
            }
        }
        if let Some(m) = &self.manifest {
            out.push(Place { source: Source::Crate, data: m.join("../Brute Force/data"), converted: vec![m.join("../decompiled")] });
        }
        let work = |p: &str| self.work.as_ref().map_or_else(|| PathBuf::from(p), |w| w.join(p));
        for (data, converted) in [("Brute Force/data", "decompiled"), ("../Brute Force/data", "../decompiled")] {
            out.push(Place { source: Source::WorkingFolder, data: work(data), converted: vec![work(converted)] });
        }
        out
    }

    /// The game's data folder: BF_DATA_DIR's if it's set and has `KEY`, else (BF_DATA_DIR unset) the
    /// first place's that has it; or what is missing.
    pub fn find(&self) -> Result<PathBuf, Missing> {
        let mut looked = self.places();
        if self.hook.is_some() {
            looked.retain(|p| p.source == Source::Hook);
        }
        if let Some(p) = looked.iter().find(|p| p.data.join(KEY).is_file()) {
            return Ok(p.data.clone());
        }
        let home = self.home();
        let expected = self.hook.clone().or_else(|| home.as_ref().map(|h| h.join(DATA))).unwrap_or_else(|| Path::new(GAME).join(DATA));
        Err(Missing { named: self.hook.is_some(), looked, expected, home })
    }

    /// `find`, with the place the data folder is in and the folders the converted files are then read from
    /// (`Kept`): that place's, there or not yet, then those of the places after it that are there. The places
    /// before it are left out: they have no copy of the game, and one of them may be a network folder that
    /// can't be reached, which each look for a movie would wait some 21 s on (#1026).
    pub fn look(&self) -> Result<Kept, Missing> {
        let data = self.find()?;
        let mut places = self.places().into_iter().skip_while(|p| p.data != data);
        let place = places.next().expect("the place `find` took the folder from");
        let mut converted = place.converted;
        converted.extend(places.flat_map(|p| p.converted).filter(|d| d.is_dir()));
        Ok(Kept { lookup: self.clone(), data, source: place.source, converted })
    }

    /// The data folder the loaders read: `find`'s, or when no place has the files, the folder that
    /// should (BF_DATA_DIR's, else `game\data` beside the exe), so a loader's error names the folder
    /// the message says to fill.
    pub fn data_dir(&self) -> PathBuf {
        self.find().unwrap_or_else(|m| m.expected)
    }

    /// A file or folder made from the disc (`movies/<name>`, `movies/<name>/audio.wav`), if a place
    /// has it: the first place's first folder that does.
    pub fn converted(&self, sub: &str) -> Option<PathBuf> {
        self.places().into_iter().flat_map(|p| p.converted).map(|d| d.join(sub)).find(|f| f.exists())
    }
}

/// The answer of the run's last look that found the files (`find`), None before the first and once the setup
/// has chosen a folder since (`choose`) (#1026).
static KEPT: RwLock<Option<Kept>> = RwLock::new(None);

/// The game's data folder in this run, looked for now, or what is missing (`Lookup::look`), the answer kept
/// for the run (`found`). A network folder that can't be reached holds the calling thread some 21 s: a run
/// calls it before its window is up, or on a thread of its own.
pub fn find() -> Result<PathBuf, Missing> {
    look_in(&Lookup::current(), &KEPT).map(|kept| kept.data)
}

/// A look at `lookup`'s places now, its answer kept in `store` (`KEPT`, or a test's own) when it found the
/// files. One that found none leaves `store` as it was.
fn look_in(lookup: &Lookup, store: &RwLock<Option<Kept>>) -> Result<Kept, Missing> {
    let answer = lookup.look();
    if let Ok(kept) = &answer {
        *store.write().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(kept.clone());
    }
    answer
}

/// The answer kept for this run's lookup, with nothing looked at on the disk, else a look now (`find`): what
/// the window's thread asks once the run has looked (#1026).
pub fn found() -> Result<Kept, Missing> {
    found_in(&Lookup::current(), &KEPT)
}

/// `found` for `lookup`, with the answer kept in `store`.
fn found_in(lookup: &Lookup, store: &RwLock<Option<Kept>>) -> Result<Kept, Missing> {
    kept_in(lookup, store).map_or_else(|| look_in(lookup, store), Ok)
}

/// `store`'s answer, when it is `lookup`'s.
fn kept_in(lookup: &Lookup, store: &RwLock<Option<Kept>>) -> Option<Kept> {
    store.read().unwrap_or_else(|poisoned| poisoned.into_inner()).as_ref().filter(|k| k.lookup == *lookup).cloned()
}

/// The data folder the loaders read in this run, the three binaries' one lookup: the one the run found
/// (`found`), or when no place has the files, the folder that should (`Lookup::data_dir`).
pub fn data_dir() -> PathBuf {
    found().map_or_else(|missing| missing.expected, |kept| kept.data)
}

/// A file or folder made from the disc in this run: from the kept folders (`Kept::converted`), or from every
/// place when the run has found no copy (`Lookup::converted`).
pub fn converted(sub: &str) -> Option<PathBuf> {
    let lookup = Lookup::current();
    match kept_in(&lookup, &KEPT) {
        Some(kept) => kept.converted(sub),
        None => lookup.converted(sub),
    }
}

/// Where a player's copy is in this run: BF_GAME_DIR's folder, the setup's, else `game` beside the exe
/// (`Lookup::home`).
pub fn home() -> Option<PathBuf> {
    Lookup::current().home()
}

/// Where the setup puts a player's copy unless told otherwise in this run: BF_GAME_DIR's folder, else
/// `game` beside the exe (`Lookup::default_home`).
pub fn default_home() -> Option<PathBuf> {
    Lookup::current().default_home()
}

/// The data folder, or, without it, what is missing said on the console and the run ended with 1:
/// bf_level's and bf_viewer's start (they have no screen of their own to say it on).
pub fn require() -> PathBuf {
    find().unwrap_or_else(|m| {
        Trouble::Missing(m).print(None);
        std::process::exit(1)
    })
}

/// What `find` says when no place has the data folder.
#[derive(Clone, PartialEq, Debug)]
pub struct Missing {
    /// whether BF_DATA_DIR named the folder (it was then the one place looked in)
    pub named: bool,
    /// the places looked in, in order
    pub looked: Vec<Place>,
    /// where the data folder was to be: BF_DATA_DIR's, else `game\data` beside the exe
    pub expected: PathBuf,
    /// `game` beside the exe, where a player's copy goes
    pub home: Option<PathBuf>,
}

/// A part of the disc that Reloaded reads besides `KEY`, which a found data folder may lack: what
/// the console calls it, where it is from the data folder, and what goes without it (Reloaded
/// starts without it, and each loader says what it didn't find). The parts are Reloaded's runtime
/// reads (todo/44-release leads.md §2.2).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Part {
    /// as the console names it
    pub name: &'static str,
    /// its path from the data folder
    pub at: &'static str,
    /// what goes without it
    pub without: &'static str,
}

/// The parts `gaps` looks for, the levels' archives aside (it counts those): default.xbe beside the
/// data folder (bf/character.rs `normal_palette`, bf/boot_screen.rs `pictures`), the sound banks (bf/audio.rs) and the English
/// voices and menu music (bf/character.rs `load_voices`, play_menu.rs `gather`).
pub const PARTS: [Part; 3] = [
    Part { name: "default.xbe", at: "../default.xbe", without: "the bump maps' palette and the boot screen" },
    Part { name: "data\\sounds\\", at: "sounds", without: "the levels' sounds and music" },
    Part { name: "data\\ml-sounds\\en\\", at: "ml-sounds/en", without: "the voices and the menu's music" },
];

/// The levels' archives as `gaps` names them: every data\*.tgz but `KEY` (the texture search reads
/// them all, bf/character.rs `texture_archives`).
pub const LEVELS: Part = Part { name: "data\\*.tgz but common.tgz", at: "", without: "the levels" };

/// What a data folder that has `KEY` lacks of the rest Reloaded reads (`PARTS`, and `LEVELS` when it
/// holds no other .tgz): nothing for a whole copy of the disc.
pub fn gaps(data: &Path) -> Vec<Part> {
    let mut out: Vec<Part> = PARTS.iter().filter(|p| !data.join(p.at).exists()).copied().collect();
    let levels = std::fs::read_dir(data).map(|d| d.flatten().any(|e| {
        let name = e.file_name().to_string_lossy().to_ascii_lowercase();
        name.ends_with(".tgz") && name != KEY
    })).unwrap_or(false);
    if !levels {
        out.push(LEVELS);
    }
    out
}

/// What a run can't start without: the game's files aren't there, or they are and didn't read.
#[derive(Clone, PartialEq, Debug)]
pub enum Trouble {
    /// no place has the data folder (`find`)
    Missing(Missing),
    /// the data folder is there, but reading it failed: `Game::load`'s error
    Unreadable { data: PathBuf, error: String },
}

/// What a line of the message is: the screen gives each its size and colour, the console prints
/// them as they are (a path indented). Some lines are for one of the two only (`on_screen`,
/// `on_console`): the places looked in are the console's (#763's lead: they don't help a player), and
/// the import's call to drop an image has its words for each.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// the first line: what's wrong
    Title,
    /// a sentence
    Text,
    /// a folder or a file, on a line of its own
    Path,
    /// a detail: an error's words
    Note,
    /// a warning (#763's import: a disc Reloaded isn't tested with)
    Warn,
    /// the screen's call to drop a disc image on it (#763), which the console says its own way
    /// (`Console`)
    Drop,
    /// a line for the console only: the heading of the places looked in, the import's words there
    Console,
    /// a place looked in, and why, under its heading: the console's only
    Place,
}

impl Kind {
    /// Whether the screen shows a line of this kind.
    pub fn on_screen(self) -> bool {
        !matches!(self, Kind::Console | Kind::Place)
    }

    /// Whether the console says a line of this kind.
    pub fn on_console(self) -> bool {
        self != Kind::Drop
    }
}

/// The exe's file name, as the console's `--import` line names it (`bf_play.exe` when the system
/// doesn't say).
pub fn exe_name() -> String {
    std::env::current_exe().ok().and_then(|e| e.file_name().map(|n| n.to_string_lossy().into_owned())).unwrap_or_else(|| "bf_play.exe".into())
}

/// A path as the message shows it: absolute, with its `..` worked out (`std::path::absolute`; on
/// Windows that's the system's own reading of it, slashes made backslashes), else as it is.
pub fn shown(p: &Path) -> String {
    std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf()).display().to_string()
}

impl Trouble {
    /// The message: what is wrong, what is missing and what to do, a line each (Reloaded's own
    /// words, #762). `import` is the folder a disc image's import would fill (#763, import.rs), when
    /// one would help: bf_play's, with BF_DATA_DIR unset (the import doesn't write a folder the hook
    /// names). The message then leads with it (#763's lead: a PC can't open an Xbox disc, so copying
    /// its files by hand is the other way, said after); bf_level's and bf_viewer's (None) say to copy
    /// the files.
    pub fn lines(&self, import: Option<&Path>) -> Vec<(Kind, String)> {
        let mut out = Vec::new();
        let mut line = |k: Kind, s: String| out.push((k, s));
        let size = crate::import::gb(crate::import::KNOWN[0].bytes);
        let exe = exe_name();
        match self {
            Trouble::Missing(m) if m.named => {
                line(Kind::Title, "Brute Force Reloaded can't find the game's files".into());
                line(Kind::Text, format!("{DATA_HOOK} names this folder, which has no {KEY} in it:"));
                line(Kind::Path, shown(&m.expected));
                line(Kind::Text, format!("Set {DATA_HOOK} to the data folder of a copy of the disc (the folder {KEY} is in), \
                                          or leave it unset to use the copy beside the exe{}", if m.home.is_some() { ", in:" } else { "." }));
                if let Some(h) = &m.home {
                    line(Kind::Path, shown(h));
                }
            }
            Trouble::Missing(m) => {
                match import {
                    // (bf_play's, with the import: it leads, the copy by hand after it)
                    Some(target) => {
                        line(Kind::Title, "Brute Force Reloaded needs the game's files".into());
                        line(Kind::Drop, "Drop your Brute Force disc image (.iso) on this window.".into());
                        line(Kind::Console, format!("Import your Brute Force disc image (.iso): drop it on Reloaded's window, or run  {exe} --import <image.iso>"));
                        line(Kind::Text, format!("Reloaded plays the original Brute Force (Xbox, 2003) from your own copy of the disc. It copies the \
                                                  files it needs out of the image ({size}), once, into this folder:"));
                        line(Kind::Path, shown(target));
                        line(Kind::Note, format!("Or copy default.xbe and the data folder from the disc into that folder yourself (so that \
                                                  data\\{KEY} is there), then start Reloaded again."));
                    }
                    None => {
                        line(Kind::Title, "Brute Force Reloaded can't find the game's files".into());
                        line(Kind::Text, "Reloaded plays the original Brute Force (Xbox, 2003) from your own copy of the disc. \
                                          Copy default.xbe and the data folder from the disc into this folder, as they are on the disc:".into());
                        line(Kind::Path, m.home.as_deref().map_or_else(|| format!("a folder named {GAME} beside Reloaded's exe"), shown));
                        line(Kind::Text, "so that this file is there:".into());
                        line(Kind::Path, shown(&m.expected.join(KEY)));
                        line(Kind::Text, "Then start Reloaded again. Of the data folder Reloaded reads the .tgz files, sounds\\ and \
                                          ml-sounds\\en\\; the rest of the disc isn't needed.".into());
                    }
                }
                // (a run from the source, `cargo run`, which a player's never is: the developers' layout)
                if m.looked.iter().any(|p| p.source == Source::Crate) {
                    line(Kind::Note, format!("From the source (cargo run): copy the disc to Brute Force\\ beside the repository's README, \
                                              or set {DATA_HOOK} to a copy's data folder (a git worktree sets it to the main checkout's)."));
                }
                line(Kind::Console, format!("Looked for {KEY} in:"));
                // (each folder once: at a drive's root the working folder and its parent are one)
                let mut said: Vec<String> = Vec::new();
                for p in &m.looked {
                    let at = shown(&p.data);
                    if !said.contains(&at) {
                        line(Kind::Place, format!("{at} ({})", p.source.says()));
                        said.push(at);
                    }
                }
            }
            Trouble::Unreadable { data, error } => {
                line(Kind::Title, "Brute Force Reloaded can't read the game's files".into());
                line(Kind::Text, "The game's data folder is there, but its files didn't read:".into());
                line(Kind::Path, shown(data));
                line(Kind::Note, error.clone());
                match import {
                    Some(target) => {
                        line(Kind::Drop, "Drop your Brute Force disc image (.iso) on this window: Reloaded copies the files it needs out of it \
                                          again, into this folder:".into());
                        line(Kind::Console, format!("Import your Brute Force disc image (.iso) again: drop it on Reloaded's window, or run  \
                                                     {exe} --import <image.iso>; the files go into this folder:"));
                        line(Kind::Path, shown(target));
                    }
                    None => line(Kind::Text, "Copy the data folder from the disc there again, then start Reloaded again.".into()),
                }
            }
        }
        out
    }

    /// The message on the console (standard error), a line each, a path and a place indented
    /// (`import` as `lines` has it).
    pub fn print(&self, import: Option<&Path>) {
        print(&self.lines(import));
    }
}

/// A message's lines on the console (standard error): those it says (`Kind::on_console`), a path and a
/// place indented.
pub fn print(lines: &[(Kind, String)]) {
    for (kind, text) in lines.iter().filter(|(k, _)| k.on_console()) {
        match kind {
            Kind::Path | Kind::Place => eprintln!("    {text}"),
            _ => eprintln!("{text}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder of the test's own under the system's temporary folder, emptied when it goes.
    struct Scratch(PathBuf);

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// Makes the folder (empty) for the test called `name`.
    fn scratch(name: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!("bf_game_dir_test_{}_{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }

    /// Puts an empty file at `path` (its folders made).
    fn touch(path: &Path) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, b"").unwrap();
    }

    /// The places come in the module notes' order, with the paths the lookups before #762 used for
    /// the developers' places (so `cargo run` and a worktree's BF_DATA_DIR read the same folders).
    #[test]
    fn the_order() {
        let l = Lookup { hook: Some("H/data".into()), game: None, chosen: None, exe_dir: Some("E".into()), manifest: Some("M".into()), work: None };
        let p = l.places();
        let sources: Vec<Source> = p.iter().map(|p| p.source).collect();
        assert_eq!(sources, [Source::Hook, Source::Exe, Source::Crate, Source::WorkingFolder, Source::WorkingFolder]);
        let text = |v: &PathBuf| v.to_string_lossy().replace('\\', "/");
        assert_eq!(text(&p[0].data), "H/data");
        assert_eq!(p[0].converted.iter().map(text).collect::<Vec<_>>(), ["H/data/../converted", "H/data/../../decompiled"]);
        assert_eq!(text(&p[1].data), "E/game/data");
        assert_eq!(p[1].converted.iter().map(text).collect::<Vec<_>>(), ["E/game/converted"]);
        assert_eq!(text(&p[2].data), "M/../Brute Force/data");
        assert_eq!(p[2].converted.iter().map(text).collect::<Vec<_>>(), ["M/../decompiled"]);
        // (the working folder's as they were: relative, written the same)
        assert_eq!(p[3].data.to_str(), Some("Brute Force/data"));
        assert_eq!(p[3].converted[0].to_str(), Some("decompiled"));
        assert_eq!(p[4].data.to_str(), Some("../Brute Force/data"));
        assert_eq!(p[4].converted[0].to_str(), Some("../decompiled"));
        // (no BF_DATA_DIR, no CARGO_MANIFEST_DIR: the exe's place and the working folder's)
        let bare = Lookup { hook: None, game: None, chosen: None, exe_dir: Some("E".into()), manifest: None, work: None };
        let sources: Vec<Source> = bare.places().iter().map(|p| p.source).collect();
        assert_eq!(sources, [Source::Exe, Source::WorkingFolder, Source::WorkingFolder]);
    }

    /// The first place with common.tgz is the data folder: beside the exe before beside the crate,
    /// and a folder named common.tgz isn't the file.
    #[test]
    fn the_first_with_the_file() {
        let s = scratch("first");
        let exe = s.0.join("rel");
        let manifest = s.0.join("repo").join("viewer");
        touch(&manifest.join("../Brute Force/data").join(KEY));
        let l = Lookup { hook: None, game: None, chosen: None, exe_dir: Some(exe.clone()), manifest: Some(manifest.clone()), work: Some(s.0.join("cwd")) };
        assert_eq!(l.find().unwrap(), manifest.join("../Brute Force/data"));
        std::fs::create_dir_all(exe.join("game/data").join(KEY)).unwrap();
        assert_eq!(l.find().unwrap(), manifest.join("../Brute Force/data"), "a folder named common.tgz");
        std::fs::remove_dir_all(exe.join("game/data").join(KEY)).unwrap();
        touch(&exe.join("game").join("data").join(KEY));
        assert_eq!(l.find().unwrap(), exe.join("game").join("data"));
        assert_eq!(l.data_dir(), exe.join("game").join("data"));
        // (the working folder's, last)
        let cwd = Lookup { hook: None, game: None, chosen: None, exe_dir: Some(s.0.join("other")), manifest: None, work: Some(s.0.join("cwd")) };
        touch(&s.0.join("cwd/../Brute Force/data").join(KEY));
        assert_eq!(cwd.find().unwrap(), s.0.join("cwd").join("../Brute Force/data"));
    }

    /// BF_DATA_DIR is taken as it is: its folder when it has the file, and when it hasn't, that
    /// folder is what's missing, though another place has the file.
    #[test]
    fn the_hook_wins() {
        let s = scratch("hook");
        let exe = s.0.join("rel");
        touch(&exe.join("game/data").join(KEY));
        let named = s.0.join("elsewhere");
        std::fs::create_dir_all(&named).unwrap();
        let l = Lookup { hook: Some(named.clone()), game: None, chosen: None, exe_dir: Some(exe.clone()), manifest: None, work: Some(s.0.join("cwd")) };
        let m = l.find().unwrap_err();
        assert!(m.named);
        assert_eq!(m.expected, named);
        assert_eq!(m.looked.len(), 1);
        assert_eq!(l.data_dir(), named, "the loaders get the folder the hook names");
        let lines = Trouble::Missing(m).lines(None);
        assert!(lines.iter().any(|(k, t)| *k == Kind::Path && *t == shown(&named)), "{lines:?}");
        assert!(lines.iter().any(|(k, t)| *k == Kind::Path && *t == shown(&exe.join("game"))), "{lines:?}");
        touch(&named.join(KEY));
        assert_eq!(l.find().unwrap(), named);
    }

    /// With nothing anywhere, the message says where to put the files (`game` beside the exe), the
    /// file that must be there, and every place looked in (on the console only); the loaders get the
    /// exe's folder.
    #[test]
    fn nothing_found() {
        let s = scratch("nothing");
        let exe = s.0.join("rel");
        let l = Lookup { hook: None, game: None, chosen: None, exe_dir: Some(exe.clone()), manifest: Some(s.0.join("no_repo/viewer")), work: Some(s.0.join("cwd")) };
        let m = l.find().unwrap_err();
        assert!(!m.named);
        assert_eq!(m.expected, exe.join("game").join("data"));
        assert_eq!(l.data_dir(), exe.join("game").join("data"));
        assert_eq!(m.looked.len(), 4);
        let lines = Trouble::Missing(m).lines(None);
        assert_eq!(lines[0].0, Kind::Title);
        let paths: Vec<&String> = lines.iter().filter(|(k, _)| *k == Kind::Path).map(|(_, t)| t).collect();
        assert_eq!(paths, [&shown(&exe.join("game")), &shown(&exe.join("game/data").join(KEY))]);
        let looked = lines.iter().filter(|(k, _)| *k == Kind::Place).count();
        assert_eq!(looked, 4);
        assert!(lines.iter().filter(|(k, _)| matches!(k, Kind::Place | Kind::Console)).all(|(k, _)| !k.on_screen() && k.on_console()));
        assert!(!lines.iter().any(|(k, _)| *k == Kind::Drop), "no import offered: bf_level's and bf_viewer's message");
        assert!(lines.iter().any(|(_, t)| t.contains("beside the exe")));
        // (a run from the source gets the developers' way too; a player's run, with no
        // CARGO_MANIFEST_DIR, doesn't)
        assert!(lines.iter().any(|(_, t)| t.starts_with("From the source")));
        let player = Lookup { manifest: None, ..l.clone() };
        assert!(!Trouble::Missing(player.find().unwrap_err()).lines(None).iter().any(|(_, t)| t.starts_with("From the source")));
        // (a folder two places name is said once, as the first names it: here the crate's
        // `x\..\Brute Force\data` is the working folder's `Brute Force\data`)
        let w = s.0.join("w");
        let twice = Lookup { hook: None, game: None, chosen: None, exe_dir: Some(exe.clone()), manifest: Some(w.join("x")), work: Some(w.clone()) };
        let m = twice.find().unwrap_err();
        assert_eq!(m.looked.len(), 4);
        let lines = Trouble::Missing(m).lines(None);
        let looked: Vec<&String> = lines.iter().filter(|(k, _)| *k == Kind::Place).map(|(_, t)| t).collect();
        assert_eq!(looked.len(), 3, "{looked:?}");
        assert!(looked[1].ends_with("(beside the source: cargo run)"), "{looked:?}");
    }

    /// A converted file is found where it is, in the order of the places, each file on its own:
    /// BF_DATA_DIR's `..\converted`, then its `..\..\decompiled`, then `game\converted` beside the
    /// exe, then `decompiled` beside the crate.
    #[test]
    fn converted_files() {
        let s = scratch("converted");
        let data = s.0.join("copy/data");
        let exe = s.0.join("rel");
        let manifest = s.0.join("repo/viewer");
        let l = Lookup { hook: Some(data.clone()), game: None, chosen: None, exe_dir: Some(exe.clone()), manifest: Some(manifest.clone()), work: Some(s.0.join("cwd")) };
        assert_eq!(l.converted("movies/credits"), None);
        touch(&manifest.join("../decompiled/movies/credits/0001.jpg"));
        assert_eq!(l.converted("movies/credits"), Some(manifest.join("../decompiled").join("movies/credits")));
        touch(&exe.join("game/converted/movies/credits/0001.jpg"));
        assert_eq!(l.converted("movies/credits"), Some(exe.join("game").join("converted").join("movies/credits")));
        touch(&data.join("../../decompiled/movies/credits/0001.jpg"));
        assert_eq!(l.converted("movies/credits"), Some(data.join("../../decompiled").join("movies/credits")));
        touch(&data.join("../converted/movies/credits/0001.jpg"));
        assert_eq!(l.converted("movies/credits"), Some(data.join("../converted").join("movies/credits")));
        // (each file on its own: a movie only the crate's folder has is found there)
        touch(&manifest.join("../decompiled/movies/menuBack/0001.jpg"));
        assert_eq!(l.converted("movies/menuBack"), Some(manifest.join("../decompiled").join("movies/menuBack")));
    }

    /// What a look keeps (#1026): the converted folders of the copy's place, there or not yet, and of the
    /// places after it that are there; none of a place before it, which has no copy (one of them may be a
    /// network folder that can't be reached).
    #[test]
    fn what_a_look_keeps() {
        let s = scratch("kept");
        let (chosen, exe, manifest) = (s.0.join("share"), s.0.join("rel"), s.0.join("repo/viewer"));
        let l = Lookup { hook: None, game: None, chosen: Some(chosen.clone()), exe_dir: Some(exe.clone()), manifest: Some(manifest.clone()),
                         work: Some(s.0.join("cwd")) };
        assert!(l.look().is_err(), "no copy yet");
        touch(&exe.join("game/data").join(KEY));
        // (the setup's folder, before the copy's place, has converted files and no copy)
        touch(&chosen.join("converted/movies/credits/0001.jpg"));
        // (a later place's folder, which is there)
        touch(&manifest.join("../decompiled/movies/menuBack/0001.jpg"));
        let kept = l.look().unwrap();
        assert_eq!((&kept.data, kept.source), (&exe.join("game").join("data"), Source::Exe));
        assert_eq!(kept.converted("movies/credits"), None, "not a place before the copy's");
        assert_eq!(kept.converted("movies/menuBack"), Some(manifest.join("../decompiled").join("movies/menuBack")));
        // (the copy's own folder, made after the look)
        touch(&exe.join("game/converted/movies/credits/0001.jpg"));
        assert_eq!(kept.converted("movies/credits"), Some(exe.join("game").join("converted").join("movies/credits")));
        // (the setup's folder with a copy of its own is then the copy's place, ahead of the exe's)
        touch(&chosen.join("data").join(KEY));
        let kept = l.look().unwrap();
        assert_eq!((kept.source, kept.converted("movies/credits")), (Source::Chosen, Some(chosen.join("converted").join("movies/credits"))));
    }

    /// The keeping (#1026), on scratch folders with a setup folder and a kept answer of the test's own: an ask
    /// takes the kept answer with nothing looked at, choosing the setup's folder, the one chosen before too,
    /// drops it, another lookup's ask looks for itself, and a look that finds nothing undoes nothing.
    #[test]
    fn what_is_kept_and_for_how_long() {
        let s = scratch("keeping");
        let (share, exe) = (s.0.join("share"), s.0.join("rel"));
        // (a working folder of the test's own: the tests run in viewer/, beside the developers' copy of the game)
        let lookup = Lookup { hook: None, game: None, chosen: Some(share.clone()), exe_dir: Some(exe.clone()), manifest: None,
                              work: Some(s.0.join("cwd")) };
        let (choice, store) = (RwLock::new(Some(share.clone())), RwLock::new(None));
        // (the run starts with no copy in the chosen folder, and takes the older one beside the exe)
        touch(&exe.join("game/data").join(KEY));
        assert_eq!(found_in(&lookup, &store).unwrap().source, Source::Exe);
        // (a copy put in the chosen folder: the kept answer is given, with nothing looked at)
        touch(&share.join("data").join(KEY));
        assert_eq!(found_in(&lookup, &store).unwrap().source, Source::Exe, "kept");
        // (the setup chooses that folder, the one it had: the next ask looks, and finds the copy there)
        choose_in(&choice, &store, Some(share.clone()));
        assert_eq!(found_in(&lookup, &store).unwrap().source, Source::Chosen, "looked again");
        // (another lookup's ask looks for itself)
        let other = Lookup { chosen: None, ..lookup.clone() };
        assert_eq!(found_in(&other, &store).unwrap().source, Source::Exe, "another lookup");
        // (a look that finds nothing leaves the answer kept: its copy taken away, it is still given)
        let nowhere = Lookup { chosen: None, exe_dir: Some(s.0.join("nowhere")), ..lookup.clone() };
        assert!(look_in(&nowhere, &store).is_err());
        std::fs::remove_file(exe.join("game/data").join(KEY)).unwrap();
        assert_eq!(found_in(&other, &store).unwrap().source, Source::Exe, "not undone");
    }

    /// The parts of a found copy: none missing for a whole one, each said when it isn't there, the
    /// levels when common.tgz is the only archive.
    #[test]
    fn the_gaps() {
        let s = scratch("gaps");
        let data = s.0.join("game/data");
        touch(&data.join(KEY));
        let names = |v: Vec<Part>| v.iter().map(|p| p.name).collect::<Vec<_>>();
        assert_eq!(names(gaps(&data)), ["default.xbe", "data\\sounds\\", "data\\ml-sounds\\en\\", LEVELS.name]);
        touch(&s.0.join("game/default.xbe"));
        touch(&data.join("sounds/sdm_e34.xwb"));
        touch(&data.join("ml-sounds/en/common-en.tgz"));
        assert_eq!(names(gaps(&data)), [LEVELS.name]);
        touch(&data.join("sdm_e34.tgz"));
        assert!(gaps(&data).is_empty());
    }

    /// A folder that's there and didn't read: the message names it and the error's words.
    #[test]
    fn unreadable() {
        let t = Trouble::Unreadable { data: "X/data".into(), error: "common.tgz: not a gzip file".into() };
        let lines = t.lines(None);
        assert!(lines[0].1.contains("can't read"));
        assert!(lines.iter().any(|(k, s)| *k == Kind::Path && *s == shown(Path::new("X/data"))));
        assert!(lines.iter().any(|(k, s)| *k == Kind::Note && s.contains("not a gzip file")));
    }

    /// BF_GAME_DIR names the player's copy's folder in place of `game` beside the exe: the second place
    /// (its data and converted folders), the folder the message names, `home`.
    #[test]
    fn the_game_hook() {
        let s = scratch("game_hook");
        let game = s.0.join("scratch/game");
        let exe = s.0.join("rel");
        touch(&exe.join("game/data").join(KEY));
        let l = Lookup { hook: None, game: Some(game.clone()), chosen: None, exe_dir: Some(exe.clone()), manifest: None, work: Some(s.0.join("cwd")) };
        assert_eq!(l.home(), Some(game.clone()));
        let p = l.places();
        assert_eq!((p[0].source, &p[0].data, &p[0].converted[0]), (Source::Game, &game.join(DATA), &game.join(CONVERTED)));
        assert!(!p.iter().any(|p| p.source == Source::Exe), "the exe's own `game` isn't looked in");
        let m = l.find().unwrap_err();
        assert_eq!(m.expected, game.join(DATA));
        assert!(Trouble::Missing(m).lines(None).iter().any(|(k, t)| *k == Kind::Place && t.ends_with("(BF_GAME_DIR)")));
        touch(&game.join("data").join(KEY));
        assert_eq!(l.find().unwrap(), game.join(DATA));
        // (BF_DATA_DIR still over it)
        let hooked = Lookup { hook: Some(exe.join("game/data")), ..l.clone() };
        assert_eq!(hooked.find().unwrap(), exe.join("game/data"));
    }

    /// The setup's folder (#801): looked in before `game` beside the exe, and the folder a player's copy
    /// is (`home`) while the setup's default stays the exe's `game` (`default_home`); a copy beside the exe
    /// is found when the setup's folder has none (a drive that isn't plugged in); BF_GAME_DIR stands for
    /// both, so a test that names it reads nothing a player's setup remembered.
    #[test]
    fn the_setups_folder() {
        let s = scratch("chosen");
        let chosen = s.0.join("D/Games/Brute Force");
        let exe = s.0.join("rel");
        let l = Lookup { hook: None, game: None, chosen: Some(chosen.clone()), exe_dir: Some(exe.clone()), manifest: None, work: Some(s.0.join("cwd")) };
        let sources: Vec<Source> = l.places().iter().map(|p| p.source).collect();
        assert_eq!(sources, [Source::Chosen, Source::Exe, Source::WorkingFolder, Source::WorkingFolder]);
        assert_eq!(l.places()[0].converted, [chosen.join(CONVERTED)]);
        assert_eq!((l.home(), l.default_home()), (Some(chosen.clone()), Some(exe.join(GAME))));
        let m = l.find().unwrap_err();
        assert_eq!(m.expected, chosen.join(DATA));
        assert!(Trouble::Missing(m).lines(None).iter().any(|(k, t)| *k == Kind::Place && t.ends_with("(chosen at the setup)")));
        touch(&exe.join("game/data").join(KEY));
        assert_eq!(l.find().unwrap(), exe.join("game").join(DATA), "the exe's copy when the setup's folder has none");
        touch(&chosen.join("data").join(KEY));
        assert_eq!(l.find().unwrap(), chosen.join(DATA), "the setup's folder first");
        let hooked = Lookup { game: Some(s.0.join("t/game")), ..l.clone() };
        assert!(!hooked.places().iter().any(|p| matches!(p.source, Source::Chosen | Source::Exe)));
        assert_eq!((hooked.home(), hooked.default_home()), (Some(s.0.join("t/game")), Some(s.0.join("t/game"))));
        assert!(hooked.find().is_err());
    }

    /// `choose` sets the run's folder, `Lookup::current` reads it, and None (or an empty path) goes back to
    /// the exe's `game`.
    #[test]
    fn choose_sets_the_run_folder() {
        let before = chosen();
        choose(Some(PathBuf::from("X:/chosen")));
        assert_eq!(Lookup::current().chosen, Some(PathBuf::from("X:/chosen")));
        choose(Some(PathBuf::new()));
        assert_eq!(chosen(), None);
        choose(before);
    }

    /// bf_play's message with the import (#763): it leads with the drop on the screen and `--import` on
    /// the console, names the folder the import fills, keeps the copy by hand after it, and the places
    /// looked in for the console; an unreadable copy's offers the import again. The screen's lines are
    /// the font's letters only (U+0020 to U+007E: FiraMono's subset, play_game_files.rs `style`).
    #[test]
    fn with_the_import() {
        let s = scratch("with_import");
        let exe = s.0.join("rel");
        let l = Lookup { hook: None, game: None, chosen: None, exe_dir: Some(exe.clone()), manifest: None, work: Some(s.0.join("cwd")) };
        let target = l.home().unwrap();
        let lines = Trouble::Missing(l.find().unwrap_err()).lines(Some(&target));
        assert_eq!(lines[0], (Kind::Title, "Brute Force Reloaded needs the game's files".to_string()));
        assert_eq!(lines[1], (Kind::Drop, "Drop your Brute Force disc image (.iso) on this window.".to_string()));
        assert!(lines[2].0 == Kind::Console && lines[2].1.contains("--import <image.iso>"), "{lines:?}");
        assert!(lines.iter().any(|(k, t)| *k == Kind::Path && *t == shown(&target)));
        assert!(lines.iter().any(|(k, t)| *k == Kind::Text && t.contains("1.17 GB")));
        assert!(lines.iter().any(|(k, t)| *k == Kind::Note && t.starts_with("Or copy default.xbe")));
        let screen: Vec<&(Kind, String)> = lines.iter().filter(|(k, _)| k.on_screen()).collect();
        assert!(!screen.iter().any(|(k, _)| *k == Kind::Place), "{screen:?}");
        assert!(screen.iter().all(|(_, t)| t.chars().all(|c| (' '..='~').contains(&c))), "{screen:?}");
        assert_eq!(lines.iter().filter(|(k, _)| *k == Kind::Place).count(), 3);
        let broken = Trouble::Unreadable { data: target.join(DATA), error: "invalid gzip header".into() }.lines(Some(&target));
        assert!(broken.iter().any(|(k, t)| *k == Kind::Drop && t.starts_with("Drop your Brute Force disc image")));
        assert!(broken.iter().any(|(k, t)| *k == Kind::Console && t.contains("--import")));
        assert!(!Trouble::Unreadable { data: target.join(DATA), error: "x".into() }.lines(None).iter().any(|(k, _)| *k == Kind::Drop));
    }
}
