//! The Xbox disc's file system, XDVDFS, read out of a disc image (#763, viewer/docs/import.md): the
//! import takes the files Reloaded reads out of the player's image of the Brute Force disc. The
//! format, the places a game partition starts at and the tree walk are the analyst's read-only
//! lister's (`todo/44-release/xdvdfs_ls.py`, which read both images here: leads.md §1.1 and §1.6):
//!
//! * 2048-byte sectors, counted from the game partition's start (`Layout::offset`): byte 0 of the
//!   image for an xiso (both images here), 0x18300000 for a full disc image (a redump: the video
//!   partition first; from the XGD1 format, no such image here).
//! * The volume descriptor is the partition's sector 32: `MAGIC` at its byte 0 and again at 0x7EC,
//!   the root directory's sector (u32 at 20) and size (u32 at 24), the volume's FILETIME (u64 at 28).
//! * A directory is a table of entries in a binary tree sorted by name, the root entry at the table's
//!   byte 0: {u16 left, u16 right (each the child's place in the table, in 4-byte words; 0 none),
//!   u32 sector, u32 size, u8 attributes (0x10 a directory), u8 the name's length, the name}, each
//!   padded to 4 bytes. An entry doesn't cross a sector: the rest of a sector is 0xFF, and so is a
//!   table's last sector past its end (the Japan/Asia image pads every table to 2048, the PAL one
//!   doesn't). An empty directory's table has size 0, or is a sector of 0xFF.
//! * A file's bytes are one run, from its sector, `size` long.
//!
//! Names are compared in any case (`find`), as the console's file system does.

use std::collections::HashSet;
use std::io::{self, Read, Seek, SeekFrom};

/// A sector's size in bytes.
pub const SECTOR: u64 = 2048;
/// The volume descriptor's magic, at its byte 0 and again at `MAGIC_AGAIN`.
pub const MAGIC: &[u8; 20] = b"MICROSOFT*XBOX*MEDIA";
/// Where the descriptor holds its magic a second time.
const MAGIC_AGAIN: usize = 0x7EC;
/// The volume descriptor's sector in the game partition.
const DESCRIPTOR: u64 = 32;
/// The attribute bit of a directory.
const DIRECTORY: u8 = 0x10;
/// The most of a directory's table read, in bytes: an entry's u16 places reach 256 KiB of it, so a
/// bigger size is a broken table (Brute Force's biggest is 2048).
const MAX_TABLE: u32 = 1 << 20;
/// The most entries a volume may have: 65,536, four times the most of the 49 Xbox images here
/// (Silent Hill 2's 16,568; Brute Force's PAL disc has 718, the Japan/Asia one 565). More is a broken or
/// looping tree (#763's review: the walk is bounded in entries, depth and path bytes).
const MAX_ENTRIES: usize = 1 << 16;
/// The most names an entry's path may have: 32, four times the deepest of the images here (8, Pirates
/// of the Caribbean's; Brute Force's 6, `fx/media/Lang/English/movies/...`).
const MAX_DEPTH: usize = 32;
/// The longest path an entry may have, in bytes: 512, about six times the longest of the images here
/// (88; Brute Force's 51).
const MAX_PATH: usize = 512;
/// The most bytes the entries' paths may have together: 4 MiB, six times the most of the images here
/// (Project Gotham Racing 2's 636,600; Brute Force's 18,949).
const MAX_PATH_BYTES: usize = 4 << 20;
/// The most of a file `Volume::read` reads whole: 64 MiB (Brute Force's biggest file read whole is
/// `common.tgz`, 4.7 MB; the import streams the others).
const MAX_READ: u32 = 64 << 20;

/// Where an image's game partition starts: the layouts an Xbox disc's image comes in, tried in
/// this order (`Volume::open`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Layout {
    /// an xiso: the game partition alone, at byte 0 (`Brute Force.iso` and the Japan/Asia image)
    Xiso,
    /// a full image of an Xbox disc (XGD1, a redump): the game partition at 0x18300000
    Redump,
    /// an Xbox 360 disc's (XGD2): the game partition at 0xFD90000
    Xgd2,
    /// an Xbox 360 disc's (XGD3): the game partition at 0x2080000
    Xgd3,
}

