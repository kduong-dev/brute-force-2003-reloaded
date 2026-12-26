//! The conversion of the Game Demos launcher's files, the import's last part (#790, of the release epic
//! #44; viewer/docs/import.md "The Game Demos launcher"). The title's DEMOS opens the Xbox "Game Demos"
//! launcher (play_demos.rs: demos.xbe, Microsoft's CDX disc launcher), drawn from its own files on the
//! disc: `cdxmedia\cdx.inx` (its config), `cdx.xpr` (its pictures), `cdx.xwb` (its sounds),
//! `ArialUni.Ttf` (its font), `ambient\ambient.wma` (its music bed), and the preview pictures and videos
//! the config names. Reloaded reads none of those formats as they are, so the import makes them once,
//! with the player's ffmpeg for the sound bed and the videos, into `game\converted\demos\` beside the exe
//! (game_dir.rs `converted`), where play_demos.rs finds them. A developer's `tools/convert_demos.py`
//! makes the same folder in `decompiled\demos\`.
//!
//! **What it makes** (`plan`), as convert_demos.py makes it, in its layout:
//!  * `ui\<name>.png`: cdx.xpr's eight textures (`XPR_TEXTURES`, bf/xpr.rs), the DXT colours widened as
//!    PIL widens them, so each picture is convert_demos.py's pixel for pixel;
//!  * `ui\arialuni.ttf`: the font, copied;
//!  * `media\<its path in lower case>`: the PNG previews the config names (`FX\FX.png`,
//!    `Mech\mechassault.png`; bf/cdx.rs `media`), copied;
//!  * `ui\sound_<n>.wav`: cdx.xwb's waves (bf/audio.rs `xwb_wav`);
//!  * `ui\ambient.wav`: ambient.wma through ffmpeg, stereo at 44.1 kHz (`ambient_args`);
//!  * `videos\<stem>\0001.jpg ...` and `audio.wav`: each video the config names (amped2, fable, halo2,
//!    pso, sudeki) through ffmpeg at 30 frames a second and JPEG quality 5, its sound stereo at 44.1
//!    kHz, Amped 2's black lead-in cut (`TRIM`; `video_args`), made in `videos\.<stem>.part` and renamed
//!    when whole, with a `.done` that says its frames and its cut;
//!  * `cdx.inx`: the config, copied as it is, last.
//!
//! A part there already is kept (a video's folder when its `.done` says its frames and its cut:
//! `whole`; the config when it is the disc's), so an import that was stopped, or made without ffmpeg,
//! goes on from what it hadn't made. A file is written under a `.part` name and renamed when whole.
//!
//! **The config last** (Reloaded's own order): play_demos.rs reads the launcher only when `cdx.inx` is
//! there (with its background and font), and without the launcher the title leaves DEMOS out, as the
//! game's own title does when demos.xbe isn't on the disc (play_menu.rs, 0xf8a6f). So the config is
//! written once the parts that need ffmpeg have run (a video that didn't convert is said, and its item
//! says so in the launcher), never while there's no ffmpeg: an import without one makes the pictures,
//! the sounds, the font and the previews, says what is missing with the movies' words (movies.rs
//! `Missing::launcher`), and DEMOS stays out until an import with ffmpeg.
//!
//! **ffmpeg** is the movies' (movies.rs `find`; play_import.rs asks it once for both, movies.rs
//! `Once`), run as theirs is (movies.rs `run_ffmpeg`: no window, its progress read, a stop killing it
//! within a tenth of a second), the disc's files read through `subfile` or copied out first
//! (`input_of`).

use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use crate::bf::xdvdfs::safe_name;
use crate::bf::{audio, cdx, xpr};
use crate::game_dir::{self, Kind, CONVERTED};
use crate::import::{self, gb, grouped, Disc, Item};
use crate::movies::{self, Ffmpeg, NoFfmpeg, One, AUDIO, BYTES_PER_SECOND, MARGIN, PART};

/// The launcher's folder, under game_dir.rs `CONVERTED` (convert_demos.py's `decompiled\demos`).
pub const DEMOS: &str = "demos";
/// The config's name in the launcher's folder (play_demos.rs reads the launcher only when it is there).
pub const INX: &str = "cdx.inx";
/// The pictures, the font and the sounds' folder.
pub const UI: &str = "ui";
/// The previews' folder.
pub const MEDIA: &str = "media";
/// The videos' folder, a folder each.
pub const VIDEOS: &str = "videos";
/// A whole video's marker: its frames, then its cut (`Trim::mark`), a line each (convert_demos.py's).
pub const DONE: &str = ".done";
/// The font's name in `UI`.
pub const FONT: &str = "arialuni.ttf";
/// The sound bed's name in `UI`.
pub const AMBIENT: &str = "ambient.wav";
/// cdx.xpr's textures in the file's order, by the names their PNGs get in `UI` (convert_demos.py's
/// `XPR_TEXTURES`; play_demos.rs reads them by these names).
pub const XPR_TEXTURES: [&str; 8] = ["background", "xbox_logo", "arrow_up", "arrow_down", "select_bar", "bar", "loading_0", "loading_1"];
/// The disc's config, the launcher's other files' list (the PAL disc's names here and below; the disc
/// is looked in in any case, import.rs `Disc::file`). A disc with it has the launcher (`plan`;
/// `import::check` asks too, #840).
pub(crate) const DISC_INX: &str = "cdxmedia/cdx.inx";
/// The disc's pictures (`XPR_TEXTURES`).
const DISC_XPR: &str = "cdxmedia/cdx.xpr";
/// The disc's sounds (`ui\sound_<n>.wav`).
const DISC_XWB: &str = "cdxmedia/cdx.xwb";
/// The disc's font (`FONT`).
const DISC_FONT: &str = "cdxmedia/ArialUni.Ttf";
/// The disc's sound bed (`AMBIENT`).
const DISC_AMBIENT: &str = "cdxmedia/ambient/ambient.wma";
/// The videos' frames a second (convert_demos.py's `VIDEO_FPS`; play_demos.rs `VIDEO_FPS` plays them
/// at it, and previews every second one).
pub const VIDEO_FPS: u32 = 30;
/// The videos' JPEG quality (`-q:v`, convert_demos.py's).
const VIDEO_QUALITY: u32 = 5;
/// A video's black and silent lead-in to cut, by its stem: the seconds and its sound's sample rate
/// (convert_demos.py's `VIDEO_TRIM`: Amped2.xmv holds 163 black frames at 30 a second and 6 s of silent
/// sound before its first picture at 5.438 s; the cut is 163 / 30 = 5.433 s, the picture cut by time,
/// the sound by its samples, as the XMV reader's sound times don't follow the samples).
pub const TRIM: [(&str, f64, u32); 1] = [("amped2", 5.433, 48_000)];
/// The bytes of WAV a byte of the sound bed's WMA makes, for the room check: a fit, rounded up
/// (ambient.wma's 6,438,726 bytes made 56,508,544: 8.8).
const WAV_PER_WMA: u64 = 10;
/// The bytes of a video file a second of it holds, for the estimate of one whose header doesn't say its
/// length: a fit, from the five (Amped2.xmv 435,000 a second, fable 336,000, halo2.bik 495,000, pso
/// 318,000, sudeki 418,000).
const VIDEO_BYTES_PER_SECOND: f64 = 400_000.0;
/// The most a file of the disc read whole may hold (cdx.xpr, the largest, has 1.7 MB).
const MAX_READ: u64 = 64 << 20;
/// How much is copied at a time (import.rs's `CHUNK`).
const CHUNK: usize = 4 << 20;
/// The bytes an XMV header needs for `length`: the duration's u32 at +28.
const XMV_HEAD: usize = 32;
/// A video's length estimate is taken only within this many seconds (Reloaded's own bound, as
/// movies.rs `MOST_FRAMES`: a header past it isn't believed). The longest of the five is 157 s.
const LONGEST: f64 = 36_000.0;

/// A video's lead-in cut (`TRIM`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Trim {
    /// the seconds cut from its picture
    pub seconds: f64,
    /// its sound's sample rate, which the cut's samples are counted in
    pub rate: u32,
}

impl Trim {
    /// `.done`'s line for it: "trim 5.433 48000" (convert_demos.py's `mark`).
    pub fn mark(&self) -> String {
        format!("trim {} {}", self.seconds, self.rate)
    }

