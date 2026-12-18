//! The Game Demos launcher's config, `cdxmedia\cdx.inx` (#790): the definition file of Microsoft's CDX
//! disc launcher (`demos.xbe`), which the title's DEMOS runs. UTF-16 LE with a byte-order mark;
//! `[Section]` lines, then `Key="Value"` or a bare word a line; a `#` outside double quotes starts a
//! comment (the file's own header says so). Read here as the front end (play_demos.rs, which builds its
//! menus and layout from the sections) and the import's conversion (bf_viewer::demos, which takes the
//! pictures and videos the sections name) both need it, and as tools/convert_demos.py reads it.

use std::collections::BTreeMap;

/// A section's lines, in the file's order: a `Key="Value"` line as (Some(key), value), a bare word as
/// (None, word); the value without its comment and its surrounding quotes.
pub type Pairs = Vec<(Option<String>, String)>;

/// The file's sections, in the order they first appear (a name given twice adds to the first's
/// lines, as convert_demos.py's `sections.setdefault` does).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Inx {
    /// each section's name and its lines
    pub sections: Vec<(String, Pairs)>,
}

impl Inx {
    /// The lines of the section `name` (the name as written), if the file has it.
    pub fn get(&self, name: &str) -> Option<&Pairs> {
        self.sections.iter().find(|(n, _)| n == name).map(|(_, p)| p)
    }

    /// Whether the file has the section `name`.
    pub fn has(&self, name: &str) -> bool {
        self.get(name).is_some()
    }
}

/// A line cut at its first `#` outside double quotes (the comment).
pub fn strip_comment(line: &str) -> &str {
    let mut quoted = false;
    for (i, c) in line.char_indices() {
        if c == '"' {
            quoted = !quoted;
        } else if c == '#' && !quoted {
            return &line[..i];
        }
    }
    line
}

/// Parses cdx.inx's bytes (UTF-16 LE, its byte-order mark skipped). A line is cut at its comment and
/// trimmed; `[Name]` starts a section; any other line before the first section is skipped; a line is
/// cut at its first `=` outside quotes into the key and the value, a line without one being a bare
/// word; the value is trimmed and its surrounding quotes taken off.
pub fn parse(bytes: &[u8]) -> Inx {
    let mut units: Vec<u16> = bytes.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
    if units.first() == Some(&0xFEFF) {
        units.remove(0);
    }
    let text = String::from_utf16_lossy(&units);
    let mut inx = Inx::default();
    let mut current: Option<usize> = None;
    for raw in text.lines() {
        let line = strip_comment(raw).trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            let name = line[1..line.len() - 1].trim().to_string();
            current = Some(match inx.sections.iter().position(|(n, _)| *n == name) {
                Some(i) => i,
                None => {
                    inx.sections.push((name, Vec::new()));
                    inx.sections.len() - 1
                }
            });
            continue;
        }
        let Some(section) = current else { continue };
        let mut quoted = false;
        let mut eq = None;
        for (i, c) in line.char_indices() {
            if c == '"' {
                quoted = !quoted;
            } else if c == '=' && !quoted {
                eq = Some(i);
                break;
            }
        }
        let (key, value) = match eq {
            Some(i) => (Some(line[..i].trim().to_string()), line[i + 1..].trim()),
            None => (None, line),
        };
        let value = value.trim().trim_matches('"').trim().to_string();
        inx.sections[section].1.push((key, value));
    }
    inx
}

/// A preview's or a video's path as a key: lower case, `/` between names (`Videos\Amped2.xmv` ->
/// `videos/amped2.xmv`). The converted previews are kept under it (`media/<key>`).
pub fn key_of(path: &str) -> String {
    path.replace('\\', "/").to_lowercase()
}

/// A video's file name without its extension, in lower case (`Videos\halo2.bik` -> `halo2`), if the
/// path is a video's (`.bik` or `.xmv`): the name of its converted folder (`videos/<stem>`).
pub fn video_stem(path: &str) -> Option<String> {
    let low = key_of(path);
    if !(low.ends_with(".bik") || low.ends_with(".xmv")) {
        return None;
    }
    std::path::Path::new(&low).file_stem().and_then(|s| s.to_str()).map(str::to_string)
}

/// What the config shows from the disc, as convert_demos.py gathers it: the PNG pictures its
/// `Preview` and `DefaultPreviewImage` values name (the Demos items' `FX\FX.png`,
/// `Mech\mechassault.png`), and the videos its `Preview`, `DefaultPreviewImage` and `FileName` values
/// name, by their stem (`video_stem`), each with the path the first line naming that stem gives (the
/// paths as written, from the disc's root). In any case, in name order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Media {
    /// the PNG previews' paths, as written
    pub pictures: Vec<String>,
    /// the videos: their stem and path, as written
    pub videos: BTreeMap<String, String>,
}

