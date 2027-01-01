//! The import of the disc's files (#763, the second ticket of the release epic #44;
//! viewer/docs/import.md): Reloaded takes the files it reads out of the player's own copy of the
//! Brute Force disc, once, into the folder `game` beside its exe (game_dir.rs, #762), and never reads
//! the image again. The ways in (an image dropped on the window or on the exe, `--import`) are
//! bf_play's (play_import.rs); this is the import itself, which the tests run in folders of their own.
//!
//! **What it takes** (`wanted`): the 173 files Reloaded reads (todo/44-release/leads.md §2.2 and §3.4:
//! 1,169,186,390 bytes of the PAL disc's 5.5 GB), in the disc's layout: `default.xbe`, `data\*.tgz`
//! (56), `data\sounds\*.xwb` (55) and `data\ml-sounds\en\*.tgz` (61). Nothing else: not the movies
//! (#764 converts them), `movies-pal`, the other languages (#513) or `default.xbe_orig`.
//!
//! **The source** (`open`): an image of the disc (an xiso, or a full redump: bf/xdvdfs.rs), opened
//! read-only; or a folder the disc was copied into (its root, where `default.xbe` is, or its `data`).
//! It is refused, with nothing written and in plain words (`Failure`), when it isn't an Xbox disc
//! image (a compressed CSO or CCI, an archive, a part of a split image, an image cut short ...), when
//! it is another game's, and when it has no `data\common.tgz`.
//!
//! **The check** (`check`, leads.md §1.5): `default.xbe`'s certificate is Brute Force's (title id
//! 0x4D53001E, "Brute Force"). Its region is the disc's when it allows one; when it allows more (a
//! region-free copy: the PAL image here allows all three) the disc's own executable's, kept beside it
//! as `default.xbe_orig`; without that, a disc Reloaded knows (`KNOWN`, told by its `common.tgz`'s
//! SHA-1) is in its region, and a copy Reloaded made (its `import.toml` describes these files) in the
//! one it records (`region_with`, #840: the copy keeps neither the `_orig` nor the movies that told the
//! region, so it was taken for a US disc), else the disc's languages say it (`region_of`). The product owner's policy (#763): the
//! European (PAL) disc is the one Reloaded is made with, supported and tested; a US disc is imported
//! and said to be untested; a Japan/Asia disc is imported with a warning.
//!
//! **The copy** (`plan`, `copy`): each file is written to `<name>.part`, its size checked and flushed
//! to the disk, then renamed to its name; its SHA-1 is taken on the way. `data\common.tgz` (game_dir.rs
//! `KEY`: the file that makes a folder the game's) is copied last, and an import that writes anything
//! takes it away first. So a folder with `common.tgz` in it is a whole copy, and an import that stops
//! (the window closed, the process killed, the disk full) leaves a folder Reloaded doesn't start from,
//! which the next import finishes (#762's review: no partial boot).
//!
//! **The manifest** (`MANIFEST`, `game\import.toml`): the disc's identity (the SHA-1 of its
//! `default.xbe` and of its `common.tgz`), where it came from, its layout, region and version,
//! Reloaded's version, and each file copied, with its size and SHA-1. It is written as the copy starts
//! and after each file, `complete` once the last is in. The next import of the same disc keeps each
//! file it lists that is there with that size (`common.tgz` checked by its SHA-1 as well): a second
//! import writes nothing, and one that stopped goes on from where it did. Another disc's import, a
//! folder that has no manifest (files copied by hand), or a fresh import (`plan`'s `fresh`: the game
//! files' screen's repair of a copy that doesn't read) trusts nothing there and copies every file.

use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{self, Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use crate::bf::xbe::{self, Certificate};
use crate::bf::xdvdfs::{self, Layout, Volume};
use crate::game_dir::{self, Kind};
use crate::{demos, movies};
use crate::sha1::{self, Sha1};

/// Brute Force's title id in its XBE's certificate ("MS-030": leads.md §1.1, both discs).
pub const BRUTE_FORCE: u32 = 0x4D53_001E;
/// Brute Force's title in its XBE's certificate.
pub const TITLE: &str = "Brute Force";
/// The import's manifest, in the folder it fills (Reloaded's own name, from #44's leads §4).
pub const MANIFEST: &str = "import.toml";
/// What a file being copied is called until it is whole: its name and this (Reloaded's own).
const PART: &str = "part";
/// The key file's path in the game folder: game_dir.rs `KEY` in `DATA`.
const KEY_PATH: &str = "data/common.tgz";
/// How much is read and written at a time (Reloaded's own: big enough that a disc's sequential read
/// isn't slowed by the calls, 4 MiB).
const CHUNK: usize = 4 << 20;
/// What the import leaves free on the drive beyond the files it writes (Reloaded's own margin, a
/// guess: the manifest and the system's own needs).
pub const MARGIN: u64 = 64 << 20;
/// The most of a disc file read whole, to check it (`default.xbe`, `default.xbe_orig`, `common.tgz`:
/// 4.4 and 4.7 MB on the PAL disc). Bigger is no file of Brute Force's.
const MAX_READ: u64 = 64 << 20;
/// Reloaded's version as the manifest has it (`reloaded = "0.1.0"`): the crate's version alone
/// (`CARGO_PKG_VERSION`), a value for a later Reloaded to read, so without the "v" and the stage that
/// bf_play's screens, its log and its console say (play_release.rs `VERSION`, "v0.1.0 (alpha)": #765's
/// review).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The disc's region: where it was sold.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Region {
    /// North America (NTSC-U): no image of it here (leads.md §1.1), so never tested
    Usa,
    /// Japan and Asia (NTSC-J): the later build, version 3 (`Brute Force (Japan, Asia)...xiso.iso`)
    Japan,
    /// Europe and the rest of the world (PAL): version 7, the disc Reloaded is made with
    Europe,
}

impl Region {
    /// The region a certificate's region bits name, when they name one (`xbe::REGION_*`).
    fn of(bits: u32) -> Option<Region> {
        match bits & xbe::REGIONS {
            xbe::REGION_NA => Some(Region::Usa),
            xbe::REGION_JAPAN => Some(Region::Japan),
            xbe::REGION_REST_OF_WORLD => Some(Region::Europe),
            _ => None,
        }
    }

    /// The region whose `key` is `key` (a manifest's `region`).
    pub fn from_key(key: &str) -> Option<Region> {
        [Region::Usa, Region::Japan, Region::Europe].into_iter().find(|r| r.key() == key)
    }

    /// The region's name in the manifest.
    pub fn key(self) -> &'static str {
        match self {
            Region::Usa => "us",
            Region::Japan => "japan-asia",
            Region::Europe => "pal",
        }
    }

    /// How the import says it.
    pub fn says(self) -> &'static str {
        match self {
            Region::Usa => "the US (NTSC-U)",
            Region::Japan => "Japan and Asia (NTSC-J)",
            Region::Europe => "Europe (PAL)",
        }
    }
}

/// Where the region was read (`region_of`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RegionFrom {
    /// `default.xbe`'s certificate, which allows that region only: the disc's own executable
    Certificate,
    /// `default.xbe_orig`'s: `default.xbe` allows more than one region (a region-free copy), and the
    /// disc's own executable is kept beside it
    Original,
    /// the disc's languages: `default.xbe` allows more than one region and the disc's own isn't there
    Languages,
    /// a disc Reloaded knows (`KNOWN`, by its `common.tgz`), `default.xbe` allowing more than one region
    /// and the disc's own not there (#840)
    Known,
    /// the `import.toml` of a copy Reloaded made, `default.xbe` allowing more than one region and the
    /// disc's own not there, and the disc not one Reloaded knows (#840)
    Record,
}

impl RegionFrom {
    /// Its name in the manifest.
    pub fn key(self) -> &'static str {
        match self {
            RegionFrom::Certificate => "default.xbe",
            RegionFrom::Original => "default.xbe_orig",
            RegionFrom::Languages => "languages",
            RegionFrom::Known => "common.tgz",
            RegionFrom::Record => "import.toml",
        }
    }
}

/// A disc Reloaded knows: its `data\common.tgz`'s SHA-1, region and version, and what the import
/// takes of it (leads.md §1.1 and §3.4).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Known {
    /// the SHA-1 of its `data/common.tgz`
    pub common_sha1: &'static str,
    /// where it was sold
    pub region: Region,
    /// its `default.xbe`'s version
    pub version: u32,
    /// the day its `default.xbe` was built (xbe.rs `Certificate::built_on`)
    pub built: &'static str,
    /// the files the import takes of it
    pub files: usize,
    /// their bytes
    pub bytes: u64,
    /// whether Reloaded is made and tested with it
    pub tested: bool,
}

/// The discs Reloaded knows (leads.md §1.1, §3.4: read from the two images here): the PAL disc,
/// version 7, built 2003-05-07, which `Brute Force\` is a copy of and every agent plays (supported and
/// tested), and the Japan/Asia disc, version 3, built 2003-07-09: a later build (warned of). No US disc
/// has been seen.
pub const KNOWN: [Known; 2] = [
    Known { common_sha1: "3bd4ab08d0fecd912a85615d141cc87c36389998", region: Region::Europe, version: 7, built: "2003-05-07", files: 173, bytes: 1_169_186_390,
            tested: true },
    Known { common_sha1: "adf5dd11138a1b93889aa95fc71f436cf90f3082", region: Region::Japan, version: 3, built: "2003-07-09", files: 173, bytes: 1_169_074_156,
            tested: false },
];

/// Where the disc file at `path` (its names joined by `/`, as the disc spells them) goes in the game
/// folder, if Reloaded reads it: `default.xbe`, and the `.tgz` of `data` and `data/ml-sounds/en` and
/// the `.xwb` of `data/sounds`, those folders alone (leads.md §2.2). The folders get Reloaded's names
/// (game_dir.rs `DATA`, in lower case), the files keep the disc's. A path with a name in it that no
/// folder may have (bf/xdvdfs.rs `safe_name`: `..`, a `\` ...) is none, so nothing the import writes or
/// takes away is outside its folder (#763's review: a manifest's path is checked here too, `plan`).
pub fn wanted(path: &str) -> Option<String> {
    if !path.split('/').all(xdvdfs::safe_name) {
        return None;
    }
    let (dir, name) = path.rsplit_once('/').unwrap_or(("", path));
    let (dir, lower) = (dir.to_ascii_lowercase(), name.to_ascii_lowercase());
    let takes = match dir.as_str() {
        "" => lower == "default.xbe",
        "data" | "data/ml-sounds/en" => lower.ends_with(".tgz"),
        "data/sounds" => lower.ends_with(".xwb"),
        _ => false,
    };
    takes.then(|| if dir.is_empty() { "default.xbe".to_string() } else { format!("{dir}/{name}") })
}

/// Whether the game folder's path `to` is the key file's (`KEY_PATH`).
fn is_key(to: &str) -> bool {
    to.eq_ignore_ascii_case(KEY_PATH)
}

/// What the source is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Media {
    /// an image of the disc, in this layout
    Image(Layout),
    /// a folder the disc's files were copied into
    Folder,
}

impl Media {
    /// Its name in the manifest.
    pub fn key(self) -> &'static str {
        match self {
            Media::Image(layout) => layout.key(),
            Media::Folder => "folder",
        }
    }
}

/// A file or folder of the source: its path (names joined by `/`), whether it is a folder, its size,
/// and, in an image, its sector.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Item {
    /// its path from the disc's root, as the disc spells it
    pub path: String,
    /// whether it is a folder
    pub dir: bool,
    /// its size in bytes
    pub size: u64,
    /// its first sector, in an image (0 in a folder)
    pub sector: u32,
}

/// A file the import takes: where it is on the disc and where it goes.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct DiscFile {
    /// the disc's
    pub item: Item,
    /// its path in the game folder (`wanted`)
    pub to: String,
}

/// An image's reader: a file, or in a test a volume in memory.
pub trait ImageReader: Read + Seek + Send {}
impl<T: Read + Seek + Send> ImageReader for T {}

/// What the files are read from.
enum Reader {
    /// an image's volume
    Image(Volume<Box<dyn ImageReader>>),
    /// a folder, the disc's root
    Folder(PathBuf),
}

/// An opened source (`open`): its tree and how to read it.
pub struct Disc {
    /// the file or folder the player gave
    pub source: PathBuf,
    /// what it is
    pub media: Media,
    /// an image's volume's day (its FILETIME: `xdvdfs::date`)
    pub date: Option<String>,
    /// every file and folder in it
    pub tree: Vec<Item>,
    /// how its files are read
    reader: Reader,
}

impl Disc {
    /// The file at `path`, in any case (the Game Demos launcher's files too, demos.rs).
    pub fn file(&self, path: &str) -> Option<Item> {
        self.tree.iter().find(|i| !i.dir && i.path.eq_ignore_ascii_case(path)).cloned()
    }