impl Layout {
    /// The layouts in the order they're tried: an xiso first, as both images here are.
    pub const ALL: [Layout; 4] = [Layout::Xiso, Layout::Redump, Layout::Xgd2, Layout::Xgd3];

    /// Where the game partition starts in the image, in bytes (the lister's `PARTITION_OFFSETS`).
    pub fn offset(self) -> u64 {
        match self {
            Layout::Xiso => 0,
            Layout::Redump => 0x1830_0000,
            Layout::Xgd2 => 0x0FD9_0000,
            Layout::Xgd3 => 0x0208_0000,
        }
    }

    /// The layout's name in the import's manifest.
    pub fn key(self) -> &'static str {
        match self {
            Layout::Xiso => "xiso",
            Layout::Redump => "redump",
            Layout::Xgd2 => "xgd2",
            Layout::Xgd3 => "xgd3",
        }
    }

    /// How the import says it.
    pub fn says(self) -> &'static str {
        match self {
            Layout::Xiso => "an xiso (the disc's game partition alone)",
            Layout::Redump => "a full disc image (the game partition at byte 0x18300000, as a redump has it)",
            Layout::Xgd2 => "an Xbox 360 disc image (XGD2)",
            Layout::Xgd3 => "an Xbox 360 disc image (XGD3)",
        }
    }
}

/// A file or directory of the volume.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Entry {
    /// its path from the volume's root, the names joined by `/`, as the disc spells them
    pub path: String,
    /// whether it is a directory
    pub dir: bool,
    /// its first sector (a directory's: its table's)
    pub sector: u32,
    /// its size in bytes (a directory's: its table's)
    pub size: u32,
    /// its attributes (0x10 a directory)
    pub attributes: u8,
}

/// An XDVDFS volume in an image: where its game partition starts and its root.
pub struct Volume<R> {
    /// the image
    reader: R,
    /// where the game partition starts
    pub layout: Layout,
    /// the root directory's table: its sector and size
    pub root: (u32, u32),
    /// the volume's time, a FILETIME (100 ns since 1601): the mastering date on a disc's own image,
    /// the day it was made on an image rebuilt from a folder (leads.md §1.1: the PAL image's says
    /// 2022-11-20)
    pub filetime: u64,
    /// the image's length in bytes
    pub len: u64,
}

/// A little-endian u16 at `at` (the caller has checked the length).
fn u16_at(b: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([b[at], b[at + 1]])
}

/// A little-endian u32 at `at` (the caller has checked the length).
fn u32_at(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(b[at..at + 4].try_into().expect("4 bytes"))
}

