//! The boot screen (#381, viewer/docs/menu.md "Starting up"): what default.xbe shows while its
//! engine init reads the data, before any data file is open. Its pictures are three 24-bit TGA
//! files compiled into the executable's `.data` (todo/drafts/done/boot-loading.md; the format tool
//! `tools/xbe_tga.py` writes them out): the squad emblem's top and bottom halves and the word
//! "Loading" in the console's language. FUN_00068290, the engine init's progress callback, steps a
//! frame counter 0 to 7 and has FUN_00068170 blit the three opaque into the back buffer at (48, 366),
//! (48, 398) and (48, 418) of the 640 x 480 screen, the emblem's channels shifted right by the frame.
//! The functions are in viewer/docs/code-map/front-end-movies-and-text.md, the addresses in
//! viewer/docs/code-map/constants.md.
//!
//! The XBE's sections are read by bf/xbe.rs (`sections`). The addresses below are the PAL disc's
//! build (Reloaded's tested disc, todo/44-release/leads.md §1.1); another build keeps the same
//! pictures elsewhere (the Japan/Asia disc's at 0x3f1dc0 ..., §1.2), so where they aren't at these
//! addresses they're found by their TGA headers, as `xbe_tga.py scan` finds them.

use crate::bf::xbe;

/// The emblem's top half: the TGA at this address of the PAL build's `.data` (FUN_00068290 points
/// EDI at it for its first blit, 0x682dc).
pub const TOP: u32 = 0x3F_7F30;
/// The emblem's bottom half: the TGA FUN_00068290's third blit draws (0x68318).
pub const BOTTOM: u32 = 0x3F_9760;
/// The word's table: ten pointers to the word's TGA by XGetLanguage, FUN_00068290's second blit
/// taking `[language x 4 + 0x3ffc18]` (0x682f1): 0x3faf90 "Loading" for 0 none, 1 English,
/// 2 Japanese, 7 Korean, 8 Chinese and 9 Portuguese, 0x3fcdf0 "Laden" (3 German), 0x3fec50
/// "Chargement" (4 French), 0x3fbec0 "Cargando" (5 Spanish), 0x3fdd20 "Caricamento" (6 Italian).
pub const WORDS: u32 = 0x3F_FC18;
/// How many languages the word's table has (XGetLanguage's 0 to 9).
pub const LANGUAGES: u32 = 10;
/// XGetLanguage's English: the word Reloaded draws until its language setting reaches the boot
/// screen (play_settings.rs `text_language`, #512).
pub const ENGLISH: u32 = 1;
/// Where the top, the word and the bottom are drawn, in pixels of the 640 x 480 screen:
/// FUN_00068290's arguments to FUN_00068170 (x 0x30; y 0x16e, 0x18e, 0x1a2).
pub const AT: [(u32, u32); 3] = [(48, 366), (48, 398), (48, 418)];
/// The emblem's halves' size (their TGA headers: 64 x 32 each).
pub const HALF: (u16, u16) = (64, 32);
/// The word's size (the five words' TGA headers: 64 x 20 each).
pub const WORD: (u16, u16) = (64, 20);
/// The whole block from `AT[0]`: the three stacked, 64 x 84 (366 + 32 = 398, 398 + 20 = 418).
pub const BLOCK: (u32, u32) = (HALF.0 as u32, 2 * HALF.1 as u32 + WORD.1 as u32);
/// The callback's frames: the counter goes `(frame + 1) mod 8` (0x682c5, `and 0x80000007`), and
/// the emblem's channels are shifted right by it: full, 1/2 ... 1/128.
pub const FRAMES: u32 = 8;
/// The callback steps once its calls add up to more than this many ms since the last step
/// (`cmp 0x96` at 0x682b0 and `jbe` at 0x682ba: strictly more than 150).
pub const STEP_MS: u32 = 150;
/// How often the loader calls back while it waits on a file read: FUN_001e4df0 runs the callback
/// and Sleep(50) in a loop, where the boot screen gets most of its calls. So a step lands every
/// 200 ms while the loader only waits (150 isn't more than 150; the next call, at 200, is): 1.6 s
/// a cycle.
pub const POLL_MS: u32 = 50;