    /// Whether the folder at `path` is there, in any case.
    pub fn has_dir(&self, path: &str) -> bool {
        self.tree.iter().any(|i| i.dir && i.path.eq_ignore_ascii_case(path))
    }

    /// A reader over `item`'s bytes (the copy's; the movies' header and, for an ffmpeg without
    /// `subfile`, their extraction: movies.rs, #764).
    pub fn stream(&mut self, item: &Item) -> io::Result<Box<dyn Read + '_>> {
        match &mut self.reader {
            Reader::Image(v) => {
                let entry = xdvdfs::Entry { path: item.path.clone(), dir: false, sector: item.sector, size: item.size as u32, attributes: 0 };
                Ok(Box::new(v.file(&entry)?))
            }
            Reader::Folder(root) => Ok(Box::new(File::open(root.join(&item.path))?.take(item.size))),
        }
    }

    /// Where `item`'s bytes start in an image, counted from the image file's first byte (the game
    /// partition's place, bf/xdvdfs.rs `Layout::offset`, and the item's sector): what ffmpeg's `subfile`
    /// reads a movie from (movies.rs, #764). None in a folder.
    pub fn at(&self, item: &Item) -> Option<u64> {
        match &self.reader {
            Reader::Image(v) => Some(v.at(item.sector)),
            Reader::Folder(_) => None,
        }
    }

    /// `item`'s file in a folder the disc was copied into; None in an image.
    pub fn path_of(&self, item: &Item) -> Option<PathBuf> {
        match &self.reader {
            Reader::Image(_) => None,
            Reader::Folder(root) => Some(root.join(&item.path)),
        }
    }

    /// `item`'s bytes, read whole (`MAX_READ` at most).
    fn read(&mut self, item: &Item) -> Result<Vec<u8>, Failure> {
        let source = self.source.clone();
        let failed = |e: io::Error| Failure::ReadFailed { source: source.clone(), file: item.path.clone(), error: e.to_string() };
        if item.size > MAX_READ {
            return Err(failed(io::Error::new(io::ErrorKind::InvalidData, format!("{} bytes, more than any file of Brute Force's", item.size))));
        }
        let mut bytes = vec![0u8; item.size as usize];
        self.stream(item).and_then(|mut r| r.read_exact(&mut bytes)).map_err(failed)?;
        Ok(bytes)
    }

    /// Whether `item`'s bytes are all in the source (an image's part, or an image cut short, has files
    /// that run past its end).
    fn holds(&self, item: &Item) -> bool {
        match &self.reader {
            Reader::Image(v) => v.at(item.sector) + item.size <= v.len,
            Reader::Folder(_) => true,
        }
    }
}

/// What a compressed image or an archive is, by its first bytes: CSO ("CISO") and CCI ("CCIM"), the
/// compressed xiso formats the leads name (§4, 44-2), and the archives an image comes in (zip, 7z,
/// RAR, gzip). None for anything else.
fn packed(head: &[u8]) -> Option<(&'static str, bool)> {
    const KINDS: [(&[u8], &str, bool); 6] = [(b"CISO", "CSO", true), (b"CCIM", "CCI", true), (b"PK\x03\x04", "zip", false),
                                              (b"7z\xBC\xAF\x27\x1C", "7z", false), (b"Rar!\x1A\x07", "RAR", false), (b"\x1F\x8B", "gzip", false)];
    KINDS.iter().find(|(magic, ..)| head.starts_with(magic)).map(|&(_, name, compressed)| (name, compressed))
}

