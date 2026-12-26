//! The conversion of the disc's movies, the import's last part (#764, of the release epic #44;
//! viewer/docs/import.md "The movies"). Reloaded can't play Bink, so ffmpeg turns each of the disc's
//! movies (`data\movies\*.bik`, 40 on the PAL disc) into JPEG frames and a stereo `audio.wav`, once,
//! into `game\converted\movies\<name>\` beside the exe, where the front end and the briefings find
//! them (game_dir.rs `converted`; play_menu.rs, play_briefing.rs). A player has no Python, so bf_play
//! runs the conversion itself; a developer runs `tools/convert_movies.py` into `decompiled\movies\`.
//!
//! **The same conversion as `tools/convert_movies.py`** (the product owner's narrowing of #764): the
//! recipe by the movie's name (`recipe`, `args`: menuBack at 15 frames a second with no sound; credits
//! and end-mission at 30 with track 0; the rest at 30 with tracks 0, 1, 2 and 3 mixed to stereo), the
//! folders' names (`names`: as the campaign list names the movie, else the disc's name), the frames a
//! whole folder has (`Bink::expected`, `complete`), each folder made under a temporary name
//! (`.<name>.part`) and renamed when whole, and a whole folder skipped (`plan`), so an import that was
//! stopped goes on from the movies it hadn't finished. What differs is how ffmpeg is found and run.
//!
//! **ffmpeg** (`find`): Reloaded doesn't include it (the product owner's decision, #764). It is
//! `BF_FFMPEG`, then `ffmpeg.exe` beside the exe, then on PATH, then on the PATH Windows has now (the
//! registry's) or in winget's Links folder (`fresh_places`: one winget has just installed is found
//! without starting Reloaded again), looked for only once the plan has a movie to convert
//! (`run_with`), and refused when older than the recipe needs (`NEEDS`). Without it the import still
//! puts the files in and says how to get it (`NoFfmpeg::lines`: winget's `Gyan.FFmpeg`, or
//! ffmpeg.org, then the image dropped again); the menu then plays on black, and the movies are left
//! out (play_menu.rs and play_briefing.rs go on without a movie that isn't there).
//!
//! **The movies are read where the import read the disc** (`convert_one`): from an image through
//! ffmpeg's `subfile` protocol, the movie's bytes in the image (`Disc::at`; leads.md §3.5: ffmpeg 7.1
//! decoded the PAL disc's movies that way), or, for an ffmpeg built without `subfile`, from a
//! temporary `.<name>.bik.part` copied out first; from a folder the disc was copied into, as files.
//!
//! **ffmpeg runs without a window** (`CREATE_NO_WINDOW`: the release has no console, #765), its
//! progress read from `-progress pipe:1` (the frames written, against `Bink::expected`). `stop` (Esc,
//! the window closed: play_import.rs `Running`) kills it within `POLL`, and its temporary folder is
//! taken away; it runs in a job object that the system closes when Reloaded's process ends however it
//! ends, which kills it too (`job`). A temporary folder is never a movie's: only a whole one is
//! renamed to the movie's name.

use std::collections::{HashMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use crate::bf::archive::Archive;
use crate::bf::bxml::{self, SchemaSet};
use crate::bf::hash::h;
use crate::bf::xdvdfs::safe_name;
use crate::game_dir::{self, Kind, CONVERTED, DATA, KEY};
use crate::import::{self, gb, grouped, Disc, Item};

/// `BF_FFMPEG=<path>`: the ffmpeg to convert with, over the other places (`find`); a path that isn't
/// there is said so, and no other is looked for (as BF_DATA_DIR names its folder, game_dir.rs). Empty
/// is unset. tools/convert_movies.py reads it too.
pub const FFMPEG_HOOK: &str = "BF_FFMPEG";
/// ffmpeg's program, beside the exe and on PATH (Windows only for the first release, #763).
pub const FFMPEG: &str = if cfg!(windows) { "ffmpeg.exe" } else { "ffmpeg" };
/// winget's id of ffmpeg, which the message without it names: Gyan Doshi's full build (`winget show
/// --id Gyan.FFmpeg --exact`, 2026-12-13: version 9.1, GPL-3.0; the imageio-ffmpeg build the leads
/// decoded the movies with, 7.1, is his "essentials" build).
pub const WINGET_ID: &str = "Gyan.FFmpeg";
/// The converted movies' folder, under game_dir.rs `CONVERTED` (Reloaded's own, #762).
pub const MOVIES: &str = "movies";
/// A converted movie's sound, beside its frames (play_menu.rs and play_briefing.rs read it).
pub const AUDIO: &str = "audio.wav";
/// The disc's movies: `data\movies`, the 29.97 frames a second set (never `data\movies-pal`, the 25 a
/// second copies a PAL console plays, FUN_001e8160: leads.md §2.3).
const DISC_MOVIES: &str = "data/movies";
/// The campaign list, in common.tgz, whose `bink-file` attributes name the movies the briefings play
/// (bf/character.rs `campaign_movies`): the folders are named as it names them (`names`).
const CAMPAIGN: &str = "campaign-bf.xmb";
/// The movie with no sound, made at 15 frames a second (play_menu.rs `MOVIE_FPS`, the menu's
/// background) and JPEG quality 4: convert_movies.py's `SILENT`, by its name in lower case.
const SILENT: [&str; 1] = ["menuback"];
/// The movies with track 0 alone, which is their sound (leads.md §3.5: the Bink headers):
/// convert_movies.py's `SINGLE_TRACK`.
const SINGLE_TRACK: [&str; 2] = ["credits", "end-mission"];
/// The movies converted first, so an import stopped early has what every start shows: the menu's
/// background and the opening movies (play_menu.rs `OPENING`); the rest in the disc's order. Reloaded's
/// own order (convert_movies.py runs four at once, in name order).
const FIRST: [&str; 4] = ["menuback", "mgs_logo_final", "da_logo_final1", "intro_montage"];
/// The four-track mix to stereo (menu.md "Starting up", convert_movies.py's `MIX`): track 0 the front
/// pair, 3 the centre (English: FUN_00178090), 1 the low channel at -6 dB, 2 the rear pair, the centre
/// and rears at -3 dB, as FUN_001781c0 routes them to the speakers; picked by their Bink id (`0:i:N`).
const MIX: &str = "[0:i:0]aresample=44100,aformat=channel_layouts=stereo[f];\
                   [0:i:3]aresample=44100,aformat=channel_layouts=stereo,volume=0.707[c];\
                   [0:i:1]aresample=44100,aformat=channel_layouts=stereo,volume=0.5[e];\
                   [0:i:2]aresample=44100,aformat=channel_layouts=stereo,volume=0.707[s];\
                   [f][c][e][s]amix=inputs=4:normalize=0,alimiter=limit=0.95:level=0[out]";
/// The single-track movies' sound: track 0 to stereo (convert_movies.py's `track0`).
const TRACK0: &str = "[0:a:0]aresample=44100,aformat=channel_layouts=stereo[out]";
/// What a temporary file or folder is called until it is whole (the import's `.part`, import.rs; the
/// Game Demos launcher's too, demos.rs).
pub(crate) const PART: &str = "part";
/// The bytes of converted movie a second of film makes, for the room check (`plan`): a fit, from the
/// 40 movies convert_movies.py made of the PAL disc (1,450 MB for 1,998 s: 0.73 MB a second; the
/// densest, M02_CS2, 1.21), rounded up for the drive's clusters. The Game Demos launcher's videos are
/// estimated with it too (demos.rs: they made 411 MB for 657 s, 0.63 MB a second).
pub(crate) const BYTES_PER_SECOND: f64 = 800_000.0;
/// What the conversion leaves free on the drive beyond its estimate (import.rs's `MARGIN`).
pub(crate) const MARGIN: u64 = 64 << 20;
/// How often the conversion looks at `stop` and ffmpeg's progress (Reloaded's own): a stop kills
/// ffmpeg within this.
const POLL: Duration = Duration::from_millis(100);
/// How long `find`'s two questions to ffmpeg (`-version`, `-protocols`) may take before it is taken
/// for one that doesn't run (Reloaded's own: they answer in a tenth of a second).
const PROBE_TIME: Duration = Duration::from_secs(20);
/// How much of a movie is copied at a time when it is copied out of the image first (import.rs's
/// `CHUNK`).
const CHUNK: usize = 4 << 20;
/// The most of ffmpeg's error output kept for the message (its last lines).
const ERROR_TAIL: usize = 2000;
/// `CREATE_NO_WINDOW` (the process creation flag): ffmpeg is a console program, and Reloaded's release
/// has no console (#765), so without it each ffmpeg would open a window of its own.
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// A Bink 1 movie's header, what the conversion needs of it (leads.md §3.5, `todo/44-release/
/// bink_head.py`: the signature `BIK` and its revision, then ten u32: the file's size, the frames at
/// +8, the largest frame, a flag, the width and height, the frame rate's numerator at +28 and
/// denominator at +32, the video flags, the audio tracks).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Bink {
    /// the movie's frames
    pub frames: u32,
    /// its frame rate's numerator (2997 on the PAL disc)
    pub rate: u32,
    /// and denominator (100: 29.97 frames a second)
    pub scale: u32,
}

/// The header's bytes `bink` reads (demos.rs reads a video's first bytes so too).
pub(crate) const HEAD: u64 = 44;

/// The most frames a movie may have (Reloaded's own bound, #764's review: a header past it isn't taken
/// for a movie, so nothing summed of it can overflow): over 9 hours at 29.97 frames a second. The PAL
/// disc's longest, the credits, has 4,500.
const MOST_FRAMES: u32 = 1_000_000;
/// The frame rates a movie may have, frames a second (Reloaded's own bound: the PAL disc's are all
/// 2997/100, 29.97).
const RATES: std::ops::RangeInclusive<f64> = 1.0..=240.0;

/// A Bink 1 header (`Bink`), or None for anything else: no frames or more than `MOST_FRAMES`, a rate
/// outside `RATES`.
pub fn bink(head: &[u8]) -> Option<Bink> {
    if head.len() < HEAD as usize || &head[..3] != b"BIK" {
        return None;
    }
    let at = |o: usize| u32::from_le_bytes([head[o], head[o + 1], head[o + 2], head[o + 3]]);
    let b = Bink { frames: at(8), rate: at(28), scale: at(32) };
    (b.scale > 0 && RATES.contains(&(b.rate as f64 / b.scale as f64)) && (1..=MOST_FRAMES).contains(&b.frames)).then_some(b)
}

impl Bink {
    /// Its length in seconds.
    pub fn seconds(&self) -> f64 {
        self.frames as f64 * self.scale as f64 / self.rate.max(1) as f64
    }

    /// The frames ffmpeg's `fps=<fps>` makes of it, at least 1: its length times `fps`, rounded
    /// (convert_movies.py's `expected_frames`; the 40 folders it made of the PAL disc have these, none
    /// at a half, where Python's round and this one would part). Worked in u128, so no header
    /// overflows it.
    pub fn expected(&self, fps: u32) -> u64 {
        let (n, d) = (self.frames as u128 * self.scale as u128 * fps as u128, self.rate.max(1) as u128);
        u64::try_from((2 * n + d) / (2 * d)).unwrap_or(u64::MAX).max(1)
    }
}

/// A movie's sound, by its recipe.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sound {
    /// none (the menu's background)
    None,
    /// track 0 to stereo (`TRACK0`)
    Track0,
    /// the four tracks mixed to stereo (`MIX`)
    Mix,
}

/// How a movie is converted: its frames a second, its JPEG quality (`-q:v`), its sound.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Recipe {
    /// frames a second (play_menu.rs `MOVIE_FPS` 15 for the menu's background, `OPENING_FPS` and
    /// play_briefing.rs `MOVIE_FPS` 30 for the others)
    pub fps: u32,
    /// the JPEG quality (`-q:v`, lower is better: 4 for the background, 5 for the others; menu.md's
    /// commands)
    pub quality: u32,
    /// its sound
    pub sound: Sound,
}

