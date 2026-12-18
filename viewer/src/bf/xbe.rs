//! An Xbox executable's (XBE) certificate: the title it is, the regions and media it may run from,
//! and its version, for the import's check of a disc image (#763, viewer/docs/import.md). The
//! offsets are the XBE format's, as `tools/xbe_tool.py` (`parse_cert`, 304-314) and the analyst's
//! `todo/44-release/xdvdfs_ls.py` (`xbe_info`) read them: the image base at header+0x104, the
//! time it was built at +0x114, the certificate's address at +0x118 (its file offset is the address
//! less the base); in the
//! certificate the title id at +0x08, the title (40 UTF-16 letters) at +0x0C, the allowed media at
//! +0x9C, the regions at +0xA0, the disc number at +0xA8 and the version at +0xAC.
//!
//! And its sections (#381), to read the bytes at a virtual address, as `tools/xbe_tga.py` `Xbe` reads
//! them: the section count at header+0x11C, the section headers' address at +0x120, each header 0x38
//! bytes (flags, virtual address, virtual size, file offset, file size, name address ...). The boot
//! screen's pictures are read so from default.xbe's `.data` (bf/boot_screen.rs).

/// The header's magic, at byte 0.
pub const MAGIC: &[u8; 4] = b"XBEH";
/// Where the header holds the image's base address.
const BASE_AT: usize = 0x104;
/// Where the header holds the time the executable was built (seconds since 1970, UTC).
const BUILT_AT: usize = 0x114;
/// Where the header holds the certificate's address.
const CERT_AT: usize = 0x118;
/// Where the header holds the number of sections.
const SECTIONS_AT: usize = 0x11C;
/// Where the header holds the section headers' address.
const SECTION_HEADERS_AT: usize = 0x120;
/// The size of a section header, and where in it the virtual address (+4), the file offset (+12) and
/// the file size (+16) are.
const SECTION_HEADER: usize = 0x38;
/// The most sections `sections` reads: Brute Force's XBE has 30 (`.text`, the libraries', `.data`
/// ...); a table that claims more is taken for a broken one (Reloaded's own bound, #381's review).
const MOST_SECTIONS: usize = 256;
/// The certificate's region bit for North America (NTSC-U).
pub const REGION_NA: u32 = 0x1;
/// The certificate's region bit for Japan (and Asia: NTSC-J).
pub const REGION_JAPAN: u32 = 0x2;
/// The certificate's region bit for the rest of the world (Europe and Australia: PAL).
pub const REGION_REST_OF_WORLD: u32 = 0x4;
/// The three regions' bits (the manufacturing bit, 0x80000000, isn't a region a disc is sold in).
pub const REGIONS: u32 = REGION_NA | REGION_JAPAN | REGION_REST_OF_WORLD;

/// What an XBE's certificate says, and when its header says it was built.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Certificate {
    /// the title id (Brute Force's is 0x4D53001E, "MS-030")
    pub title_id: u32,
    /// the title's name, as the dashboard shows it
    pub title: String,
    /// the media it may be started from (bit 1 the DVD, 0x2; bit 0 the hard disk)
    pub media: u32,
    /// the regions it may run in (`REGION_*`)
    pub region: u32,
    /// the disc's number in a set
    pub disk: u32,
    /// the build's version (the PAL disc's is 7, the Japan/Asia disc's 3: todo/44-release/leads.md §1.1;
    /// each region's discs are counted on their own, so a later build can have a lower one)
    pub version: u32,
    /// when it was built, the header's time (seconds since 1970, UTC: the PAL disc's 2003-05-07, the
    /// Japan/Asia disc's 2003-07-09, leads.md §1.1)
    pub built: u32,
}

impl Certificate {
    /// The day it was built ("2003-05-07"), as the import's messages give it.
    pub fn built_on(&self) -> String {
        // (the seconds since 1970 as a FILETIME: 100 ns since 1601)
        crate::bf::xdvdfs::date((self.built as u64 + 11_644_473_600) * 10_000_000)
    }
}

/// A little-endian u32 at `at`, if `bytes` reaches that far.
fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    bytes.get(at..at.checked_add(4)?).map(|b| u32::from_le_bytes(b.try_into().expect("4 bytes")))
}