/// Whether the file's name is a split image's part's: `<name>.<n>.iso` (`.1.iso`, `.2.iso`: the leads'
/// §4, 44-2).
fn split_name(path: &Path) -> bool {
    let name = path.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    name.strip_suffix(".iso").and_then(|s| s.rsplit_once('.')).is_some_and(|(_, n)| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
}

/// Opens the source: a folder (`open_folder`), or a file, read-only, which must be an Xbox disc image
/// (`open_image`). Nothing is written. A relative path is taken from the working folder, and said and
/// kept whole (#763's review: `--import data` named no folder in its messages).
pub fn open(source: &Path) -> Result<Disc, Failure> {
    let whole = std::path::absolute(source).unwrap_or_else(|_| source.to_path_buf());
    let source = whole.as_path();
    let meta = fs::metadata(source).map_err(|e| match e.kind() {
        io::ErrorKind::NotFound => Failure::NotThere(source.to_path_buf()),
        _ => Failure::CantRead(source.to_path_buf(), e.to_string()),
    })?;
    if meta.is_dir() {
        return open_folder(source);
    }
    let mut file = File::open(source).map_err(|e| Failure::CantRead(source.to_path_buf(), e.to_string()))?;
    let mut head = [0u8; 8];
    let n = file.read(&mut head).map_err(|e| Failure::CantRead(source.to_path_buf(), e.to_string()))?;
    if let Some((kind, compressed)) = packed(&head[..n]) {
        return Err(if compressed { Failure::Compressed(source.to_path_buf(), kind) } else { Failure::Archive(source.to_path_buf(), kind) });
    }
    open_image(source.to_path_buf(), Box::new(file))
}

/// Opens an image (`reader`, named `source`): its volume (bf/xdvdfs.rs `Volume::open`) and its tree. A
/// tree that doesn't read is a split image's part when the name says so (its tables may be in the next
/// part: #763's review), an image cut short when a table is past its end, else a broken file system.
pub fn open_image(source: PathBuf, reader: Box<dyn ImageReader>) -> Result<Disc, Failure> {
    let volume = Volume::open(reader).map_err(|e| Failure::CantRead(source.clone(), e.to_string()))?;
    let Some(mut volume) = volume else {
        return Err(if split_name(&source) { Failure::Split(source) } else { Failure::NotXbox(source) });
    };
    let tree = volume.entries().map_err(|e| match e.kind() {
        _ if split_name(&source) => Failure::Split(source.clone()),
        io::ErrorKind::UnexpectedEof => Failure::CutShort(source.clone()),
        _ => Failure::CantRead(source.clone(), format!("its file system is broken ({e})")),
    })?
        .into_iter().map(|e| Item { path: e.path, dir: e.dir, size: e.size as u64, sector: e.sector }).collect();
    Ok(Disc { media: Media::Image(volume.layout), date: Some(xdvdfs::date(volume.filetime)), tree, reader: Reader::Image(volume), source })
}

/// The most files and folders a folder's walk lists (`walk`): the PAL disc has 718.
const MAX_ITEMS: usize = 100_000;
/// The deepest a folder's walk goes: the disc's deepest folder is 5 down (`fx/media/Lang/English/movies`).
const MAX_DEPTH: usize = 8;

/// Opens a folder the disc was copied into: its root (where `default.xbe` is), or its `data` folder
/// (the root is then the one above it). Anything else isn't a copy of the disc.
fn open_folder(dir: &Path) -> Result<Disc, Failure> {
    let is_data = dir.file_name().is_some_and(|n| n.eq_ignore_ascii_case("data"));
    let root = if dir.join("default.xbe").is_file() {
        dir.to_path_buf()
    } else if is_data && dir.join("../default.xbe").is_file() {
        dir.parent().map_or_else(|| dir.to_path_buf(), Path::to_path_buf)
    } else {
        return Err(Failure::NotGameFolder(dir.to_path_buf()));
    };
    let mut tree = Vec::new();
    walk(&root, "", 0, &mut tree).map_err(|e| Failure::CantRead(root.clone(), e.to_string()))?;
    Ok(Disc { source: root.clone(), media: Media::Folder, date: None, tree, reader: Reader::Folder(root) })
}

/// Lists `dir`'s files and folders into `out`, their paths under `prefix`, and its folders' in turn. A
/// link or junction is followed (a copy whose `data` was moved to another drive), within `MAX_DEPTH`
/// and `MAX_ITEMS`; one into the import's own folder is refused later (`into_itself`).
fn walk(dir: &Path, prefix: &str, depth: usize, out: &mut Vec<Item>) -> io::Result<()> {
    if depth > MAX_DEPTH {
        return Ok(());
    }
    let mut items: Vec<fs::DirEntry> = fs::read_dir(dir)?.flatten().collect();
    items.sort_by_key(|e| e.file_name());
    for e in items {
        if out.len() >= MAX_ITEMS {
            return Ok(());
        }
        let name = e.file_name().to_string_lossy().into_owned();
        // (a name the import couldn't write, bf/xdvdfs.rs `safe_name`: not the disc's)
        if !xdvdfs::safe_name(&name) {
            continue;
        }
        let Ok(meta) = fs::metadata(e.path()) else { continue };
        let path = format!("{prefix}{name}");
        if meta.is_dir() {
            out.push(Item { path: path.clone(), dir: true, size: 0, sector: 0 });
            walk(&e.path(), &format!("{path}/"), depth + 1, out)?;
        } else {
            out.push(Item { path, dir: false, size: meta.len(), sector: 0 });
        }
    }
    Ok(())
}

/// The disc's region and where it was read (leads.md §1.5): `cert`'s when it allows one region; the
/// disc's own executable's (`original`, `default.xbe_orig`) when `cert` allows more and that allows
/// one; else the disc's languages (`has` says whether a folder is on the disc): `data/movies-pal`, the
/// 25 fps movies the game plays on a PAL console (FUN_001e8160: leads.md §1.1), means Europe;
/// `data/ml-sounds/jp` or `ko` Japan/Asia; neither, the US (**a guess**: there is no US disc to check).
pub fn region_of(cert: &Certificate, original: Option<&Certificate>, has: &dyn Fn(&str) -> bool) -> (Region, RegionFrom) {
    if let Some(r) = Region::of(cert.region).filter(|_| xbe::regions(cert.region) == 1) {
        return (r, RegionFrom::Certificate);
    }
    if let Some(r) = original.filter(|o| xbe::regions(o.region) == 1).and_then(|o| Region::of(o.region)) {
        return (r, RegionFrom::Original);
    }
    let region = if has("data/movies-pal") {
        Region::Europe
    } else if has("data/ml-sounds/jp") || has("data/ml-sounds/ko") {
        Region::Japan
    } else {
        Region::Usa
    };
    (region, RegionFrom::Languages)
}

/// `region_of`'s answer, but where that would be the languages' guess: a disc Reloaded knows (`known`,
/// by its `common.tgz`) is in its region, and else a copy Reloaded made (`record`, its `import.toml`'s
/// `region`) in the one it records (#840).
fn region_with(cert: &Certificate, original: Option<&Certificate>, known: Option<&Known>, record: Option<Region>,
               has: &dyn Fn(&str) -> bool) -> (Region, RegionFrom) {
    let found = region_of(cert, original, has);
    if found.1 != RegionFrom::Languages {
        return found;
    }
    known.map(|k| (k.region, RegionFrom::Known)).or_else(|| record.map(|r| (r, RegionFrom::Record))).unwrap_or(found)
}

/// What the check found (`check`): the disc, its region and version, whether Reloaded knows it, and
/// the files to take.
#[derive(Clone, Debug)]
pub struct Report {
    /// the file or folder the player gave
    pub source: PathBuf,
    /// what it is
    pub media: Media,
    /// an image's volume's day
    pub date: Option<String>,
    /// `default.xbe`'s certificate
    pub cert: Certificate,
    /// `default.xbe_orig`'s, Brute Force's, if the disc has one (a region-free copy keeps the disc's
    /// own executable under that name)
    pub original: Option<Certificate>,
    /// the disc's region
    pub region: Region,
    /// where the region was read
    pub from: RegionFrom,
    /// `version.bin`'s text (the PAL disc's says 2092, the Japan/Asia disc's 6036)
    pub version_bin: Option<String>,
    /// the disc, if Reloaded knows it (by its `common.tgz`'s SHA-1)
    pub known: Option<Known>,
    /// the files to take, in the image's order (the fewest seeks), `common.tgz` last
    pub files: Vec<DiscFile>,
    /// their bytes
    pub bytes: u64,
    /// the SHA-1 of the disc's `default.xbe`: half its identity
    pub xbe_sha1: String,
    /// the SHA-1 of its `data/common.tgz`: the other half
    pub common_sha1: String,
    /// whether the source is a copy Reloaded made: its `import.toml` describes these files (#840)
    pub reloaded_copy: bool,
    /// how many of the disc's movies (`data\movies\*.bik`, movies.rs `is_disc_movie`) the source has: a
    /// copy Reloaded made has none, so no movie of a copy's import comes from it (#840)
    pub movies: usize,
    /// whether the source has the Game Demos launcher (`cdxmedia\cdx.inx`), which a copy Reloaded made
    /// hasn't either
    pub launcher: bool,
}

/// A size in decimal gigabytes, two places ("1.17 GB"), as the leads give the import's size.
pub fn gb(bytes: u64) -> String {
    format!("{:.2} GB", bytes as f64 / 1e9)
}

/// A size in decimal megabytes, whole ("412 MB").
pub fn mb(bytes: u64) -> String {
    format!("{:.0} MB", bytes as f64 / 1e6)
}

/// A number with its thousands grouped ("1,169,186,390").
pub fn grouped(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// A path written as Windows writes it (`\` between names), for the messages.
fn windows(path: &str) -> String {
    path.replace('/', "\\")
}

impl Report {
    /// Whether `default.xbe` allows more than one region: a region-free copy of the disc (the PAL
    /// image here: leads.md §1.1).
    pub fn region_free(&self) -> bool {
        xbe::regions(self.cert.region) > 1
    }

    /// The disc in a line: "Brute Force, version 7, Europe (PAL): a region-free copy".
    pub fn disc(&self) -> String {
        let free = if self.region_free() { ": a region-free copy" } else { "" };
        format!("{}, version {}, {}{free}", self.cert.title, self.cert.version, self.region.says())
    }

    /// What the import says of the source and the disc, a line each: the image's layout, the disc,
    /// where its region was read, the policy's line for its region and version (a warning for any disc
    /// but the tested one), and what will be copied.
    pub fn lines(&self) -> Vec<(Kind, String)> {
        let mut out = Vec::new();
        out.push((Kind::Text, match self.media {
            Media::Image(layout) => format!("The image: {}{}.", layout.says(), self.date.as_ref().map_or(String::new(), |d| format!(", its volume written {d}"))),
            Media::Folder if self.reloaded_copy => "The folder: a copy Reloaded made of the disc's files.".to_string(),
            Media::Folder => "The folder: a copy of the disc's files.".to_string(),
        }));
        out.push((Kind::Text, format!("The disc: {} (title id {:08X}), version {}, built {}, {}.", self.cert.title, self.cert.title_id, self.cert.version,
                                      self.cert.built_on(), self.region.says())));
        match self.from {
            RegionFrom::Certificate => {}
            RegionFrom::Original => out.push((Kind::Note, format!("A region-free copy: its default.xbe is made to run in every region, so the region is the disc's own \
                executable's, kept beside it as default.xbe_orig ({}).", self.region.says()))),
            RegionFrom::Languages => out.push((Kind::Note, format!("Its default.xbe runs in every region and the disc's own isn't kept, so the region is \
                guessed from the disc's languages: {}.", self.region.says()))),
            RegionFrom::Known => out.push((Kind::Note, format!("A region-free copy without the disc's own executable: its region is that of the disc its \
                files are from ({}).", self.region.says()))),
            RegionFrom::Record => out.push((Kind::Note, format!("A region-free copy without the disc's own executable: its region is the one its import.toml \
                records ({}).", self.region.says()))),
        }
        let tested = KNOWN.iter().find(|k| k.tested).copied();
        match (self.known, self.region) {
            (Some(k), _) if k.tested => out.push((Kind::Text, "This is the disc Reloaded is made with: supported and tested.".into())),
            // (later by the day it was built: each region counts its versions on its own, so the Japan/Asia
            // disc's 3 is a later build than the European disc's 7, leads.md §1.1)
            (_, Region::Japan) => {
                let built = self.cert.built_on();
                let later = tested.is_some_and(|t| built.as_str() > t.built);
                out.push((Kind::Warn, format!("This is the Japan/Asia disc, {} than the European disc Reloaded is made with{}. It is imported, but Reloaded \
                    isn't tested with it: some things may not look or work right.", if later { "a later build" } else { "another build" },
                    tested.map_or(String::new(), |t| format!(" (built {built}, the European disc {})", t.built)))));
            }
            (_, Region::Usa) => out.push((Kind::Warn, "Reloaded is made with the European (PAL) disc and hasn't been tried with the US disc: \
                it is imported, but untested.".into())),
            (_, Region::Europe) => out.push((Kind::Warn, format!("Reloaded is made with the European disc{}, and this copy's files aren't that \
                disc's: it is imported, but untested.", tested.map_or(String::new(), |t| format!(", version {}", t.version))))),
        }
        out.push((Kind::Text, format!("{} files, {}: default.xbe and, of the data folder, the .tgz files, sounds\\ and ml-sounds\\en\\.", self.files.len(), gb(self.bytes))));
        out
    }
}

/// Checks the disc (leads.md §1.5): its `default.xbe` is Brute Force's; its region (`region_of`), its
/// version and `version.bin`; whether Reloaded knows it; the files to take, which must all be in the
/// image. Reads `default.xbe`, `default.xbe_orig` and `common.tgz` (about 14 MB), writes nothing.
pub fn check(disc: &mut Disc) -> Result<Report, Failure> {
    let source = disc.source.clone();
    // (an image's part, or an image cut short: its files run past its end, default.xbe's too maybe)
    let cut = |source: PathBuf| if split_name(&source) { Failure::Split(source) } else { Failure::CutShort(source) };
    let Some(xbe_item) = disc.file("default.xbe") else { return Err(Failure::NoXbe(source)) };
    if !disc.holds(&xbe_item) {
        return Err(cut(source));
    }
    let xbe_bytes = disc.read(&xbe_item)?;
    let cert = xbe::certificate(&xbe_bytes).map_err(|why| Failure::NotBruteForce { source: source.clone(), what: format!("its default.xbe is {why}") })?;
    if cert.title_id != BRUTE_FORCE || cert.title != TITLE {
        return Err(Failure::NotBruteForce { source, what: format!("it is {} (title id {:08X})", if cert.title.is_empty() { "a game with no title" } else { cert.title.as_str() }, cert.title_id) });
    }
    let original = disc.file("default.xbe_orig").and_then(|o| disc.read(&o).ok())
        .and_then(|b| xbe::certificate(&b).ok()).filter(|c| c.title_id == BRUTE_FORCE);
    let version_bin = disc.file("version.bin").filter(|v| v.size <= 64).and_then(|v| disc.read(&v).ok())
        .map(|b| String::from_utf8_lossy(&b).trim().to_string()).filter(|t| !t.is_empty() && t.chars().all(|c| c.is_ascii_graphic() || c == ' '));
    let mut files: Vec<DiscFile> = Vec::new();
    // (one file a name: a valid tree has no two names alike in any case)
    let mut names = HashSet::new();
    for item in disc.tree.iter().filter(|i| !i.dir) {
        if let Some(to) = wanted(&item.path) {
            if names.insert(to.to_ascii_lowercase()) {
                files.push(DiscFile { item: item.clone(), to });
            }
        }
    }
    files.sort_by_key(|f| (is_key(&f.to), f.item.sector, f.to.to_ascii_lowercase()));
    let Some(key) = files.last().filter(|f| is_key(&f.to)).map(|f| f.item.clone()) else { return Err(Failure::Incomplete(source)) };
    if files.iter().any(|f| !disc.holds(&f.item)) {
        return Err(cut(source));
    }
    let common = disc.read(&key)?;
    let common_sha1 = sha1::of(&common);
    let known = KNOWN.iter().find(|k| k.common_sha1 == common_sha1).copied();
    let xbe_sha1 = sha1::of(&xbe_bytes);
    // (a copy Reloaded made: its import.toml describes these very files, by their two SHA-1s; one that
    // doesn't is another disc's, or the files were changed by hand since)
    let record = disc.file(MANIFEST).and_then(|m| disc.read(&m).ok()).and_then(|b| parse_manifest(&String::from_utf8_lossy(&b)))
        .filter(|m| m.xbe_sha1 == xbe_sha1 && m.common_sha1 == common_sha1);
    let (region, from) = region_with(&cert, original.as_ref(), known.as_ref(), record.as_ref().and_then(|m| m.region), &|p| disc.has_dir(p));
    let movies = disc.tree.iter().filter(|i| !i.dir && movies::is_disc_movie(&i.path)).count();
    let launcher = disc.file(demos::DISC_INX).is_some();
    let bytes = files.iter().map(|f| f.item.size).sum();
    Ok(Report { source, media: disc.media, date: disc.date.clone(), xbe_sha1, cert, original, region, from, version_bin, known,
                files, bytes, common_sha1, reloaded_copy: record.is_some(), movies, launcher })
}

/// A file the import has written (or found as an earlier import of the same disc left it): its path
/// in the game folder, its size and SHA-1, as the manifest lists it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Done {
    /// its path in the game folder (`DiscFile::to`)
    pub to: String,
    /// its size in bytes
    pub size: u64,
    /// its SHA-1, in hex
    pub sha1: String,
}

/// A manifest as read back (`read_manifest`): what the next import needs of it, and where its disc was.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Manifest {
    /// whether the import that wrote it finished
    pub complete: bool,
    /// the image or folder it was imported from (`source`), if the file says: the first-run setup offers it
    /// again when the player copies the files into another folder (#801, OPTIONS' Game Folder)
    pub source: Option<String>,
    /// the disc's region as it was imported (`region`), if the file says: a copy's own record of it,
    /// which `check` takes for a region-free copy (#840)
    pub region: Option<Region>,
    /// the disc's identity: its `default.xbe`'s SHA-1 and its `common.tgz`'s
    pub xbe_sha1: String,
    /// see `xbe_sha1`
    pub common_sha1: String,
    /// the files it lists
    pub files: Vec<Done>,
}

/// What the import will do in its folder (`plan`).
#[derive(Clone, Debug)]
pub struct Plan {
    /// the folder it fills (the disc's root: `default.xbe`, `data\`, the manifest)
    pub target: PathBuf,
    /// the files to copy, in order (`common.tgz` last)
    pub copy: Vec<DiscFile>,
    /// the files already there as an earlier import of this disc left them
    pub kept: Vec<Done>,
    /// the files an earlier import wrote that this disc hasn't (another disc's): taken away
    pub stale: Vec<String>,
    /// the bytes to write
    pub need: u64,
    /// the free bytes on the folder's drive, if the system says
    pub free: Option<u64>,
    /// whether the folder's manifest is this disc's and says it finished
    pub complete: bool,
}

impl Plan {
    /// What the import is to do, in a line: "173 files to copy (1.17 GB), 0 there already; 430.12 GB
    /// free".
    pub fn line(&self) -> String {
        let free = self.free.map_or(String::new(), |f| format!("; {} free on the drive", gb(f)));
        if self.copy.is_empty() {
            format!("All {} files are there already: nothing to copy{free}.", self.kept.len())
        } else {
            format!("{} files to copy ({}), {} there already{free}.", self.copy.len(), gb(self.need), self.kept.len())
        }
    }
}

/// `BF_TEST_FREE=<bytes>`: the free bytes every room check sees (`free_space`: the import's, the movies'
/// and the launcher's, the first-run setup's folder page), whatever the drive has, so a test sees the
/// refusal of a drive too full without filling one (#801). A `BF_TEST_` hook, so a test run's marker in
/// bf_play (play_settings.rs `TEST_PREFIXES`).
pub const FREE_HOOK: &str = "BF_TEST_FREE";

/// The free bytes on `dir`'s drive, for the import's check that the files fit: kernel32's
/// `GetDiskFreeSpaceExW` (the bytes free to this user), on the nearest folder of `dir` that exists
/// (`FREE_HOOK`'s bytes instead when it is set). None when the system doesn't say.
pub fn free_space(dir: &Path) -> Option<u64> {
    if let Some(bytes) = std::env::var(FREE_HOOK).ok().and_then(|v| v.trim().replace(['_', ','], "").parse::<u64>().ok()) {
        return Some(bytes);
    }
    let mut at = Some(dir);
    while let Some(d) = at {
        if d.is_dir() {
            return free_on(d);
        }
        at = d.parent().filter(|p| !p.as_os_str().is_empty());
    }
    free_on(Path::new("."))
}

/// `free_space` of a folder that exists.
#[cfg(windows)]
fn free_on(dir: &Path) -> Option<u64> {
    use std::os::windows::ffi::OsStrExt;
    let wide: Vec<u16> = std::path::absolute(dir).ok()?.as_os_str().encode_wide().chain([0]).collect();
    let mut free = 0u64;
    // SAFETY: a NUL-ended UTF-16 path, and one u64 written (the others may be null: the call's own rule)
    let ok = unsafe { win32::GetDiskFreeSpaceExW(wide.as_ptr(), &mut free, std::ptr::null_mut(), std::ptr::null_mut()) };
    (ok != 0).then_some(free)
}

/// `free_space` elsewhere: the system isn't asked (Reloaded's first release is Windows only, #763).
#[cfg(not(windows))]
fn free_on(_dir: &Path) -> Option<u64> {
    None
}

