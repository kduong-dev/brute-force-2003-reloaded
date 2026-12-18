//! Build script: puts the game's splash_screen picture (h_10198036, the cut splash screen's
//! 128 x 128 logo) in `bf_play.exe` as its Windows icon resource, so Explorer, the taskbar and
//! Task Manager show it; play_icon.rs gives the game's window the same icon from that resource.
//!
//! The picture is the game's, kept in the git-ignored `decompiled/` folder (CLAUDE.md: never
//! committed): `../decompiled/cut/splash_screen/h_10198036.png` from the crate, or
//! `../../decompiled/...` from `BF_DATA_DIR` (a worktree's, which points into the main
//! checkout). Without it (a clone with no extracted data) the build goes on and bf_play has no
//! icon resource; the window keeps Windows' default icon too (play_icon.rs).
//!
//! A release build (the `release` profile: the zip a player downloads, tools/package.ps1, #765)
//! gets no icon either, the picture there or not: it is the game's, and a release carries none of
//! the game's files (#765's rule), so a local package and a CI build on a machine without
//! `decompiled/` make the same exe.
//!
//! The script reads the PNG with the `png` crate (the decoder Bevy's image reader already uses),
//! turns it 180 degrees and then mirrors it left to right, which is the picture mirrored top to
//! bottom (the product owner's call of 2026-12-15), scales it down with a box filter to the icon
//! sizes, writes the entries as 32-bit DIBs and packs them in a COFF `.res` file (RT_ICON 1..N
//! and RT_GROUP_ICON 1, as windres writes them) in OUT_DIR. A GNU linker's ld doesn't read a
//! `.res`, so windres (the MinGW toolchain's) turns it into a COFF object; an MSVC link.exe
//! takes the `.res` itself. Either goes to the `bf_play` binary alone.

use std::fs::{self, File};
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The splash_screen picture under `decompiled/`: the cut splash screen's 128 x 128 RGBA
/// picture h_10198036 (opaque).
const PICTURE: &str = "cut/splash_screen/h_10198036.png";

/// The icon's sizes (pixels, square): Windows picks the nearest for the Explorer views, the
/// title bar's small icon (16), the taskbar and Alt-Tab (32 or 48) and the large ones (128).
const SIZES: [usize; 6] = [16, 24, 32, 48, 64, 128];

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    // (a release build ships none of the game's files, this picture included: #765. Said before
    // BF_DATA_DIR's line, so a release build doesn't depend on that variable either: a package made
    // with it set and one made without are one build)
    if std::env::var("PROFILE").as_deref() == Ok("release") {
        return;
    }
    println!("cargo::rerun-if-env-changed=BF_DATA_DIR");
    // Only Windows executables have icon resources; the viewers and other targets get none.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default());
    let Some(picture) = picture_path(&manifest) else { return };
    println!("cargo::rerun-if-changed={}", picture.display());
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap_or_default());
    match resource(&picture, &out) {
        Ok(arg) => println!("cargo::rustc-link-arg-bin=bf_play={arg}"),
        Err(e) => eprintln!("icon: {e}; bf_play gets no icon resource"),
    }
}

/// Where the splash_screen picture is: `../decompiled/cut/splash_screen/h_10198036.png` from
/// the crate (the checkout's `viewer/`), else `../../decompiled/...` from `BF_DATA_DIR`
/// (`Brute Force/data` in the main checkout, which a worktree sets: CLAUDE.md).
fn picture_path(manifest: &Path) -> Option<PathBuf> {
    let mut places = vec![manifest.join("../decompiled").join(PICTURE)];
    if let Some(data) = std::env::var_os("BF_DATA_DIR") {
        places.push(PathBuf::from(data).join("../../decompiled").join(PICTURE));
    }
    places.into_iter().find(|p| p.is_file())
}

/// Makes the icon's `.res` in `out` from the picture and returns the file to give bf_play's
/// link: a COFF object on a GNU target (`windres` converts the `.res`), else the `.res` itself
/// (MSVC's link.exe reads it).
fn resource(picture: &Path, out: &Path) -> Result<String, String> {
    let (sw, sh, rgba) = read_png(picture)?;
    let rgba = mirrored(&turned(&rgba, sw as usize, sh as usize), sw as usize, sh as usize);
    let sizes: Vec<usize> = SIZES.iter().copied().filter(|&s| s <= sw as usize && s <= sh as usize).collect();
    if sizes.is_empty() {
        return Err(format!("{}: the picture is too small for an icon", picture.display()));
    }
    let res_path = out.join("bf_play_icon.res");
    fs::write(&res_path, res(&rgba, sw as usize, sh as usize, &sizes))
        .map_err(|e| format!("{}: {e}", res_path.display()))?;
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("gnu") {
        return Ok(res_path.display().to_string());
    }
    let windres = ["x86_64-w64-mingw32-windres", "windres"].into_iter()
        .find(|tool| Command::new(tool).arg("--version").output().is_ok_and(|o| o.status.success()))
        .ok_or("no windres on PATH (the MinGW toolchain's) to make the icon's COFF object")?;
    let obj = out.join("bf_play_icon.o");
    let status = Command::new(windres).arg(&res_path).arg("-O").arg("coff").arg("-o").arg(&obj).status()
        .map_err(|e| format!("{windres}: {e}"))?;
    if !status.success() {
        return Err(format!("{windres} exited with {status}"));
    }
    Ok(obj.display().to_string())
}