/// The certificate of the XBE in `xbe` (the whole file, or at least its headers), or why it isn't
/// one.
pub fn certificate(xbe: &[u8]) -> Result<Certificate, String> {
    if xbe.get(..4) != Some(MAGIC.as_slice()) {
        return Err("not an Xbox executable (no XBEH at its start)".into());
    }
    let short = || "an Xbox executable cut short (its certificate isn't in it)".to_string();
    let base = u32_at(xbe, BASE_AT).ok_or_else(short)?;
    let cert = u32_at(xbe, CERT_AT).ok_or_else(short)?;
    let at = cert.checked_sub(base).ok_or_else(|| "an Xbox executable whose certificate is before its start".to_string())? as usize;
    let word = |off: usize| u32_at(xbe, at + off).ok_or_else(short);
    let built = u32_at(xbe, BUILT_AT).ok_or_else(short)?;
    let title_id = word(0x08)?;
    let title: Vec<u16> = xbe.get(at + 0x0C..at + 0x0C + 80).ok_or_else(short)?
        .chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|&c| c != 0).collect();
    Ok(Certificate {
        title_id,
        title: String::from_utf16_lossy(&title),
        media: word(0x9C)?,
        region: word(0xA0)?,
        disk: word(0xA8)?,
        version: word(0xAC)?,
        built,
    })
}

/// How many of the three regions `region` allows (`REGIONS`): 1 for a disc's own XBE, 3 for a
/// region-free one (the PAL image here: todo/44-release/leads.md §1.1).
pub fn regions(region: u32) -> u32 {
    (region & REGIONS).count_ones()
}

/// A section's bytes in the file: where they go in memory and where they are in the file.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Section {
    /// its virtual address
    pub address: u32,
    /// where its bytes start in the file
    pub offset: usize,
    /// how many of its bytes the file holds (the rest of its virtual size is zero)
    pub size: usize,
}

/// The sections of the XBE in `xbe` (the whole file), in its table's order (their addresses rising);
/// None if it isn't an XBE or its table isn't in it.
pub fn sections(xbe: &[u8]) -> Option<Vec<Section>> {
    if xbe.get(..4) != Some(MAGIC.as_slice()) {
        return None;
    }
    let base = u32_at(xbe, BASE_AT)?;
    let count = u32_at(xbe, SECTIONS_AT)? as usize;
    let table = u32_at(xbe, SECTION_HEADERS_AT)?.checked_sub(base)? as usize;
    // (a real table has a few dozen: Brute Force's 30; more is a broken or made file)
    if count > MOST_SECTIONS {
        return None;
    }
    (0..count).map(|i| {
        let at = table + i * SECTION_HEADER;
        Some(Section { address: u32_at(xbe, at + 4)?, offset: u32_at(xbe, at + 12)? as usize, size: u32_at(xbe, at + 16)? as usize })
    }).collect()
}

/// A section's bytes in the file (as many as the file has of them).
pub fn bytes_of<'a>(xbe: &'a [u8], s: &Section) -> &'a [u8] {
    xbe.get(s.offset..s.offset.saturating_add(s.size).min(xbe.len())).unwrap_or(&[])
}

/// The file's bytes from the virtual address `va` to the end of its section's bytes in the file, if a
/// section has `va` in the file.
pub fn from_address<'a>(xbe: &'a [u8], sections: &[Section], va: u32) -> Option<&'a [u8]> {
    let s = sections.iter().find(|s| va >= s.address && ((va - s.address) as usize) < s.size)?;
    bytes_of(xbe, s).get((va - s.address) as usize..).filter(|b| !b.is_empty())
}