    /// The samples cut from its sound: its seconds times the rate, rounded (260,784 for Amped 2's).
    pub fn samples(&self) -> u64 {
        (self.seconds * self.rate as f64).round() as u64
    }
}

/// The cut of the video `stem` (`TRIM`), if it has one.
pub fn trim_of(stem: &str) -> Option<Trim> {
    TRIM.iter().find(|(s, ..)| s.eq_ignore_ascii_case(stem)).map(|&(_, seconds, rate)| Trim { seconds, rate })
}

/// ffmpeg's arguments for a video read from `input` into the folder `dir` (convert_demos.py's command,
/// with `-nostats -progress pipe:1` for the progress, as movies.rs `args`): the first picture stream
/// at `VIDEO_FPS` and JPEG quality `VIDEO_QUALITY` into `%04d.jpg`, the cut taken off its start by
/// time (`trim`, then its times from 0), and the first sound stream, if any, stereo at 44.1 kHz into
/// audio.wav, the cut taken off by samples.
pub fn video_args(input: &OsStr, dir: &Path, trim: Option<Trim>) -> Vec<OsString> {
    let mut a: Vec<OsString> = ["-hide_banner", "-loglevel", "error", "-nostdin", "-nostats", "-progress", "pipe:1", "-y", "-i"]
        .iter().map(OsString::from).collect();
    a.push(input.to_os_string());
    let fps = format!("fps={VIDEO_FPS}");
    let vf = match trim {
        Some(t) => format!("trim=start={},setpts=PTS-STARTPTS,{fps}", t.seconds),
        None => fps,
    };
    let quality = VIDEO_QUALITY.to_string();
    a.extend(["-map", "0:v:0", "-vf", vf.as_str(), "-q:v", quality.as_str()].iter().map(OsString::from));
    a.push(movies::frames_pattern(dir));
    a.extend(["-map", "0:a:0?"].iter().map(OsString::from));
    if let Some(t) = trim {
        a.push("-af".into());
        a.push(format!("atrim=start_sample={},asetpts=PTS-STARTPTS", t.samples()).into());
    }
    a.extend(["-ac", "2", "-ar", "44100"].iter().map(OsString::from));
    a.push(dir.join(AUDIO).into_os_string());
    a
}

/// ffmpeg's arguments for the sound bed read from `input` into the WAV `to` (convert_demos.py's
/// `convert_ambient`: stereo at 44.1 kHz), `-f wav` named as `to` is a `.part` file.
pub fn ambient_args(input: &OsStr, to: &Path) -> Vec<OsString> {
    let mut a: Vec<OsString> = ["-hide_banner", "-loglevel", "error", "-nostdin", "-nostats", "-progress", "pipe:1", "-y", "-i"]
        .iter().map(OsString::from).collect();
    a.push(input.to_os_string());
    a.extend(["-ac", "2", "-ar", "44100", "-f", "wav"].iter().map(OsString::from));
    a.push(to.as_os_str().to_os_string());
    a
}

/// Whether `dir` is a whole video's folder (convert_demos.py's check, and its frames counted): its
/// `.done` says as many frames as it has, at least one, then the cut it was made with (`Trim::mark`,
/// none without), and its audio.wav is there.
pub fn whole(dir: &Path, trim: Option<Trim>) -> bool {
    let Ok(done) = fs::read_to_string(dir.join(DONE)) else { return false };
    let mut lines = done.lines();
    let Some(frames) = lines.next().and_then(|l| l.trim().parse::<usize>().ok()).filter(|&n| n > 0) else { return false };
    let marks: Vec<String> = lines.map(str::to_string).collect();
    marks == trim.map(|t| t.mark()).into_iter().collect::<Vec<_>>() && dir.join(AUDIO).is_file() && jpegs(dir) == frames
}

/// The JPEG frames in `dir`.
fn jpegs(dir: &Path) -> usize {
    fs::read_dir(dir).map(|d| d.flatten().filter(|e| e.file_name().to_string_lossy().to_ascii_lowercase().ends_with(".jpg")).count()).unwrap_or(0)
}

/// A video's length in seconds, about, from its first bytes `head`: a Bink's from its header (movies.rs
/// `bink`); an XMV's (`xobX` at +12) from the duration at +28, which ffmpeg's XMV reader takes for
/// milliseconds but is about twice the length ffmpeg converts on this disc, so it is halved (a fit:
/// fable 208,608 for 3,131 frames at 30 a second, pso 314,583 for 4,711, sudeki 218,081 for 3,265,
/// Amped2 276,650 for 4,049 before its cut; within 3%, for the bar and the room only); else, or past
/// `LONGEST`, from the file's `size` (`VIDEO_BYTES_PER_SECOND`).
pub fn length(head: &[u8], size: u64) -> f64 {
    let header = if let Some(b) = movies::bink(head) {
        Some(b.seconds())
    } else if head.len() >= XMV_HEAD && &head[12..16] == b"xobX" {
        Some(u32::from_le_bytes([head[28], head[29], head[30], head[31]]) as f64 / 2000.0)
    } else {
        None
    };
    header.filter(|s| *s > 0.0 && *s <= LONGEST).unwrap_or(size as f64 / VIDEO_BYTES_PER_SECOND)
}

/// A video to make.
#[derive(Clone, PartialEq, Debug)]
pub struct Video {
    /// its folder's name: the file's stem in lower case (bf/cdx.rs `video_stem`)
    pub stem: String,
    /// the disc's file
    pub item: Item,
    /// its cut (`TRIM`)
    pub trim: Option<Trim>,
    /// its length after the cut, about (`length`)
    pub seconds: f64,
    /// the frames it makes, about: the seconds times `VIDEO_FPS` (the bar's)
    pub frames: u64,
}

/// How a part of the launcher is made.
#[derive(Clone, PartialEq, Debug)]
pub enum Make {
    /// cdx.xpr's texture of that place, to a PNG
    Picture(usize),
    /// cdx.xwb's wave of that place, to a WAV
    Sound(usize),
    /// the disc's file, copied as it is (the font, a preview)
    Copy(Item),
    /// the sound bed, through ffmpeg
    Ambient(Item),
    /// a video, through ffmpeg
    Video(Video),
}

impl Make {
    /// Whether it needs ffmpeg.
    pub fn ffmpeg(&self) -> bool {
        matches!(self, Make::Ambient(_) | Make::Video(_))
    }
}

/// A part of the launcher: its path in the launcher's folder (`/` between names: `ui/background.png`,
/// `videos/amped2`), how it is made, and the bytes it needs, about (the room check).
#[derive(Clone, PartialEq, Debug)]
pub struct Part {
    /// its path in the launcher's folder
    pub name: String,
    /// how it is made
    pub make: Make,
    /// the bytes it takes, about
    pub need: u64,
}

impl Part {
    /// Its frames, about, for a video; 0 for another part.
    pub fn frames(&self) -> u64 {
        match &self.make {
            Make::Video(v) => v.frames,
            _ => 0,
        }
    }
}

/// What the conversion will do (`plan`).
#[derive(Clone, PartialEq, Debug)]
pub struct Plan {
    /// the launcher's folder: `<game>\converted\demos`
    pub dir: PathBuf,
    /// the parts to make, in order: the pictures, the font, the previews, the sounds, then the sound bed
    /// and the videos (ffmpeg's), in name order
    pub make: Vec<Part>,
    /// the config to write last, when the one there isn't the disc's (None: it is there)
    pub config: Option<Item>,
    /// the parts there already
    pub kept: Vec<String>,
    /// what can't be made, and why (a file the disc lacks, a name that can't be a file's)
    pub left_out: Vec<(String, String)>,
    /// the disc's cdx.xpr, the pictures' source
    pub xpr: Option<Item>,
    /// the disc's cdx.xwb, the sounds' source
    pub xwb: Option<Item>,
    /// the free bytes on the folder's drive, if the system says (asked only with something to make)
    pub free: Option<u64>,
}

impl Plan {
    /// Whether a part to make needs ffmpeg.
    pub fn needs_ffmpeg(&self) -> bool {
        self.make.iter().any(|p| p.make.ffmpeg())
    }

    /// Whether there's nothing to make or write.
    pub fn nothing(&self) -> bool {
        self.make.is_empty() && self.config.is_none()
    }