/// Whether `name` can be a file's or a folder's name in the import's folder: not empty, no `/`, `\`
/// or `:` (which would reach out of a folder), none of the other letters Windows' names can't have
/// (`* ? " < > |`, a control character), and not ending in a space or a dot (Windows drops those, so
/// `.`, `..` and `.. ` are none). No disc here has another (the 49 images' names). One rule for every
/// name the import takes (#763's review): a table's entry (`node`), a folder's file (bf_viewer::import
/// `walk`) and each name of a path the import writes or takes away (`wanted`, its manifest's paths).
pub fn safe_name(name: &str) -> bool {
    !name.is_empty() && !name.ends_with([' ', '.']) && !name.chars().any(|c| matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') || c.is_control())
}

/// An entry of a directory's table at byte `at`: its two children's places, its sector, size,
/// attributes and name. None for padding (0xFF: both children 0xFFFF and the sector 0xFFFFFFFF, the
/// lister's test), for an entry that runs past the table, and for a name that can't be a file's
/// (`safe_name`: no disc has one, and it would reach out of the import's folder).
fn node(table: &[u8], at: usize) -> Option<(u16, u16, u32, u32, u8, String)> {
    if at + 14 > table.len() {
        return None;
    }
    let (left, right, sector) = (u16_at(table, at), u16_at(table, at + 2), u32_at(table, at + 4));
    if left == 0xFFFF && right == 0xFFFF && sector == 0xFFFF_FFFF {
        return None;
    }
    let size = u32_at(table, at + 8);
    let (attributes, len) = (table[at + 12], table[at + 13] as usize);
    let name = table.get(at + 14..at + 14 + len)?;
    // (Latin-1: each byte its letter, as the lister reads the names)
    let name: String = name.iter().map(|&b| b as char).collect();
    safe_name(&name).then_some((left, right, sector, size, attributes, name))
}

impl<R: Read + Seek> Volume<R> {
    /// The volume in `reader`, at the first place of `Layout::ALL` that has the descriptor (both
    /// magics); None when none has (not an Xbox disc image).
    pub fn open(mut reader: R) -> io::Result<Option<Volume<R>>> {
        let len = reader.seek(SeekFrom::End(0))?;
        for layout in Layout::ALL {
            let at = layout.offset() + DESCRIPTOR * SECTOR;
            if len < at + SECTOR {
                continue;
            }
            let mut head = [0u8; SECTOR as usize];
            reader.seek(SeekFrom::Start(at))?;
            reader.read_exact(&mut head)?;
            if &head[..20] == MAGIC && &head[MAGIC_AGAIN..MAGIC_AGAIN + 20] == MAGIC {
                let root = (u32_at(&head, 20), u32_at(&head, 24));
                let filetime = u64::from_le_bytes(head[28..36].try_into().expect("8 bytes"));
                return Ok(Some(Volume { reader, layout, root, filetime, len }));
            }
        }
        Ok(None)
    }

    /// Where sector `sector` starts in the image, in bytes.
    pub fn at(&self, sector: u32) -> u64 {
        self.layout.offset() + sector as u64 * SECTOR
    }

    /// Whether `entry`'s bytes are all in the image (a part of a split image, or an image cut short,
    /// has files that run past its end).
    pub fn holds(&self, entry: &Entry) -> bool {
        self.at(entry.sector) + entry.size as u64 <= self.len
    }

    /// Every entry of the volume: each directory's in its tree's order (by name), a directory's own
    /// after its parent's. A table that loops back to one already read is read once; a broken one
    /// (too big, or past the image's end: `UnexpectedEof`) is an error, and so is a tree past the
    /// bounds no disc comes near (`MAX_ENTRIES`, `MAX_DEPTH`, `MAX_PATH`, `MAX_PATH_BYTES`).
    pub fn entries(&mut self) -> io::Result<Vec<Entry>> {
        let broken = |why: String| io::Error::new(io::ErrorKind::InvalidData, why);
        let mut out = Vec::new();
        // (each directory still to read: its path's prefix, how many names that has, its table)
        let mut dirs = vec![(String::new(), 0usize, self.root.0, self.root.1)];
        let mut tables = HashSet::new();
        let mut path_bytes = 0usize;
        while let Some((prefix, depth, sector, size)) = dirs.pop() {
            if size == 0 || !tables.insert(sector) {
                continue;
            }
            if size > MAX_TABLE {
                return Err(broken(format!("the directory {prefix:?} has a table of {size} bytes")));
            }
            let mut table = vec![0u8; size as usize];
            let at = self.at(sector);
            self.reader.seek(SeekFrom::Start(at))?;
            self.reader.read_exact(&mut table)?;
            // (the tree in order: the left subtree, the entry, the right one; each place once, so a
            // child that points back up ends the walk there)
            let mut seen = HashSet::new();
            let mut stack = vec![(0usize, false)];
            let mut found = Vec::new();
            while let Some((at, ready)) = stack.pop() {
                let Some((left, right, sector, size, attributes, name)) = node(&table, at) else { continue };
                if ready {
                    let path = format!("{prefix}{name}");
                    path_bytes += path.len();
                    if depth + 1 > MAX_DEPTH || path.len() > MAX_PATH || path_bytes > MAX_PATH_BYTES || out.len() + found.len() >= MAX_ENTRIES {
                        return Err(broken(format!("its tree goes past what a disc has (at {:?}: more than {MAX_DEPTH} folders deep, a path over \
                                                   {MAX_PATH} bytes, more than {MAX_ENTRIES} entries or {MAX_PATH_BYTES} bytes of paths)", truncated(&path))));
                    }
                    found.push(Entry { path, dir: attributes & DIRECTORY != 0, sector, size, attributes });
                    continue;
                }
                if !seen.insert(at) {
                    continue;
                }
                if right != 0 {
                    stack.push((right as usize * 4, false));
                }
                stack.push((at, true));
                if left != 0 {
                    stack.push((left as usize * 4, false));
                }
            }
            for e in found.iter().filter(|e| e.dir).rev() {
                dirs.push((format!("{}/", e.path), depth + 1, e.sector, e.size));
            }
            out.extend(found);
        }
        Ok(out)
    }

    /// A reader over `entry`'s bytes (a file's), from its first.
    pub fn file(&mut self, entry: &Entry) -> io::Result<io::Take<&mut R>> {
        let at = self.at(entry.sector);
        self.reader.seek(SeekFrom::Start(at))?;
        Ok((&mut self.reader).take(entry.size as u64))
    }

    /// `entry`'s bytes (a file's), read whole: `MAX_READ` at most, and only bytes the image has
    /// (`holds`), so a broken entry's size isn't what is allocated (#763's review).
    pub fn read(&mut self, entry: &Entry) -> io::Result<Vec<u8>> {
        if entry.size > MAX_READ {
            return Err(io::Error::new(io::ErrorKind::InvalidData, format!("{} is {} bytes, more than is read whole", entry.path, entry.size)));
        }
        if !self.holds(entry) {
            return Err(io::Error::new(io::ErrorKind::UnexpectedEof, format!("{} runs past the image's end", entry.path)));
        }
        let mut bytes = vec![0u8; entry.size as usize];
        let at = self.at(entry.sector);
        self.reader.seek(SeekFrom::Start(at))?;
        self.reader.read_exact(&mut bytes)?;
        Ok(bytes)
    }
}

/// `path`'s first 80 bytes, for a message (at a letter's boundary).
fn truncated(path: &str) -> &str {
    let mut end = path.len().min(80);
    while !path.is_char_boundary(end) {
        end -= 1;
    }
    &path[..end]
}

/// The entry at `path` (names joined by `/` or `\`), in any case.
pub fn find<'a>(entries: &'a [Entry], path: &str) -> Option<&'a Entry> {
    let want = path.replace('\\', "/");
    entries.iter().find(|e| e.path.eq_ignore_ascii_case(&want))
}