/// The recipe of the disc's movie `stem` (its file's name without `.bik`, in any case), as
/// convert_movies.py's `recipe`.
pub fn recipe(stem: &str) -> Recipe {
    let low = stem.to_ascii_lowercase();
    if SILENT.contains(&low.as_str()) {
        Recipe { fps: 15, quality: 4, sound: Sound::None }
    } else if SINGLE_TRACK.contains(&low.as_str()) {
        Recipe { fps: 30, quality: 5, sound: Sound::Track0 }
    } else {
        Recipe { fps: 30, quality: 5, sound: Sound::Mix }
    }
}

/// A path for ffmpeg's image2 output: its `%` doubled (image2 reads `%` as the frame number's place,
/// anywhere in the path), then the frames' `%04d.jpg` (play_menu.rs `movie_files` sorts them by name:
/// 4500 frames at the most, the credits; the Game Demos launcher's videos too, demos.rs).
pub(crate) fn frames_pattern(dir: &Path) -> OsString {
    let mut out = OsString::from(dir.as_os_str().to_string_lossy().replace('%', "%%"));
    out.push(std::path::MAIN_SEPARATOR_STR);
    out.push("%04d.jpg");
    out
}

/// ffmpeg's arguments for a movie of `recipe` read from `input`, into the folder `dir`: convert_movies.py's
/// command (the frames, then the sound), with `-nostats -progress pipe:1` for the progress (`convert_one`).
/// The frames and the sound come out of one run: with the same ffmpeg the bytes are the two runs'
/// menu.md wrote (MGS_Logo_Final: 300 frames and its audio.wav, identical).
pub fn args(recipe: Recipe, input: &OsStr, dir: &Path) -> Vec<OsString> {
    let mut a: Vec<OsString> = ["-hide_banner", "-loglevel", "error", "-nostdin", "-nostats", "-progress", "pipe:1", "-y", "-i"]
        .iter().map(OsString::from).collect();
    a.push(input.to_os_string());
    let fps = format!("fps={}", recipe.fps);
    let quality = recipe.quality.to_string();
    a.extend(["-map", "0:v:0", "-vf", fps.as_str(), "-q:v", quality.as_str()].iter().map(OsString::from));
    a.push(frames_pattern(dir));
    let graph = match recipe.sound {
        Sound::None => return a,
        Sound::Track0 => TRACK0,
        Sound::Mix => MIX,
    };
    a.extend(["-filter_complex", graph, "-map", "[out]", "-ac", "2", "-ar", "44100"].iter().map(OsString::from));
    a.push(dir.join(AUDIO).into_os_string());
    a
}

/// ffmpeg's input for the bytes `start` to `end` of the image `image`: its `subfile` protocol (leads.md
/// §3.5), the image named through `file:` so no part of its path is read as another protocol's.
pub fn subfile(image: &Path, start: u64, end: u64) -> OsString {
    let mut s = OsString::from(format!("subfile,,start,{start},end,{end},,:file:"));
    s.push(image.as_os_str());
    s
}

/// Whether the folder `dir` is a whole movie: `expected` frames, and its audio.wav when the movie has
/// sound (convert_movies.py's `complete`).
pub fn complete(dir: &Path, expected: u64, sound: bool) -> bool {
    let Ok(entries) = fs::read_dir(dir) else { return false };
    let mut frames = 0u64;
    let mut audio = false;
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().to_ascii_lowercase();
        if name.ends_with(".jpg") {
            frames += 1;
        } else if name == AUDIO {
            audio = e.metadata().is_ok_and(|m| m.is_file() && m.len() > 0);
        }
    }
    frames == expected && (audio || !sound)
}

/// The movies' folder names as the campaign list names them (convert_movies.py's `campaign_names`):
/// each `bink-file` of common.tgz's campaign-bf.xmb without `.bik`, by its name in lower case (`mb01`
/// for the disc's `MB01.bik`, `hawk_intro_final` ...), read from the data folder `data` (the import's,
/// whole by then). A movie the list doesn't name keeps the disc's name.
pub fn names(data: &Path) -> Result<HashMap<String, String>, String> {
    let ar = Archive::open(&data.join(KEY), |n| n.ends_with(".xsb") || n == CAMPAIGN)?;
    let mut schemas = SchemaSet::default();
    for n in ar.find("", ".xsb") {
        if let Some(d) = ar.get(&n) {
            schemas.add(d).map_err(|e| format!("{n}: {e}"))?;
        }
    }
    let list = ar.get(CAMPAIGN).ok_or_else(|| format!("no {CAMPAIGN} in {KEY}"))?;
    let root = bxml::parse(list, &schemas).map_err(|e| format!("{CAMPAIGN}: {e}"))?;
    let mut out = HashMap::new();
    for e in root.walk() {
        if let Some(file) = e.attr(h("bink-file")).and_then(|v| v.as_str()) {
            let stem = stem_of(file);
            out.insert(stem.to_ascii_lowercase(), stem.to_string());
        }
    }
    Ok(out)
}

/// A movie's file name without its `.bik`, in any case. Its last bytes are compared, not sliced as a
/// string, so a name with a letter beyond ASCII is just a name (#764's review: `naïves` panicked).
fn stem_of(file: &str) -> &str {
    let b = file.as_bytes();
    if b.len() > 4 && b[b.len() - 4..].eq_ignore_ascii_case(b".bik") { &file[..file.len() - 4] } else { file }
}

/// A movie to convert: its folder's name, the disc's file, its header and recipe.
#[derive(Clone, PartialEq, Debug)]
pub struct Movie {
    /// its folder's name (`names`)
    pub name: String,
    /// the disc's file
    pub item: Item,
    /// its Bink header
    pub bink: Bink,
    /// how it's converted (`recipe`, by the disc's name)
    pub recipe: Recipe,
    /// the frames its folder has when whole (`Bink::expected`)
    pub frames: u64,
}

/// What the conversion will do (`plan`).
#[derive(Clone, PartialEq, Debug)]
pub struct Plan {
    /// the folder the movies go in: `<game>\converted\movies`
    pub dir: PathBuf,
    /// the movies to convert, in order (`FIRST`, then the disc's order)
    pub convert: Vec<Movie>,
    /// the movies whose folders are whole already
    pub kept: Vec<String>,
    /// the disc's `.bik` files that can't be converted, and why
    pub left_out: Vec<(String, String)>,
    /// the seconds of film to convert
    pub seconds: f64,
    /// the bytes they need, about (`BYTES_PER_SECOND`)
    pub need: u64,
    /// the free bytes on the folder's drive, if the system says
    pub free: Option<u64>,
}

impl Plan {
    /// What the conversion is to do, in a line.
    pub fn line(&self) -> String {
        if self.convert.is_empty() {
            return format!("All {} movies are there already: nothing to convert.", self.kept.len());
        }
        let free = self.free.map_or(String::new(), |f| format!("; {} free on the drive", gb(f)));
        format!("{} movies to convert ({:.0} min of film, about {}), {} there already{free}.", self.convert.len(), self.seconds / 60.0, gb(self.need),
                self.kept.len())
    }
}

/// Whether the disc's path `path` is one of the movies the import converts (a `.bik` file in
/// `DISC_MOVIES`, in any case): what `plan` takes of the disc, and what `import::check` counts to say
/// whether a source has any (#840: a copy Reloaded made has none).
pub fn is_disc_movie(path: &str) -> bool {
    let (folder, file) = path.rsplit_once('/').unwrap_or(("", path));
    folder.eq_ignore_ascii_case(DISC_MOVIES) && stem_of(file).len() < file.len()
}

/// The disc's movies (`DISC_MOVIES`'s `.bik` files) and what to do with each in `<game>\converted\movies`:
/// a whole folder kept (`complete`), the rest converted, a file whose header isn't Bink 1's, or whose
/// folder's name can't be one (bf/xdvdfs.rs `safe_name`, #763's rule for anything the import writes),
/// left out. `names` names the folders (`names`).
pub fn plan(disc: &mut Disc, game: &Path, names: &HashMap<String, String>) -> Plan {
    let dir = game.join(CONVERTED).join(MOVIES);
    let mut convert = Vec::new();
    let mut kept = Vec::new();
    let mut left_out = Vec::new();
    let mut seen = HashSet::new();
    let files: Vec<Item> = disc.tree.iter().filter(|i| !i.dir && is_disc_movie(&i.path)).cloned().collect();
    for item in files {
        let file = item.path.rsplit_once('/').map_or(item.path.as_str(), |(_, f)| f);
        let stem = stem_of(file).to_string();
        let name = names.get(&stem.to_ascii_lowercase()).cloned().unwrap_or_else(|| stem.clone());
        if !safe_name(&name) || !safe_name(&temp_name(&name)) {
            left_out.push((stem, "its name can't be a folder's".into()));
            continue;
        }
        if !seen.insert(name.to_ascii_lowercase()) {
            continue;
        }
        let mut head = Vec::new();
        let read = disc.stream(&item).and_then(|r| r.take(HEAD).read_to_end(&mut head));
        let Some(bink) = read.ok().and_then(|_| bink(&head)) else {
            left_out.push((name, "it isn't a Bink 1 movie".into()));
            continue;
        };
        let recipe = recipe(&stem);
        let frames = bink.expected(recipe.fps);
        if complete(&dir.join(&name), frames, recipe.sound != Sound::None) {
            kept.push(name);
        } else {
            convert.push(Movie { name, item, bink, recipe, frames });
        }
    }
    let rank = |m: &Movie| {
        let stem = stem_of(m.item.path.rsplit('/').next().unwrap_or_default()).to_ascii_lowercase();
        FIRST.iter().position(|f| *f == stem).unwrap_or(FIRST.len())
    };
    convert.sort_by_key(|m| (rank(m), m.item.sector, m.name.to_ascii_lowercase()));
    let seconds: f64 = convert.iter().map(|m| m.bink.seconds()).sum();
    let need = (seconds * BYTES_PER_SECOND) as u64;
    let free = if convert.is_empty() { None } else { import::free_space(&dir) };
    Plan { dir, convert, kept, left_out, seconds, need, free }
}

/// A movie's temporary folder's name while ffmpeg writes it (convert_movies.py's `.<name>.part`).
fn temp_name(name: &str) -> String {
    format!(".{name}.{PART}")
}

/// The movies' folders in `dir` (`Plan::dir`) when the source has no movies to match them to
/// (`Failure::NoMovies`): every folder but a temporary one (`temp_name`), as a folder is given a
/// movie's name only when it is whole.
fn there_already(dir: &Path) -> usize {
    let Ok(entries) = fs::read_dir(dir) else { return 0 };
    entries.flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_dir()) && !e.file_name().to_string_lossy().starts_with('.')).count()
}

/// Where ffmpeg was found (`find`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Found {
    /// BF_FFMPEG names it
    Hook,
    /// beside the exe
    BesideExe,
    /// in a folder on PATH, Reloaded's own (the one it started with)
    OnPath,
    /// in a folder on the system's Path as Windows has it now (`fresh_places`)
    SystemPath,
    /// in a folder on the user's Path as Windows has it now (`fresh_places`)
    UserPath,
    /// in winget's Links folder (`fresh_places`)
    WingetLinks,
}

impl Found {
    /// How the messages say where it was found.
    pub fn says(self) -> &'static str {
        match self {
            Found::Hook => "BF_FFMPEG",
            Found::BesideExe => "beside the exe",
            Found::OnPath => "on PATH",
            Found::SystemPath => "on the system's PATH",
            Found::UserPath => "on the user's PATH",
            Found::WingetLinks => "in winget's Links folder",
        }
    }
}