    /// The bytes the parts to make need, about: all of them with an ffmpeg, else those without it.
    pub fn need(&self, ffmpeg: bool) -> u64 {
        let parts = self.make.iter().filter(|p| ffmpeg || !p.make.ffmpeg()).fold(0u64, |sum, p| sum.saturating_add(p.need));
        parts.saturating_add(self.config.as_ref().map_or(0, |c| c.size))
    }

    /// What the conversion is to do, in a line; `ffmpeg` whether one runs (found, or none needed).
    /// Without one, the line ends on what is made now and what waits for it (the config waits too:
    /// `convert` writes it only after ffmpeg's parts).
    pub fn line(&self, ffmpeg: bool) -> String {
        if self.nothing() {
            return "The Game Demos launcher is there already: nothing to convert.".into();
        }
        let videos: Vec<&Video> = self.make.iter().filter_map(|p| match &p.make { Make::Video(v) => Some(v), _ => None }).collect();
        let minutes = videos.iter().map(|v| v.seconds).sum::<f64>() / 60.0;
        let parts = self.make.len() + usize::from(self.config.is_some());
        let film = match videos.len() {
            0 => String::new(),
            1 => format!("1 video, {minutes:.0} min; "),
            n => format!("{n} videos, {minutes:.0} min; "),
        };
        let free = self.free.map_or(String::new(), |f| format!("; {} free on the drive", gb(f)));
        let noun = if parts == 1 { "part" } else { "parts" };
        let line = format!("The Game Demos launcher: {parts} {noun} to make ({film}about {}), {} there already{free}.", gb(self.need(true)),
                           self.kept.len());
        if ffmpeg || !self.needs_ffmpeg() {
            return line;
        }
        let now = self.make.iter().filter(|p| !p.make.ffmpeg()).count();
        let wait = if parts - now == 1 { "the other one waits".to_string() } else { format!("the other {} wait", parts - now) };
        match now {
            0 => format!("{line} Without ffmpeg, they wait for it."),
            1 => format!("{line} Without ffmpeg, the one that doesn't need it is made now, and {wait} for it."),
            n => format!("{line} Without ffmpeg, the {n} that don't need it are made now, and {wait} for it."),
        }
    }
}

/// The disc's file `item`, read whole (`MAX_READ` at the most).
fn read(disc: &mut Disc, item: &Item) -> io::Result<Vec<u8>> {
    if item.size > MAX_READ {
        return Err(io::Error::new(io::ErrorKind::InvalidData, format!("{} bytes, more than any of the launcher's files", item.size)));
    }
    let mut bytes = vec![0u8; item.size as usize];
    disc.stream(item)?.read_exact(&mut bytes)?;
    Ok(bytes)
}

/// A path of the launcher's folder (`/` between names) in `dir`, if each of its names can be a file's
/// (bf/xdvdfs.rs `safe_name`, #763's rule for anything the import writes), and so is its `.part` name.
fn place(dir: &Path, name: &str) -> Option<PathBuf> {
    let names: Vec<&str> = name.split('/').collect();
    let last = names.last()?;
    (names.iter().all(|n| safe_name(n)) && safe_name(&format!(".{last}.{PART}"))).then(|| names.iter().fold(dir.to_path_buf(), |p, n| p.join(n)))
}

/// The disc's launcher (the module notes) and what to do with each of its parts in
/// `<game>\converted\demos`: a part there already kept, the rest made, what the disc lacks left out.
/// None when the disc has no launcher (no `cdxmedia\cdx.inx`); a config that doesn't read is a failure.
pub fn plan(disc: &mut Disc, game: &Path) -> Result<Option<Plan>, Failure> {
    let dir = game.join(CONVERTED).join(DEMOS);
    let Some(inx) = disc.file(DISC_INX) else { return Ok(None) };
    let text = read(disc, &inx).map_err(|e| Failure::Unreadable(inx.path.clone(), e.to_string()))?;
    let media = cdx::media(&cdx::parse(&text));
    let mut make = Vec::new();
    let mut kept = Vec::new();
    let mut left_out = Vec::new();
    let mut add = |name: String, made: Make, need: u64, make: &mut Vec<Part>| {
        let there = match &made {
            Make::Video(v) => whole(&dir.join(VIDEOS).join(&v.stem), v.trim),
            _ => place(&dir, &name).is_some_and(|p| p.is_file()),
        };
        if there {
            kept.push(name);
        } else {
            make.push(Part { name, make: made, need });
        }
    };
    // (the pictures: a PNG at most a picture's RGBA bytes, the background's 2 MiB)
    let xpr = disc.file(DISC_XPR);
    for (i, n) in XPR_TEXTURES.iter().enumerate() {
        match &xpr {
            Some(_) => add(format!("{UI}/{n}.png"), Make::Picture(i), 2 << 20, &mut make),
            None => left_out.push((format!("{UI}/{n}.png"), "the disc has no cdxmedia\\cdx.xpr".into())),
        }
    }
    match disc.file(DISC_FONT) {
        Some(font) => add(format!("{UI}/{FONT}"), Make::Copy(font.clone()), font.size, &mut make),
        None => left_out.push((format!("{UI}/{FONT}"), "the disc has no cdxmedia\\ArialUni.Ttf".into())),
    }
    for picture in &media.pictures {
        let key = cdx::key_of(picture);
        let name = format!("{MEDIA}/{key}");
        match (disc.file(&key), place(&dir, &name)) {
            (_, None) => left_out.push((name, "its name can't be a file's".into())),
            (None, _) => left_out.push((name, format!("the disc has no {picture}"))),
            (Some(item), Some(_)) => add(name, Make::Copy(item.clone()), item.size, &mut make),
        }
    }
    let xwb = disc.file(DISC_XWB);
    match &xwb {
        Some(bank) => {
            let mut head = Vec::new();
            let directory = disc.stream(bank).and_then(|r| r.take(audio::XWB_HEAD).read_to_end(&mut head)).map(|_| audio::xwb_directory(&head));
            match directory {
                Ok(waves) if !waves.is_empty() => {
                    for (i, (_, _, range)) in waves.iter().enumerate() {
                        // (an ADPCM wave's 36 bytes make 64 samples of 2: 3.6 times its bytes at most)
                        add(format!("{UI}/sound_{i}.wav"), Make::Sound(i), range.len() as u64 * 4 + 44, &mut make);
                    }
                }
                _ => left_out.push((format!("{UI}/sound_*.wav"), "the disc's cdxmedia\\cdx.xwb has no waves that read".into())),
            }
        }
        None => left_out.push((format!("{UI}/sound_*.wav"), "the disc has no cdxmedia\\cdx.xwb".into())),
    }
    match disc.file(DISC_AMBIENT) {
        Some(bed) => add(format!("{UI}/{AMBIENT}"), Make::Ambient(bed.clone()), bed.size.saturating_mul(WAV_PER_WMA), &mut make),
        None => left_out.push((format!("{UI}/{AMBIENT}"), "the disc has no cdxmedia\\ambient\\ambient.wma".into())),
    }
    for (stem, path) in &media.videos {
        let name = format!("{VIDEOS}/{stem}");
        let Some(item) = disc.file(&path.replace('\\', "/")) else {
            left_out.push((name, format!("the disc has no {path}")));
            continue;
        };
        if place(&dir, &name).is_none() {
            left_out.push((name, "its name can't be a folder's".into()));
            continue;
        }
        let trim = trim_of(stem);
        let mut head = Vec::new();
        let _ = disc.stream(&item).and_then(|r| r.take(movies::HEAD.max(XMV_HEAD as u64)).read_to_end(&mut head));
        let seconds = (length(&head, item.size) - trim.map_or(0.0, |t| t.seconds)).max(0.0);
        let frames = ((seconds * VIDEO_FPS as f64).round() as u64).max(1);
        let need = (seconds * BYTES_PER_SECOND) as u64;
        add(name, Make::Video(Video { stem: stem.clone(), item, trim, seconds, frames }), need, &mut make);
    }
    let config = match place(&dir, INX).and_then(|p| fs::read(p).ok()) {
        Some(there) if there == text => {
            kept.push(INX.into());
            None
        }
        _ => Some(inx),
    };
    let mut plan = Plan { dir, make, config, kept, left_out, xpr, xwb, free: None };
    if !plan.nothing() {
        plan.free = import::free_space(&plan.dir);
    }
    Ok(Some(plan))
}