/// The config's pictures and videos (`Media`).
pub fn media(inx: &Inx) -> Media {
    let mut pictures: Vec<String> = Vec::new();
    let mut videos: BTreeMap<String, String> = BTreeMap::new();
    for (_, pairs) in &inx.sections {
        for (key, value) in pairs {
            let Some(key) = key.as_deref() else { continue };
            let preview = key.eq_ignore_ascii_case("Preview") || key.eq_ignore_ascii_case("DefaultPreviewImage");
            if preview && value.to_ascii_lowercase().ends_with(".png") {
                if !pictures.iter().any(|p| key_of(p) == key_of(value)) {
                    pictures.push(value.clone());
                }
            } else if preview || key.eq_ignore_ascii_case("FileName") {
                if let Some(stem) = video_stem(value) {
                    videos.entry(stem).or_insert_with(|| value.clone());
                }
            }
        }
    }
    pictures.sort_by_key(|p| key_of(p));
    Media { pictures, videos }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `text` as cdx.inx stores it: UTF-16 LE with a byte-order mark.
    fn utf16(text: &str) -> Vec<u8> {
        let mut bytes = vec![0xFF, 0xFE];
        for unit in text.encode_utf16() {
            bytes.extend_from_slice(&unit.to_le_bytes());
        }
        bytes
    }

    /// The sections in order, their keys and bare words, comments cut outside quotes only, quotes
    /// taken off; a line before the first section skipped; a section given twice adds to the first.
    #[test]
    fn sections_keys_and_words() {
        let inx = parse(&utf16("# header\nStray=\"x\"\n[Layout]\nMainTextColor=\"0xFFE1E1E1\" # a comment\nUpArrowX=\"266\" #Exhibition=280\n\
                                [MainMenu]\nDemosMenu\nVideosMenu\n[Video1]\nDescription=\"Evil# or good\"\nDisplayName = \"Amped 2\"\n[Layout]\nPreviewX=\"367\"\n"));
        let names: Vec<&str> = inx.sections.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(names, ["Layout", "MainMenu", "Video1"]);
        assert_eq!(inx.get("Layout").unwrap(), &vec![(Some("MainTextColor".to_string()), "0xFFE1E1E1".to_string()),
                                                     (Some("UpArrowX".to_string()), "266".to_string()), (Some("PreviewX".to_string()), "367".to_string())]);
        assert_eq!(inx.get("MainMenu").unwrap(), &vec![(None, "DemosMenu".to_string()), (None, "VideosMenu".to_string())]);
        assert_eq!(inx.get("Video1").unwrap()[0].1, "Evil# or good");
        assert_eq!(inx.get("Video1").unwrap()[1], (Some("DisplayName".to_string()), "Amped 2".to_string()));
        assert!(!inx.has("Stray") && inx.has("Layout"));
    }

    /// The pictures and videos a config names: the PNG previews once each (in any case), the videos by
    /// stem from Preview, DefaultPreviewImage and FileName, the first path kept.
    #[test]
    fn what_it_shows() {
        let inx = parse(&utf16("[DemosMenu]\nPreview=\"Mech\\mechassault.png\"\nDemo1\n[VideosMenu]\nPreview=\"Videos\\halo2.bik\"\n\
                                [Video1]\nPreview=\"Videos\\Amped2.xmv\"\nFileName=\"Videos\\Amped2.xmv\"\n[Demo1]\nPreview=\"FX\\FX.png\"\nFileName=\"FX\\FX.xbe\"\n\
                                [Demo2]\nPreview=\"MECH\\MechAssault.PNG\"\n[Video5]\nFileName=\"Videos\\HALO2.BIK\"\n"));
        let m = media(&inx);
        assert_eq!(m.pictures, ["FX\\FX.png", "Mech\\mechassault.png"]);
        assert_eq!(m.videos.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect::<Vec<_>>(), [("amped2", "Videos\\Amped2.xmv"), ("halo2", "Videos\\halo2.bik")]);
        assert_eq!(key_of("Videos\\Amped2.xmv"), "videos/amped2.xmv");
        assert_eq!(video_stem("Videos\\halo2.BIK").as_deref(), Some("halo2"));
        assert_eq!(video_stem("FX\\FX.png"), None);
    }
}