/// The one kernel32 call the import needs, declared here rather than pulling in a Windows bindings
/// crate (as play_settings.rs does for its language).
#[cfg(windows)]
mod win32 {
    #[link(name = "kernel32")]
    extern "system" {
        /// kernel32's `GetDiskFreeSpaceExW`: the free bytes on a folder's drive, to this user, on the
        /// drive, and its size (each a ULARGE_INTEGER, any of them null).
        pub fn GetDiskFreeSpaceExW(dir: *const u16, free_to_caller: *mut u64, total: *mut u64, free: *mut u64) -> i32;
    }
}

/// Whether Reloaded can write in `target`: the folder made, and a small file written there and taken
/// away again.
fn writable(target: &Path) -> Result<(), Failure> {
    let cant = |e: io::Error| Failure::CantWrite(target.to_path_buf(), e.to_string());
    fs::create_dir_all(target).map_err(cant)?;
    probe_in(target).map_err(cant)
}

/// A small file written in the folder `dir` and taken away again (`writable`, `can_write`).
fn probe_in(dir: &Path) -> io::Result<()> {
    let probe = dir.join(format!(".write-test-{}", std::process::id()));
    File::create(&probe).and_then(|mut f| f.write_all(b"Brute Force Reloaded"))?;
    let _ = fs::remove_file(&probe);
    Ok(())
}

/// Whether Reloaded could write in `target`, leaving nothing behind (#801: the setup's third page asks it
/// of a folder the player is choosing, before the copy): a small file written in `target` and taken away
/// again. A `target` that isn't there yet is tried the way the copy would make it (`writable`): the
/// folders missing on the way to it made one by one under the nearest that is there, the file written in
/// the last, and then the file and only the folders this call made taken away again. (#801's review: a
/// file written in the nearest folder that is there, as before, refused `C:\Brute Force`, since `C:\` lets a
/// user make a folder but not a file.) Else the folder tried and what the system said; a file where
/// `target` (or a folder on the way to it) would be is `NotADirectory`, and no folder of the path at all
/// (a drive that isn't there) `NotFound`.
pub fn can_write(target: &Path) -> Result<(), (PathBuf, io::Error)> {
    // (the folders of the path that aren't there, `target` first, up to the nearest that is)
    let mut missing = Vec::new();
    let mut at = Some(target);
    while let Some(d) = at {
        match fs::metadata(d) {
            Ok(m) if m.is_dir() => break,
            Ok(_) => return Err((d.to_path_buf(), io::Error::new(io::ErrorKind::NotADirectory, "a file is there, not a folder"))),
            Err(_) => {
                missing.push(d);
                at = d.parent().filter(|p| !p.as_os_str().is_empty());
            }
        }
    }
    if at.is_none() {
        return Err((target.to_path_buf(), io::Error::new(io::ErrorKind::NotFound, "no folder of it is there (a drive that isn't plugged in?)")));
    }
    let mut made = Vec::new();
    let mut tried = Ok(());
    for d in missing.iter().rev() {
        match fs::create_dir(d) {
            Ok(()) => made.push(*d),
            // (made by someone else meanwhile: theirs, so it stays)
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists && d.is_dir() => {}
            Err(e) => {
                tried = Err((d.to_path_buf(), e));
                break;
            }
        }
    }
    if tried.is_ok() {
        tried = probe_in(target).map_err(|e| (target.to_path_buf(), e));
    }
    // (the deepest first; a folder something else has put a file in since is not empty, and stays)
    for d in made.iter().rev() {
        let _ = fs::remove_dir(d);
    }
    tried
}

/// What the import will do in `target` with the disc of `report` (the module notes): with the folder's
/// manifest of this disc, the files it lists that are there with their size are kept (`common.tgz` if
/// its SHA-1 is the manifest's too), the rest copied; with another disc's, or none, every file is. When
/// anything is written, `common.tgz` is copied again, last (`copy` takes it away first). `fresh` trusts
/// nothing there, as for another disc: every file is copied again (the repair of a copy that is there
/// and doesn't read, whose broken file may have kept its size: play_game_files.rs). Refused when the
/// drive hasn't the room or the folder can't be written to, and when the source is the folder itself
/// (`into_itself`); nothing is written by the plan but a small probe file (and the folder, when it isn't
/// there), and not even that when nothing is to do.
pub fn plan(report: &Report, target: &Path, fresh: bool) -> Result<Plan, Failure> {
    let plan = survey(report, target, fresh)?;
    if plan.need > 0 || !plan.stale.is_empty() || !plan.complete {
        writable(target)?;
    }
    Ok(plan)
}

/// `plan` without its probe of the folder: what an import of `report`'s disc would do in `target`, the
/// room checked and nothing written or made (#801: the setup's third page asks it of the folder the
/// player is choosing; `can_write` is its probe that leaves nothing behind).
pub fn survey(report: &Report, target: &Path, fresh: bool) -> Result<Plan, Failure> {
    if into_itself(report, target) {
        return Err(Failure::IntoItself { source: report.source.clone(), target: target.to_path_buf() });
    }
    let old = read_manifest(target);
    let same = old.as_ref().filter(|m| !fresh && m.xbe_sha1 == report.xbe_sha1 && m.common_sha1 == report.common_sha1);
    let mut copy = Vec::new();
    let mut kept = Vec::new();
    for f in &report.files {
        let listed = same.and_then(|m| m.files.iter().find(|d| d.to.eq_ignore_ascii_case(&f.to)));
        let there = fs::metadata(target.join(&f.to)).ok().filter(|m| m.is_file()).map(|m| m.len());
        match listed {
            Some(d) if d.size == f.item.size && there == Some(d.size) && (!is_key(&f.to) || whole(&target.join(&f.to), &d.sha1)) => kept.push(d.clone()),
            _ => copy.push(f.clone()),
        }
    }
    // (an earlier import's files this disc hasn't, and only names the import writes: a manifest's
    // other paths are left alone)
    let stale: Vec<String> = old.as_ref().map_or_else(Vec::new, |m| m.files.iter().map(|d| d.to.clone())
        .filter(|to| wanted(to).is_some_and(|w| w.eq_ignore_ascii_case(to)) && !report.files.iter().any(|f| f.to.eq_ignore_ascii_case(to)))
        .filter(|to| target.join(to).is_file()).collect());
    if !copy.is_empty() || !stale.is_empty() {
        if let Some(i) = kept.iter().position(|d| is_key(&d.to)) {
            kept.remove(i);
            copy.extend(report.files.iter().filter(|f| is_key(&f.to)).cloned());
        }
    }
    let need: u64 = copy.iter().map(|f| f.item.size).sum();
    let free = free_space(target);
    let complete = same.is_some_and(|m| m.complete);
    if let Some(free) = free.filter(|&f| need > 0 && f < need + MARGIN) {
        return Err(Failure::NoSpace { target: target.to_path_buf(), need: need + MARGIN, free });
    }
    Ok(Plan { target: target.to_path_buf(), copy, kept, stale, need, free, complete })
}

/// Whether the import of `report`'s source into `target` would write over what it reads (#763's review:
/// the copy takes `common.tgz` away first, and a folder imported into itself then has none to copy): a
/// folder the disc was copied into that is `target`, or whose `data` or `common.tgz` is target's (a
/// junction or a link to it, as the player's game folder dropped on its own screen); an image that is a
/// file the import writes there. The paths as the system resolves them (`fs::canonicalize`), in any case.
fn into_itself(report: &Report, target: &Path) -> bool {
    let real = |p: &Path| fs::canonicalize(p).ok();
    let is = |a: Option<PathBuf>, b: &Path| a.zip(real(b)).is_some_and(|(a, b)| a.as_os_str().eq_ignore_ascii_case(b.as_os_str()));
    match report.media {
        Media::Folder => ["", "data", KEY_PATH].iter().any(|p| is(real(&report.source.join(p)), &target.join(p))),
        Media::Image(_) => {
            let image = real(&report.source);
            image.is_some() && report.files.iter().map(|f| f.to.as_str()).chain([MANIFEST]).any(|to| is(image.clone(), &target.join(to)))
        }
    }
}

/// Whether the file at `path` has the SHA-1 `sha1` (read whole: the key file, 4.7 MB).
fn whole(path: &Path, sha1: &str) -> bool {
    let Ok(mut f) = File::open(path) else { return false };
    let mut hash = Sha1::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        match f.read(&mut buf) {
            Ok(0) => return hash.hex() == sha1,
            Ok(n) => hash.update(&buf[..n]),
            Err(_) => return false,
        }
    }
}

/// How far the copy is (`copy`'s calls, about every 4 MiB).
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Progress {
    /// the file being copied (its path in the game folder)
    pub file: String,
    /// its place among the files to copy, from 0
    pub index: usize,
    /// how many there are to copy
    pub files: usize,
    /// the bytes copied so far
    pub done: u64,
    /// the bytes there are to copy
    pub total: u64,
}

impl Progress {
    /// How far, from 0 to 1.
    pub fn share(&self) -> f32 {
        if self.total == 0 { 1.0 } else { (self.done as f64 / self.total as f64) as f32 }
    }

    /// "412 of 1,169 MB (35%): data\sounds\e34.xwb, 12 of 173".
    pub fn line(&self) -> String {
        format!("{} of {} MB ({:.0}%): {}, {} of {}", grouped(self.done / 1_000_000), grouped(self.total / 1_000_000), self.share() * 100.0,
                windows(&self.file), self.index + 1, self.files)
    }
}

/// What an import did (`copy`).
#[derive(Clone, PartialEq, Debug)]
pub struct Summary {
    /// the folder it filled
    pub target: PathBuf,
    /// the files it copied
    pub copied: usize,
    /// the files that were there already
    pub kept: usize,
    /// the earlier import's files it took away
    pub removed: usize,
    /// the bytes it wrote
    pub bytes: u64,
    /// how long the copy took
    pub seconds: f64,
}

impl Summary {
    /// What it did, in a line.
    pub fn line(&self) -> String {
        if self.copied == 0 {
            format!("All {} files were there already: nothing was copied.", self.kept)
        } else {
            let rate = if self.seconds > 0.0 { format!(", {:.0} MB/s", self.bytes as f64 / 1e6 / self.seconds) } else { String::new() };
            format!("Copied {} files ({}) in {:.1} s{rate}; {} were there already.", self.copied, gb(self.bytes), self.seconds, self.kept)
        }
    }
}

/// Copies the plan's files (the module notes): `common.tgz` away first, the earlier import's other
/// disc's files too, the manifest written, then each file through its `.part` (`copy_one`), the
/// manifest after each, `complete` after the last (`common.tgz`). With nothing to copy, the manifest
/// is made whole if it isn't, and nothing else is written. `tell` hears the progress about every 4 MiB;
/// `stop` set ends the copy at the next (the file being copied isn't kept).
pub fn copy(disc: &mut Disc, report: &Report, plan: &Plan, tell: &mut dyn FnMut(&Progress), stop: &AtomicBool) -> Result<Summary, Failure> {
    let started = Instant::now();
    let target = plan.target.clone();
    let mut done = plan.kept.clone();
    let summary = |copied: usize, bytes: u64, started: Instant| Summary { target: target.clone(), copied, kept: plan.kept.len(), removed: plan.stale.len(), bytes,
                                                                        seconds: started.elapsed().as_secs_f64() };
    let wrote = |e: io::Error, file: &str| Failure::WriteFailed { target: target.clone(), file: file.to_string(), error: e.to_string() };
    if plan.copy.is_empty() && plan.stale.is_empty() {
        if !plan.complete {
            write_manifest(&target, report, &done, true).map_err(|e| wrote(e, MANIFEST))?;
        }
        return Ok(summary(0, 0, started));
    }
    // (from here until it's back the folder isn't the game's: game_dir.rs `find` looks for it)
    remove(&target.join(KEY_PATH)).map_err(|e| wrote(e, KEY_PATH))?;
    for to in &plan.stale {
        remove(&target.join(to)).map_err(|e| wrote(e, to))?;
    }
    write_manifest(&target, report, &done, false).map_err(|e| wrote(e, MANIFEST))?;
    let mut so_far = 0u64;
    for (index, f) in plan.copy.iter().enumerate() {
        let mut step = |n: u64| {
            so_far += n;
            tell(&Progress { file: f.to.clone(), index, files: plan.copy.len(), done: so_far, total: plan.need });
        };
        step(0);
        let sha1 = copy_one(disc, f, &target, &mut step, stop)?;
        done.push(Done { to: f.to.clone(), size: f.item.size, sha1 });
        let last = index + 1 == plan.copy.len();
        write_manifest(&target, report, &done, last).map_err(|e| wrote(e, MANIFEST))?;
    }
    Ok(summary(plan.copy.len(), plan.need, started))
}