/// How far the conversion is (`convert`'s calls: as each part starts, and as ffmpeg says a video's
/// progress, about twice a second).
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Progress {
    /// the part being made (`Part::name`)
    pub name: String,
    /// its place among the parts to make, from 0
    pub index: usize,
    /// how many there are to make
    pub parts: usize,
    /// a video's frames written so far
    pub frame: u64,
    /// a video's frames when whole, about (0 for another part)
    pub frames: u64,
    /// the frames of the videos before it
    pub done: u64,
    /// the frames of all the videos to make
    pub total: u64,
}

impl Progress {
    /// How far, from 0 to 1: by the videos' frames, or by the parts when there's no video to make.
    pub fn share(&self) -> f32 {
        match (self.total, self.parts) {
            (0, 0) => 1.0,
            (0, parts) => self.index as f32 / parts as f32,
            (total, _) => ((self.done + self.frame.min(self.frames)) as f64 / total as f64).min(1.0) as f32,
        }
    }

    /// "videos/amped2, 17 of 22: 1,234 of 3,987 frames (36% of the launcher)", or for another part
    /// "ui/ambient.wav, 16 of 22".
    pub fn line(&self) -> String {
        if self.frames == 0 {
            return format!("{}, {} of {}", self.name, self.index + 1, self.parts);
        }
        format!("{}, {} of {}: {} of {} frames ({:.0}% of the launcher)", self.name, self.index + 1, self.parts, grouped(self.frame.min(self.frames)),
                grouped(self.frames), self.share() * 100.0)
    }
}

/// What a conversion did (`convert`).
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Summary {
    /// the parts made
    pub made: usize,
    /// the parts there already
    pub kept: usize,
    /// the parts that weren't made, and why
    pub failed: Vec<(String, String)>,
    /// what couldn't be made (`Plan::left_out`)
    pub left_out: Vec<(String, String)>,
    /// the parts left for an ffmpeg (there was none)
    pub waiting: usize,
    /// the files written (frames, sounds, pictures ...)
    pub files: u64,
    /// their bytes
    pub bytes: u64,
    /// how long it took
    pub seconds: f64,
    /// the ffmpeg's version, when one ran
    pub ffmpeg: Option<String>,
    /// whether the config is in the launcher's folder at the end, so play_demos.rs reads the launcher
    pub ready: bool,
}

impl Summary {
    /// Whether the whole launcher is there.
    pub fn complete(&self) -> bool {
        self.ready && self.waiting == 0 && self.failed.is_empty() && self.left_out.is_empty()
    }

    /// What it did, a line each: what was converted (or that it was there), then what wasn't
    /// (`problems`).
    pub fn lines(&self) -> Vec<(Kind, String)> {
        let mut out = Vec::new();
        let with = self.ffmpeg.as_ref().map_or(String::new(), |v| format!(" with ffmpeg {v}"));
        let files = if self.files == 1 { "1 file".to_string() } else { format!("{} files", grouped(self.files)) };
        if self.made == 0 && self.failed.is_empty() {
            if self.waiting == 0 {
                out.push((Kind::Text, "The Game Demos launcher was there already: nothing was converted.".into()));
            }
        } else if self.made > 0 && self.kept == 0 && self.waiting == 0 {
            out.push((Kind::Text, format!("Converted the Game Demos launcher ({}, {files}) in {}{with}.", gb(self.bytes), movies::took(self.seconds))));
        } else if self.made > 0 {
            let all = self.made + self.kept + self.failed.len() + self.waiting;
            let were = if self.kept == 1 { "was" } else { "were" };
            out.push((Kind::Text, format!("Converted {} of the Game Demos launcher's {all} parts ({}, {files}) in {}{with}; {} {were} there already.",
                                          self.made, gb(self.bytes), movies::took(self.seconds), self.kept)));
        }
        out.extend(self.problems());
        out
    }

    /// The parts that didn't convert, a warning and `LISTED` of them (movies.rs `listed`), then what
    /// couldn't be made.
    pub fn problems(&self) -> Vec<(Kind, String)> {
        let mut out = Vec::new();
        if !self.failed.is_empty() {
            let one = self.failed.len() == 1;
            out.push((Kind::Warn, format!("{} {} of the Game Demos launcher didn't convert (the launcher goes on without {}):", self.failed.len(),
                                          if one { "part" } else { "parts" }, if one { "it" } else { "them" })));
            movies::listed(&mut out, self.failed.iter().map(|(name, why)| format!("{name}: {why}")));
        }
        movies::listed(&mut out, self.left_out.iter().map(|(name, why)| format!("{name} isn't converted: {why}.")));
        out
    }
}

/// Why the conversion didn't happen, or stopped.
#[derive(Clone, PartialEq, Debug)]
pub enum Failure {
    /// the source didn't open (import.rs's words)
    Source(import::Failure),
    /// the disc's config didn't read: its path, and why
    Unreadable(String, String),
    /// the drive hasn't the room: the folder, the bytes needed (about) and free
    NoRoom { dir: PathBuf, need: u64, free: u64 },
    /// the launcher's folder can't be made
    CantWrite(PathBuf, String),
    /// stopped (Esc, the window closed)
    Stopped,
}

impl Failure {
    /// The message (Reloaded's own words).
    pub fn lines(&self) -> Vec<(Kind, String)> {
        let mut out = Vec::new();
        match self {
            Failure::Source(f) => {
                out.push((Kind::Warn, "The Game Demos launcher wasn't converted: the disc's files didn't read.".into()));
                out.extend(f.lines().into_iter().map(|(k, t)| (if k == Kind::Title { Kind::Text } else { k }, t)));
            }
            Failure::Unreadable(path, why) => {
                out.push((Kind::Warn, format!("The Game Demos launcher wasn't converted: the disc's {} didn't read.", path.replace('/', "\\"))));
                out.push((Kind::Note, why.clone()));
            }
            Failure::NoRoom { dir, need, free } => {
                out.push((Kind::Warn, format!("The Game Demos launcher wasn't converted: it needs about {} free on the drive, and it has {}:", gb(*need),
                                              gb(*free))));
                out.push((Kind::Path, game_dir::shown(dir)));
                out.push((Kind::Text, "Free some room, then drop the disc image again: Reloaded converts the launcher, and copies nothing it has already.".into()));
            }
            Failure::CantWrite(dir, why) => {
                out.push((Kind::Warn, "The Game Demos launcher wasn't converted: Reloaded can't write its folder:".into()));
                out.push((Kind::Path, game_dir::shown(dir)));
                out.push((Kind::Note, why.clone()));
            }
            Failure::Stopped => {
                out.push((Kind::Title, "The conversion of the Game Demos launcher was stopped".into()));
                out.push((Kind::Text, "The game's files are in, and so is what was converted so far: import the image again to convert the rest.".into()));
            }
        }
        out
    }
}

/// What came of the launcher's part of an import (`run`).
#[derive(Clone, PartialEq, Debug)]
pub enum Outcome {
    /// the disc has no launcher (no `cdxmedia\cdx.inx`): there's nothing to make, and the title leaves
    /// DEMOS out, as the game's does without demos.xbe
    Absent,
    /// made (ffmpeg ran, or nothing needed it): what was done
    Converted(Summary),
    /// no ffmpeg: what was made without it (the parts ffmpeg makes wait for the next import, and the
    /// config with them)
    NoFfmpeg(NoFfmpeg, Summary),
    /// it didn't happen (the source, the config, the room, the folder)
    Failed(Failure),
}

impl Outcome {
    /// Whether the whole launcher is there, or the disc has none: the screen goes on to the game by
    /// itself then.
    pub fn complete(&self) -> bool {
        match self {
            Outcome::Absent => true,
            Outcome::Converted(s) => s.complete(),
            _ => false,
        }
    }

    /// Whether the launcher's config is in place, so the title shows DEMOS (play_demos.rs also needs
    /// its background and font).
    pub fn ready(&self) -> bool {
        matches!(self, Outcome::Converted(s) | Outcome::NoFfmpeg(_, s) if s.ready)
    }