/// The ffmpeg the conversion runs (`find`).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Ffmpeg {
    /// its program
    pub path: PathBuf,
    /// where it was found
    pub found: Found,
    /// its version, as `ffmpeg -version` says it ("7.1-essentials_build-www.gyan.dev")
    pub version: String,
    /// whether it reads the `subfile` protocol (`-protocols`' inputs): the movies are read straight
    /// out of an image then, else copied out of it first
    pub subfile: bool,
}

/// What the game lacks without the movies, the message's last line when none of them is there
/// (`Missing::without`, `Failure::NoMovies`): play_menu.rs and play_briefing.rs go on without them.
const WITHOUT: &str = "Without them the menu plays on black, and the opening movies, the credits and the briefings are left out.";
/// `WITHOUT` when the Game Demos launcher waits for ffmpeg too (#790): the title leaves DEMOS out
/// without it (play_menu.rs, as the game's own title does without the launcher: 0xf8a6f).
const WITHOUT_ALL: &str = "Without them the menu plays on black, and the opening movies, the credits, the briefings and the title's DEMOS are left out.";

/// What is left to convert when there's no ffmpeg: how many of the disc's movies have no whole folder
/// (#764's review: an import after one that converted some says how many are left, and what the game
/// lacks without them only when none is there), and whether the Game Demos launcher waits for it too
/// (#790: one message says both, demos.rs).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Missing {
    /// the movies without a whole folder (`Plan::convert`)
    pub missing: usize,
    /// the disc's movies (`Plan::convert` and `Plan::kept`; a file that isn't a movie aside)
    pub movies: usize,
    /// whether the Game Demos launcher waits for ffmpeg too (demos.rs `Outcome::NoFfmpeg`)
    pub launcher: bool,
}

impl Missing {
    /// The message's subject: "The movies weren't converted" when none of them is there, else "2 of the
    /// 40 movies weren't converted" ("1 of the 40 movies wasn't"); "... and the Game Demos launcher
    /// weren't converted" with the launcher, "The Game Demos launcher wasn't converted" for it alone.
    fn not_converted(self) -> String {
        let movies = match self.missing {
            0 => return "The Game Demos launcher wasn't converted".into(),
            n if n >= self.movies => "The movies".to_string(),
            n => format!("{n} of the {} movies", self.movies),
        };
        match self.launcher {
            true => format!("{movies} and the Game Demos launcher weren't converted"),
            false if self.missing == 1 && self.movies > 1 => format!("{movies} wasn't converted"),
            false => format!("{movies} weren't converted"),
        }
    }

    /// What an import converts once ffmpeg is there: "the movies", "the movies and the Game Demos
    /// launcher", "the Game Demos launcher".
    fn what(self) -> &'static str {
        match (self.missing, self.launcher) {
            (0, _) => "the Game Demos launcher",
            (_, true) => "the movies and the Game Demos launcher",
            (_, false) => "the movies",
        }
    }

    /// The message's last line: what the game lacks (`WITHOUT`, `WITHOUT_ALL`) when none of the movies is
    /// there, else that it goes on without the ones left, and without DEMOS when the launcher waits too.
    fn without(self) -> String {
        let demos = if self.launcher { ", and the title's DEMOS is left out" } else { "" };
        match self.missing {
            0 => "Until then the title's DEMOS is left out.".into(),
            n if n >= self.movies => if self.launcher { WITHOUT_ALL } else { WITHOUT }.into(),
            1 => format!("Until then the game goes on without it{demos}."),
            _ => format!("Until then the game goes on without them{demos}."),
        }
    }
}

/// Why there's no ffmpeg to convert with (`find`).
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum NoFfmpeg {
    /// BF_FFMPEG names a file that isn't there
    Named(PathBuf),
    /// none beside the exe (its folder, if the system says), on PATH, or on the PATH Windows has now
    /// (`fresh_places`)
    NotFound(Option<PathBuf>),
    /// one was found and didn't run as ffmpeg: its path and what went wrong
    Broken { path: PathBuf, error: String },
    /// one was found older than the recipe needs (`NEEDS`, which has no version: #764's review): its
    /// path, its version, and the option its filter lacks ("amix's normalize")
    TooOld { path: PathBuf, version: String, lack: String },
}

impl NoFfmpeg {
    /// The message: that the movies weren't converted, and how to get ffmpeg and convert them
    /// (Reloaded's own words, #764: winget's id, or ffmpeg.org's build beside the exe; then the image
    /// again, which copies nothing and converts the movies, `plan`). `screen`: for the import's screen,
    /// where the image is dropped on its window again (play_game_files.rs `take_drop` takes a drop
    /// after an import that left the movies out), else the console's. Either finds an ffmpeg winget
    /// has just installed, `find` reading the PATH Windows has now (`fresh_places`); a new start
    /// (closing the window, a new command prompt) is the fallback for when the message comes back
    /// (the product owner's decision on #764's review). `missing`: how many movies are left, which the
    /// first line and the last say (#764's review), and whether the Game Demos launcher waits too (#790).
    pub fn lines(&self, screen: bool, missing: Missing) -> Vec<(Kind, String)> {
        let mut out = Vec::new();
        let subject = missing.not_converted();
        let exe = game_dir::exe_name();
        let beside = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf));
        match self {
            NoFfmpeg::Named(path) => {
                out.push((Kind::Warn, format!("{subject}: {FFMPEG_HOOK} names an ffmpeg that isn't there:")));
                out.push((Kind::Path, game_dir::shown(path)));
            }
            NoFfmpeg::NotFound(_) => {
                out.push((Kind::Warn, format!("{subject}: that needs ffmpeg, a free program Reloaded doesn't include.")));
            }
            NoFfmpeg::Broken { path, error } => {
                out.push((Kind::Warn, format!("{subject}: the ffmpeg found didn't run:")));
                out.push((Kind::Path, game_dir::shown(path)));
                out.push((Kind::Note, error.clone()));
            }
            NoFfmpeg::TooOld { path, version, lack } => {
                out.push((Kind::Warn, format!("{subject}: the ffmpeg found ({version}) is too old for them:")));
                out.push((Kind::Path, game_dir::shown(path)));
                out.push((Kind::Note, format!("it has no {lack}")));
            }
        }
        out.push((Kind::Text, "To get ffmpeg, run this in a command prompt (winget comes with Windows):".into()));
        out.push((Kind::Path, format!("winget install {WINGET_ID}")));
        let folder = match self {
            NoFfmpeg::NotFound(Some(dir)) => Some(dir.clone()),
            _ => beside,
        };
        out.push((Kind::Text, format!("or download a Windows build from ffmpeg.org and put its {FFMPEG} beside {exe}{}", if folder.is_some() { ", in:" } else { "." })));
        if let Some(dir) = folder {
            out.push((Kind::Path, game_dir::shown(&dir)));
        }
        let what = missing.what();
        out.push((Kind::Text, if screen {
            format!("Then drop the disc image on this window again: Reloaded converts {what}, and copies nothing it has already. \
                     If this message comes back, close the window and drop the image on {exe}.")
        } else {
            format!("Then drop the disc image on {exe}, or run {exe} --import again: Reloaded converts {what}, and copies nothing it has already. \
                     If this message comes back, run it from a new command prompt.")
        }));
        out.push((Kind::Note, missing.without()));
        out
    }
}

/// The ffmpeg to convert with: BF_FFMPEG's, else `ffmpeg.exe` beside the exe, else on PATH, else on
/// the PATH Windows has now or in winget's Links folder (`locate`, `fresh_places`), asked its version,
/// whether it reads `subfile` and whether it is new enough (`probe`); or why there's none. `stop` ends
/// its questions (they are killed, and what comes back is a `Broken` the caller looks past, `run`).
pub fn find(stop: &AtomicBool) -> Result<Ffmpeg, NoFfmpeg> {
    let hook = std::env::var_os(FFMPEG_HOOK).filter(|v| !v.is_empty()).map(PathBuf::from);
    let exe_dir = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf));
    let (path, found) = locate(hook.as_deref(), exe_dir.as_deref(), std::env::var_os("PATH").as_deref(), fresh_places)?;
    probe(path, found, stop)
}

/// ffmpeg looked for once in an import (#790): the movies' conversion and the Game Demos launcher's
/// (demos.rs) both need it, and the second asks this, so its questions aren't put twice. The answer is
/// kept unless a stop cut the questions short.
#[derive(Default)]
pub struct Once(Option<Result<Ffmpeg, NoFfmpeg>>);

impl Once {
    /// `find`'s answer, the first time; the same answer after.
    pub fn find(&mut self, stop: &AtomicBool) -> Result<Ffmpeg, NoFfmpeg> {
        if let Some(found) = &self.0 {
            return found.clone();
        }
        let found = find(stop);
        if !stop.load(Ordering::Relaxed) {
            self.0 = Some(found.clone());
        }
        found
    }
}

/// Where ffmpeg is (the product owner's order, #764): `hook` (BF_FFMPEG) when it's set, that file only;
/// else `FFMPEG` in `exe_dir`; else in the first folder of `path` (PATH, Reloaded's own) that has it;
/// else in the first of `fresh`'s folders that has it (`fresh_places`, asked only then).
pub fn locate(hook: Option<&Path>, exe_dir: Option<&Path>, path: Option<&OsStr>, fresh: impl FnOnce() -> Vec<(PathBuf, Found)>) -> Result<(PathBuf, Found), NoFfmpeg> {
    if let Some(named) = hook {
        return if named.is_file() { Ok((named.to_path_buf(), Found::Hook)) } else { Err(NoFfmpeg::Named(named.to_path_buf())) };
    }
    if let Some(dir) = exe_dir {
        let beside = dir.join(FFMPEG);
        if beside.is_file() {
            return Ok((beside, Found::BesideExe));
        }
    }
    if let Some(on) = path.into_iter().flat_map(std::env::split_paths).map(|d| d.join(FFMPEG)).find(|p| p.is_file()) {
        return Ok((on, Found::OnPath));
    }
    if let Some(on) = fresh().into_iter().map(|(d, found)| (d.join(FFMPEG), found)).find(|(p, _)| p.is_file()) {
        return Ok(on);
    }
    Err(NoFfmpeg::NotFound(exe_dir.map(Path::to_path_buf)))
}

/// winget's Links folder under `%LOCALAPPDATA%`, where `winget install` puts a link to each program it
/// installs for the user (Gyan.FFmpeg's `ffmpeg.exe` among them) and which it adds to the user's Path
/// the first time (the product owner's decision on #764's review, which names it).
const WINGET_LINKS: [&str; 3] = ["Microsoft", "WinGet", "Links"];

/// The folders on the PATH Windows has now, which Reloaded's own PATH (the one it started with) may
/// lack, so an ffmpeg winget has just installed is found without starting Reloaded again (the
/// product owner's decision on #764's review): the system's Path, then the user's, the order Windows
/// puts them in a new program's PATH (`registry::path`: the `Environment` keys, which winget and the
/// system's settings write), a REG_EXPAND_SZ's `%NAME%`s expanded from Reloaded's own environment
/// (`expand`: a name only the registry has is left as it is); then winget's Links folder itself
/// (`WINGET_LINKS`), should its Path entry be missing.
fn fresh_places() -> Vec<(PathBuf, Found)> {
    let var = |name: &str| (!name.is_empty() && !name.contains(['=', '\0'])).then(|| std::env::var(name).ok()).flatten();
    let mut out = Vec::new();
    for (machine, found) in [(true, Found::SystemPath), (false, Found::UserPath)] {
        if let Some((value, expands)) = registry::path(machine) {
            let value = if expands { expand(&value, var) } else { value };
            out.extend(folders(&value).into_iter().map(|d| (d, found)));
        }
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA").filter(|v| !v.is_empty()) {
        out.push((WINGET_LINKS.iter().fold(PathBuf::from(local), |p, part| p.join(part)), Found::WingetLinks));
    }
    out
}