/// The size of a TGA file's header (FUN_00068170 starts the pixels at the id's length + 0x12).
const TGA_HEADER: usize = 18;

/// A 24-bit TGA as FUN_00068170 reads it: its size and its pixels, top row first (a bottom-up file,
/// descriptor bit 0x20 clear, is read from its last row up, as the blitter does), 3 bytes each in
/// the file's order, blue, green, red.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Tga {
    /// pixels across
    pub width: u16,
    /// rows
    pub height: u16,
    /// width x height pixels, B G R each, top row first
    pub bgr: Vec<u8>,
}

/// The boot screen's three pictures (`pictures`).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Pictures {
    /// the emblem's top half (`TOP`), drawn at `AT[0]`
    pub top: Tga,
    /// the word in the language asked for (`WORDS`), drawn at `AT[1]`
    pub word: Tga,
    /// the emblem's bottom half (`BOTTOM`), drawn at `AT[2]`
    pub bottom: Tga,
}

/// The 24-bit TGA at the start of `bytes`, if it is a plain one of `size` (colour-map type 0, image
/// type 2: uncompressed true colour, 24 bits a pixel, origin 0) and all its pixels are there.
fn tga(bytes: &[u8], size: (u16, u16)) -> Option<Tga> {
    let h = bytes.get(..TGA_HEADER)?;
    let le = |at: usize| u16::from_le_bytes([h[at], h[at + 1]]);
    if h[1] != 0 || h[2] != 2 || h[3..8] != [0; 5] || le(8) != 0 || le(10) != 0 || (le(12), le(14)) != size || h[16] != 24 {
        return None;
    }
    let (w, rows) = (size.0 as usize, size.1 as usize);
    let start = TGA_HEADER + h[0] as usize;
    let px = bytes.get(start..start + w * rows * 3)?;
    let top_first = h[17] & 0x20 != 0;
    let mut bgr = Vec::with_capacity(px.len());
    for r in 0..rows {
        let row = if top_first { r } else { rows - 1 - r };
        bgr.extend_from_slice(&px[row * w * 3..(row + 1) * w * 3]);
    }
    Some(Tga { width: size.0, height: size.1, bgr })
}

/// The boot screen's pictures in default.xbe's bytes, the word in XGetLanguage's `language`
/// (`ENGLISH`; a language past the table's 0 to 9 is read as English): at the PAL build's addresses (`TOP`,
/// `BOTTOM`, the word's pointer in `WORDS`) if those hold them; else, another build, the first two
/// 64 x 32 TGAs in the file for the emblem's top and bottom and the first 64 x 20 for the word
/// (both discs keep them in that order, the first word "Loading": todo/44-release/leads.md §1.2).
/// None if the file isn't an XBE or has no such pictures.
pub fn pictures(file: &[u8], language: u32) -> Option<Pictures> {
    let sections = xbe::sections(file)?;
    let at = |va: u32, size: (u16, u16)| xbe::from_address(file, &sections, va).and_then(|b| tga(b, size));
    let language = if language < LANGUAGES { language } else { ENGLISH };
    let word = xbe::from_address(file, &sections, WORDS + 4 * language).and_then(|b| b.get(..4))
        .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]])).and_then(|va| at(va, WORD));
    if let (Some(top), Some(word), Some(bottom)) = (at(TOP, HALF), word, at(BOTTOM, HALF)) {
        return Some(Pictures { top, word, bottom });
    }
    // (another build: the first TGAs of those sizes in the file, which keeps its sections in their
    // addresses' order; the file's bytes looked through once, whatever its section table says)
    let (mut halves, mut words) = (Vec::new(), Vec::new());
    for o in 0..file.len().saturating_sub(TGA_HEADER) {
        // (a cheap look first: colour-map type 0, image type 2, 24 bits)
        if file[o + 1] != 0 || file[o + 2] != 2 || file[o + 16] != 24 {
            continue;
        }
        if halves.len() < 2 {
            if let Some(t) = tga(&file[o..], HALF) {
                halves.push(t);
                continue;
            }
        }
        if words.is_empty() {
            if let Some(t) = tga(&file[o..], WORD) {
                words.push(t);
            }
        }
        if halves.len() == 2 && !words.is_empty() {
            break;
        }
    }
    let word = words.pop()?;
    let bottom = halves.pop()?;
    let top = halves.pop()?;
    Some(Pictures { top, word, bottom })
}