    /// What the import says of the launcher; `screen`: on the import's screen, else on the console. Its
    /// no-ffmpeg message alone (movies.rs `NoFfmpeg::lines`; play_import.rs says it with the movies'
    /// when theirs is one too), then what else went wrong (`Summary::problems`).
    pub fn lines(&self, screen: bool) -> Vec<(Kind, String)> {
        match self {
            Outcome::Absent => vec![(Kind::Note, "The disc has no Game Demos launcher (cdxmedia\\cdx.inx), so the title leaves DEMOS out.".into())],
            Outcome::Converted(s) => s.lines(),
            Outcome::NoFfmpeg(no, s) => [no.lines(screen, movies::Missing { missing: 0, movies: 0, launcher: true }), s.problems()].concat(),
            Outcome::Failed(f) => f.lines(),
        }
    }
}

/// A step of the conversion, as `run` tells it.
pub enum Step<'a> {
    /// ffmpeg found
    Found(&'a Ffmpeg),
    /// the launcher looked at: what will be made, and whether an ffmpeg runs (found, or none needed;
    /// `Plan::line`'s)
    Planned(&'a Plan, bool),
    /// a part's progress
    Part(&'a Progress),
    /// a part ended: its place, its name, and its files, bytes and seconds, or why it wasn't made
    Ended { index: usize, parts: usize, name: &'a str, result: &'a Result<(u64, u64, f64), String> },
}

/// The launcher's part of the import of `source` into `game`: `run_with` the ffmpeg `find` finds. None
/// when stopped.
pub fn run(source: &Path, game: &Path, tell: &mut dyn FnMut(Step), stop: &AtomicBool) -> Option<Outcome> {
    run_with(source, game, tell, stop, movies::find)
}

/// `run`, with `find` the way to ffmpeg: the launcher planned first (`plan`), ffmpeg looked for only when
/// a part needs it, then `convert`. None when stopped (in ffmpeg's questions too).
pub fn run_with(source: &Path, game: &Path, tell: &mut dyn FnMut(Step), stop: &AtomicBool,
                find: impl FnOnce(&AtomicBool) -> Result<Ffmpeg, NoFfmpeg>) -> Option<Outcome> {
    let started = Instant::now();
    let mut disc = match import::open(source) {
        Ok(disc) => disc,
        Err(f) => return Some(Outcome::Failed(Failure::Source(f))),
    };
    let plan = match plan(&mut disc, game) {
        Ok(Some(plan)) => plan,
        Ok(None) => return Some(Outcome::Absent),
        Err(f) => return Some(Outcome::Failed(f)),
    };
    let ffmpeg = if plan.needs_ffmpeg() {
        match find(stop) {
            Ok(f) => Ok(Some(f)),
            Err(_) if stop.load(Ordering::Relaxed) => return None,
            Err(no) => Err(no),
        }
    } else {
        Ok(None)
    };
    if let Ok(Some(f)) = &ffmpeg {
        tell(Step::Found(f));
    }
    let found = match &ffmpeg {
        Ok(f) => Some(f.as_ref()),
        Err(_) => None,
    };
    match (convert(&mut disc, &plan, found, tell, stop, started), ffmpeg) {
        (Err(Failure::Stopped), _) => None,
        (Err(f), _) => Some(Outcome::Failed(f)),
        (Ok(summary), Err(no)) => Some(Outcome::NoFfmpeg(no, summary)),
        (Ok(summary), Ok(_)) => Some(Outcome::Converted(summary)),
    }
}

/// The disc's cdx.xpr and cdx.xwb, each read once, when a part first needs it.
#[derive(Default)]
struct Sources {
    /// cdx.xpr's bytes, or why they didn't read (None before a picture needs them)
    xpr: Option<Result<Vec<u8>, String>>,
    /// cdx.xwb's bytes, or why they didn't read (None before a sound needs them)
    xwb: Option<Result<Vec<u8>, String>>,
}

/// Makes the parts `plan` has to make, read from `disc` into its folder, each step told to `tell`, then
/// writes the config (the module notes). `ffmpeg`: `Some(Some(it))` the one found, `Some(None)` none
/// needed, `None` one needed and none there: the parts that need it then wait for the next import, and
/// the config with them. `stop` ends it within ffmpeg's poll or a copy's 4 MiB. A part that isn't made
/// is said and the others go on. `started`: when the launcher's part began, for the time it took.
fn convert(disc: &mut Disc, plan: &Plan, ffmpeg: Option<Option<&Ffmpeg>>, tell: &mut dyn FnMut(Step), stop: &AtomicBool, started: Instant) -> Result<Summary, Failure> {
    // (the parts made now: all of them with ffmpeg or none needed, else those without it)
    let runs = ffmpeg.is_some();
    tell(Step::Planned(plan, runs));
    let with = ffmpeg.flatten();
    let todo: Vec<&Part> = plan.make.iter().filter(|p| runs || !p.make.ffmpeg()).collect();
    let mut summary = Summary { kept: plan.kept.len(), left_out: plan.left_out.clone(), ffmpeg: with.map(|f| f.version.clone()),
                                waiting: plan.make.len() - todo.len(), ..Default::default() };
    if plan.nothing() {
        summary.ready = true;
        summary.seconds = started.elapsed().as_secs_f64();
        return Ok(summary);
    }
    let need = plan.need(runs).saturating_add(MARGIN);
    if let Some(free) = plan.free.filter(|&f| f < need) {
        return Err(Failure::NoRoom { dir: plan.dir.clone(), need, free });
    }
    fs::create_dir_all(&plan.dir).map_err(|e| Failure::CantWrite(plan.dir.clone(), e.to_string()))?;
    let total = todo.iter().fold(0u64, |sum, p| sum.saturating_add(p.frames()));
    // (the config, written last, is the last part: when ffmpeg runs, or none is needed)
    let config = plan.config.as_ref().filter(|_| runs);
    let parts = todo.len() + usize::from(config.is_some());
    let mut done = 0u64;
    let mut sources = Sources::default();
    for (index, part) in todo.iter().enumerate() {
        if stop.load(Ordering::Relaxed) {
            return Err(Failure::Stopped);
        }
        let one = Instant::now();
        let frames = part.frames();
        let mut step = |frame: u64| tell(Step::Part(&Progress { name: part.name.clone(), index, parts, frame, frames, done, total }));
        step(0);
        let result = match make_one(disc, plan, part, with, &mut sources, &mut step, stop) {
            Err(One::Stopped) => return Err(Failure::Stopped),
            Err(One::Failed(why)) => Err(why),
            Ok((files, bytes)) => Ok((files, bytes, one.elapsed().as_secs_f64())),
        };
        match &result {
            Ok((files, bytes, _)) => {
                summary.made += 1;
                summary.files += files;
                summary.bytes += bytes;
            }
            Err(why) => summary.failed.push((part.name.clone(), why.clone())),
        }
        tell(Step::Ended { index, parts, name: &part.name, result: &result });
        done = done.saturating_add(frames);
    }
    // (the config, last: only once the parts ffmpeg makes have run, the module notes; there already
    // from an earlier import, it stays)
    match config {
        None => summary.ready = plan.config.is_none(),
        Some(item) => {
            if stop.load(Ordering::Relaxed) {
                return Err(Failure::Stopped);
            }
            let one = Instant::now();
            let index = todo.len();
            tell(Step::Part(&Progress { name: INX.into(), index, parts, frame: 0, frames: 0, done, total }));
            let result = place(&plan.dir, INX).ok_or_else(|| "its name can't be a file's".to_string())
                .and_then(|to| read(disc, item).map_err(|e| e.to_string()).and_then(|bytes| write_file(&to, &bytes).map_err(|e| e.to_string())))
                .map(|bytes| (1, bytes, one.elapsed().as_secs_f64()));
            match &result {
                Ok((files, bytes, _)) => {
                    summary.made += 1;
                    summary.files += files;
                    summary.bytes += bytes;
                    summary.ready = true;
                }
                Err(why) => summary.failed.push((INX.into(), why.clone())),
            }
            tell(Step::Ended { index, parts, name: INX, result: &result });
        }
    }
    summary.seconds = started.elapsed().as_secs_f64();
    Ok(summary)
}

/// Makes one part into the launcher's folder (`Make`): its files and bytes.
fn make_one(disc: &mut Disc, plan: &Plan, part: &Part, ffmpeg: Option<&Ffmpeg>, sources: &mut Sources, step: &mut dyn FnMut(u64),
            stop: &AtomicBool) -> Result<(u64, u64), One> {
    let failed = |why: String| One::Failed(why);
    let to = place(&plan.dir, &part.name).ok_or_else(|| failed("its name can't be a file's".into()))?;
    if let Some(folder) = to.parent() {
        fs::create_dir_all(folder).map_err(|e| failed(format!("its folder couldn't be made: {e}")))?;
    }
    let written = |r: io::Result<u64>| r.map(|bytes| (1, bytes)).map_err(|e| failed(format!("it couldn't be written: {e}")));
    match &part.make {
        Make::Picture(i) => {
            let bytes = source(&mut sources.xpr, disc, plan.xpr.as_ref(), "cdx.xpr").map_err(failed)?;
            let textures = xpr::textures(bytes).map_err(|e| failed(format!("cdx.xpr: {e}")))?;
            let t = textures.get(*i).ok_or_else(|| failed(format!("cdx.xpr has {} textures, not {}", textures.len(), i + 1)))?;
            let rgba = xpr::decode(bytes, t).ok_or_else(|| failed(format!("cdx.xpr's texture {i} is in a format not read here (0x{:02X})", t.fmt)))?;
            let png = png(t.w, t.h, rgba).map_err(failed)?;
            written(write_file(&to, &png))
        }
        Make::Sound(i) => {
            let bank = source(&mut sources.xwb, disc, plan.xwb.as_ref(), "cdx.xwb").map_err(failed)?;
            let waves = audio::xwb_entries(bank);
            let (_, fmt, range) = waves.get(*i).cloned().ok_or_else(|| failed(format!("cdx.xwb has {} waves that read, not {}", waves.len(), i + 1)))?;
            let wav = audio::xwb_wav(bank, fmt, range).ok_or_else(|| failed("cdx.xwb's wave is in a format not read here".into()))?;
            written(write_file(&to, &wav))
        }
        Make::Copy(item) => copy(disc, item, &to, stop),
        Make::Ambient(item) => {
            let ffmpeg = ffmpeg.ok_or_else(|| failed("no ffmpeg".into()))?;
            ambient(ffmpeg, disc, item, &to, step, stop)
        }
        Make::Video(v) => {
            let ffmpeg = ffmpeg.ok_or_else(|| failed("no ffmpeg".into()))?;
            video(ffmpeg, disc, v, &to, step, stop)
        }
    }
}

/// The disc's `item` (cdx.xpr or cdx.xwb), read into `slot` the first time a part needs it.
fn source<'a>(slot: &'a mut Option<Result<Vec<u8>, String>>, disc: &mut Disc, item: Option<&Item>, what: &str) -> Result<&'a [u8], String> {
    let read = slot.get_or_insert_with(|| match item {
        Some(item) => read(disc, item).map_err(|e| format!("the disc's {what} didn't read: {e}")),
        None => Err(format!("the disc has no {what}")),
    });
    read.as_deref().map_err(Clone::clone)
}