/// An XBE as small as `certificate` reads, for the tests here and the import's: the header with the
/// base 0x10000, built at 1,052,348,168 s (2003-05-07 22:56:08 UTC, the PAL disc's: leads.md §1.1), and
/// the certificate at 0x10180 (file offset 0x180, as on the disc).
#[cfg(test)]
pub(crate) fn made(title_id: u32, title: &str, region: u32, version: u32) -> Vec<u8> {
    let mut x = vec![0u8; 0x180 + 0x1D0];
    x[..4].copy_from_slice(MAGIC);
    x[BASE_AT..BASE_AT + 4].copy_from_slice(&0x1_0000u32.to_le_bytes());
    x[BUILT_AT..BUILT_AT + 4].copy_from_slice(&1_052_348_168u32.to_le_bytes());
    x[CERT_AT..CERT_AT + 4].copy_from_slice(&0x1_0180u32.to_le_bytes());
    let c = 0x180;
    x[c + 0x08..c + 0x0C].copy_from_slice(&title_id.to_le_bytes());
    for (i, u) in title.encode_utf16().take(40).enumerate() {
        x[c + 0x0C + 2 * i..c + 0x0E + 2 * i].copy_from_slice(&u.to_le_bytes());
    }
    x[c + 0x9C..c + 0xA0].copy_from_slice(&2u32.to_le_bytes());
    x[c + 0xA0..c + 0xA4].copy_from_slice(&region.to_le_bytes());
    x[c + 0xAC..c + 0xB0].copy_from_slice(&version.to_le_bytes());
    x
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The sections read back: an address's bytes from the section that has it, none past a
    /// section's bytes in the file, nor in a file cut short or one that isn't an XBE.
    #[test]
    fn reads_the_sections() {
        let mut x = vec![0u8; 0x1100];
        x[..4].copy_from_slice(MAGIC);
        let mut put = |at: usize, v: u32| x[at..at + 4].copy_from_slice(&v.to_le_bytes());
        put(BASE_AT, 0x1_0000);
        put(SECTIONS_AT, 2);
        put(SECTION_HEADERS_AT, 0x1_0200);
        // (two sections of 0x80 bytes: at 0x20000 from the file's 0x1000, at 0x30000 from its 0x1080)
        for (i, (va, raw, size)) in [(0x2_0000u32, 0x1000u32, 0x80u32), (0x3_0000, 0x1080, 0x80)].into_iter().enumerate() {
            put(0x200 + i * SECTION_HEADER + 4, va);
            put(0x200 + i * SECTION_HEADER + 12, raw);
            put(0x200 + i * SECTION_HEADER + 16, size);
        }
        x[0x1010] = 7;
        x[0x1090] = 9;
        let s = sections(&x).unwrap();
        assert_eq!(s[1], Section { address: 0x3_0000, offset: 0x1080, size: 0x80 });
        assert_eq!(from_address(&x, &s, 0x2_0010).map(|b| (b[0], b.len())), Some((7, 0x70)));
        assert_eq!(from_address(&x, &s, 0x3_0010).map(|b| (b[0], b.len())), Some((9, 0x70)));
        assert_eq!(from_address(&x, &s, 0x2_0080), None, "past the first's bytes");
        assert_eq!(from_address(&x[..0x1090], &s, 0x3_0010), None, "past the file's end");
        assert_eq!(bytes_of(&x[..0x10A0], &s[1]).len(), 0x20);
        assert_eq!(sections(&x[..0x110]), None);
        let mut many = x.clone();
        many[SECTIONS_AT..SECTIONS_AT + 4].copy_from_slice(&(MOST_SECTIONS as u32 + 1).to_le_bytes());
        assert_eq!(sections(&many), None, "more sections than any real table");
        assert_eq!(sections(b"MZ\x90\x00"), None);
    }

    /// A made certificate reads back; the regions are counted; a file that isn't an XBE, or is cut
    /// short, says so.
    #[test]
    fn reads_a_certificate() {
        let x = made(0x4D53_001E, "Brute Force", REGIONS, 7);
        let c = certificate(&x).unwrap();
        assert_eq!((c.title_id, c.title.as_str(), c.region, c.version, c.media), (0x4D53_001E, "Brute Force", 7, 7, 2));
        assert_eq!(regions(c.region), 3);
        assert_eq!(c.built_on(), "2003-05-07");
        assert_eq!(regions(REGION_REST_OF_WORLD | 0x8000_0000), 1, "the manufacturing bit isn't a region");
        assert!(certificate(b"MZ\x90\x00").unwrap_err().contains("not an Xbox executable"));
        assert!(certificate(&x[..0x200]).unwrap_err().contains("cut short"));
        let mut before = x.clone();
        before[CERT_AT..CERT_AT + 4].copy_from_slice(&0x100u32.to_le_bytes());
        assert!(certificate(&before).is_err());
    }
}