/// The block FUN_00068290 draws at `frame` (0 to 7): `BLOCK`'s 64 x 84 as R G B A, top row first,
/// the emblem's top half and bottom half with every channel shifted right by the frame and the word
/// as it is between them (its shift is 0 at every call), alpha 255 everywhere: FUN_00068170 writes
/// every pixel, black included (the colour key it is given is 0 at all three calls), with alpha 0xff.
pub fn block(p: &Pictures, frame: u32) -> Vec<u8> {
    let shift = frame % FRAMES;
    let mut out = Vec::with_capacity(BLOCK.0 as usize * BLOCK.1 as usize * 4);
    for (t, shift) in [(&p.top, shift), (&p.word, 0), (&p.bottom, shift)] {
        for px in t.bgr.chunks_exact(3) {
            out.extend_from_slice(&[px[2] >> shift, px[1] >> shift, px[0] >> shift, 0xFF]);
        }
    }
    out
}

/// FUN_00068290's counter: each call adds the ms since the last call ([0x4a5c2c]); once that is
/// more than `STEP_MS` the frame ([0x4a5c28]) steps, `(frame + 1) mod 8`, the three pictures are
/// drawn at the new frame and swapped to the screen, and the ms go back to 0. The frame starts at 0
/// and steps before it's drawn, so the first picture is frame 1 (half bright), and nothing is drawn
/// before the first step.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Pulse {
    /// the frame last drawn (0 to 7; 0 too before anything is drawn)
    pub frame: u32,
    /// the ms of calls since the last step
    pub since: u32,
    /// the last call's time in ms ([0x4a5c30]: the game's 0, GetTickCount's before any call, is "none")
    pub last: Option<u32>,
}