/// The PNG file of a `w` x `h` RGBA8 picture, through Bevy's image type (as play_prompt_sheet.rs writes
/// its sheet).
fn png(w: u32, h: u32, rgba: Vec<u8>) -> Result<Vec<u8>, String> {
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    let image = bevy::image::Image::new(Extent3d { width: w, height: h, depth_or_array_layers: 1 }, TextureDimension::D2, rgba,
                                        TextureFormat::Rgba8UnormSrgb, bevy::asset::RenderAssetUsages::default());
    let format = bevy::image::ImageFormat::Png.as_image_crate_format().ok_or("no PNG writer")?;
    let mut out = io::Cursor::new(Vec::new());
    image.try_into_dynamic().map_err(|e| format!("{e:?}"))?.write_to(&mut out, format).map_err(|e| format!("its PNG wasn't made: {e}"))?;
    Ok(out.into_inner())
}

/// The temporary name a file is written under till it is whole: `.<name>.part`, beside it.
fn temp_of(to: &Path) -> PathBuf {
    let name = to.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    to.with_file_name(format!(".{name}.{PART}"))
}

/// Writes `bytes` to `to`, under its temporary name first (`temp_of`), renamed when whole: its bytes.
fn write_file(to: &Path, bytes: &[u8]) -> io::Result<u64> {
    let temp = temp_of(to);
    let result = fs::write(&temp, bytes).and_then(|_| movies::rename(&temp, to));
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result.map(|_| bytes.len() as u64)
}