/// `text` with each `%NAME%` that `var` knows replaced by its value, as Windows expands a REG_EXPAND_SZ
/// value (`ExpandEnvironmentStringsW`; checked on this PC through PowerShell's
/// `[Environment]::ExpandEnvironmentVariables`, #764's review): a name `var` doesn't know is left as it
/// is, its closing `%` then opening the next name (`%NOPE%USERNAME%` is `%NOPE` and the user's name);
/// a `%` with no closing one is kept. `var` is asked the name as written (Windows' names are in any
/// case: `std::env::var` finds them so).
fn expand(text: &str, var: impl Fn(&str) -> Option<String>) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('%') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let Some(close) = after.find('%') else {
            out.push_str(&rest[open..]);
            return out;
        };
        let name = &after[..close];
        match var(name) {
            Some(value) => {
                out.push_str(&value);
                rest = &after[close + 1..];
            }
            None => {
                out.push('%');
                out.push_str(name);
                rest = &after[close..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// The folders a Path value names (after `expand`): split at each `;` outside double quotes, the quotes
/// taken out (as std's `split_paths` reads PATH on Windows, which a folder with a `;` in its name needs),
/// the spaces around each trimmed, the empty ones skipped (`;;`, a `;` at the end).
fn folders(value: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut folder = String::new();
    let mut quoted = false;
    for c in value.chars().chain(Some(';')) {
        match c {
            '"' => quoted = !quoted,
            ';' if !quoted => {
                let trimmed = folder.trim();
                if !trimmed.is_empty() {
                    out.push(PathBuf::from(trimmed));
                }
                folder.clear();
            }
            _ => folder.push(c),
        }
    }
    out
}

/// The filter options the recipe uses that an old ffmpeg lacks (#764's review): amix's `normalize` (MIX:
/// the tracks added as they are, not each at a quarter; convert_movies.py needs 4.4 for it) and
/// alimiter's `level` (MIX's `level=0`). Each is asked for (`-h filter=<it>`), so no version number has
/// to be read: a build's names its version as it likes ("7.1-essentials_build-www.gyan.dev",
/// "N-112345-g...").
const NEEDS: [(&str, &str); 2] = [("amix", "normalize"), ("alimiter", "level")];

/// Asks the ffmpeg at `path` its version (`-version`'s first line: "ffmpeg version <it> Copyright ..."),
/// its input protocols (`-protocols`, for `subfile`) and its filters' options (`NEEDS`). One that
/// doesn't answer as ffmpeg is `Broken`, one without the options `TooOld`. `stop` ends the questions
/// (`output`).
fn probe(path: PathBuf, found: Found, stop: &AtomicBool) -> Result<Ffmpeg, NoFfmpeg> {
    let broken = |error: String| NoFfmpeg::Broken { path: path.clone(), error };
    let version_text = output(&path, &["-hide_banner", "-version"], stop).map_err(broken)?;
    let Some(version) = version_text.lines().next().and_then(|l| l.strip_prefix("ffmpeg version ")).and_then(|r| r.split_whitespace().next()) else {
        return Err(broken("it didn't say it is ffmpeg (-version)".into()));
    };
    let protocols = output(&path, &["-hide_banner", "-protocols"], stop).map_err(broken)?;
    let inputs = protocols.split("Output:").next().unwrap_or_default();
    let subfile = inputs.lines().any(|l| l.trim() == "subfile");
    for (filter, option) in NEEDS {
        let help = output(&path, &["-hide_banner", "-h", &format!("filter={filter}")], stop).map_err(broken)?;
        if !has_option(&help, option) {
            return Err(NoFfmpeg::TooOld { path: path.clone(), version: version.to_string(), lack: format!("{filter}'s {option}") });
        }
    }
    Ok(Ffmpeg { path: path.clone(), found, version: version.to_string(), subfile })
}

/// Whether ffmpeg's help on a filter (`-h filter=<it>`: its "AVOptions" table, an option a line, its
/// name first) lists `option`. (An unknown filter's help is one line, "Unknown filter", and it ends
/// well all the same.)
fn has_option(help: &str, option: &str) -> bool {
    help.lines().any(|l| l.split_whitespace().next() == Some(option))
}

/// A command for the program at `path`, without a window of its own (`CREATE_NO_WINDOW`) and with
/// nothing to read on its input.
fn quiet(path: &Path) -> Command {
    let mut c = Command::new(path);
    c.stdin(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(CREATE_NO_WINDOW);
    }
    c
}

/// What the program at `path` writes with `args`, when it ends well within `PROBE_TIME`; else what went
/// wrong. It is killed when it takes longer, or when `stop` is set (Esc, the window closed: #764's
/// review, so a stop isn't held up by a program that hangs).
fn output(path: &Path, args: &[&str], stop: &AtomicBool) -> Result<String, String> {
    let mut child = quiet(path).args(args).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().map_err(|e| e.to_string())?;
    job::adopt(&child);
    let mut out = child.stdout.take().ok_or("no output")?;
    let reader = std::thread::spawn(move || {
        let mut text = Vec::new();
        let _ = out.read_to_end(&mut text);
        String::from_utf8_lossy(&text).into_owned()
    });
    let started = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if started.elapsed() < PROBE_TIME && !stop.load(Ordering::Relaxed) => std::thread::sleep(Duration::from_millis(20)),
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(if stop.load(Ordering::Relaxed) { "stopped".into() } else { format!("it didn't answer in {} s", PROBE_TIME.as_secs()) });
            }
            Err(e) => return Err(e.to_string()),
        }
    };
    let text = reader.join().unwrap_or_default();
    if status.success() { Ok(text) } else { Err(format!("it ended with {status}")) }
}

/// How far the conversion is (`convert`'s calls, as ffmpeg says its progress: about twice a second).
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Progress {
    /// the movie being converted (its folder's name)
    pub name: String,
    /// its place among the movies to convert, from 0
    pub index: usize,
    /// how many there are to convert
    pub movies: usize,
    /// its frames written so far
    pub frame: u64,
    /// its frames when whole
    pub frames: u64,
    /// the frames of the movies before it
    pub done: u64,
    /// the frames of all the movies to convert
    pub total: u64,
}

impl Progress {
    /// How far, from 0 to 1, by the frames.
    pub fn share(&self) -> f32 {
        if self.total == 0 { 1.0 } else { ((self.done + self.frame.min(self.frames)) as f64 / self.total as f64) as f32 }
    }

    /// "mb01, 19 of 40: 1,234 of 3,982 frames (36% of the movies)".
    pub fn line(&self) -> String {
        format!("{}, {} of {}: {} of {} frames ({:.0}% of the movies)", self.name, self.index + 1, self.movies, grouped(self.frame.min(self.frames)),
                grouped(self.frames), self.share() * 100.0)
    }
}

/// What a conversion did (`convert`).
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Summary {
    /// the movies converted
    pub converted: usize,
    /// the movies whose folders were whole already
    pub kept: usize,
    /// the movies that didn't convert, and why (ffmpeg's last words)
    pub failed: Vec<(String, String)>,
    /// the disc's files that couldn't be converted (`Plan::left_out`)
    pub left_out: Vec<(String, String)>,
    /// the files written (frames and sounds)
    pub files: u64,
    /// their bytes
    pub bytes: u64,
    /// how long it took
    pub seconds: f64,
    /// the ffmpeg's version
    pub ffmpeg: String,
}

/// A time in words: "45.2 s", "2 min 31 s".
pub(crate) fn took(seconds: f64) -> String {
    if seconds < 60.0 {
        format!("{seconds:.1} s")
    } else {
        let s = seconds.round() as u64;
        format!("{} min {} s", s / 60, s % 60)
    }
}

impl Summary {
    /// Whether every movie the disc has is converted.
    pub fn complete(&self) -> bool {
        self.failed.is_empty() && self.left_out.is_empty()
    }

    /// What it did, a line each: the movies converted (or that they were there), then any that didn't
    /// convert, a warning, and the files left out: `LISTED` of each at the most, then how many more
    /// (#764's review: 40 failures wouldn't fit the screen).
    pub fn lines(&self) -> Vec<(Kind, String)> {
        let mut out = Vec::new();
        if self.converted == 0 && self.failed.is_empty() {
            out.push((Kind::Text, format!("All {} movies were there already: nothing was converted.", self.kept)));
        } else if self.converted > 0 {
            out.push((Kind::Text, format!("Converted {} movies ({}, {} files) in {} with ffmpeg {}; {} were there already.", self.converted, gb(self.bytes),
                                          grouped(self.files), took(self.seconds), self.ffmpeg, self.kept)));
        }
        if !self.failed.is_empty() {
            out.push((Kind::Warn, format!("{} {} didn't convert, and {} left out (the menu and the briefings go on without them):", self.failed.len(),
                                          if self.failed.len() == 1 { "movie" } else { "movies" }, if self.failed.len() == 1 { "is" } else { "are" })));
            listed(&mut out, self.failed.iter().map(|(name, why)| format!("{name}: {why}")));
        }
        listed(&mut out, self.left_out.iter().map(|(name, why)| format!("{name} isn't converted: {why}.")));
        out
    }
}

/// The most of a list (the movies that didn't convert, the files left out) said a line each; the rest
/// are counted (Reloaded's own: the screen has room for about 20 lines under its title).
const LISTED: usize = 5;

/// `notes` as Notes, `LISTED` of them, then "and N more." for the rest.
pub(crate) fn listed(out: &mut Vec<(Kind, String)>, notes: impl Iterator<Item = String>) {
    let notes: Vec<String> = notes.collect();
    out.extend(notes.iter().take(LISTED).map(|n| (Kind::Note, n.clone())));
    if notes.len() > LISTED {
        out.push((Kind::Note, format!("and {} more.", notes.len() - LISTED)));
    }
}

/// Why a conversion didn't happen, or stopped.
#[derive(Clone, PartialEq, Debug)]
pub enum Failure {
    /// the source didn't open (import.rs's words)
    Source(import::Failure),
    /// the drive hasn't the room: the folder, the bytes needed (about) and free
    NoRoom { dir: PathBuf, need: u64, free: u64 },
    /// the movies' folder can't be made
    CantWrite(PathBuf, String),
    /// the source has no movies (no `DISC_MOVIES\*.bik`: a copy of the disc made without them), so they
    /// are missing, not "all there" (#764's review); with the movies' folders an earlier import made
    /// (`there_already`), which stay
    NoMovies { there: usize },
    /// stopped (Esc, the window closed)
    Stopped,
}

impl Failure {
    /// The message (Reloaded's own words).
    pub fn lines(&self) -> Vec<(Kind, String)> {
        let mut out = Vec::new();
        match self {
            Failure::NoMovies { there } => {
                out.push((Kind::Warn, "The movies weren't converted: what was imported has none (its data\\movies folder has no .bik files).".into()));
                out.push((Kind::Text, format!("To convert them, drop the disc image on {} again: Reloaded copies nothing it has already.", game_dir::exe_name())));
                // (#764's review: what the game lacks only when no movie is there)
                out.push((Kind::Note, match there {
                    0 => WITHOUT.into(),
                    1 => "The movie converted before stays.".into(),
                    n => format!("The {n} movies converted before stay."),
                }));
            }
            Failure::Source(f) => {
                out.push((Kind::Warn, "The movies weren't converted: the disc's movies didn't read.".into()));
                out.extend(f.lines().into_iter().map(|(k, t)| (if k == Kind::Title { Kind::Text } else { k }, t)));
            }
            Failure::NoRoom { dir, need, free } => {
                out.push((Kind::Warn, format!("The movies weren't converted: they need about {} free on the drive, and it has {}:", gb(*need), gb(*free))));
                out.push((Kind::Path, game_dir::shown(dir)));
                out.push((Kind::Text, "Free some room, then drop the disc image again: Reloaded converts the movies, and copies nothing it has already.".into()));
            }
            Failure::CantWrite(dir, why) => {
                out.push((Kind::Warn, "The movies weren't converted: Reloaded can't write their folder:".into()));
                out.push((Kind::Path, game_dir::shown(dir)));
                out.push((Kind::Note, why.clone()));
            }
            Failure::Stopped => {
                out.push((Kind::Title, "The conversion of the movies was stopped".into()));
                out.push((Kind::Text, "The game's files are in, and so are the movies converted so far: import the image again to convert the rest.".into()));
            }
        }
        out
    }
}