impl Pulse {
    /// One call at `now` (ms, a clock that only goes on): true if it steps, the screen then showing
    /// `block(.., self.frame)`.
    pub fn call(&mut self, now: u32) -> bool {
        let step = match self.last {
            Some(last) => {
                self.since = self.since.saturating_add(now.wrapping_sub(last));
                self.since > STEP_MS
            }
            None => false,
        };
        if step {
            self.frame = (self.frame + 1) % FRAMES;
            self.since = 0;
        }
        self.last = Some(now);
        step
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An XBE as small as `pictures` reads, for the tests: the header with the image base 0x10000 and
    /// one section, `size` bytes of the file from 0x1000 at the virtual address `va`, the rest zero.
    fn made_xbe(va: u32, size: usize) -> Vec<u8> {
        let mut x = vec![0u8; 0x1000 + size];
        x[..4].copy_from_slice(xbe::MAGIC);
        let mut put = |at: usize, v: u32| x[at..at + 4].copy_from_slice(&v.to_le_bytes());
        // (the image base at 0x104, one section, its header at 0x10200: the XBE format, bf/xbe.rs)
        put(0x104, 0x1_0000);
        put(0x11C, 1);
        put(0x120, 0x1_0200);
        // (the one header at file offset 0x200: flags, its address, its size, its file offset and size)
        put(0x200 + 4, va);
        put(0x200 + 8, size as u32);
        put(0x200 + 12, 0x1000);
        put(0x200 + 16, size as u32);
        x
    }

    /// A bottom-up 24-bit TGA of `size` whose pixel (x, y from the top) is `colour(x, y)` as R G B.
    fn made_tga(size: (u16, u16), colour: impl Fn(usize, usize) -> [u8; 3]) -> Vec<u8> {
        let mut t = vec![0u8; TGA_HEADER];
        t[2] = 2;
        t[12..14].copy_from_slice(&size.0.to_le_bytes());
        t[14..16].copy_from_slice(&size.1.to_le_bytes());
        t[16] = 24;
        for y in (0..size.1 as usize).rev() {
            for x in 0..size.0 as usize {
                let [r, g, b] = colour(x, y);
                t.extend_from_slice(&[b, g, r]);
            }
        }
        t
    }

    /// The section the made XBEs have: from 0x3f7000, far enough for the PAL addresses' table.
    const VA: u32 = 0x3F_7000;

    /// Puts `bytes` at the virtual address `va` of a `made_xbe(VA, ..)`.
    fn put(x: &mut [u8], va: u32, bytes: &[u8]) {
        let at = 0x1000 + (va - VA) as usize;
        x[at..at + bytes.len()].copy_from_slice(bytes);
    }

    /// The made pictures: the emblem's halves told apart by their red (10 the top, 20 the bottom),
    /// a word by its green (the language's id), each pixel's blue its row, so the rows' order shows.
    fn half(red: u8) -> Vec<u8> {
        made_tga(HALF, |x, y| [red, x as u8, 200 + y as u8])
    }
    fn word(id: u8) -> Vec<u8> {
        made_tga(WORD, |_, y| [255, id, y as u8])
    }

    /// The PAL layout: the pictures at `TOP` and `BOTTOM`, the five words where the table points,
    /// read top row first, B G R; the word by the language, one past the table English's.
    #[test]
    fn reads_the_pal_addresses() {
        let mut x = made_xbe(VA, 0x9000);
        put(&mut x, TOP, &half(10));
        put(&mut x, BOTTOM, &half(20));
        let words = [(0x3F_AF90, 1u8), (0x3F_CDF0, 3), (0x3F_EC50, 4), (0x3F_BEC0, 5), (0x3F_DD20, 6)];
        for (va, id) in words {
            put(&mut x, va, &word(id));
        }
        let table = [0x3F_AF90u32, 0x3F_AF90, 0x3F_AF90, 0x3F_CDF0, 0x3F_EC50, 0x3F_BEC0, 0x3F_DD20, 0x3F_AF90, 0x3F_AF90, 0x3F_AF90];
        let bytes: Vec<u8> = table.iter().flat_map(|v| v.to_le_bytes()).collect();
        put(&mut x, WORDS, &bytes);
        let p = pictures(&x, ENGLISH).expect("the pictures");
        assert_eq!((p.top.width, p.top.height, p.word.width, p.word.height), (64, 32, 64, 20));
        // (the top row first: its pixel (5, 0) is blue 200, green 5, red 10; the last row's blue 231)
        assert_eq!(&p.top.bgr[5 * 3..6 * 3], &[200, 5, 10]);
        assert_eq!(p.top.bgr[(31 * 64) * 3], 231);
        assert_eq!(p.bottom.bgr[2], 20);
        assert_eq!(p.word.bgr[1], 1);
        assert_eq!(pictures(&x, 3).unwrap().word.bgr[1], 3, "German's Laden");
        assert_eq!(pictures(&x, 6).unwrap().word.bgr[1], 6, "Italian's Caricamento");
        assert_eq!(pictures(&x, 99).unwrap().word.bgr[1], 1, "past the table: English");
    }

    /// Another build's: the pictures elsewhere, found by their headers in address order (the two
    /// halves and the first word); none at all, or not an XBE, or one cut short: None.
    #[test]
    fn finds_another_builds() {
        let mut x = made_xbe(VA, 0x9000);
        put(&mut x, 0x3F_7100, &half(10));
        put(&mut x, 0x3F_9000, &half(20));
        put(&mut x, 0x3F_B000, &word(1));
        put(&mut x, 0x3F_C000, &word(3));
        let p = pictures(&x, ENGLISH).expect("found by the scan");
        assert_eq!((p.top.bgr[2], p.bottom.bgr[2], p.word.bgr[1]), (10, 20, 1));
        assert_eq!(pictures(&made_xbe(VA, 0x9000), ENGLISH), None, "no pictures");
        assert_eq!(pictures(b"MZ\x90\x00", ENGLISH), None, "not an XBE");
        assert_eq!(pictures(&x[..0x110], ENGLISH), None, "cut short");
        // (a header whose pixels run past the section's end isn't one)
        let mut short = made_xbe(VA, 0x200);
        put(&mut short, VA, &half(10)[..0x100]);
        assert_eq!(pictures(&short, ENGLISH), None);
    }

    /// The block: R G B A, the halves' channels shifted by the frame (255, 127 ... 1 at 0 to 7),
    /// the word never, every alpha 255; 64 x 84 in all.
    #[test]
    fn the_block_at_each_frame() {
        let full = |_: usize, _: usize| [234, 252, 255];
        let p = Pictures { top: tga(&made_tga(HALF, full), HALF).unwrap(), word: tga(&made_tga(WORD, |_, _| [255; 3]), WORD).unwrap(),
                           bottom: tga(&made_tga(HALF, full), HALF).unwrap() };
        for frame in 0..FRAMES {
            let b = block(&p, frame);
            assert_eq!(b.len(), 64 * 84 * 4);
            assert_eq!(&b[..4], &[234 >> frame, 252 >> frame, 255 >> frame, 255], "the top at {frame}");
            assert_eq!(&b[32 * 64 * 4..32 * 64 * 4 + 4], &[255, 255, 255, 255], "the word at {frame}");
            assert_eq!(&b[52 * 64 * 4..52 * 64 * 4 + 4], &[234 >> frame, 252 >> frame, 255 >> frame, 255], "the bottom at {frame}");
            assert!(b.chunks_exact(4).all(|px| px[3] == 255));
        }
        assert_eq!(block(&p, 1)[2], 127);
        assert_eq!(block(&p, 7)[2], 1);
    }

    /// Called every 50 ms from 0 (the loader's read wait): nothing for 200 ms, then frame 1 and a step
    /// each 200 ms, 1/2 ... 1/128, full, 1/2 again; called every 10 ms, a step at 160 (more than 150).
    #[test]
    fn the_pulse() {
        let mut p = Pulse::default();
        let steps: Vec<(u32, u32)> = (0..=36).map(|k| k * POLL_MS).filter_map(|t| p.call(t).then_some((t, p.frame))).collect();
        assert_eq!(steps, [(200, 1), (400, 2), (600, 3), (800, 4), (1000, 5), (1200, 6), (1400, 7), (1600, 0), (1800, 1)]);
        let mut p = Pulse::default();
        assert_eq!((0..=20).map(|k| k * 10).find(|&t| p.call(t)), Some(160));
        // (a stall: one call after a long wait steps once, and the next 200 ms are counted afresh)
        let mut p = Pulse::default();
        p.call(0);
        assert!(p.call(900));
        assert_eq!(p.frame, 1);
        assert!(!p.call(1000));
    }
}

/// The boot screen read from the game's own default.xbe, beside the data folder (BF_DATA_DIR, else
/// ../Brute Force/data): the PAL build's addresses hold the pictures, the emblem's brightest
/// channels are blue 255, green 252, red 234 (the analyst's reading, todo/drafts/done/boot-loading.md),
/// the English word is white on black, and default.xbe_orig (the PAL disc's own, unpatched) gives
/// the same. Skipped without the file.
#[cfg(test)]
mod game_tests {
    use super::*;