/// The picture's RGBA8 pixels (width, height, row-major RGBA): 8 bits a channel after
/// `normalize_to_color8`; RGB, grayscale and gray+alpha are widened to RGBA (alpha 255).
fn read_png(path: &Path) -> Result<(u32, u32, Vec<u8>), String> {
    let file = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut decoder = png::Decoder::new(BufReader::new(file));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().map_err(|e| format!("{}: {e}", path.display()))?;
    let mut buf = vec![0; reader.output_buffer_size().ok_or("the picture is too large")?];
    let info = reader.next_frame(&mut buf).map_err(|e| format!("{}: {e}", path.display()))?;
    let px = &buf[..info.buffer_size()];
    let rgba: Vec<u8> = match info.color_type {
        png::ColorType::Rgba => px.to_vec(),
        png::ColorType::Rgb => px.chunks_exact(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect(),
        png::ColorType::Grayscale => px.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::GrayscaleAlpha => px.chunks_exact(2).flat_map(|p| [p[0], p[0], p[0], p[1]]).collect(),
        other => return Err(format!("{}: {other:?} picture", path.display())),
    };
    if rgba.len() != info.width as usize * info.height as usize * 4 {
        return Err(format!("{}: unexpected picture size", path.display()));
    }
    Ok((info.width, info.height, rgba))
}

/// `rgba` (`w` x `h`) turned 180 degrees: its pixels reversed in row-major order (the rows
/// bottom to top, each row right to left). The icon's first flip, the product owner's request
/// of 2026-12-15.
fn turned(rgba: &[u8], w: usize, h: usize) -> Vec<u8> {
    let n = w * h;
    let mut out = vec![0u8; rgba.len()];
    for i in 0..n {
        let src = (n - 1 - i) * 4;
        out[i * 4..i * 4 + 4].copy_from_slice(&rgba[src..src + 4]);
    }
    out
}

/// `rgba` (`w` x `h`) mirrored left to right: each row reversed, the rows in their order. The
/// icon's second flip, the product owner's request of 2026-12-15: after the 180-degree turn
/// the picture is mirrored top to bottom.
fn mirrored(rgba: &[u8], w: usize, h: usize) -> Vec<u8> {
    let mut out = vec![0u8; rgba.len()];
    for y in 0..h {
        for x in 0..w {
            let src = (y * w + x) * 4;
            let dst = (y * w + (w - 1 - x)) * 4;
            out[dst..dst + 4].copy_from_slice(&rgba[src..src + 4]);
        }
    }
    out
}

/// `rgba` (`sw` x `sh`) scaled to `dw` x `dh` by a box filter: each destination pixel is the
/// area-weighted mean of the source pixels its box covers (an exact mean for the halvings;
/// alpha averaged with the colour, the picture being opaque).
fn scaled(rgba: &[u8], sw: usize, sh: usize, dw: usize, dh: usize) -> Vec<u8> {
    let mut out = vec![0u8; dw * dh * 4];
    for dy in 0..dh {
        let y0 = dy as f64 * sh as f64 / dh as f64;
        let y1 = (dy + 1) as f64 * sh as f64 / dh as f64;
        for dx in 0..dw {
            let x0 = dx as f64 * sw as f64 / dw as f64;
            let x1 = (dx + 1) as f64 * sw as f64 / dw as f64;
            let mut sum = [0f64; 4];
            let mut area = 0f64;
            for sy in y0.floor() as usize..(y1.ceil() as usize).min(sh) {
                let wy = y1.min((sy + 1) as f64) - y0.max(sy as f64);
                if wy <= 0.0 {
                    continue;
                }
                for sx in x0.floor() as usize..(x1.ceil() as usize).min(sw) {
                    let wx = x1.min((sx + 1) as f64) - x0.max(sx as f64);
                    if wx <= 0.0 {
                        continue;
                    }
                    let w = wx * wy;
                    let p = (sy * sw + sx) * 4;
                    for c in 0..4 {
                        sum[c] += rgba[p + c] as f64 * w;
                    }
                    area += w;
                }
            }
            let o = (dy * dw + dx) * 4;
            for c in 0..4 {
                out[o + c] = (sum[c] / area.max(f64::EPSILON)).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    out
}

/// One icon image as its .ico entry's DIB: a BITMAPINFOHEADER (40 bytes), the XOR pixels
/// bottom-up as 32-bit BGRA, and the AND mask (1 bit a pixel, rows padded to 4 bytes,
/// bottom-up), 1 where a pixel is fully transparent (none in this picture).
fn dib(rgba: &[u8], w: usize, h: usize) -> Vec<u8> {
    let xor = w * h * 4;
    let mask_row = (w + 31) / 32 * 4;
    let mask = mask_row * h;
    let mut out = Vec::with_capacity(40 + xor + mask);
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(w as i32).to_le_bytes());
    out.extend_from_slice(&((2 * h) as i32).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&((xor + mask) as u32).to_le_bytes());
    out.extend_from_slice(&[0; 16]);
    for y in (0..h).rev() {
        for x in 0..w {
            let p = (y * w + x) * 4;
            out.extend_from_slice(&[rgba[p + 2], rgba[p + 1], rgba[p], rgba[p + 3]]);
        }
    }
    for y in (0..h).rev() {
        let mut row = vec![0u8; mask_row];
        for x in 0..w {
            if rgba[(y * w + x) * 4 + 3] == 0 {
                row[x / 8] |= 0x80 >> (x % 8);
            }
        }
        out.extend_from_slice(&row);
    }
    out
}

/// A `.res` resource header (32 bytes; no type or name strings, the ids are ordinals):
/// DataSize, HeaderSize, Type and Name (`0xFFFF` in the low word, the id high), DataVersion,
/// MemoryFlags (`0x1010`, windres's), LanguageId (0x0409, US English, windres's), Version,
/// Characteristics.
fn header(data: usize, ty: u32, name: u32) -> [u8; 32] {
    let mut h = [0u8; 32];
    h[0..4].copy_from_slice(&(data as u32).to_le_bytes());
    h[4..8].copy_from_slice(&32u32.to_le_bytes());
    h[8..12].copy_from_slice(&(0xFFFF | (ty << 16)).to_le_bytes());
    h[12..16].copy_from_slice(&(0xFFFF | (name << 16)).to_le_bytes());
    h[20..22].copy_from_slice(&0x1010u16.to_le_bytes());
    h[22..24].copy_from_slice(&0x0409u16.to_le_bytes());
    h
}

/// The icon resource file (COFF `.res`, the format windres writes): an empty header, then each
/// size as `RT_ICON` (type 3) with id 1..N, then `RT_GROUP_ICON` (type 14) id 1: a GRPICONDIR
/// (reserved 0, type 1, count) and its 14-byte entries naming each size and its `RT_ICON` id.
/// Each resource is its 32-byte header, its data, and padding to the next 4 bytes.
fn res(rgba: &[u8], sw: usize, sh: usize, sizes: &[usize]) -> Vec<u8> {
    let mut res = Vec::new();
    let mut empty = [0u8; 32];
    empty[4..8].copy_from_slice(&32u32.to_le_bytes());
    empty[8..12].copy_from_slice(&0xFFFFu32.to_le_bytes());
    empty[12..16].copy_from_slice(&0xFFFFu32.to_le_bytes());
    res.extend_from_slice(&empty);
    let mut group = Vec::new();
    group.extend_from_slice(&0u16.to_le_bytes());
    group.extend_from_slice(&1u16.to_le_bytes());
    group.extend_from_slice(&(sizes.len() as u16).to_le_bytes());
    for (k, &s) in sizes.iter().enumerate() {
        let id = (k + 1) as u16;
        let px = if s == sw && s == sh { rgba.to_vec() } else { scaled(rgba, sw, sh, s, s) };
        let d = dib(&px, s, s);
        res.extend_from_slice(&header(d.len(), 3, id as u32));
        res.extend_from_slice(&d);
        while res.len() % 4 != 0 {
            res.push(0);
        }
        // (sizes are under 256: one byte each)
        group.extend_from_slice(&[s as u8, s as u8, 0, 0]);
        group.extend_from_slice(&1u16.to_le_bytes());
        group.extend_from_slice(&32u16.to_le_bytes());
        group.extend_from_slice(&(d.len() as u32).to_le_bytes());
        group.extend_from_slice(&id.to_le_bytes());
    }
    res.extend_from_slice(&header(group.len(), 14, 1));
    res.extend_from_slice(&group);
    while res.len() % 4 != 0 {
        res.push(0);
    }
    res
}