/// Copies the disc's file `item` to `to`, under its temporary name first, in `CHUNK`s with `stop` looked
/// at between them: one file and its bytes.
fn copy(disc: &mut Disc, item: &Item, to: &Path, stop: &AtomicBool) -> Result<(u64, u64), One> {
    let temp = temp_of(to);
    let result = (|| -> Result<(u64, u64), One> {
        let failed = |e: io::Error| One::Failed(format!("it couldn't be copied: {e}"));
        let mut out = fs::File::create(&temp).map_err(failed)?;
        let mut from = disc.stream(item).map_err(failed)?;
        let mut buf = vec![0u8; CHUNK.min(item.size as usize).max(1)];
        let mut left = item.size;
        while left > 0 {
            if stop.load(Ordering::Relaxed) {
                return Err(One::Stopped);
            }
            let n = (left as usize).min(buf.len());
            from.read_exact(&mut buf[..n]).map_err(failed)?;
            out.write_all(&buf[..n]).map_err(failed)?;
            left -= n as u64;
        }
        drop(out);
        movies::rename(&temp, to).map_err(failed)?;
        Ok((1, item.size))
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

/// The sound bed through ffmpeg into `to` (`ambient_args`), under its temporary name first.
fn ambient(ffmpeg: &Ffmpeg, disc: &mut Disc, item: &Item, to: &Path, step: &mut dyn FnMut(u64), stop: &AtomicBool) -> Result<(u64, u64), One> {
    let temp = temp_of(to);
    let wma = to.with_file_name(format!(".ambient.wma.{PART}"));
    let result = (|| -> Result<(u64, u64), One> {
        let input = movies::input_of(ffmpeg, disc, item, &wma, stop)?;
        movies::run_ffmpeg(ffmpeg, ambient_args(&input, &temp), step, stop)?;
        let bytes = fs::metadata(&temp).map(|m| m.len()).unwrap_or(0);
        if bytes == 0 {
            return Err(One::Failed("ffmpeg made no sound".into()));
        }
        movies::rename(&temp, to).map_err(|e| One::Failed(format!("it couldn't be renamed: {e}")))?;
        Ok((1, bytes))
    })();
    let _ = fs::remove_file(&wma);
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

/// One video into its folder `out` (`videos\<stem>`): ffmpeg writes `videos\.<stem>.part`
/// (`video_args`), its progress told to `step`; when it ends well with frames and a sound, its `.done`
/// is written and the folder renamed to `out` (one there already, not whole, taken away first). The
/// temporary folder and file are taken away on a failure or a stop. Its files and bytes.
fn video(ffmpeg: &Ffmpeg, disc: &mut Disc, v: &Video, out: &Path, step: &mut dyn FnMut(u64), stop: &AtomicBool) -> Result<(u64, u64), One> {
    let temp = temp_of(out);
    let ext = v.item.path.rsplit_once('.').map_or("video", |(_, e)| e).to_ascii_lowercase();
    let file = out.with_file_name(format!(".{}.{ext}.{PART}", v.stem));
    let result = (|| -> Result<(u64, u64), One> {
        let failed = |what: &str, e: io::Error| One::Failed(format!("{what}: {e}"));
        movies::remove_folder(&temp).map_err(|e| failed("its old temporary folder couldn't be taken away", e))?;
        fs::create_dir_all(&temp).map_err(|e| failed("its folder couldn't be made", e))?;
        let input = movies::input_of(ffmpeg, disc, &v.item, &file, stop)?;
        movies::run_ffmpeg(ffmpeg, video_args(&input, &temp, v.trim), step, stop)?;
        let frames = jpegs(&temp);
        if frames == 0 {
            return Err(One::Failed("ffmpeg made no frames".into()));
        }
        if !fs::metadata(temp.join(AUDIO)).is_ok_and(|m| m.len() > 0) {
            return Err(One::Failed("ffmpeg made no audio.wav".into()));
        }
        let done = format!("{frames}\n") + &v.trim.map_or(String::new(), |t| format!("{}\n", t.mark()));
        fs::write(temp.join(DONE), done).map_err(|e| failed("its .done couldn't be written", e))?;
        let (files, bytes) = fs::read_dir(&temp).map(|d| d.flatten().filter_map(|e| e.metadata().ok()).filter(|m| m.is_file())
            .fold((0u64, 0u64), |(n, b), meta| (n + 1, b + meta.len()))).unwrap_or_default();
        movies::remove_folder(out).map_err(|e| failed("an earlier folder of it couldn't be taken away", e))?;
        movies::rename(&temp, out).map_err(|e| failed("its folder couldn't be renamed", e))?;
        Ok((files, bytes))
    })();
    let _ = fs::remove_file(&file);
    if result.is_err() {
        let _ = fs::remove_dir_all(&temp);
    }
    result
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
        let dir = std::env::temp_dir().join(format!("bf_demos_test_{}_{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }

    /// `text` as cdx.inx stores it: UTF-16 LE with a byte-order mark.
    fn utf16(text: &str) -> Vec<u8> {
        let mut bytes = vec![0xFF, 0xFE];
        for unit in text.encode_utf16() {
            bytes.extend_from_slice(&unit.to_le_bytes());
        }
        bytes
    }

    /// An XPR0 file with one 4 x 4 DXT3 texture of one colour.
    fn xpr_file() -> Vec<u8> {
        let mut b = b"XPR0".to_vec();
        b.extend_from_slice(&0u32.to_le_bytes());
        b.extend_from_slice(&64u32.to_le_bytes());
        for v in [0x0004_0001u32, 0, 0, 0x29 | (0x0E << 8) | (1 << 16) | (2 << 20) | (2 << 24), 0, 0xFFFF_FFFF] {
            b.extend_from_slice(&v.to_le_bytes());
        }
        b.resize(64, 0xAD);
        b.extend_from_slice(&[0xFF; 8]);
        b.extend_from_slice(&[0x1F, 0x00, 0x1F, 0x00, 0, 0, 0, 0]);
        b
    }

    /// A wave bank (WBND v2) with one PCM wave of 4 samples, mono at 44,100: the bank's header, its
    /// segments' table, its data and one 24-byte entry.
    fn xwb_file() -> Vec<u8> {
        let mut b = vec![0u8; 0x200];
        b[..4].copy_from_slice(b"WBND");
        let put = |b: &mut Vec<u8>, at: usize, v: u32| b[at..at + 4].copy_from_slice(&v.to_le_bytes());
        // (the segments: bank data at 0x40, the entries at 0x100, no names, the waves at 0x180)
        put(&mut b, 4, 2);
        put(&mut b, 8, 0x40);
        put(&mut b, 16, 0x100);
        put(&mut b, 32, 0x180);
        // (the bank data: its count at +4, an entry's size at +24)
        put(&mut b, 0x44, 1);
        put(&mut b, 0x58, 24);
        // (the entry: its format, mono PCM at 44,100, and its data's place and length)
        put(&mut b, 0x104, (1 << 2) | (44_100 << 5));
        put(&mut b, 0x108, 0);
        put(&mut b, 0x10C, 8);
        b[0x180..0x188].copy_from_slice(&[1, 0, 2, 0, 3, 0, 4, 0]);
        b
    }

    /// A copy of a disc in a folder: default.xbe, the launcher's config naming a preview and two videos,
    /// its pictures, sounds and font, and one of the two videos.
    fn disc(root: &Path) {
        let cdx = root.join("cdxmedia");
        fs::create_dir_all(cdx.join("ambient")).unwrap();
        fs::create_dir_all(root.join("fx")).unwrap();
        fs::create_dir_all(root.join("videos")).unwrap();
        fs::write(root.join("default.xbe"), b"XBEH").unwrap();
        fs::write(cdx.join("cdx.inx"), utf16("[MainMenu]\nDemosMenu\nVideosMenu\n[DemosMenu]\nDemo1\n[Demo1]\nPreview=\"FX\\FX.png\"\n\
                                               [VideosMenu]\nVideo1\nVideo2\n[Video1]\nFileName=\"Videos\\Amped2.xmv\"\n[Video2]\nFileName=\"Videos\\gone.bik\"\n")).unwrap();
        fs::write(cdx.join("cdx.xpr"), xpr_file()).unwrap();
        fs::write(cdx.join("cdx.xwb"), xwb_file()).unwrap();
        fs::write(cdx.join("ArialUni.Ttf"), b"font").unwrap();
        fs::write(cdx.join("ambient/ambient.wma"), b"wma").unwrap();
        fs::write(root.join("fx/FX.png"), b"png").unwrap();
        let mut xmv = vec![0u8; 64];
        xmv[12..16].copy_from_slice(b"xobX");
        xmv[28..32].copy_from_slice(&20_000u32.to_le_bytes());
        fs::write(root.join("videos/Amped2.xmv"), xmv).unwrap();
    }

    /// The video's command: convert_demos.py's, Amped 2's cut by time and by samples, the sound's stream
    /// optional; the sound bed's names its format.
    #[test]
    fn the_commands() {
        let trim = trim_of("Amped2").unwrap();
        assert_eq!((trim.mark(), trim.samples()), ("trim 5.433 48000".to_string(), 260_784));
        let a: Vec<String> = video_args(OsStr::new("in.xmv"), Path::new("out"), Some(trim)).iter().map(|s| s.to_string_lossy().into_owned()).collect();
        let at = |s: &str| a.iter().position(|x| x == s).unwrap();
        assert_eq!(a[at("-vf") + 1], "trim=start=5.433,setpts=PTS-STARTPTS,fps=30");
        assert_eq!(a[at("-af") + 1], "atrim=start_sample=260784,asetpts=PTS-STARTPTS");
        assert_eq!(a[at("-q:v") + 1], "5");
        assert!(a.iter().any(|x| x == "0:a:0?") && a.last().unwrap().ends_with("audio.wav"));
        let plain: Vec<String> = video_args(OsStr::new("in.bik"), Path::new("out"), trim_of("halo2")).iter().map(|s| s.to_string_lossy().into_owned()).collect();
        assert!(plain.contains(&"fps=30".to_string()) && !plain.contains(&"-af".to_string()));
        let bed: Vec<String> = ambient_args(OsStr::new("a.wma"), Path::new(".ambient.wav.part")).iter().map(|s| s.to_string_lossy().into_owned()).collect();
        assert!(bed.ends_with(&["-ac", "2", "-ar", "44100", "-f", "wav", ".ambient.wav.part"].map(String::from)));
    }

    /// A video's folder is whole with its `.done`'s frames, its cut and its sound; the length of an XMV
    /// is its header's halved, of anything else its bytes'.
    #[test]
    fn whole_videos() {
        let s = scratch("whole");
        let dir = s.0.join("amped2");
        fs::create_dir_all(&dir).unwrap();
        for i in 1..=3 {
            fs::write(dir.join(format!("{i:04}.jpg")), b"").unwrap();
        }
        fs::write(dir.join(AUDIO), b"RIFF").unwrap();
        let trim = trim_of("amped2");
        fs::write(dir.join(DONE), "3\ntrim 5.433 48000\n").unwrap();
        assert!(whole(&dir, trim));
        assert!(!whole(&dir, None), "a cut it wasn't made with");
        fs::write(dir.join(DONE), "3\n").unwrap();
        assert!(whole(&dir, None) && !whole(&dir, trim), "convert_demos.py's marker without a cut");
        fs::write(dir.join(DONE), "3\r\ntrim 5.433 48000\r\n").unwrap();
        assert!(whole(&dir, trim), "convert_demos.py's on Windows, its lines ended by CR LF");
        fs::write(dir.join(DONE), "3\n").unwrap();
        fs::write(dir.join(DONE), "4\n").unwrap();
        assert!(!whole(&dir, None), "a frame missing");
        fs::write(dir.join(DONE), "3\n").unwrap();
        fs::remove_file(dir.join(AUDIO)).unwrap();
        assert!(!whole(&dir, None), "no sound");
        let mut xmv = vec![0u8; 32];
        xmv[12..16].copy_from_slice(b"xobX");
        xmv[28..32].copy_from_slice(&208_608u32.to_le_bytes());
        assert!((length(&xmv, 1) - 104.304).abs() < 1e-9);
        assert_eq!(length(b"nothing", 800_000), 2.0);
    }

    /// The plan of a disc copied into a folder, then a conversion without ffmpeg: what needs none is made
    /// (the pictures as PNGs, the sound as a WAV, the font and the preview copied), the sound bed and the
    /// video wait, and the config with them, so the launcher isn't ready; a video the disc lacks is left
    /// out. Then the same plan finds those parts there.
    #[test]
    fn without_ffmpeg() {
        let s = scratch("noff");
        let root = s.0.join("disc");
        disc(&root);
        let game = s.0.join("game");
        let mut d = import::open(&root).unwrap();
        let p = plan(&mut d, &game).unwrap().unwrap();
        assert_eq!(p.dir, game.join("converted").join("demos"));
        let names: Vec<&str> = p.make.iter().map(|m| m.name.as_str()).collect();
        assert_eq!(names, ["ui/background.png", "ui/xbox_logo.png", "ui/arrow_up.png", "ui/arrow_down.png", "ui/select_bar.png", "ui/bar.png",
                           "ui/loading_0.png", "ui/loading_1.png", "ui/arialuni.ttf", "media/fx/fx.png", "ui/sound_0.wav", "ui/ambient.wav", "videos/amped2"]);
        let Make::Video(v) = &p.make[12].make else { panic!() };
        assert_eq!((v.trim, v.frames), (trim_of("amped2"), ((10.0 - 5.433) * 30.0f64).round() as u64));
        assert_eq!(p.left_out, [("videos/gone".to_string(), "the disc has no Videos\\gone.bik".to_string())]);
        assert!(p.config.is_some() && p.needs_ffmpeg());
        // (the plan's line: without ffmpeg, what is made now and what waits, the config with the videos)
        assert!(!p.line(true).contains("Without"), "{}", p.line(true));
        assert!(p.line(false).starts_with(&p.line(true)), "{}", p.line(false));
        assert!(p.line(false).ends_with(". Without ffmpeg, the 11 that don't need it are made now, and the other 3 wait for it."), "{}", p.line(false));
        let never = AtomicBool::new(false);
        let out = run_with(&root, &game, &mut |_| {}, &never, |_| Err(NoFfmpeg::NotFound(None)));
        let Some(Outcome::NoFfmpeg(_, sum)) = &out else { panic!("{out:?}") };
        // (one texture in the file: the other seven fail, said; the rest made)
        assert_eq!((sum.made, sum.waiting, sum.failed.len(), sum.ready), (4, 2, 7, false), "{sum:?}");
        assert!(sum.failed[0].1.contains("cdx.xpr has 1 textures"), "{:?}", sum.failed);
        let ui = p.dir.join(UI);
        let png = fs::read(ui.join("background.png")).unwrap();
        assert_eq!(&png[1..4], b"PNG");
        let wav = fs::read(ui.join("sound_0.wav")).unwrap();
        assert_eq!((&wav[..4], wav.len()), (b"RIFF".as_slice(), 44 + 8));
        assert_eq!(fs::read(ui.join(FONT)).unwrap(), b"font");
        assert_eq!(fs::read(p.dir.join("media/fx/fx.png")).unwrap(), b"png");
        assert!(!p.dir.join(INX).exists() && !out.as_ref().unwrap().ready() && !out.as_ref().unwrap().complete());
        assert!(fs::read_dir(&ui).unwrap().flatten().all(|e| !e.file_name().to_string_lossy().ends_with(".part")), "no temporary file left");
        let again = plan(&mut d, &game).unwrap().unwrap();
        assert_eq!(again.make.iter().filter(|m| !m.make.ffmpeg()).count(), 7, "the pictures that failed, again");
        assert!(again.kept.iter().any(|k| k == "ui/background.png") && again.kept.iter().any(|k| k == "media/fx/fx.png"));
    }

    /// With every part there already, nothing to make, and the config the disc's: no ffmpeg asked for,
    /// and the launcher complete. A disc without a launcher has nothing to make. The words: no letter
    /// past the screen's, and never Python.
    #[test]
    fn there_already() {
        let s = scratch("there");
        let root = s.0.join("disc");
        disc(&root);
        fs::remove_file(root.join("cdxmedia/cdx.inx")).unwrap();
        fs::write(root.join("cdxmedia/cdx.inx"), utf16("[MainMenu]\nDemosMenu\n[DemosMenu]\nDemo1\n[Demo1]\nPreview=\"FX\\FX.png\"\n")).unwrap();
        let game = s.0.join("game");
        let never = AtomicBool::new(false);
        let no_find = |_: &AtomicBool| -> Result<Ffmpeg, NoFfmpeg> { panic!("ffmpeg looked for with nothing that needs it") };
        let dir = game.join("converted/demos");
        let ui = dir.join(UI);
        fs::create_dir_all(&ui).unwrap();
        for n in XPR_TEXTURES {
            fs::write(ui.join(format!("{n}.png")), b"p").unwrap();
        }
        for n in [FONT, "sound_0.wav", AMBIENT] {
            fs::write(ui.join(n), b"x").unwrap();
        }
        fs::create_dir_all(dir.join("media/fx")).unwrap();
        fs::write(dir.join("media/fx/fx.png"), b"x").unwrap();
        let mut said = Vec::new();
        let out = run_with(&root, &game, &mut |step| if let Step::Planned(p, ffmpeg) = step { said.push(p.line(ffmpeg)) }, &never, no_find).unwrap();
        let Outcome::Converted(sum) = &out else { panic!("{out:?}") };
        assert_eq!((sum.made, sum.kept, sum.ready), (1, 12, true), "the config written, last");
        assert!(said.len() == 1 && said[0].starts_with("The Game Demos launcher: 1 part to make (") && said[0].contains(", 12 there already"), "{said:?}");
        assert!(out.lines(true)[0].1.starts_with("Converted 1 of the Game Demos launcher's 13 parts (0.00 GB, 1 file) in "), "{:?}", out.lines(true));
        assert!(out.lines(true)[0].1.ends_with("; 12 were there already."), "{:?}", out.lines(true));
        assert!(out.complete() && out.ready());
        assert_eq!(fs::read(dir.join(INX)).unwrap(), fs::read(root.join("cdxmedia/cdx.inx")).unwrap());
        let next = run_with(&root, &game, &mut |_| {}, &never, no_find).unwrap();
        assert_eq!(next.lines(true)[0].1, "The Game Demos launcher was there already: nothing was converted.");
        fs::remove_dir_all(root.join("cdxmedia")).unwrap();
        assert_eq!(run_with(&root, &game, &mut |_| {}, &never, no_find), Some(Outcome::Absent));
        let words: Vec<(Kind, String)> = [Outcome::Absent.lines(true), Failure::Stopped.lines(), next.lines(false),
                                          Outcome::NoFfmpeg(NoFfmpeg::NotFound(None), Summary::default()).lines(true)].concat();
        assert!(words.iter().all(|(_, t)| t.chars().all(|c| (' '..='~').contains(&c)) && !t.to_ascii_lowercase().contains("python")), "{words:?}");
    }

    /// The progress: by the videos' frames, or by the parts when there's no video; its line.
    #[test]
    fn the_progress() {
        let p = Progress { name: "videos/amped2".into(), index: 16, parts: 22, frame: 1234, frames: 3987, done: 0, total: 19_000 };
        assert_eq!(p.line(), "videos/amped2, 17 of 22: 1,234 of 3,987 frames (6% of the launcher)");
        let bed = Progress { name: "ui/ambient.wav".into(), index: 1, parts: 4, ..Default::default() };
        assert_eq!((bed.line(), bed.share()), ("ui/ambient.wav, 2 of 4".to_string(), 0.25));
        let all = Summary { made: 22, files: 19_743, bytes: 488_000_000, seconds: 91.0, ffmpeg: Some("7.1".into()), ready: true, ..Default::default() };
        assert_eq!(all.lines()[0].1, "Converted the Game Demos launcher (0.49 GB, 19,743 files) in 1 min 31 s with ffmpeg 7.1.");
        let failed = Summary { failed: vec![("videos/amped2".into(), "Invalid data".into())], ..all.clone() };
        assert!(!failed.complete() && failed.lines().iter().any(|(k, t)| *k == Kind::Warn && t.starts_with("1 part of the Game Demos launcher didn't convert")));
        assert!(Summary { made: 21, kept: 1, ..all.clone() }.lines()[0].1.ends_with("; 1 was there already."));
        let some = Summary { made: 2, kept: 20, ..all };
        assert!(some.lines()[0].1.starts_with("Converted 2 of the Game Demos launcher's 22 parts"), "{:?}", some.lines());
    }
}