    /// The PAL build's pictures as the module's notes above say.
    #[test]
    fn the_pal_build() {
        let dir = std::env::var_os("BF_DATA_DIR").map(std::path::PathBuf::from).unwrap_or_else(|| "../Brute Force/data".into());
        let Ok(file) = std::fs::read(dir.join("../default.xbe")) else { return };
        let p = pictures(&file, ENGLISH).expect("the boot screen's pictures");
        let sections = xbe::sections(&file).unwrap();
        assert!(xbe::from_address(&file, &sections, TOP).and_then(|b| tga(b, HALF)).is_some(), "at the PAL address");
        let most = |t: &Tga, c: usize| t.bgr.chunks_exact(3).map(|px| px[c]).max().unwrap();
        assert_eq!((most(&p.top, 0), most(&p.top, 1), most(&p.top, 2)), (255, 252, 234));
        assert_eq!((most(&p.word, 0), most(&p.word, 1), most(&p.word, 2)), (255, 255, 255));
        assert!(p.word.bgr.chunks_exact(3).any(|px| px == [0, 0, 0]), "the word's black ground");
        if let Ok(orig) = std::fs::read(dir.join("../default.xbe_orig")) {
            assert_eq!(pictures(&orig, ENGLISH), Some(p), "the region-free copy's .data is the disc's");
        }
    }
}