/// A FILETIME's day, as `YYYY-MM-DD` (UTC): the volume's date, which the import reports. The days
/// since 1970 to a civil date by the proleptic Gregorian calendar (the usual algorithm: eras of 400
/// years).
pub fn date(filetime: u64) -> String {
    // (100 ns since 1601-01-01 to whole days since 1970-01-01: 11644473600 s between them)
    let days = (filetime / 10_000_000) as i64 / 86_400 - 134_774;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

/// What the tests and the import's tests make volumes of: a directory's contents, each a file's
/// bytes or a directory, and an image built from them (`image`).
#[cfg(test)]
pub(crate) mod made {
    use super::*;

    /// A file's bytes or a directory's contents.
    pub enum Item {
        File(Vec<u8>),
        Dir(Vec<(String, Item)>),
        /// an empty directory whose table is one sector of 0xFF (the Japan/Asia image's way), where
        /// an empty `Dir` has a table of size 0
        PaddedEmpty,
    }

    /// The table of a directory of these names (in the tree's order: sorted in capitals), each
    /// entry's place in it, and its length: the middle name the root, at byte 0, each half's middle
    /// its child, an entry put in the next sector when it would cross one.
    fn layout(names: &[String]) -> (Vec<usize>, Vec<(Option<usize>, Option<usize>)>, usize) {
        fn place(lo: usize, hi: usize, order: &mut Vec<usize>, kids: &mut Vec<(Option<usize>, Option<usize>)>) -> Option<usize> {
            if lo >= hi {
                return None;
            }
            let mid = (lo + hi) / 2;
            order.push(mid);
            let left = place(lo, mid, order, kids);
            let right = place(mid + 1, hi, order, kids);
            kids[mid] = (left, right);
            Some(mid)
        }
        let mut order = Vec::new();
        let mut kids = vec![(None, None); names.len()];
        place(0, names.len(), &mut order, &mut kids);
        let mut at = vec![0usize; names.len()];
        let mut end = 0usize;
        for &i in &order {
            let len = (14 + names[i].len()).div_ceil(4) * 4;
            if end / SECTOR as usize != (end + len - 1) / SECTOR as usize {
                end = end.div_ceil(SECTOR as usize) * SECTOR as usize;
            }
            at[i] = end;
            end += len;
        }
        (at, kids, end)
    }

    /// An image of the volume of `root` (an xiso: the partition at byte 0): sectors 0-31 zeros, the
    /// descriptor, then each directory's table and each file, a sector apart. With `pad`, every
    /// table's last sector is filled with 0xFF to its end and its size says so (the Japan/Asia
    /// image's way); without, a table's size is its entries' (the PAL image's).
    pub fn image(root: &[(String, Item)], pad: bool) -> Vec<u8> {
        let mut img = vec![0u8; (DESCRIPTOR as usize + 1) * SECTOR as usize];
        let (sector, size) = dir(&mut img, root, pad);
        let d = DESCRIPTOR as usize * SECTOR as usize;
        img[d..d + 20].copy_from_slice(MAGIC);
        img[d + 20..d + 24].copy_from_slice(&sector.to_le_bytes());
        img[d + 24..d + 28].copy_from_slice(&size.to_le_bytes());
        // (2003-07-10 16:26:45, the Japan/Asia image's mastering time)
        img[d + 28..d + 36].copy_from_slice(&127_023_280_050_000_000u64.to_le_bytes());
        img[d + MAGIC_AGAIN..d + MAGIC_AGAIN + 20].copy_from_slice(MAGIC);
        img
    }

    /// Appends `bytes` at the image's next sector; its sector.
    fn put(img: &mut Vec<u8>, bytes: &[u8], fill: u8) -> u32 {
        let sector = img.len().div_ceil(SECTOR as usize);
        img.resize(sector * SECTOR as usize, 0);
        img.extend_from_slice(bytes);
        let end = img.len().div_ceil(SECTOR as usize) * SECTOR as usize;
        img.resize(end, fill);
        sector as u32
    }

    /// Writes a directory's contents and then its table; its table's sector and size.
    fn dir(img: &mut Vec<u8>, items: &[(String, Item)], pad: bool) -> (u32, u32) {
        let mut sorted: Vec<&(String, Item)> = items.iter().collect();
        sorted.sort_by_key(|(n, _)| n.to_ascii_uppercase());
        let mut placed = Vec::new();
        for (name, item) in &sorted {
            let (sector, size, attributes) = match item {
                Item::File(bytes) => (put(img, bytes, 0), bytes.len() as u32, 0x20u8),
                Item::Dir(inner) if inner.is_empty() => (0, 0, DIRECTORY),
                Item::Dir(inner) => {
                    let (s, z) = dir(img, inner, pad);
                    (s, z, DIRECTORY)
                }
                Item::PaddedEmpty => (put(img, &[0xFF; SECTOR as usize], 0xFF), SECTOR as u32, DIRECTORY),
            };
            placed.push((name.clone(), sector, size, attributes));
        }
        let names: Vec<String> = placed.iter().map(|p| p.0.clone()).collect();
        let (at, kids, end) = layout(&names);
        let mut table = vec![0xFFu8; end];
        for (i, (name, sector, size, attributes)) in placed.iter().enumerate() {
            let a = at[i];
            let place = |k: Option<usize>| k.map_or(0u16, |k| (at[k] / 4) as u16);
            table[a..a + 2].copy_from_slice(&place(kids[i].0).to_le_bytes());
            table[a + 2..a + 4].copy_from_slice(&place(kids[i].1).to_le_bytes());
            table[a + 4..a + 8].copy_from_slice(&sector.to_le_bytes());
            table[a + 8..a + 12].copy_from_slice(&size.to_le_bytes());
            table[a + 12] = *attributes;
            table[a + 13] = name.len() as u8;
            table[a + 14..a + 14 + name.len()].copy_from_slice(name.as_bytes());
            // (an entry's padding to 4 bytes: 0xFF, as the discs have it)
        }
        let size = if pad { end.div_ceil(SECTOR as usize) * SECTOR as usize } else { end };
        table.resize(size, 0xFF);
        let sector = put(img, &table, 0xFF);
        (sector, size as u32)
    }

    /// An image `base` bytes into a reader that serves zeros before it (a full disc image's video
    /// partition, without the 400 MB of it): `Read` and `Seek` over `base + data.len()` bytes.
    pub struct Behind {
        pub base: u64,
        pub data: Vec<u8>,
        pub pos: u64,
    }

    impl Read for Behind {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            let end = self.base + self.data.len() as u64;
            if self.pos >= end {
                return Ok(0);
            }
            let n = buf.len().min((end - self.pos) as usize);
            for (i, b) in buf[..n].iter_mut().enumerate() {
                let p = self.pos + i as u64;
                *b = if p < self.base { 0 } else { self.data[(p - self.base) as usize] };
            }
            self.pos += n as u64;
            Ok(n)
        }
    }

    impl Seek for Behind {
        fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
            let end = self.base + self.data.len() as u64;
            self.pos = match to {
                SeekFrom::Start(p) => p,
                SeekFrom::End(d) => end.checked_add_signed(d).ok_or(io::ErrorKind::InvalidInput)?,
                SeekFrom::Current(d) => self.pos.checked_add_signed(d).ok_or(io::ErrorKind::InvalidInput)?,
            };
            Ok(self.pos)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::made::{image, Behind, Item};
    use super::*;
    use std::io::Cursor;

    /// A file item of `n` bytes, each its place's low byte plus `seed`.
    fn bytes(n: usize, seed: u8) -> Item {
        Item::File((0..n).map(|i| (i as u8).wrapping_add(seed)).collect())
    }

    /// A small Brute Force-like tree: the root's three entries (the middle one the tree's root, one
    /// left and one right of it), `data` with seven files (subtrees two deep on both sides), its
    /// `sounds`, an empty `movies` (size 0) and an empty padded one (a sector of 0xFF), and a
    /// directory of 120 long names whose table runs over three sectors (an entry never crosses one:
    /// the rest of a sector is 0xFF).
    fn tree() -> Vec<(String, Item)> {
        let data = vec![
            ("common.tgz".to_string(), bytes(5000, 1)),
            ("e34.tgz".to_string(), bytes(3000, 2)),
            ("mp1.tgz".to_string(), bytes(10, 3)),
            ("sdm_e34.tgz".to_string(), bytes(4097, 4)),
            ("tutorial.tgz".to_string(), bytes(0, 5)),
            ("Zed.tgz".to_string(), bytes(2048, 6)),
            ("alpha.tgz".to_string(), bytes(1, 7)),
            ("sounds".to_string(), Item::Dir(vec![("sdm_e34.xwb".to_string(), bytes(76, 8))])),
            ("movies".to_string(), Item::Dir(vec![])),
            ("movies-pal".to_string(), Item::PaddedEmpty),
        ];
        let many = (0..120).map(|i| (format!("a_long_name_for_the_table_to_fill_sectors_{i:03}.bin"), bytes(3, i as u8))).collect();
        vec![
            ("default.xbe".to_string(), bytes(700, 9)),
            ("data".to_string(), Item::Dir(data)),
            ("Mech".to_string(), Item::Dir(many)),
        ]
    }

    /// Every path the tree has, in any order.
    fn paths(entries: &[Entry]) -> Vec<String> {
        let mut p: Vec<String> = entries.iter().map(|e| e.path.clone()).collect();
        p.sort();
        p
    }

    /// Reads the volume and checks it against `tree`: every entry there, the right ones directories,
    /// the bytes of a few files, a path in other capitals.
    fn check<R: Read + Seek>(v: &mut Volume<R>) {
        let entries = v.entries().unwrap();
        assert_eq!(entries.len(), 3 + 10 + 1 + 120, "{:?}", paths(&entries));
        for want in ["default.xbe", "data", "data/common.tgz", "data/Zed.tgz", "data/alpha.tgz", "data/sounds/sdm_e34.xwb", "data/movies", "data/movies-pal",
                     "Mech/a_long_name_for_the_table_to_fill_sectors_119.bin"] {
            assert!(entries.iter().any(|e| e.path == want), "{want} in {:?}", paths(&entries));
        }
        assert!(find(&entries, "DATA\\Sounds\\SDM_E34.XWB").is_some_and(|e| !e.dir && e.size == 76));
        assert!(find(&entries, "data/movies").is_some_and(|e| e.dir && e.size == 0));
        assert!(find(&entries, "data/movies-pal").is_some_and(|e| e.dir && e.size == 2048));
        assert!(find(&entries, "data/nothing.tgz").is_none());
        // (the tree's order in a table: by name in capitals, `alpha` before `common` before `Zed`)
        let data: Vec<&str> = entries.iter().filter(|e| e.path.starts_with("data/") && !e.path[5..].contains('/')).map(|e| &e.path[5..]).collect();
        assert_eq!(data, ["alpha.tgz", "common.tgz", "e34.tgz", "movies", "movies-pal", "mp1.tgz", "sdm_e34.tgz", "sounds", "tutorial.tgz", "Zed.tgz"]);
        for (path, n, seed) in [("data/common.tgz", 5000, 1u8), ("data/sdm_e34.tgz", 4097, 4), ("data/Zed.tgz", 2048, 6), ("default.xbe", 700, 9), ("data/tutorial.tgz", 0, 5)] {
            let e = find(&entries, path).unwrap().clone();
            assert!(v.holds(&e));
            let want: Vec<u8> = (0..n).map(|i| (i as u8).wrapping_add(seed)).collect();
            assert_eq!(v.read(&e).unwrap(), want, "{path}");
            let mut streamed = Vec::new();
            v.file(&e).unwrap().read_to_end(&mut streamed).unwrap();
            assert_eq!(streamed, want, "{path} streamed");
        }
    }

    /// The same volume read as an xiso (the partition at byte 0) and behind 0x18300000 bytes of zeros
    /// (a full disc image's layout), its tables unpadded (the PAL image's way) and padded to sectors
    /// (the Japan/Asia image's).
    #[test]
    fn both_layouts() {
        for pad in [false, true] {
            let img = image(&tree(), pad);
            let len = img.len() as u64;
            let mut xiso = Volume::open(Cursor::new(img.clone())).unwrap().expect("an xiso");
            assert_eq!(xiso.layout, Layout::Xiso);
            assert_eq!(date(xiso.filetime), "2003-07-10");
            check(&mut xiso);
            let behind = Behind { base: Layout::Redump.offset(), data: img, pos: 0 };
            let mut full = Volume::open(behind).unwrap().expect("a full image");
            assert_eq!(full.layout, Layout::Redump);
            assert_eq!(full.len, 0x1830_0000 + len);
            check(&mut full);
        }
    }

    /// The table of 120 long names runs over sectors: the entries after the first sector are reached
    /// through the tree, and the 0xFF at each sector's end is no entry.
    #[test]
    fn padding_between_sectors() {
        let img = image(&tree(), false);
        let mut v = Volume::open(Cursor::new(img)).unwrap().unwrap();
        let entries = v.entries().unwrap();
        let mech = find(&entries, "Mech").unwrap();
        assert!(mech.size > 2 * SECTOR as u32, "the table runs over three sectors: {}", mech.size);
        assert_eq!(entries.iter().filter(|e| e.path.starts_with("Mech/")).count(), 120);
    }

    /// Not a volume: zeros, a descriptor with one magic only, too short an image.
    #[test]
    fn not_a_volume() {
        assert!(Volume::open(Cursor::new(vec![0u8; 40 * 2048])).unwrap().is_none());
        let mut one = vec![0u8; 40 * 2048];
        one[32 * 2048..32 * 2048 + 20].copy_from_slice(MAGIC);
        assert!(Volume::open(Cursor::new(one)).unwrap().is_none());
        assert!(Volume::open(Cursor::new(vec![0u8; 100])).unwrap().is_none());
    }

    /// A broken table: a child that points back at itself, one past the table's end, a name with a
    /// path in it. The walk ends, and the bad entries aren't there.
    #[test]
    fn broken_tables() {
        let mut img = image(&[("a.bin".to_string(), bytes(4, 0)), ("b.bin".to_string(), bytes(4, 1)), ("c.bin".to_string(), bytes(4, 2))], false);
        let d = 32 * 2048;
        let root = u32_at(&img, d + 20) as usize * 2048;
        // (the table: b.bin the root at byte 0, a.bin its left child at byte 20 (word 5), c.bin its
        // right at 40; b.bin's right made a place past the table's end, a.bin's right a.bin itself)
        assert_eq!(u16_at(&img, root), 5);
        img[root + 2..root + 4].copy_from_slice(&0x7000u16.to_le_bytes());
        img[root + 20 + 2..root + 20 + 4].copy_from_slice(&5u16.to_le_bytes());
        let mut v = Volume::open(Cursor::new(img.clone())).unwrap().unwrap();
        let entries = v.entries().unwrap();
        assert_eq!(paths(&entries), ["a.bin", "b.bin"]);
        // (a name with a `\` in it, which would reach out of the import's folder: not an entry)
        img[root + 14] = b'\\';
        let mut v = Volume::open(Cursor::new(img)).unwrap().unwrap();
        assert!(v.entries().unwrap().is_empty());
    }

    /// The walk's bounds (#763's review): a tree 33 folders deep, and a path over 512 bytes (three
    /// names of 255), are errors, not walked; a name no folder may have isn't an entry; `read` won't
    /// allocate a size past the image's end or `MAX_READ`.
    #[test]
    fn bounded() {
        let mut deep = Item::Dir(vec![("x.bin".to_string(), bytes(4, 0))]);
        for _ in 0..MAX_DEPTH {
            deep = Item::Dir(vec![("d".to_string(), deep)]);
        }
        let mut v = Volume::open(Cursor::new(image(&[("top".to_string(), deep)], false))).unwrap().unwrap();
        assert_eq!(v.entries().unwrap_err().kind(), io::ErrorKind::InvalidData);
        let long = "n".repeat(255);
        let long_names = [(long.clone(), Item::Dir(vec![(long.clone(), Item::Dir(vec![(long.clone(), bytes(4, 0))]))]))];
        let mut v = Volume::open(Cursor::new(image(&long_names, false))).unwrap().unwrap();
        assert!(v.entries().unwrap_err().to_string().contains("past what a disc has"));
        let mut v = Volume::open(Cursor::new(image(&tree()[..1], false))).unwrap().unwrap();
        let e = v.entries().unwrap()[0].clone();
        assert_eq!(v.read(&Entry { size: MAX_READ + 1, ..e.clone() }).unwrap_err().kind(), io::ErrorKind::InvalidData);
        assert_eq!(v.read(&Entry { sector: (v.len / SECTOR) as u32, ..e }).unwrap_err().kind(), io::ErrorKind::UnexpectedEof);
        for bad in ["", ".", "..", ".. ", "a.", "a ", "a/b", "a\\b", "c:", "a*", "a?", "a\"b", "a<", "a>", "a|", "a\u{1}"] {
            assert!(!safe_name(bad), "{bad:?}");
        }
        for good in ["default.xbe", "common.tgz", "ml-sounds", "e34-en.tgz", "Lang", "a.b c"] {
            assert!(safe_name(good), "{good:?}");
        }
    }

    /// The days of FILETIMEs: the PAL image's volume time (2022-11-20 21:31:01) and the epochs.
    #[test]
    fn dates() {
        assert_eq!(date(0), "1601-01-01");
        assert_eq!(date(116_444_736_000_000_000), "1970-01-01");
        assert_eq!(date(133_134_534_610_000_000), "2022-11-20");
        assert_eq!(date(116_444_736_000_000_000 + 951_782_400 * 10_000_000), "2000-02-29");
    }
}