/// Takes the file at `path` away if it is there.
fn remove(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

/// Copies one file (`copy`): its bytes to `<name>.part` in `CHUNK`s, hashed on the way, `step` told
/// each chunk's size; the size checked, the file flushed to the disk and renamed to its name. Its SHA-1.
/// On a failure (or `stop`) the `.part` is taken away.
fn copy_one(disc: &mut Disc, f: &DiscFile, target: &Path, step: &mut dyn FnMut(u64), stop: &AtomicBool) -> Result<String, Failure> {
    let to = target.join(&f.to);
    let name = to.file_name().map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    let part = to.with_file_name(format!("{name}.{PART}"));
    let source = disc.source.clone();
    let wrote = |e: io::Error| Failure::WriteFailed { target: target.to_path_buf(), file: f.to.clone(), error: e.to_string() };
    let read = |e: io::Error| Failure::ReadFailed { source: source.clone(), file: f.item.path.clone(), error: e.to_string() };
    if let Some(dir) = to.parent() {
        fs::create_dir_all(dir).map_err(wrote)?;
    }
    let result = (|| -> Result<String, Failure> {
        let mut out = File::create(&part).map_err(wrote)?;
        let mut from = disc.stream(&f.item).map_err(read)?;
        let mut hash = Sha1::new();
        let mut buf = vec![0u8; CHUNK];
        let mut left = f.item.size;
        while left > 0 {
            if stop.load(Ordering::Relaxed) {
                return Err(Failure::Stopped);
            }
            let n = (left as usize).min(CHUNK);
            from.read_exact(&mut buf[..n]).map_err(read)?;
            hash.update(&buf[..n]);
            out.write_all(&buf[..n]).map_err(wrote)?;
            left -= n as u64;
            step(n as u64);
        }
        out.sync_all().map_err(wrote)?;
        let written = out.metadata().map_err(wrote)?.len();
        if written != f.item.size {
            return Err(wrote(io::Error::other(format!("{written} bytes written of {}", f.item.size))));
        }
        drop(out);
        fs::rename(&part, &to).map_err(wrote)?;
        Ok(hash.hex())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&part);
    }
    result
}

/// A string as TOML writes a basic one: in quotes, `\` and `"` escaped, a control character as `\uXXXX`.
fn quote(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c.is_control() => out.push_str(&format!("\\u{:04X}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The basic string at `s`'s start (`quote`'s), and what follows it.
fn unquote(s: &str) -> Option<(String, &str)> {
    let mut chars = s.strip_prefix('"')?.char_indices();
    let mut out = String::new();
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => return Some((out, &s[i + 2..])),
            '\\' => match chars.next()?.1 {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'u' => {
                    let hex: String = (0..4).filter_map(|_| chars.next().map(|(_, c)| c)).collect();
                    out.push(char::from_u32(u32::from_str_radix(&hex, 16).ok()?)?);
                }
                _ => return None,
            },
            c => out.push(c),
        }
    }
    None
}

/// The manifest's text (`MANIFEST`, TOML): what was imported, from where, and each file in `done`.
fn manifest_text(report: &Report, done: &[Done], complete: bool) -> String {
    let mut files: Vec<&Done> = done.iter().collect();
    files.sort_by_key(|d| d.to.to_ascii_lowercase());
    let bytes: u64 = files.iter().map(|d| d.size).sum();
    let mut t = String::new();
    t.push_str("# Brute Force Reloaded's import of the disc's files (viewer/docs/import.md). Written by the import, and read by\n");
    t.push_str("# the next one: it keeps the files listed here that are still there with their size, and copies the rest.\n");
    t.push_str(&format!("reloaded = {}\n", quote(VERSION)));
    t.push_str(&format!("complete = {complete}\n"));
    t.push_str(&format!("source = {}\n", quote(&report.source.display().to_string())));
    t.push_str(&format!("layout = {}\n", quote(report.media.key())));
    if let Some(d) = &report.date {
        t.push_str(&format!("volume_date = {}\n", quote(d)));
    }
    t.push_str(&format!("title = {}\n", quote(&report.cert.title)));
    t.push_str(&format!("title_id = \"{:08X}\"\n", report.cert.title_id));
    t.push_str(&format!("version = {}\n", report.cert.version));
    t.push_str(&format!("region = {}\n", quote(report.region.key())));
    t.push_str(&format!("region_from = {}\n", quote(report.from.key())));
    t.push_str(&format!("region_free_copy = {}\n", report.region_free()));
    if let Some(v) = &report.version_bin {
        t.push_str(&format!("version_bin = {}\n", quote(v)));
    }
    t.push_str(&format!("known_disc = {}\n", quote(&report.known.map_or_else(|| "none".to_string(), |k| format!("{}-{}", k.region.key(), k.version)))));
    t.push_str(&format!("xbe_sha1 = {}\n", quote(&report.xbe_sha1)));
    t.push_str(&format!("common_sha1 = {}\n", quote(&report.common_sha1)));
    t.push_str(&format!("files = {}\n", files.len()));
    t.push_str(&format!("bytes = {bytes}\n"));
    t.push_str("\n[files]\n");
    for d in files {
        t.push_str(&format!("{} = {{ size = {}, sha1 = {} }}\n", quote(&d.to), d.size, quote(&d.sha1)));
    }
    t
}

/// Writes the manifest in `target`: through a temporary file renamed over the old one (as
/// play_settings.rs `write_atomically` does), flushed to the disk when it says `complete`.
fn write_manifest(target: &Path, report: &Report, done: &[Done], complete: bool) -> io::Result<()> {
    let path = target.join(MANIFEST);
    let temp = target.join(format!("{MANIFEST}.{PART}"));
    let mut f = File::create(&temp)?;
    f.write_all(manifest_text(report, done, complete).as_bytes())?;
    if complete {
        f.sync_all()?;
    }
    drop(f);
    fs::rename(&temp, &path)
}

/// The manifest in `target`, if there is one that reads (`parse_manifest`).
pub fn read_manifest(target: &Path) -> Option<Manifest> {
    let bytes = fs::read(target.join(MANIFEST)).ok()?;
    parse_manifest(&String::from_utf8_lossy(&bytes))
}

/// A manifest's text (`manifest_text`'s): `complete`, the two SHA-1s and the `[files]`. None when a line
/// the import needs doesn't read, or a file's path has a name no folder may have (bf/xdvdfs.rs
/// `safe_name`: Reloaded never wrote it, #763's review): the next import then trusts nothing in the
/// folder, and takes nothing away.
pub fn parse_manifest(text: &str) -> Option<Manifest> {
    let mut m = Manifest::default();
    let mut in_files = false;
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        if line.starts_with('[') {
            in_files = line == "[files]";
            continue;
        }
        if in_files {
            let (to, rest) = unquote(line)?;
            let rest = rest.trim_start().strip_prefix('=')?.trim().strip_prefix('{')?.strip_suffix('}')?;
            let mut size = None;
            let mut sha1 = None;
            for part in rest.split(',') {
                let (k, v) = part.split_once('=')?;
                match k.trim() {
                    "size" => size = v.trim().parse::<u64>().ok(),
                    "sha1" => sha1 = unquote(v.trim()).map(|(s, _)| s),
                    _ => {}
                }
            }
            if !to.split('/').all(xdvdfs::safe_name) {
                return None;
            }
            m.files.push(Done { to, size: size?, sha1: sha1? });
            continue;
        }
        let Some((k, v)) = line.split_once('=') else { continue };
        match k.trim() {
            "complete" => m.complete = v.trim() == "true",
            "source" => m.source = unquote(v.trim()).map(|(s, _)| s).filter(|s| !s.is_empty()),
            "region" => m.region = unquote(v.trim()).and_then(|(s, _)| Region::from_key(&s)),
            "xbe_sha1" => m.xbe_sha1 = unquote(v.trim())?.0,
            "common_sha1" => m.common_sha1 = unquote(v.trim())?.0,
            _ => {}
        }
    }
    (!m.xbe_sha1.is_empty() && !m.common_sha1.is_empty()).then_some(m)
}

/// A step of the import, as `import` tells it.
pub enum Step<'a> {
    /// the disc checked: what it is
    Checked(&'a Report),
    /// the folder looked at: what will be copied
    Planned(&'a Plan),
    /// the copy's progress
    Copying(&'a Progress),
}

/// The whole import of `source` into `target`: `open`, `check`, `plan` (`fresh` as it has it), `copy`,
/// each step told to `tell`; `stop` ends it at the next 4 MiB.
pub fn import(source: &Path, target: &Path, fresh: bool, tell: &mut dyn FnMut(Step), stop: &AtomicBool) -> Result<Summary, Failure> {
    let mut disc = open(source)?;
    let report = check(&mut disc)?;
    tell(Step::Checked(&report));
    let plan = plan(&report, target, fresh)?;
    tell(Step::Planned(&plan));
    copy(&mut disc, &report, &plan, &mut |p| tell(Step::Copying(p)), stop)
}

/// Why an import didn't happen, or stopped: said in plain words (`lines`).
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Failure {
    /// nothing at the path
    NotThere(PathBuf),
    /// the file or folder can't be read (the system's words)
    CantRead(PathBuf, String),
    /// a compressed image (CSO, CCI)
    Compressed(PathBuf, &'static str),
    /// an archive (zip, 7z, RAR, gzip)
    Archive(PathBuf, &'static str),
    /// a part of a split image (`.1.iso`, `.2.iso`)
    Split(PathBuf),
    /// an image whose files run past its end
    CutShort(PathBuf),
    /// a file that has no Xbox file system
    NotXbox(PathBuf),
    /// a folder without `default.xbe` (nor a `data` folder beside one)
    NotGameFolder(PathBuf),
    /// an Xbox disc with no `default.xbe`
    NoXbe(PathBuf),
    /// an Xbox disc that isn't Brute Force: what it is instead
    NotBruteForce { source: PathBuf, what: String },
    /// Brute Force with no `data/common.tgz`
    Incomplete(PathBuf),
    /// the game folder can't be made or written to
    CantWrite(PathBuf, String),
    /// the source is the folder the import fills, or in it (`into_itself`)
    IntoItself { source: PathBuf, target: PathBuf },
    /// the drive hasn't the room: the bytes needed and free
    NoSpace { target: PathBuf, need: u64, free: u64 },
    /// reading a file of the source failed while copying
    ReadFailed { source: PathBuf, file: String, error: String },
    /// writing a file failed
    WriteFailed { target: PathBuf, file: String, error: String },
    /// the import was stopped (the window closed)
    Stopped,
}

/// The file's or folder's name, for the messages ("Brute Force.iso").
fn name_of(path: &Path) -> String {
    path.file_name().map_or_else(|| path.display().to_string(), |n| n.to_string_lossy().into_owned())
}

impl Failure {
    /// Whether the source was refused before anything was written (not an image of the disc, or no
    /// room or no right to write): the folder is as it was. False for an import that stopped part way.
    pub fn refused(&self) -> bool {
        !matches!(self, Failure::ReadFailed { .. } | Failure::WriteFailed { .. } | Failure::Stopped)
    }

    /// The message: what is wrong (a title) and what to do, a line each (Reloaded's own words).
    pub fn lines(&self) -> Vec<(Kind, String)> {
        let path = |p: &Path| (Kind::Path, game_dir::shown(p));
        let mut out = Vec::new();
        match self {
            Failure::NotThere(p) => {
                out.push((Kind::Title, "There is no such file".to_string()));
                out.push((Kind::Text, "Reloaded found nothing at:".into()));
                out.push(path(p));
            }
            Failure::CantRead(p, why) => {
                out.push((Kind::Title, "Reloaded can't read it".to_string()));
                out.push(path(p));
                out.push((Kind::Note, why.clone()));
            }
            Failure::Compressed(p, kind) => {
                out.push((Kind::Title, "That disc image is compressed".to_string()));
                out.push((Kind::Text, format!("{} is a compressed Xbox disc image ({kind}). Reloaded reads a plain .iso: unpack it to one first.", name_of(p))));
            }
            Failure::Archive(p, kind) => {
                out.push((Kind::Title, "That is an archive, not a disc image".to_string()));
                out.push((Kind::Text, format!("{} is a {kind} archive. Take the disc image (.iso) out of it first, then drop that.", name_of(p))));
            }
            Failure::Split(p) => {
                out.push((Kind::Title, "That is part of a split disc image".to_string()));
                out.push((Kind::Text, format!("{} is one part of a disc image split in two or more (.1.iso, .2.iso ...). Join the parts into one .iso first.", name_of(p))));
            }
            Failure::CutShort(p) => {
                out.push((Kind::Title, "That disc image is cut short".to_string()));
                out.push((Kind::Text, format!("{}'s files run past its end: a part of a split image, or a copy that didn't finish.", name_of(p))));
            }
            Failure::NotXbox(p) => {
                out.push((Kind::Title, "That isn't an Xbox disc image".to_string()));
                out.push((Kind::Text, format!("{} has no Xbox file system where an Xbox disc image has one. Reloaded needs an image of \
                    the Brute Force disc (an .iso: an xiso, or a full image of the disc).", name_of(p))));
            }
            Failure::NotGameFolder(p) => {
                out.push((Kind::Title, "That isn't a copy of the Brute Force disc".to_string()));
                out.push((Kind::Text, "This folder has no default.xbe in it (nor is it the data folder beside one):".into()));
                out.push(path(p));
            }
            Failure::NoXbe(p) => {
                out.push((Kind::Title, "That isn't Brute Force".to_string()));
                out.push((Kind::Text, format!("{} is an Xbox disc image, but it has no default.xbe: not the Brute Force disc.", name_of(p))));
            }
            Failure::NotBruteForce { source, what } => {
                out.push((Kind::Title, "That isn't Brute Force".to_string()));
                out.push((Kind::Text, format!("{} is an Xbox disc image, but not Brute Force: {what}.", name_of(source))));
            }
            Failure::Incomplete(p) => {
                out.push((Kind::Title, "That isn't a whole copy of the disc".to_string()));
                out.push((Kind::Text, format!("{} is Brute Force, but data\\common.tgz isn't on it.", name_of(p))));
            }
            Failure::CantWrite(p, why) => {
                out.push((Kind::Title, "Reloaded can't write its folder".to_string()));
                out.push((Kind::Text, "The game's files go into this folder, beside Reloaded, and it can't be written to:".into()));
                out.push(path(p));
                out.push((Kind::Note, why.clone()));
                out.push((Kind::Text, "Move the Brute Force Reloaded folder somewhere you can write to (not under C:\\Program Files), then try again.".into()));
            }
            Failure::IntoItself { source, target } => {
                out.push((Kind::Title, "That is the folder the files go into".to_string()));
                out.push((Kind::Text, format!("{} is where Reloaded keeps its copy of the game's files, or is in it, so importing it would write over what it \
                    reads. Drop the Brute Force disc image (.iso) instead, or a copy of the disc kept in another folder. The folder:", name_of(source))));
                out.push(path(target));
            }
            Failure::NoSpace { target, need, free } => {
                out.push((Kind::Title, "Not enough room on the drive".to_string()));
                out.push((Kind::Text, format!("The import needs {} free on the drive of this folder, and it has {}:", gb(*need), gb(*free))));
                out.push(path(target));
                out.push((Kind::Text, "Free some room, or move the Brute Force Reloaded folder to a drive with more, then try again.".into()));
            }
            Failure::ReadFailed { source, file, error } => {
                out.push((Kind::Title, "The import stopped".to_string()));
                out.push((Kind::Text, format!("Reading {} from {} failed:", windows(file), name_of(source))));
                out.push((Kind::Note, error.clone()));
                out.push((Kind::Text, "The files copied so far are kept: try again to go on from where it stopped.".into()));
            }
            Failure::WriteFailed { target, file, error } => {
                out.push((Kind::Title, "The import stopped".to_string()));
                out.push((Kind::Text, format!("Writing {} into this folder failed:", windows(file))));
                out.push(path(target));
                out.push((Kind::Note, error.clone()));
                out.push((Kind::Text, "The files copied so far are kept: try again to go on from where it stopped.".into()));
            }
            Failure::Stopped => {
                out.push((Kind::Title, "The import was stopped".to_string()));
                out.push((Kind::Text, "The files copied so far are kept: import the image again to go on from where it stopped.".into()));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bf::xdvdfs::made::{image, Behind, Item as Made};
    use std::io::Cursor;

    /// A folder of the test's own under the system's temporary folder, emptied when it goes.
    struct Scratch(PathBuf);

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// Makes the folder (empty) for the test called `name`.
    fn scratch(name: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!("bf_import_test_{}_{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }

    /// A file item of `n` bytes from `seed`.
    fn bytes(n: usize, seed: u8) -> Made {
        Made::File((0..n).map(|i| (i as u8).wrapping_mul(31).wrapping_add(seed)).collect())
    }

    /// A small disc like Brute Force's, its `default.xbe` the certificate given (`xbe::made`), with
    /// `orig` a `default.xbe_orig` too: `data` with common.tgz, two levels, a movie (not taken), the
    /// banks, the English voices and the German ones (not taken), and `movies-pal` when `pal`.
    fn disc(xbe: Vec<u8>, orig: Option<Vec<u8>>, pal: bool, seed: u8) -> Vec<(String, Made)> {
        let mut data = vec![
            ("common.tgz".to_string(), bytes(9000, seed)),
            ("sdm_e34.tgz".to_string(), bytes(5000, seed + 1)),
            ("e34.tgz".to_string(), bytes(3000, seed + 2)),
            ("movies".to_string(), Made::Dir(vec![("menuBack.bik".to_string(), bytes(700, 3))])),
            ("sounds".to_string(), Made::Dir(vec![("sdm_e34.xwb".to_string(), bytes(2100, seed + 4)), ("readme.txt".to_string(), bytes(10, 5))])),
            ("ml-sounds".to_string(), Made::Dir(vec![
                ("en".to_string(), Made::Dir(vec![("common-en.tgz".to_string(), bytes(4100, seed + 6))])),
                ("de".to_string(), Made::Dir(vec![("common-de.tgz".to_string(), bytes(4100, 7))])),
            ])),
        ];
        if pal {
            data.push(("movies-pal".to_string(), Made::Dir(vec![("menuBack.bik".to_string(), bytes(600, 8))])));
        }
        let mut root = vec![("default.xbe".to_string(), Made::File(xbe)), ("data".to_string(), Made::Dir(data)),
                            ("version.bin".to_string(), Made::File(b"2092".to_vec())), ("dashupdate.xbe".to_string(), bytes(100, 9))];
        if let Some(o) = orig {
            root.push(("default.xbe_orig".to_string(), Made::File(o)));
        }
        root
    }

    /// Brute Force's certificate in an XBE, these regions.
    fn bf(region: u32, version: u32) -> Vec<u8> {
        xbe::made(BRUTE_FORCE, TITLE, region, version)
    }

    /// The files a made disc's import writes, by their paths in the game folder.
    const TAKEN: [&str; 6] = ["data/common.tgz", "data/e34.tgz", "data/ml-sounds/en/common-en.tgz", "data/sdm_e34.tgz", "data/sounds/sdm_e34.xwb", "default.xbe"];

    /// Every file under `dir`, by its path from it (`/` between names), sorted.
    fn files_under(dir: &Path) -> Vec<String> {
        let mut out = Vec::new();
        let mut walked = Vec::new();
        walk(dir, "", 0, &mut walked).unwrap();
        for i in walked.into_iter().filter(|i| !i.dir) {
            out.push(i.path);
        }
        out.sort();
        out
    }

    /// The paths taken: `default.xbe`, the `.tgz` of `data` and `data/ml-sounds/en`, the `.xwb` of
    /// `data/sounds`, in any case, the folders named as Reloaded names them; nothing else.
    #[test]
    fn what_is_taken() {
        assert_eq!(wanted("default.xbe").as_deref(), Some("default.xbe"));
        assert_eq!(wanted("DEFAULT.XBE").as_deref(), Some("default.xbe"));
        assert_eq!(wanted("data/common.tgz").as_deref(), Some("data/common.tgz"));
        assert_eq!(wanted("Data/MP1.TGZ").as_deref(), Some("data/MP1.TGZ"));
        assert_eq!(wanted("data/sounds/e01.xwb").as_deref(), Some("data/sounds/e01.xwb"));
        assert_eq!(wanted("data/ml-sounds/en/e01-en.tgz").as_deref(), Some("data/ml-sounds/en/e01-en.tgz"));
        for no in ["default.xbe_orig", "dashupdate.xbe", "data/movies/credits.bik", "data/movies-pal/x.tgz", "data/ml-sounds/de/e01-de.tgz",
                   "data/sounds/e01.tgz", "data/sounds/x/e01.xwb", "fx/a.tgz", "data", "data/ml-sounds/en/x.xwb", "../data/x.tgz"] {
            assert_eq!(wanted(no), None, "{no}");
        }
    }

    /// The region, by §1.5's cases: one region allowed (each of the three); more, with the disc's own
    /// executable (its region) or without (the languages: `movies-pal` Europe, `jp` or `ko` Japan, none
    /// the US); and an `_orig` that allows more than one too.
    #[test]
    fn the_region() {
        let cert = |region| xbe::certificate(&bf(region, 7)).unwrap();
        let none = |_: &str| false;
        assert_eq!(region_of(&cert(4), None, &none), (Region::Europe, RegionFrom::Certificate));
        assert_eq!(region_of(&cert(1), None, &none), (Region::Usa, RegionFrom::Certificate));
        assert_eq!(region_of(&cert(2 | 0x8000_0000), None, &none), (Region::Japan, RegionFrom::Certificate));
        assert_eq!(region_of(&cert(7), Some(&cert(4)), &none), (Region::Europe, RegionFrom::Original));
        assert_eq!(region_of(&cert(7), Some(&cert(2)), &none), (Region::Japan, RegionFrom::Original));
        assert_eq!(region_of(&cert(7), None, &|p: &str| p == "data/movies-pal"), (Region::Europe, RegionFrom::Languages));
        assert_eq!(region_of(&cert(3), None, &|p: &str| p == "data/ml-sounds/ko"), (Region::Japan, RegionFrom::Languages));
        assert_eq!(region_of(&cert(7), Some(&cert(5)), &none), (Region::Usa, RegionFrom::Languages));
        assert_eq!(region_of(&cert(0), None, &none), (Region::Usa, RegionFrom::Languages));
    }

    /// The check of made discs: the PAL image's case (a region-free default.xbe, its _orig Europe),
    /// the same files behind 0x18300000 bytes (a full image), a disc of one region with no _orig, and
    /// a Japan/Asia one (its warning); what is taken, in order, common.tgz last.
    #[test]
    fn the_check() {
        let img = image(&disc(bf(7, 7), Some(bf(4, 7)), true, 10), false);
        let mut d = open_image("pal.iso".into(), Box::new(Cursor::new(img.clone()))).unwrap();
        let r = check(&mut d).unwrap();
        assert_eq!(r.media, Media::Image(Layout::Xiso));
        assert_eq!((r.region, r.from, r.region_free(), r.cert.version), (Region::Europe, RegionFrom::Original, true, 7));
        assert_eq!((r.movies, r.launcher, r.reloaded_copy), (1, false, false), "the made disc's one movie, no launcher, no manifest");
        assert_eq!(r.version_bin.as_deref(), Some("2092"));
        assert_eq!(r.known, None, "a made disc isn't a known one");
        assert_eq!(r.files.len(), 6);
        assert_eq!(r.files.last().unwrap().to, "data/common.tgz");
        let mut taken: Vec<&str> = r.files.iter().map(|f| f.to.as_str()).collect();
        taken.sort();
        assert_eq!(taken, TAKEN);
        assert_eq!(r.bytes, 9000 + 5000 + 3000 + 2100 + 4100 + bf(7, 7).len() as u64);
        assert!(r.disc().contains("Europe (PAL): a region-free copy"), "{}", r.disc());
        assert!(r.lines().iter().any(|(k, t)| *k == Kind::Note && t.contains("default.xbe_orig")));
        assert!(r.lines().iter().any(|(k, t)| *k == Kind::Warn && t.contains("aren't that disc's")), "a PAL disc Reloaded doesn't know: {:?}", r.lines());
        // (behind 0x18300000 bytes: the same check)
        let mut full = open_image("full.iso".into(), Box::new(Behind { base: Layout::Redump.offset(), data: img, pos: 0 })).unwrap();
        let rf = check(&mut full).unwrap();
        assert_eq!(rf.media, Media::Image(Layout::Redump));
        assert_eq!((rf.region, rf.from, rf.common_sha1.as_str(), rf.xbe_sha1.as_str()), (r.region, r.from, r.common_sha1.as_str(), r.xbe_sha1.as_str()));
        // (one region and no _orig: the certificate's)
        let mut us = open_image("us.iso".into(), Box::new(Cursor::new(image(&disc(bf(1, 7), None, false, 10), true)))).unwrap();
        let ru = check(&mut us).unwrap();
        assert_eq!((ru.region, ru.from, ru.region_free()), (Region::Usa, RegionFrom::Certificate, false));
        assert!(ru.lines().iter().any(|(k, t)| *k == Kind::Warn && t.contains("hasn't been tried with the US disc")));
        // (the Japan/Asia disc: built 2003-07-09 21:54:14 UTC, leads.md §1.1, a later build than the
        // European disc's 2003-05-07 whatever its version; one built the same day is another build)
        let mut jx = bf(2, 3);
        jx[0x114..0x118].copy_from_slice(&1_057_787_654u32.to_le_bytes());
        let mut jp = open_image("jp.iso".into(), Box::new(Cursor::new(image(&disc(jx, None, false, 10), true)))).unwrap();
        let rj = check(&mut jp).unwrap();
        assert_eq!((rj.region, rj.cert.version, rj.cert.built_on().as_str()), (Region::Japan, 3, "2003-07-09"));
        assert!(rj.lines().iter().any(|(k, t)| *k == Kind::Text && t.contains("version 3, built 2003-07-09, Japan and Asia")), "{:?}", rj.lines());
        assert!(rj.lines().iter().any(|(k, t)| *k == Kind::Warn && t.contains("Japan/Asia disc, a later build than the European disc Reloaded is made with \
            (built 2003-07-09, the European disc 2003-05-07)")), "{:?}", rj.lines());
        let mut same_day = open_image("jp2.iso".into(), Box::new(Cursor::new(image(&disc(bf(2, 3), None, false, 10), true)))).unwrap();
        assert!(check(&mut same_day).unwrap().lines().iter().any(|(k, t)| *k == Kind::Warn && t.contains("Japan/Asia disc, another build")));
    }

    /// The tested disc is known by its common.tgz's SHA-1, and said to be so, with no warning.
    #[test]
    fn a_known_disc() {
        let mut r = {
            let mut d = open_image("x.iso".into(), Box::new(Cursor::new(image(&disc(bf(7, 7), Some(bf(4, 7)), true, 10), false)))).unwrap();
            check(&mut d).unwrap()
        };
        r.known = Some(KNOWN[0]);
        let lines = r.lines();
        assert!(lines.iter().any(|(_, t)| t.contains("supported and tested")));
        assert!(!lines.iter().any(|(k, _)| *k == Kind::Warn));
        r.known = Some(KNOWN[1]);
        r.region = Region::Japan;
        assert!(r.lines().iter().any(|(k, _)| *k == Kind::Warn));
    }

    /// The refusals, each before anything is written: no file, a file that isn't an Xbox image, a CSO
    /// and a zip, a split image's part and an image cut short, another game, an Xbox disc without
    /// default.xbe, Brute Force without common.tgz, a folder that isn't a copy of the disc.
    #[test]
    fn refusals() {
        let s = scratch("refusals");
        let at = |name: &str, bytes: &[u8]| {
            let p = s.0.join(name);
            fs::write(&p, bytes).unwrap();
            p
        };
        assert_eq!(open(&s.0.join("nothing.iso")).err(), Some(Failure::NotThere(s.0.join("nothing.iso"))));
        let iso9660 = {
            let mut b = vec![0u8; 40 * 2048];
            b[0x8001..0x8006].copy_from_slice(b"CD001");
            b
        };
        assert!(matches!(open(&at("pc.iso", &iso9660)), Err(Failure::NotXbox(_))));
        assert!(matches!(open(&at("game.cso", b"CISO\x18\0\0\0rest")), Err(Failure::Compressed(_, "CSO"))));
        assert!(matches!(open(&at("game.zip", b"PK\x03\x04rest")), Err(Failure::Archive(_, "zip"))));
        // (a split image's first part: the descriptor and tables there, a file past its end; here
        // common.tgz's entry made to start 10 sectors past the image's end)
        let mut cut = image(&disc(bf(7, 7), None, true, 10), false);
        let entry = cut.windows(10).position(|w| w == b"common.tgz").unwrap() - 14;
        let past = (cut.len() / 2048 + 10) as u32;
        cut[entry + 4..entry + 8].copy_from_slice(&past.to_le_bytes());
        assert!(matches!(open(&at("Brute Force.1.iso", &cut)).and_then(|mut d| check(&mut d)), Err(Failure::Split(_))));
        assert!(matches!(open(&at("Brute Force.iso", &cut)).and_then(|mut d| check(&mut d)), Err(Failure::CutShort(_))));
        // (default.xbe past the end: said before it is read)
        let mut cut_xbe = image(&disc(bf(7, 7), None, true, 10), false);
        let entry = cut_xbe.windows(11).position(|w| w == b"default.xbe").unwrap() - 14;
        cut_xbe[entry + 4..entry + 8].copy_from_slice(&past.to_le_bytes());
        assert!(matches!(open(&at("Brute Force.2.iso", &cut_xbe)).and_then(|mut d| check(&mut d)), Err(Failure::Split(_))));
        // (another game's disc, as Halo's: title id 4D530004)
        let halo = image(&disc(xbe::made(0x4D53_0004, "Halo - Combat Evolved", 7, 1), None, false, 10), false);
        let f = open(&at("Halo.iso", &halo)).and_then(|mut d| check(&mut d)).unwrap_err();
        assert!(matches!(&f, Failure::NotBruteForce { what, .. } if what.contains("Halo - Combat Evolved (title id 4D530004)")), "{f:?}");
        assert!(f.lines().iter().any(|(_, t)| t.contains("Halo.iso is an Xbox disc image, but not Brute Force")));
        assert!(f.refused());
        let no_xbe = image(&[("data".to_string(), Made::Dir(vec![("common.tgz".to_string(), bytes(10, 0))]))], false);
        assert!(matches!(open(&at("noxbe.iso", &no_xbe)).and_then(|mut d| check(&mut d)), Err(Failure::NoXbe(_))));
        let no_key = image(&[("default.xbe".to_string(), Made::File(bf(4, 7))), ("data".to_string(), Made::Dir(vec![("e34.tgz".to_string(), bytes(10, 0))]))], false);
        assert!(matches!(open(&at("nokey.iso", &no_key)).and_then(|mut d| check(&mut d)), Err(Failure::Incomplete(_))));
        fs::create_dir_all(s.0.join("photos")).unwrap();
        assert!(matches!(open(&s.0.join("photos")), Err(Failure::NotGameFolder(_))));
        // (a split image's first part whose `data` table is in the next part: split, not "broken", by
        // its name; cut short without it)
        let mut tables_past = image(&disc(bf(7, 7), None, true, 10), false);
        let entry = tables_past.windows(4).position(|w| w == b"data").unwrap() - 14;
        tables_past[entry + 4..entry + 8].copy_from_slice(&past.to_le_bytes());
        assert!(matches!(open(&at("Brute Force.3.iso", &tables_past)), Err(Failure::Split(_))));
        assert!(matches!(open(&at("Brute Force cut.iso", &tables_past)), Err(Failure::CutShort(_))));
        // (nothing was written beside the sources but what the test wrote)
        assert_eq!(files_under(&s.0).len(), 11);
        assert!(!split_name(Path::new("Brute Force.iso")) && split_name(Path::new("x.2.ISO")) && !split_name(Path::new("x..iso")));
    }

    /// Runs the whole import of `source` into `target`, the stop flag down.
    fn run(source: &mut Disc, target: &Path) -> Result<(Summary, Report), Failure> {
        let report = check(source)?;
        let plan = plan(&report, target, false)?;
        let summary = copy(source, &report, &plan, &mut |_| {}, &AtomicBool::new(false))?;
        Ok((summary, report))
    }

    /// An import into an empty folder: the six files and the manifest, each file's bytes the disc's
    /// and its SHA-1 in the manifest; the image untouched. A second import keeps all and writes
    /// nothing.
    #[test]
    fn imports_and_skips() {
        let s = scratch("imports");
        let img = image(&disc(bf(7, 7), Some(bf(4, 7)), true, 10), false);
        let iso = s.0.join("Brute Force.iso");
        fs::write(&iso, &img).unwrap();
        let target = s.0.join("rel/game");
        let mut d = open(&iso).unwrap();
        let (sum, report) = run(&mut d, &target).unwrap();
        assert_eq!((sum.copied, sum.kept, sum.bytes), (6, 0, report.bytes));
        let mut want: Vec<String> = TAKEN.iter().map(|s| s.to_string()).collect();
        want.push(MANIFEST.to_string());
        want.sort();
        assert_eq!(files_under(&target), want);
        let m = read_manifest(&target).unwrap();
        assert!(m.complete);
        assert_eq!(m.files.len(), 6);
        for f in &report.files {
            let on_disk = fs::read(target.join(&f.to)).unwrap();
            let mut from = d.stream(&f.item).unwrap();
            let mut orig = Vec::new();
            from.read_to_end(&mut orig).unwrap();
            assert_eq!(on_disk, orig, "{}", f.to);
            assert_eq!(m.files.iter().find(|x| x.to == f.to).unwrap().sha1, sha1::of(&orig));
        }
        assert_eq!(fs::read(&iso).unwrap(), img, "the image is as it was");
        let text = fs::read_to_string(target.join(MANIFEST)).unwrap();
        for line in ["complete = true", "layout = \"xiso\"", "region = \"pal\"", "region_from = \"default.xbe_orig\"", "region_free_copy = true", "version = 7",
                     "version_bin = \"2092\"", "known_disc = \"none\"", "files = 6"] {
            assert!(text.lines().any(|l| l == line), "{line} in\n{text}");
        }
        assert!(text.contains(&format!("source = {}", quote(&iso.display().to_string()))));
        // (again: everything kept, nothing written, the manifest's bytes as they were)
        let before = fs::metadata(target.join("data/common.tgz")).unwrap().modified().unwrap();
        let mut d = open(&iso).unwrap();
        let (again, _) = run(&mut d, &target).unwrap();
        assert_eq!((again.copied, again.kept), (0, 6));
        assert_eq!(fs::read_to_string(target.join(MANIFEST)).unwrap(), text);
        assert_eq!(fs::metadata(target.join("data/common.tgz")).unwrap().modified().unwrap(), before);
        assert_eq!(files_under(&target), want);
        // (a folder source, its data folder given: the import's own result taken as a copy of the disc,
        // the same files out of it. It keeps neither the _orig nor the movies that told its region, and its
        // import.toml says it: #840, where it was taken for a US disc)
        let mut folder = open(&target.join("data")).unwrap();
        assert_eq!(folder.media, Media::Folder);
        assert_eq!(folder.source, target);
        let other = s.0.join("other/game");
        let (sum, rep) = run(&mut folder, &other).unwrap();
        assert_eq!((sum.copied, rep.media, rep.from, rep.region), (6, Media::Folder, RegionFrom::Record, Region::Europe));
        assert!(rep.reloaded_copy && rep.movies == 0 && !rep.launcher, "{rep:?}");
        assert_eq!(files_under(&other), want);
        for f in TAKEN {
            assert_eq!(fs::read(other.join(f)).unwrap(), fs::read(target.join(f)).unwrap(), "{f}");
        }
    }

    /// A copy Reloaded made (its import.toml describes the files) is said to be one, and has the region
    /// recorded there (#840), where neither the disc's own executable nor its languages are in it; a disc
    /// Reloaded knows has its own region before that, the disc's own executable before both and a
    /// certificate of one region before all; a manifest of other files counts for nothing.
    #[test]
    fn a_copy_reloaded_made() {
        let cert = |region| xbe::certificate(&bf(region, 7)).unwrap();
        let none = |_: &str| false;
        let pal = &KNOWN[0];
        assert_eq!(region_with(&cert(7), None, Some(pal), Some(Region::Japan), &none), (Region::Europe, RegionFrom::Known));
        assert_eq!(region_with(&cert(7), None, None, Some(Region::Japan), &none), (Region::Japan, RegionFrom::Record));
        assert_eq!(region_with(&cert(7), None, None, None, &none), (Region::Usa, RegionFrom::Languages), "as before without either");
        assert_eq!(region_with(&cert(1), None, Some(pal), Some(Region::Japan), &none), (Region::Usa, RegionFrom::Certificate));
        assert_eq!(region_with(&cert(7), Some(&cert(2)), Some(pal), None, &none), (Region::Japan, RegionFrom::Original), "the disc's own first");

        let s = scratch("copy");
        let img = image(&disc(bf(7, 7), Some(bf(4, 7)), true, 10), false);
        let iso = s.0.join("Brute Force.iso");
        fs::write(&iso, &img).unwrap();
        let target = s.0.join("rel/game");
        let mut d = open(&iso).unwrap();
        run(&mut d, &target).unwrap();
        let manifest = target.join(MANIFEST);
        let text = fs::read_to_string(&manifest).unwrap();
        let checked = || check(&mut open(&target).unwrap()).unwrap();
        let copy = checked();
        assert_eq!((copy.reloaded_copy, copy.region, copy.from, copy.movies, copy.launcher), (true, Region::Europe, RegionFrom::Record, 0, false));
        assert!(copy.region_free());
        assert!(copy.lines().iter().any(|(k, t)| *k == Kind::Text && t == "The folder: a copy Reloaded made of the disc's files."), "{:?}", copy.lines());
        assert!(copy.lines().iter().any(|(k, t)| *k == Kind::Note && t.contains("its import.toml records (Europe (PAL))")), "{:?}", copy.lines());
        // (the record is what says it, as the manifest has it)
        fs::write(&manifest, text.replace("region = \"pal\"", "region = \"japan-asia\"")).unwrap();
        assert_eq!((checked().region, checked().from), (Region::Japan, RegionFrom::Record));
        // (a manifest of other files is none of this copy's)
        fs::write(&manifest, text.replace("xbe_sha1 = \"", "xbe_sha1 = \"0")).unwrap();
        let other = checked();
        assert_eq!((other.reloaded_copy, other.region, other.from), (false, Region::Usa, RegionFrom::Languages));
        // (a copy whose manifest says no region: the languages)
        fs::write(&manifest, text.lines().filter(|l| !l.starts_with("region = ")).collect::<Vec<_>>().join("\n")).unwrap();
        let unsaid = checked();
        assert_eq!((unsaid.reloaded_copy, unsaid.from), (true, RegionFrom::Languages));
    }

    /// An import that stops part way (`stop` set after the second file) leaves no common.tgz, so the
    /// folder isn't the game's; the next import keeps the files the manifest lists and copies the rest.
    /// A file the player broke since (its size changed) is copied again; a broken common.tgz with the
    /// right size too (its SHA-1).
    #[test]
    fn stops_and_goes_on() {
        let s = scratch("resume");
        let img = image(&disc(bf(7, 7), Some(bf(4, 7)), true, 20), false);
        let target = s.0.join("game");
        let mut d = open_image("bf.iso".into(), Box::new(Cursor::new(img.clone()))).unwrap();
        let report = check(&mut d).unwrap();
        let first = plan(&report, &target, false).unwrap();
        assert_eq!(first.copy.len(), 6);
        let stop = AtomicBool::new(false);
        let mut seen = 0;
        let r = copy(&mut d, &report, &first, &mut |p| {
            if p.index >= 2 {
                stop.store(true, Ordering::Relaxed);
            }
            seen = seen.max(p.index);
        }, &stop);
        assert_eq!(r.unwrap_err(), Failure::Stopped);
        assert!(!target.join("data/common.tgz").exists(), "no key: game_dir.rs doesn't take the folder");
        let lookup = game_dir::Lookup { game: Some(target.clone()), work: Some(s.0.join("cwd")), ..Default::default() };
        assert!(lookup.find().is_err());
        let m = read_manifest(&target).unwrap();
        assert!(!m.complete);
        assert_eq!(m.files.len(), 2, "{m:?}");
        assert!(!files_under(&target).iter().any(|f| f.ends_with(".part")), "{:?}", files_under(&target));
        // (the player's break: one of the copied files cut)
        let broken = &m.files[0].to;
        fs::write(target.join(broken), b"cut").unwrap();
        let mut d = open_image("bf.iso".into(), Box::new(Cursor::new(img.clone()))).unwrap();
        let report = check(&mut d).unwrap();
        let again = plan(&report, &target, false).unwrap();
        assert_eq!((again.copy.len(), again.kept.len()), (5, 1));
        assert!(again.copy.iter().any(|f| &f.to == broken));
        let sum = copy(&mut d, &report, &again, &mut |_| {}, &AtomicBool::new(false)).unwrap();
        assert_eq!((sum.copied, sum.kept), (5, 1));
        assert!(read_manifest(&target).unwrap().complete);
        assert_eq!(lookup.find().unwrap(), target.join("data"));
        // (common.tgz broken with its size kept: copied again, alone)
        let key = target.join("data/common.tgz");
        let mut k = fs::read(&key).unwrap();
        k[100] ^= 0xFF;
        fs::write(&key, &k).unwrap();
        let p = plan(&report, &target, false).unwrap();
        assert_eq!(p.copy.iter().map(|f| f.to.as_str()).collect::<Vec<_>>(), ["data/common.tgz"]);
        // (a fresh import, the repair of a copy that doesn't read: everything copied again)
        let fresh = plan(&report, &target, true).unwrap();
        assert_eq!((fresh.copy.len(), fresh.kept.len(), fresh.complete), (6, 0, false));
        assert!(fresh.copy.last().is_some_and(|f| f.to == "data/common.tgz"));
    }

    /// Another disc's import into a folder an earlier one filled: nothing of the earlier is trusted
    /// (the files of the same names and sizes are copied again), and its files the new disc hasn't are
    /// taken away; files the import never wrote are left alone.
    #[test]
    fn another_disc() {
        let s = scratch("another");
        let target = s.0.join("game");
        let mut a = open_image("a.iso".into(), Box::new(Cursor::new(image(&disc(bf(4, 7), None, true, 30), false)))).unwrap();
        run(&mut a, &target).unwrap();
        fs::write(target.join("data/mine.txt"), b"the player's").unwrap();
        // (disc b: other bytes at the same sizes, and no e34.tgz)
        let mut tree = disc(bf(2, 3), None, false, 40);
        if let Made::Dir(data) = &mut tree[1].1 {
            data.retain(|(n, _)| n != "e34.tgz");
        }
        let mut b = open_image("b.iso".into(), Box::new(Cursor::new(image(&tree, true)))).unwrap();
        let report = check(&mut b).unwrap();
        let p = plan(&report, &target, false).unwrap();
        assert_eq!((p.copy.len(), p.kept.len(), p.stale.clone()), (5, 0, vec!["data/e34.tgz".to_string()]));
        copy(&mut b, &report, &p, &mut |_| {}, &AtomicBool::new(false)).unwrap();
        assert!(!target.join("data/e34.tgz").exists());
        assert!(target.join("data/mine.txt").exists());
        assert_eq!(read_manifest(&target).unwrap().common_sha1, report.common_sha1);
    }

    /// A folder imported into itself (the player's game folder, or its `data`, dropped on its own
    /// screen; a junction to it) is refused before anything is written, its `common.tgz` kept (#763's
    /// review); so is an image that is a file the import writes. A manifest's path that climbs out of the
    /// folder is never taken away: the manifest isn't trusted (#763's review).
    #[test]
    fn never_out_of_its_folder() {
        let s = scratch("itself");
        let game = s.0.join("game");
        let mut d = open_image("bf.iso".into(), Box::new(Cursor::new(image(&disc(bf(7, 7), Some(bf(4, 7)), true, 60), false)))).unwrap();
        run(&mut d, &game).unwrap();
        fs::remove_file(game.join(MANIFEST)).unwrap();
        let before = files_under(&game);
        for source in [game.clone(), game.join("data"), s.0.join("./game/../game")] {
            let mut folder = open(&source).unwrap();
            let report = check(&mut folder).unwrap();
            let f = plan(&report, &game, false).unwrap_err();
            assert!(matches!(&f, Failure::IntoItself { .. }) && f.refused(), "{source:?}: {f:?}");
            assert!(f.lines()[0].1.contains("the folder the files go into"));
        }
        assert_eq!(files_under(&game), before, "nothing written or taken away");
        // (an image that is a file the import writes: here named as the key)
        let key = s.0.join("image/game/data/common.tgz");
        fs::create_dir_all(key.parent().unwrap()).unwrap();
        fs::write(&key, image(&disc(bf(7, 7), None, true, 61), false)).unwrap();
        let mut img = open(&key).unwrap();
        let report = check(&mut img).unwrap();
        assert!(matches!(plan(&report, &s.0.join("image/game"), false), Err(Failure::IntoItself { .. })));
        assert!(plan(&report, &s.0.join("elsewhere"), false).is_ok());
        // (a manifest with a path out of the folder, the review's: not read, so nothing taken away)
        let trav = s.0.join("trav/game");
        fs::create_dir_all(&trav).unwrap();
        let victim = s.0.join("trav/victim.tgz");
        fs::write(&victim, b"the player's own file").unwrap();
        let text = format!("xbe_sha1 = \"{}\"\ncommon_sha1 = \"{}\"\ncomplete = true\n\n[files]\n\"data/..\\\\..\\\\victim.tgz\" = {{ size = 21, sha1 = \"{}\" }}\n",
                           "11".repeat(20), "22".repeat(20), "33".repeat(20));
        fs::write(trav.join(MANIFEST), &text).unwrap();
        assert_eq!(parse_manifest(&text), None);
        assert_eq!(wanted("data/..\\..\\victim.tgz"), None);
        let mut d = open_image("bf.iso".into(), Box::new(Cursor::new(image(&disc(bf(7, 7), Some(bf(4, 7)), true, 60), false)))).unwrap();
        let (sum, _) = run(&mut d, &trav).unwrap();
        assert_eq!((sum.copied, sum.removed), (6, 0));
        assert_eq!(fs::read(&victim).unwrap(), b"the player's own file");
    }

    /// The manifest reads back as it was written: sizes, SHA-1s, a source path with quotes and
    /// backslashes; a manifest without its identity, with a broken file line, or with a file's path that
    /// has quotes, a backslash or a control character (written as TOML has them, and no folder's name
    /// has them: bf/xdvdfs.rs `safe_name`), doesn't.
    #[test]
    fn the_manifest() {
        let mut d = open_image("C:\\Some \"quoted\" path\\bf.iso".into(), Box::new(Cursor::new(image(&disc(bf(4, 7), None, true, 50), false)))).unwrap();
        let r = check(&mut d).unwrap();
        let done = vec![Done { to: "data/a b-c.tgz".into(), size: 12, sha1: "ab".repeat(20) }, Done { to: "default.xbe".into(), size: 3, sha1: "cd".repeat(20) }];
        let text = manifest_text(&r, &done, false);
        let m = parse_manifest(&text).unwrap();
        assert!(!m.complete);
        assert_eq!((m.xbe_sha1.as_str(), m.common_sha1.as_str()), (r.xbe_sha1.as_str(), r.common_sha1.as_str()));
        assert_eq!(m.files, done);
        assert!(text.contains("source = \"C:\\\\Some \\\"quoted\\\" path\\\\bf.iso\""), "{text}");
        assert_eq!(m.source.as_deref(), Some("C:\\Some \"quoted\" path\\bf.iso"));
        assert_eq!(unquote("\"a\\u0041\" rest"), Some(("aA".to_string(), " rest")));
        assert!(parse_manifest("complete = true\n").is_none());
        assert!(parse_manifest(&text.replace("size = 12", "size = twelve")).is_none());
        let odd = manifest_text(&r, &[Done { to: "data/a\"b\\c\u{1}.tgz".into(), size: 12, sha1: "ab".repeat(20) }], false);
        assert!(odd.contains(r#""data/a\"b\\c\u0001.tgz" = "#), "{odd}");
        assert!(parse_manifest(&odd).is_none());
    }

    /// `can_write` of a folder that isn't there makes the folders on the way to it and takes them away
    /// again, and only those (#801's review): a folder that was there stays, with what it holds, and a
    /// folder that is there is tried as it is; a file in the way is `NotADirectory`, and no folder of the
    /// path at all (a drive that isn't there) `NotFound`.
    #[test]
    fn the_write_probe() {
        let dir = scratch("write_probe");
        let kept = dir.0.join("kept");
        fs::create_dir_all(&kept).unwrap();
        fs::write(kept.join("note.txt"), b"mine").unwrap();
        assert!(can_write(&kept.join("Brute Force").join("game")).is_ok());
        assert!(!kept.join("Brute Force").exists(), "the folders it made are gone");
        assert_eq!(files_under(&dir.0), ["kept/note.txt"]);
        assert!(can_write(&kept).is_ok());
        assert_eq!(files_under(&dir.0), ["kept/note.txt"], "no probe left");
        let (at, e) = can_write(&kept.join("note.txt").join("game")).unwrap_err();
        assert_eq!((at, e.kind()), (kept.join("note.txt"), io::ErrorKind::NotADirectory));
        if cfg!(windows) && !Path::new("Q:\\").exists() {
            assert_eq!(can_write(Path::new("Q:\\no such drive\\game")).unwrap_err().1.kind(), io::ErrorKind::NotFound);
        }
    }

    /// The sizes and the progress as the messages write them.
    #[test]
    fn the_words() {
        assert_eq!(gb(1_169_186_390), "1.17 GB");
        assert_eq!(grouped(1_169_186_390), "1,169,186,390");
        assert_eq!(grouped(999), "999");
        let p = Progress { file: "data/sounds/e34.xwb".into(), index: 11, files: 173, done: 412_000_000, total: 1_169_186_390 };
        assert_eq!(p.line(), "412 of 1,169 MB (35%): data\\sounds\\e34.xwb, 12 of 173");
        let f = Failure::NoSpace { target: "X:/game".into(), need: 1_233_000_000, free: 420_000_000 };
        assert!(f.lines().iter().any(|(_, t)| t.contains("needs 1.23 GB") && t.contains("has 0.42 GB")));
        assert!(Failure::Stopped.lines()[0].1.contains("stopped") && !Failure::Stopped.refused());
    }
}