/// What came of the movies' part of an import (`run`).
#[derive(Clone, PartialEq, Debug)]
pub enum Outcome {
    /// ffmpeg ran: what it converted
    Converted(Summary),
    /// no ffmpeg, and how many movies are left
    NoFfmpeg(NoFfmpeg, Missing),
    /// the movies weren't converted (the source, the room, the folder)
    Failed(Failure),
}

impl Outcome {
    /// Whether every movie is converted: the screen goes on to the game by itself then.
    pub fn complete(&self) -> bool {
        matches!(self, Outcome::Converted(s) if s.complete())
    }

    /// What the import says of the movies; `screen`: on the import's screen, else on the console
    /// (`NoFfmpeg::lines`).
    pub fn lines(&self, screen: bool) -> Vec<(Kind, String)> {
        match self {
            Outcome::Converted(s) => s.lines(),
            Outcome::NoFfmpeg(no, missing) => no.lines(screen, *missing),
            Outcome::Failed(f) => f.lines(),
        }
    }
}

/// A step of the conversion, as `convert` tells it.
pub enum Step<'a> {
    /// ffmpeg found
    Found(&'a Ffmpeg),
    /// the movies looked at: what will be converted
    Planned(&'a Plan),
    /// a movie's progress
    Movie(&'a Progress),
    /// a movie ended: its place, its name, and its frames, bytes and seconds or why it didn't convert
    Ended { index: usize, movies: usize, name: &'a str, result: &'a Result<(u64, u64, f64), String> },
}

/// The movies' part of the import of `source` into `game` (the folder it filled, whose data folder has
/// the campaign list): `run_with` the ffmpeg `find` finds. None when stopped.
pub fn run(source: &Path, game: &Path, tell: &mut dyn FnMut(Step), stop: &AtomicBool) -> Option<Outcome> {
    run_with(source, game, tell, stop, find)
}

/// `run`, with `find` the way to ffmpeg: the movies planned first (`plan`), so a source without them is
/// said (`Failure::NoMovies`) and one whose movies are all converted already needs no ffmpeg (#764's
/// review: it warned that they weren't converted); ffmpeg is looked for only when there's a movie to
/// convert, then `convert`. None when stopped (in ffmpeg's questions too).
pub fn run_with(source: &Path, game: &Path, tell: &mut dyn FnMut(Step), stop: &AtomicBool,
                find: impl FnOnce(&AtomicBool) -> Result<Ffmpeg, NoFfmpeg>) -> Option<Outcome> {
    let started = Instant::now();
    let mut disc = match import::open(source) {
        Ok(disc) => disc,
        Err(f) => return Some(Outcome::Failed(Failure::Source(f))),
    };
    let names = names(&game.join(DATA)).unwrap_or_else(|e| {
        println!("movies: the campaign list didn't read ({e}): the folders get the disc's names");
        HashMap::new()
    });
    let plan = plan(&mut disc, game, &names);
    if plan.convert.is_empty() && plan.kept.is_empty() && plan.left_out.is_empty() {
        return Some(Outcome::Failed(Failure::NoMovies { there: there_already(&plan.dir) }));
    }
    if plan.convert.is_empty() {
        tell(Step::Planned(&plan));
        let summary = Summary { kept: plan.kept.len(), left_out: plan.left_out.clone(), seconds: started.elapsed().as_secs_f64(), ..Default::default() };
        return Some(Outcome::Converted(summary));
    }
    let ffmpeg = match find(stop) {
        Ok(f) => f,
        Err(_) if stop.load(Ordering::Relaxed) => return None,
        Err(no) => return Some(Outcome::NoFfmpeg(no, Missing { missing: plan.convert.len(), movies: plan.convert.len() + plan.kept.len(), launcher: false })),
    };
    tell(Step::Found(&ffmpeg));
    match convert(&mut disc, &plan, &ffmpeg, tell, stop, started) {
        Ok(summary) => Some(Outcome::Converted(summary)),
        Err(Failure::Stopped) => None,
        Err(f) => Some(Outcome::Failed(f)),
    }
}

/// Converts the movies `plan` has to convert, read from `disc` (an image, or a folder the disc was
/// copied into), into its folder with `ffmpeg` (`convert_one` for each, in order), each step told to
/// `tell`; `stop` ends it within `POLL`, the movie being converted left out (the next import converts
/// it). A movie that doesn't convert is said and left out, and the others go on. `started`: when the
/// movies' part began, for the time it took.
fn convert(disc: &mut Disc, plan: &Plan, ffmpeg: &Ffmpeg, tell: &mut dyn FnMut(Step), stop: &AtomicBool, started: Instant) -> Result<Summary, Failure> {
    tell(Step::Planned(plan));
    let mut summary = Summary { kept: plan.kept.len(), left_out: plan.left_out.clone(), ffmpeg: ffmpeg.version.clone(), ..Default::default() };
    let need = plan.need.saturating_add(MARGIN);
    if let Some(free) = plan.free.filter(|&f| f < need) {
        return Err(Failure::NoRoom { dir: plan.dir.clone(), need, free });
    }
    fs::create_dir_all(&plan.dir).map_err(|e| Failure::CantWrite(plan.dir.clone(), e.to_string()))?;
    let total = plan.convert.iter().fold(0u64, |sum, m| sum.saturating_add(m.frames));
    let mut done = 0u64;
    for (index, m) in plan.convert.iter().enumerate() {
        if stop.load(Ordering::Relaxed) {
            return Err(Failure::Stopped);
        }
        let one = Instant::now();
        let mut step = |frame: u64| tell(Step::Movie(&Progress { name: m.name.clone(), index, movies: plan.convert.len(), frame, frames: m.frames, done, total }));
        step(0);
        let result = match convert_one(ffmpeg, disc, m, &plan.dir, &mut step, stop) {
            Err(One::Stopped) => return Err(Failure::Stopped),
            Err(One::Failed(why)) => Err(why),
            Ok((files, bytes)) => Ok((files, bytes, one.elapsed().as_secs_f64())),
        };
        match &result {
            Ok((files, bytes, _)) => {
                summary.converted += 1;
                summary.files += files;
                summary.bytes += bytes;
            }
            Err(why) => summary.failed.push((m.name.clone(), why.clone())),
        }
        tell(Step::Ended { index, movies: plan.convert.len(), name: &m.name, result: &result });
        done = done.saturating_add(m.frames);
    }
    summary.seconds = started.elapsed().as_secs_f64();
    Ok(summary)
}

/// How one movie's conversion didn't happen (one of the Game Demos launcher's parts' too, demos.rs).
pub(crate) enum One {
    /// stopped
    Stopped,
    /// it failed: why
    Failed(String),
}

/// A running ffmpeg, killed and waited for when dropped unless it has ended (a stop, a failure on the
/// way), so its files can be taken away.
struct Ffrun(Child);

impl Drop for Ffrun {
    /// Kills it if it is still running, and waits for it.
    fn drop(&mut self) {
        if matches!(self.0.try_wait(), Ok(None)) {
            let _ = self.0.kill();
        }
        let _ = self.0.wait();
    }
}

/// Converts one movie into `<dir>\<name>` (the module notes): ffmpeg writes `<dir>\.<name>.part`
/// (`args`), its progress told to `step` (the frames written); when it ends well and the folder is
/// whole (`complete`), the folder is renamed to the movie's name (one there already, not whole, taken
/// away first). The temporary folder and file are taken away on a failure or a stop. Its files and
/// bytes.
fn convert_one(ffmpeg: &Ffmpeg, disc: &mut Disc, m: &Movie, dir: &Path, step: &mut dyn FnMut(u64), stop: &AtomicBool) -> Result<(u64, u64), One> {
    let temp = dir.join(temp_name(&m.name));
    let bik = dir.join(format!(".{}.bik.{PART}", m.name));
    let result = (|| -> Result<(u64, u64), One> {
        let failed = |what: &str, e: io::Error| One::Failed(format!("{what}: {e}"));
        remove_folder(&temp).map_err(|e| failed("its old temporary folder couldn't be taken away", e))?;
        fs::create_dir_all(&temp).map_err(|e| failed("its folder couldn't be made", e))?;
        let input = input_of(ffmpeg, disc, &m.item, &bik, stop)?;
        run_ffmpeg(ffmpeg, args(m.recipe, &input, &temp), step, stop)?;
        let sound = m.recipe.sound != Sound::None;
        if !complete(&temp, m.frames, sound) {
            let made = fs::read_dir(&temp).map(|d| d.flatten().filter(|e| e.file_name().to_string_lossy().to_ascii_lowercase().ends_with(".jpg")).count()).unwrap_or(0);
            return Err(One::Failed(format!("ffmpeg made {made} of {} frames{}", m.frames, if sound { " or no audio.wav" } else { "" })));
        }
        let (files, bytes) = fs::read_dir(&temp).map(|d| d.flatten().filter_map(|e| e.metadata().ok()).filter(|m| m.is_file())
            .fold((0u64, 0u64), |(n, b), meta| (n + 1, b + meta.len()))).unwrap_or_default();
        let out = dir.join(&m.name);
        remove_folder(&out).map_err(|e| failed("an earlier folder of it couldn't be taken away", e))?;
        rename(&temp, &out).map_err(|e| failed("its folder couldn't be renamed", e))?;
        Ok((files, bytes))
    })();
    let _ = fs::remove_file(&bik);
    if result.is_err() {
        let _ = fs::remove_dir_all(&temp);
    }
    result
}

/// ffmpeg's input for the disc's file `item` (the module notes): from an image through `subfile` when
/// this ffmpeg reads it, else copied out first into `copy` (`extract`; the caller takes it away); from a
/// folder the disc was copied into, the file itself. Shared with the Game Demos launcher's videos and
/// ambient bed (demos.rs, #790).
pub(crate) fn input_of(ffmpeg: &Ffmpeg, disc: &mut Disc, item: &Item, copy: &Path, stop: &AtomicBool) -> Result<OsString, One> {
    match (disc.at(item), disc.path_of(item)) {
        (Some(start), _) if ffmpeg.subfile => Ok(subfile(&disc.source, start, start + item.size)),
        (Some(_), _) => {
            extract(disc, item, copy, stop)?;
            Ok(copy.as_os_str().to_os_string())
        }
        (None, Some(file)) => Ok(file.into_os_string()),
        (None, None) => Err(One::Failed("the disc's file has no place".into())),
    }
}

/// Runs `ffmpeg` with `args` (the module notes: no window, in the job object) till it ends, the frames
/// it says it has written (`-progress pipe:1`'s `frame=`) told to `step`; `stop` kills it within `POLL`.
/// Ok when it ends well, else its last words (three lines of its error output). Shared with the Game
/// Demos launcher's conversion (demos.rs, #790).
pub(crate) fn run_ffmpeg(ffmpeg: &Ffmpeg, args: Vec<OsString>, step: &mut dyn FnMut(u64), stop: &AtomicBool) -> Result<(), One> {
    let mut child = quiet(&ffmpeg.path).args(args).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()
        .map_err(|e| One::Failed(format!("ffmpeg didn't start: {e}")))?;
    job::adopt(&child);
    let (out, err) = (child.stdout.take(), child.stderr.take());
    let mut run = Ffrun(child);
    // (the progress, read on threads of their own so a stop is seen within POLL whatever ffmpeg does)
    let (tx, rx) = mpsc::channel::<u64>();
    if let Some(out) = out {
        std::thread::spawn(move || {
            for line in BufReader::new(out).lines().map_while(Result::ok) {
                if let Some(n) = line.strip_prefix("frame=").and_then(|n| n.trim().parse::<u64>().ok()) {
                    if tx.send(n).is_err() {
                        break;
                    }
                }
            }
        });
    }
    let errors = err.map(|mut err| std::thread::spawn(move || {
        let mut tail = Vec::new();
        let mut buf = [0u8; 4096];
        while let Ok(n) = err.read(&mut buf) {
            if n == 0 {
                break;
            }
            tail.extend_from_slice(&buf[..n]);
            if tail.len() > ERROR_TAIL {
                tail.drain(..tail.len() - ERROR_TAIL);
            }
        }
        String::from_utf8_lossy(&tail).into_owned()
    }));
    loop {
        if stop.load(Ordering::Relaxed) {
            return Err(One::Stopped);
        }
        match rx.recv_timeout(POLL) {
            Ok(frame) => step(frame),
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
    let status = run.0.wait().map_err(|e| One::Failed(format!("ffmpeg: {e}")))?;
    let said = errors.and_then(|t| t.join().ok()).unwrap_or_default();
    if !status.success() {
        let last: Vec<&str> = said.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
        let words = last[last.len().saturating_sub(3)..].join(" ");
        return Err(One::Failed(if words.is_empty() { format!("ffmpeg ended with {status}") } else { words }));
    }
    Ok(())
}

/// Takes the folder at `path` away with what is in it, if it is there.
pub(crate) fn remove_folder(path: &Path) -> io::Result<()> {
    match fs::remove_dir_all(path) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

/// Renames the folder `from` to `to`, again a few times while the system holds a file in it (a virus
/// scan of the new frames can, for a moment).
pub(crate) fn rename(from: &Path, to: &Path) -> io::Result<()> {
    let mut tries = 0;
    loop {
        match fs::rename(from, to) {
            Err(_) if tries < 20 => {
                tries += 1;
                std::thread::sleep(Duration::from_millis(100));
            }
            done => return done,
        }
    }
}

/// Copies a movie out of the image into the temporary file `to` (for an ffmpeg without `subfile`), in
/// `CHUNK`s, `stop` looked at between them.
fn extract(disc: &mut Disc, item: &Item, to: &Path, stop: &AtomicBool) -> Result<(), One> {
    let failed = |e: io::Error| One::Failed(format!("it couldn't be copied out of the image: {e}"));
    let mut out = fs::File::create(to).map_err(failed)?;
    let mut from = disc.stream(item).map_err(failed)?;
    let mut buf = vec![0u8; CHUNK];
    let mut left = item.size;
    while left > 0 {
        if stop.load(Ordering::Relaxed) {
            return Err(One::Stopped);
        }
        let n = (left as usize).min(CHUNK);
        from.read_exact(&mut buf[..n]).map_err(failed)?;
        out.write_all(&buf[..n]).map_err(failed)?;
        left -= n as u64;
    }
    Ok(())
}

/// A job object for the ffmpegs Reloaded starts (Windows'), made once and never closed: the system
/// closes it as Reloaded's process ends, however it ends (the window closed, a crash, the task killed),
/// and its limit `KILL_ON_JOB_CLOSE` kills every process in it then. So no ffmpeg goes on writing a
/// movie's temporary folder after Reloaded is gone.
#[cfg(windows)]
mod job {
    use std::ffi::c_void;
    use std::os::windows::io::AsRawHandle;
    use std::sync::OnceLock;

    /// `JOBOBJECT_BASIC_LIMIT_INFORMATION` (winnt.h), as the system lays it out on x64.
    #[repr(C)]
    #[derive(Default)]
    struct Basic {
        /// PerProcessUserTimeLimit
        per_process_user_time: i64,
        /// PerJobUserTimeLimit
        per_job_user_time: i64,
        /// LimitFlags
        flags: u32,
        /// MinimumWorkingSetSize
        min_working_set: usize,
        /// MaximumWorkingSetSize
        max_working_set: usize,
        /// ActiveProcessLimit
        processes: u32,
        /// Affinity
        affinity: usize,
        /// PriorityClass
        priority: u32,
        /// SchedulingClass
        scheduling: u32,
    }

    /// `JOBOBJECT_EXTENDED_LIMIT_INFORMATION` (winnt.h): the basic limits, the IO counters and four
    /// memory sizes.
    #[repr(C)]
    #[derive(Default)]
    struct Extended {
        /// BasicLimitInformation
        basic: Basic,
        /// IoInfo (six u64 counters)
        io: [u64; 6],
        /// ProcessMemoryLimit
        process_memory: usize,
        /// JobMemoryLimit
        job_memory: usize,
        /// PeakProcessMemoryUsed
        peak_process_memory: usize,
        /// PeakJobMemoryUsed
        peak_job_memory: usize,
    }

    /// `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` (winnt.h).
    const KILL_ON_JOB_CLOSE: u32 = 0x2000;
    /// `JobObjectExtendedLimitInformation`, the information class of `Extended` (winnt.h).
    const EXTENDED_LIMITS: i32 = 9;

    #[link(name = "kernel32")]
    extern "system" {
        /// kernel32's `CreateJobObjectW`: a new job object (no security attributes, no name).
        fn CreateJobObjectW(attributes: *mut c_void, name: *const u16) -> *mut c_void;
        /// kernel32's `SetInformationJobObject`: sets a job's limits.
        fn SetInformationJobObject(job: *mut c_void, class: i32, info: *mut c_void, length: u32) -> i32;
        /// kernel32's `AssignProcessToJobObject`: puts a process in a job.
        fn AssignProcessToJobObject(job: *mut c_void, process: *mut c_void) -> i32;
    }

    /// The job (its handle as a number), made on first use; None when the system didn't make it.
    fn job() -> Option<usize> {
        static JOB: OnceLock<Option<usize>> = OnceLock::new();
        *JOB.get_or_init(|| {
            // SAFETY: a new unnamed job with default security; its handle is kept for the process's life
            let job = unsafe { CreateJobObjectW(std::ptr::null_mut(), std::ptr::null()) };
            if job.is_null() {
                return None;
            }
            let mut limits = Extended::default();
            limits.basic.flags = KILL_ON_JOB_CLOSE;
            // SAFETY: the job's handle and a whole `Extended`, its size given
            let ok = unsafe { SetInformationJobObject(job, EXTENDED_LIMITS, (&mut limits as *mut Extended).cast(), std::mem::size_of::<Extended>() as u32) };
            (ok != 0).then_some(job as usize)
        })
    }

    /// Puts `child` in the job (the module notes); without the job it runs as any process does.
    pub fn adopt(child: &std::process::Child) {
        if let Some(job) = job() {
            // SAFETY: the job's handle, and the child's process handle, open while `child` is
            unsafe { AssignProcessToJobObject(job as *mut c_void, child.as_raw_handle()) };
        }
    }
}

/// Elsewhere there's no job (Reloaded's first release is Windows only, #763): a stop still kills
/// ffmpeg.
#[cfg(not(windows))]
mod job {
    /// Nothing to do.
    pub fn adopt(_child: &std::process::Child) {}
}

/// The Path values Windows builds a new program's PATH from (`fresh_places`), read from the registry
/// with advapi32's `RegGetValueW` (Reloaded's own calls, as `job`'s: the crate has no registry
/// library, and #764's review asked for no new one).
#[cfg(windows)]
mod registry {
    use std::ffi::c_void;

    /// `HKEY_LOCAL_MACHINE` (winreg.h): the predefined key 0x80000002, a handle sign-extended to 64 bits.
    const MACHINE: isize = 0x8000_0002_u32 as i32 as isize;
    /// `HKEY_CURRENT_USER` (winreg.h): 0x80000001, sign-extended.
    const USER: isize = 0x8000_0001_u32 as i32 as isize;
    /// The system's environment, under `MACHINE`: what the system's settings call the system variables.
    const MACHINE_KEY: &str = r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment";
    /// The user's environment, under `USER`: the user variables (winget adds its Links folder to its
    /// Path).
    const USER_KEY: &str = "Environment";
    /// `RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ | RRF_NOEXPAND` (winreg.h): a string of either type, as it
    /// is stored (`super::expand` expands it, so the expansion is tested).
    const FLAGS: u32 = 0x2 | 0x4 | 0x1000_0000;
    /// `REG_EXPAND_SZ` (winnt.h): a string whose `%NAME%`s are expanded.
    const EXPAND_SZ: u32 = 2;
    /// `ERROR_MORE_DATA` (winerror.h): the value grew between the two calls.
    const MORE_DATA: i32 = 234;
    /// The longest Path value read, in bytes (Reloaded's own bound): an environment block holds 32,767
    /// characters, so a longer value isn't a PATH Windows gives a program.
    const MOST: u32 = 1 << 20;

    #[link(name = "advapi32")]
    extern "system" {
        /// advapi32's `RegGetValueW`: a value's type and data (or, with no buffer, its size in bytes),
        /// read from a key's subkey; 0 when it went well, else a system error code.
        fn RegGetValueW(key: isize, sub_key: *const u16, value: *const u16, flags: u32, kind: *mut u32, data: *mut c_void, size: *mut u32) -> i32;
    }

    /// `text` as a NUL-terminated UTF-16 string, as the system's W calls take it.
    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(Some(0)).collect()
    }

    /// The system's Path (`machine`) or the user's, as it is stored, and whether it is a REG_EXPAND_SZ
    /// (its `%NAME%`s to be expanded); None when it isn't there or doesn't read.
    pub fn path(machine: bool) -> Option<(String, bool)> {
        let (key, sub_key) = if machine { (MACHINE, MACHINE_KEY) } else { (USER, USER_KEY) };
        let (sub_key, name) = (wide(sub_key), wide("Path"));
        // (twice at most should it grow between the size and the read)
        for _ in 0..2 {
            let mut size = 0u32;
            // SAFETY: the key is a predefined one, the names NUL-terminated; no buffer, so only the size
            // is written
            let status = unsafe { RegGetValueW(key, sub_key.as_ptr(), name.as_ptr(), FLAGS, std::ptr::null_mut(), std::ptr::null_mut(), &mut size) };
            if status != 0 || size > MOST {
                return None;
            }
            let mut data = vec![0u16; size as usize / 2 + 1];
            let (mut kind, mut got) = (0u32, (data.len() * 2) as u32);
            // SAFETY: as above, with a buffer of `got` bytes, the size given
            let status = unsafe { RegGetValueW(key, sub_key.as_ptr(), name.as_ptr(), FLAGS, &mut kind, data.as_mut_ptr().cast(), &mut got) };
            if status == MORE_DATA {
                continue;
            }
            if status != 0 {
                return None;
            }
            let end = data.iter().position(|&c| c == 0).unwrap_or(data.len());
            return Some((String::from_utf16_lossy(&data[..end]), kind == EXPAND_SZ));
        }
        None
    }
}

/// Elsewhere there's no registry: only PATH as the program has it.
#[cfg(not(windows))]
mod registry {
    /// None.
    pub fn path(_machine: bool) -> Option<(String, bool)> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder of the test's own under the system's temporary folder, emptied when it goes.
    struct Scratch(PathBuf);

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// Makes the folder (empty) for the test called `name`.
    fn scratch(name: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!("bf_movies_test_{}_{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }

    /// A Bink 1 header with these frames and rate, and `tracks` audio tracks.
    fn header(frames: u32, rate: u32, scale: u32, tracks: u32) -> Vec<u8> {
        let mut b = b"BIKi".to_vec();
        for v in [0, frames, 0, 0, 640, 480, rate, scale, 0, tracks] {
            b.extend_from_slice(&u32::to_le_bytes(v));
        }
        b
    }

    /// The header's frames and rate; the frames a folder has at 30 and 15 a second, as the 40 folders
    /// convert_movies.py made of the PAL disc have them (credits 4,505 of 4,500, menuBack 571 of 1,140).
    #[test]
    fn the_header() {
        let credits = bink(&header(4500, 2997, 100, 1)).unwrap();
        assert_eq!(credits, Bink { frames: 4500, rate: 2997, scale: 100 });
        assert_eq!(credits.expected(30), 4505);
        assert!((credits.seconds() - 150.15).abs() < 0.01);
        assert_eq!(bink(&header(1140, 2997, 100, 0)).unwrap().expected(15), 571);
        for (frames, made) in [(300, 300), (3978, 3982), (1449, 1450), (2516, 2519), (1898, 1900)] {
            assert_eq!(bink(&header(frames, 2997, 100, 8)).unwrap().expected(30), made, "{frames}");
        }
        assert_eq!(Bink { frames: 1, rate: 2997, scale: 100 }.expected(1), 1, "at least one");
        assert_eq!(bink(b"RIFF...."), None);
        assert_eq!(bink(&header(10, 0, 100, 0)), None, "no rate");
        assert_eq!(bink(&header(10, 2997, 0, 0)), None, "no scale");
        assert_eq!(bink(&header(10, 2997, 100, 0)[..40]), None, "short");
        // (#764's review: headers out of range aren't movies, and nothing made of one overflows)
        assert_eq!(bink(&header(0, 2997, 100, 0)), None, "no frames");
        assert_eq!(bink(&header(MOST_FRAMES + 1, 2997, 100, 0)), None, "too many frames");
        assert!(bink(&header(MOST_FRAMES, 2997, 100, 0)).is_some());
        assert_eq!(bink(&header(10, 2997, 1, 0)), None, "2997 a second");
        assert_eq!(bink(&header(10, 1, 100, 0)), None, "one a hundred seconds");
        assert_eq!(bink(&header(1_000_000_000, 4_000_000_000, 4_000_000_000, 0)), None);
        assert_eq!(Bink { frames: u32::MAX, rate: 1, scale: u32::MAX }.expected(u32::MAX), u64::MAX);
        assert_eq!(Bink { frames: 1_000_000_000, rate: 0, scale: 4_000_000_000 }.expected(30), u64::MAX);
    }

    /// The recipes by name, in any case: the background, the single-track movies, the rest.
    #[test]
    fn the_recipes() {
        assert_eq!(recipe("menuBack"), Recipe { fps: 15, quality: 4, sound: Sound::None });
        assert_eq!(recipe("credits"), Recipe { fps: 30, quality: 5, sound: Sound::Track0 });
        assert_eq!(recipe("End-Mission"), Recipe { fps: 30, quality: 5, sound: Sound::Track0 });
        assert_eq!(recipe("MB01"), Recipe { fps: 30, quality: 5, sound: Sound::Mix });
    }

    /// ffmpeg's arguments: convert_movies.py's command, the frames' pattern with its `%` doubled, the
    /// sound's graph and file; none for the background. The `subfile` input.
    #[test]
    fn the_arguments() {
        let text = |a: Vec<OsString>| a.iter().map(|s| s.to_string_lossy().replace('\\', "/")).collect::<Vec<_>>().join(" ");
        let dir = Path::new("G/converted/movies/.mb01.part");
        let mix = text(args(recipe("MB01"), OsStr::new("in.bik"), dir));
        assert_eq!(mix, format!("-hide_banner -loglevel error -nostdin -nostats -progress pipe:1 -y -i in.bik -map 0:v:0 -vf fps=30 -q:v 5 \
                                 G/converted/movies/.mb01.part/%04d.jpg -filter_complex {MIX} -map [out] -ac 2 -ar 44100 G/converted/movies/.mb01.part/audio.wav"));
        assert!(MIX.starts_with("[0:i:0]aresample=44100,aformat=channel_layouts=stereo[f];[0:i:3]") && !MIX.contains(' '));
        let one = text(args(recipe("credits"), OsStr::new("c.bik"), Path::new("d")));
        assert!(one.ends_with(&format!("-filter_complex {TRACK0} -map [out] -ac 2 -ar 44100 d/audio.wav")), "{one}");
        let silent = text(args(recipe("menuBack"), OsStr::new("m.bik"), Path::new("100%")));
        assert!(silent.ends_with("-vf fps=15 -q:v 4 100%%/%04d.jpg"), "{silent}");
        assert_eq!(subfile(Path::new("D:/ISO/Brute Force.iso"), 4153993216, 4158978176).to_string_lossy(),
                   "subfile,,start,4153993216,end,4158978176,,:file:D:/ISO/Brute Force.iso");
    }

    /// A folder is whole with its frames (exactly) and its sound when it has one; the temporary
    /// folder's name; a name with `.bik` in any case.
    #[test]
    fn whole_folders() {
        let s = scratch("whole");
        let d = s.0.join("mb01");
        fs::create_dir_all(&d).unwrap();
        for i in 1..=3 {
            fs::write(d.join(format!("{i:04}.jpg")), b"x").unwrap();
        }
        assert!(!complete(&d, 3, true), "no sound");
        assert!(complete(&d, 3, false));
        assert!(!complete(&d, 4, false), "a frame short");
        fs::write(d.join(AUDIO), b"").unwrap();
        assert!(!complete(&d, 3, true), "an empty audio.wav");
        fs::write(d.join(AUDIO), b"RIFF").unwrap();
        assert!(complete(&d, 3, true));
        assert!(!complete(&s.0.join("none"), 0, false));
        assert_eq!(temp_name("mb01"), ".mb01.part");
        assert_eq!((stem_of("MB01.BIK"), stem_of("credits.bik"), stem_of(".bik"), stem_of("x")), ("MB01", "credits", ".bik", "x"));
        // (#764's review: a letter beyond ASCII in the last four bytes panicked)
        assert_eq!((stem_of("na\u{ef}ves"), stem_of("\u{e9}t\u{e9}.BIK"), stem_of("\u{e9}\u{e9}"), stem_of("\u{1f3ac}")), ("na\u{ef}ves", "\u{e9}t\u{e9}", "\u{e9}\u{e9}", "\u{1f3ac}"));
    }

    /// ffmpeg is BF_FFMPEG's (that one only, said when it isn't there), else beside the exe, else the
    /// first on PATH, else the first in the PATH Windows has now (asked only then); none says so.
    #[test]
    fn where_ffmpeg_is() {
        let s = scratch("ffmpeg");
        let (exe, on1, on2, now) = (s.0.join("exe"), s.0.join("bin1"), s.0.join("bin2"), s.0.join("now"));
        for d in [&exe, &on1, &on2, &now] {
            fs::create_dir_all(d).unwrap();
        }
        let path = std::env::join_paths([&on1, &on2]).unwrap();
        let fresh = || vec![(s.0.join("gone"), Found::SystemPath), (now.clone(), Found::UserPath), (on1.clone(), Found::WingetLinks)];
        let unasked = || -> Vec<(PathBuf, Found)> { panic!("the PATH Windows has now is asked for only when nothing else has ffmpeg") };
        assert_eq!(locate(None, Some(&exe), Some(&path), Vec::new), Err(NoFfmpeg::NotFound(Some(exe.clone()))));
        assert_eq!(locate(None, Some(&exe), Some(&path), fresh), Err(NoFfmpeg::NotFound(Some(exe.clone()))));
        // (#764's review: an ffmpeg winget installed after Reloaded started)
        fs::write(now.join(FFMPEG), b"").unwrap();
        assert_eq!(locate(None, Some(&exe), Some(&path), fresh), Ok((now.join(FFMPEG), Found::UserPath)));
        assert_eq!(locate(None, Some(&exe), None, fresh), Ok((now.join(FFMPEG), Found::UserPath)), "no PATH of its own");
        fs::write(on2.join(FFMPEG), b"").unwrap();
        assert_eq!(locate(None, Some(&exe), Some(&path), unasked), Ok((on2.join(FFMPEG), Found::OnPath)));
        fs::write(on1.join(FFMPEG), b"").unwrap();
        assert_eq!(locate(None, Some(&exe), Some(&path), unasked).unwrap().0, on1.join(FFMPEG));
        fs::write(exe.join(FFMPEG), b"").unwrap();
        assert_eq!(locate(None, Some(&exe), Some(&path), unasked), Ok((exe.join(FFMPEG), Found::BesideExe)));
        let named = s.0.join("tools/ffmpeg-7.exe");
        assert_eq!(locate(Some(&named), Some(&exe), Some(&path), unasked), Err(NoFfmpeg::Named(named.clone())), "BF_FFMPEG alone");
        fs::create_dir_all(named.parent().unwrap()).unwrap();
        fs::write(&named, b"").unwrap();
        assert_eq!(locate(Some(&named), Some(&exe), Some(&path), unasked), Ok((named.clone(), Found::Hook)));
        // (a program that isn't ffmpeg doesn't answer as one)
        assert!(matches!(probe(named.clone(), Found::Hook, &AtomicBool::new(false)), Err(NoFfmpeg::Broken { .. })));
        // (an option in ffmpeg's help on a filter: its name first on its line, not a longer one's)
        let help = "Filter alimiter\n  Audio lookahead limiter.\nalimiter AVOptions:\n   level_in          <double>     ..F.A....T. set input level\n";
        assert!(has_option(help, "level_in") && !has_option(help, "level"));
        assert!(has_option(&format!("{help}   level             <boolean>    ..F.A....T. auto level (default true)\n"), "level"));
        assert!(!has_option("Unknown filter 'amix'.\n", "normalize"));
    }

    /// A Path value from the registry: its `%NAME%`s expanded as Windows expands them (PowerShell's
    /// `[Environment]::ExpandEnvironmentVariables('%NOPE%USERNAME%|%%|50%|%username%|%=x%')` gave
    /// `%NOPE<the user's name>|%%|50%|<the user's name>|%=x%`), then split into folders; then the real
    /// one read, which depends on the machine running the test (its last part).
    #[test]
    fn the_fresh_path() {
        let var = |name: &str| match name.to_ascii_uppercase().as_str() {
            "LOCALAPPDATA" => Some(r"C:\Users\P\AppData\Local".to_string()),
            "SYSTEMROOT" => Some(r"C:\WINDOWS".to_string()),
            "USERNAME" => Some("P".to_string()),
            "TWO" => Some(r"C:\a;C:\b".to_string()),
            _ => None,
        };
        assert_eq!(expand(r"%LOCALAPPDATA%\Microsoft\WinGet\Links", var), r"C:\Users\P\AppData\Local\Microsoft\WinGet\Links");
        assert_eq!(expand(r"%SystemRoot%\system32;%SYSTEMROOT%", var), r"C:\WINDOWS\system32;C:\WINDOWS", "in any case");
        assert_eq!(expand("%NOPE%USERNAME%|%%|50%|%username%|%=x%", var), "%NOPEP|%%|50%|P|%=x%", "as Windows does");
        assert_eq!(expand(r"C:\100%\bin;%USERNAME", var), r"C:\100%\bin;%USERNAME", "no closing %");
        assert_eq!(expand("", var), "");
        assert_eq!(expand("caf\u{e9}%USERNAME%\u{e9}", var), "caf\u{e9}P\u{e9}");
        let value = expand(r#"%SystemRoot%\system32;;"C:\Program Files\x;y\bin"; %TWO% ;%LOCALAPPDATA%\Microsoft\WinGet\Links;"#, var);
        assert_eq!(folders(&value), [r"C:\WINDOWS\system32", r"C:\Program Files\x;y\bin", r"C:\a", r"C:\b", r"C:\Users\P\AppData\Local\Microsoft\WinGet\Links"].map(PathBuf::from));
        assert!(folders("").is_empty() && folders(" ; ;").is_empty());
        // (the PATH Windows has now. This part depends on the machine: it reads the PC's own registry and
        // environment, and expects what every Windows 10 or 11 has, a system Path whose `%SystemRoot%\system32`
        // is a folder once expanded, a user Path, and LOCALAPPDATA set, for winget's Links folder last)
        if cfg!(windows) {
            let places = fresh_places();
            let system32 = |d: &Path| d.file_name().is_some_and(|n| n.eq_ignore_ascii_case("system32")) && d.is_dir();
            assert!(places.iter().any(|(d, f)| *f == Found::SystemPath && system32(d)), "{places:?}");
            assert!(registry::path(false).is_some(), "the user's Path (a Windows 10 or 11 profile has one, its WindowsApps folder)");
            assert_eq!(places.last().map(|(d, f)| (d.ends_with(r"Microsoft\WinGet\Links"), *f)), Some((true, Found::WingetLinks)), "{places:?}");
        }
    }

    /// The message without ffmpeg: a warning first, winget's id and ffmpeg.org, the image again; the
    /// screen's letters only (play_game_files.rs `style`: FiraMono's subset, U+0020 to U+007E).
    #[test]
    fn without_ffmpeg() {
        let too_old = NoFfmpeg::TooOld { path: "f".into(), version: "4.3.1".into(), lack: "amix's normalize".into() };
        let none_there = Missing { missing: 40, movies: 40, launcher: false };
        for no in [NoFfmpeg::NotFound(Some("C:/R".into())), NoFfmpeg::Named("C:/x/ffmpeg.exe".into()), NoFfmpeg::Broken { path: "f".into(), error: "e".into() }, too_old] {
            let lines = no.lines(true, none_there);
            assert_eq!(lines[0].0, Kind::Warn, "{lines:?}");
            assert!(lines.iter().any(|(k, t)| *k == Kind::Path && *t == format!("winget install {WINGET_ID}")));
            assert!(lines.iter().any(|(_, t)| t.contains("ffmpeg.org")));
            assert!(lines.iter().all(|(_, t)| t.chars().all(|c| (' '..='~').contains(&c))), "{lines:?}");
            // (#764's review: the image dropped again finds an ffmpeg just installed; a new start is the
            // fallback)
            assert!(lines.iter().any(|(_, t)| t.starts_with("Then drop the disc image on this window again:")
                                                && t.ends_with(&format!("If this message comes back, close the window and drop the image on {}.", game_dir::exe_name()))), "{lines:?}");
            assert!(no.lines(false, none_there).iter().any(|(_, t)| t.contains("--import again: ") && t.ends_with("If this message comes back, run it from a new command prompt.")));
            // (#764's review: how many are left, and what the game lacks only when none is there)
            assert!(lines[0].1.starts_with("The movies weren't converted: ") && lines.last().unwrap() == &(Kind::Note, WITHOUT.to_string()), "{lines:?}");
            let some = no.lines(true, Missing { missing: 2, movies: 40, launcher: false });
            assert!(some[0].1.starts_with("2 of the 40 movies weren't converted: "), "{some:?}");
            assert_eq!(some.last().unwrap().1, "Until then the game goes on without them.");
            assert!(!some.iter().any(|(_, t)| t.contains("plays on black")));
            let one = no.lines(false, Missing { missing: 1, movies: 40, launcher: false });
            assert!(one[0].1.starts_with("1 of the 40 movies wasn't converted: ") && one.last().unwrap().1.ends_with("without it."), "{one:?}");
            assert!(!Outcome::NoFfmpeg(no, none_there).complete());
        }
        // (#790: the Game Demos launcher waiting too, or alone, in the same message)
        let no = NoFfmpeg::NotFound(None);
        let both = no.lines(true, Missing { launcher: true, ..none_there });
        assert_eq!(both[0].1, "The movies and the Game Demos launcher weren't converted: that needs ffmpeg, a free program Reloaded doesn't include.");
        assert!(both.iter().any(|(_, t)| t.starts_with("Then drop the disc image on this window again: Reloaded converts the movies and the Game Demos launcher, ")));
        assert_eq!(both.last().unwrap(), &(Kind::Note, WITHOUT_ALL.to_string()));
        let some_and = no.lines(false, Missing { missing: 1, movies: 40, launcher: true });
        assert!(some_and[0].1.starts_with("1 of the 40 movies and the Game Demos launcher weren't converted: "), "{some_and:?}");
        assert_eq!(some_and.last().unwrap().1, "Until then the game goes on without it, and the title's DEMOS is left out.");
        let alone = no.lines(true, Missing { missing: 0, movies: 40, launcher: true });
        assert!(alone[0].1.starts_with("The Game Demos launcher wasn't converted: "), "{alone:?}");
        assert!(alone.iter().any(|(_, t)| t.contains("Reloaded converts the Game Demos launcher, ")));
        assert_eq!(alone.last().unwrap().1, "Until then the title's DEMOS is left out.");
        assert!(alone.iter().chain(&both).all(|(_, t)| t.chars().all(|c| (' '..='~').contains(&c)) && !t.to_ascii_lowercase().contains("python")));
        // (#764's review: no version the options can't back)
        let old = NoFfmpeg::TooOld { path: "f".into(), version: "4.3.1".into(), lack: "amix's normalize".into() }.lines(true, none_there);
        assert_eq!(old[0].1, "The movies weren't converted: the ffmpeg found (4.3.1) is too old for them:");
        assert_eq!(old[2], (Kind::Note, "it has no amix's normalize".to_string()));
        let all = Summary { converted: 40, files: 59_432, bytes: 1_450_300_000, seconds: 151.0, ffmpeg: "7.1".into(), ..Default::default() };
        assert!(Outcome::Converted(all.clone()).complete());
        assert_eq!(all.lines()[0].1, "Converted 40 movies (1.45 GB, 59,432 files) in 2 min 31 s with ffmpeg 7.1; 0 were there already.");
        let one_failed = Summary { failed: vec![("mb01".into(), "Invalid data".into())], ..all };
        assert!(!Outcome::Converted(one_failed.clone()).complete());
        assert!(one_failed.lines().iter().any(|(k, t)| *k == Kind::Note && t == "mb01: Invalid data"));
        assert_eq!(Summary { kept: 40, ..Default::default() }.lines()[0].1, "All 40 movies were there already: nothing was converted.");
        // (#764's review: a long list is cut at LISTED, the rest counted)
        let many = Summary { failed: (0..7).map(|i| (format!("m{i}"), "Invalid data".to_string())).collect(), ..Default::default() };
        let notes: Vec<String> = many.lines().into_iter().filter(|(k, _)| *k == Kind::Note).map(|(_, t)| t).collect();
        assert_eq!(notes.len(), LISTED + 1);
        assert_eq!(notes.last().unwrap(), "and 2 more.");
        assert!(!Outcome::Failed(Failure::NoMovies { there: 0 }).complete());
        // (#764's review: a source without movies, over the folders an earlier import made)
        assert_eq!(Failure::NoMovies { there: 0 }.lines().last().unwrap().1, WITHOUT);
        assert_eq!(Failure::NoMovies { there: 1 }.lines().last().unwrap().1, "The movie converted before stays.");
        assert_eq!(Failure::NoMovies { there: 40 }.lines().last().unwrap().1, "The 40 movies converted before stay.");
    }

    /// The plan of a folder the disc was copied into: the movies by the campaign's names, a whole
    /// folder kept, a file that isn't Bink left out, the background and the opening first.
    #[test]
    fn the_plan() {
        let s = scratch("plan");
        let disc_root = s.0.join("disc");
        let movies = disc_root.join("data/movies");
        fs::create_dir_all(&movies).unwrap();
        fs::write(disc_root.join("default.xbe"), b"XBEH").unwrap();
        fs::write(movies.join("MB01.bik"), header(3978, 2997, 100, 8)).unwrap();
        fs::write(movies.join("credits.bik"), header(300, 2997, 100, 1)).unwrap();
        fs::write(movies.join("menuBack.bik"), header(1140, 2997, 100, 0)).unwrap();
        fs::write(movies.join("broken.bik"), b"not a movie").unwrap();
        fs::write(movies.join("notes.txt"), b"x").unwrap();
        let game = s.0.join("game");
        let kept = game.join("converted/movies/credits");
        fs::create_dir_all(&kept).unwrap();
        for i in 1..=300 {
            fs::write(kept.join(format!("{i:04}.jpg")), b"").unwrap();
        }
        fs::write(kept.join(AUDIO), b"RIFF").unwrap();
        let names = HashMap::from([("mb01".to_string(), "mb01".to_string())]);
        let mut disc = import::open(&disc_root).unwrap();
        let p = plan(&mut disc, &game, &names);
        assert_eq!(p.dir, game.join("converted").join("movies"));
        assert_eq!(p.convert.iter().map(|m| m.name.as_str()).collect::<Vec<_>>(), ["menuBack", "mb01"]);
        assert_eq!((p.convert[0].frames, p.convert[1].frames), (571, 3982));
        assert_eq!(p.kept, ["credits"]);
        assert_eq!(p.left_out.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(), ["broken"]);
        assert!(p.line().starts_with("2 movies to convert (3 min of film, about 0.14 GB), 1 there already"), "{}", p.line());
    }

    /// #764's review: the movies are planned before ffmpeg is looked for, so a folder whose movies are
    /// all converted needs none; a source without movies says they're missing; a name with a letter
    /// beyond ASCII is planned, not a panic; a stop while ffmpeg is asked ends the run; no ffmpeg with a
    /// movie to convert says so.
    #[test]
    fn planned_first() {
        let s = scratch("first");
        let disc_root = s.0.join("disc");
        let movies = disc_root.join("data/movies");
        fs::create_dir_all(&movies).unwrap();
        fs::write(disc_root.join("default.xbe"), b"XBEH").unwrap();
        fs::write(movies.join("menuBack.bik"), header(2, 2997, 100, 0)).unwrap();
        fs::write(movies.join("na\u{ef}ves"), b"x").unwrap();
        let game = s.0.join("game");
        let whole = game.join("converted/movies/menuBack");
        fs::create_dir_all(&whole).unwrap();
        fs::write(whole.join("0001.jpg"), b"").unwrap();
        let never = AtomicBool::new(false);
        let no_find = |_: &AtomicBool| -> Result<Ffmpeg, NoFfmpeg> { panic!("ffmpeg looked for with nothing to convert") };
        let all = run_with(&disc_root, &game, &mut |_| {}, &never, no_find);
        let Some(Outcome::Converted(sum)) = &all else { panic!("{all:?}") };
        assert_eq!((sum.kept, sum.converted, sum.failed.len(), sum.left_out.len()), (1, 0, 0, 0));
        assert!(all.unwrap().complete());
        // (a movie to convert, and no ffmpeg; then a stop while it is asked)
        fs::write(movies.join("MB01.bik"), header(30, 2997, 100, 8)).unwrap();
        let none = run_with(&disc_root, &game, &mut |_| {}, &never, |_| Err(NoFfmpeg::NotFound(None)));
        assert_eq!(none, Some(Outcome::NoFfmpeg(NoFfmpeg::NotFound(None), Missing { missing: 1, movies: 2, launcher: false })), "menuBack there, MB01 not");
        let stopped = AtomicBool::new(true);
        assert_eq!(run_with(&disc_root, &game, &mut |_| {}, &stopped, |_| Err(NoFfmpeg::Broken { path: "f".into(), error: "stopped".into() })), None);
        // (no movies at all: missing, not "all 0 there")
        let bare = s.0.join("bare");
        fs::create_dir_all(bare.join("data")).unwrap();
        fs::write(bare.join("default.xbe"), b"XBEH").unwrap();
        fs::create_dir_all(game.join("converted/movies/.mb01.part")).unwrap();
        assert_eq!(run_with(&bare, &game, &mut |_| {}, &never, no_find), Some(Outcome::Failed(Failure::NoMovies { there: 1 })), "menuBack's folder, not a temporary one");
        assert_eq!(run_with(&bare, &s.0.join("empty"), &mut |_| {}, &never, no_find), Some(Outcome::Failed(Failure::NoMovies { there: 0 })));
    }
}
