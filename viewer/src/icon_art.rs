//! The game's icon picture as pixels: the splash_screen logo `h_10198036` (the cut splash
//! screen's 128 x 128 picture) mirrored top to bottom (the product owner's call of 2026-12-15),
//! scaled by a box filter to the icon sizes, written as 32-bit DIBs, a Windows icon resource
//! (build.rs: the local builds' exe icon) and an `.ico` file (#849: the setup and the window's
//! icon from the player's own imported files).
//!
//! Compiled into `bf_viewer` (`bf_viewer::icon_art`; tests here) and into `build.rs`
//! (`#[path = "src/icon_art.rs"] mod icon_art;`, which reads the git-ignored
//! `decompiled/cut/splash_screen/h_10198036.png` when it is there): std alone, no dependencies.

/// The icon's sizes (pixels, square): Windows picks the nearest for the Explorer views, the
/// title bar's small icon (16), the taskbar and Alt-Tab (32 or 48) and the large ones (128).
pub const SIZES: [usize; 6] = [16, 24, 32, 48, 64, 128];

/// The sizes `SIZES` allows for a `sw` x `sh` picture: each that isn't larger than the picture in
/// either direction (a 128 x 128 picture gets all six).
pub fn sizes(sw: usize, sh: usize) -> Vec<usize> {
    SIZES.iter().copied().filter(|&s| s <= sw && s <= sh).collect()
}

/// `rgba` (`w` x `h`, row-major RGBA, top row first) turned 180 degrees: its pixels reversed in
/// row-major order (the rows bottom to top, each row right to left). The icon's first flip, the
/// product owner's request of 2026-12-15.
pub fn turned(rgba: &[u8], w: usize, h: usize) -> Vec<u8> {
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
pub fn mirrored(rgba: &[u8], w: usize, h: usize) -> Vec<u8> {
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

/// The game's icon as the exe and the window show it: `rgba` (`w` x `h`, top row first) turned
/// 180 degrees and then mirrored left to right (`turned`, `mirrored`), which is the picture
/// mirrored top to bottom, the product owner's call of 2026-12-15.
pub fn icon_pixels(rgba: &[u8], w: usize, h: usize) -> Vec<u8> {
    mirrored(&turned(rgba, w, h), w, h)
}

/// `rgba` (`sw` x `sh`) scaled to `dw` x `dh` by a box filter: each destination pixel is the
/// area-weighted mean of the source pixels its box covers (an exact mean for the halvings;
/// alpha averaged with the colour, the picture being opaque).
pub fn scaled(rgba: &[u8], sw: usize, sh: usize, dw: usize, dh: usize) -> Vec<u8> {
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

/// One icon image as its .ico entry's DIB (and the icon resource's RT_ICON data): a
/// BITMAPINFOHEADER (40 bytes), the XOR pixels bottom-up as 32-bit BGRA, and the AND mask (1 bit
/// a pixel, rows padded to 4 bytes, bottom-up), 1 where a pixel is fully transparent (none in
/// this picture).
pub fn dib(rgba: &[u8], w: usize, h: usize) -> Vec<u8> {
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

/// A Windows `.ico` file (ICONDIR + ICONDIRENTRY per size + the DIBs): `rgba` (`sw` x `sh`,
/// already the icon's pixels) at each of `sizes` (each no larger than the picture), 32-bit
/// DIBs. The file the setup writes into the game folder for the desktop shortcut (#849), the
/// same images the exe's icon resource holds. (`#[allow(dead_code)]`: compiled into build.rs
/// too, which makes the exe's icon resource and doesn't write an .ico file.)
#[allow(dead_code)]
pub fn ico(rgba: &[u8], sw: usize, sh: usize, sizes: &[usize]) -> Vec<u8> {
    let images: Vec<Vec<u8>> = sizes
        .iter()
        .map(|&s| {
            let px = if s == sw && s == sh { rgba.to_vec() } else { scaled(rgba, sw, sh, s, s) };
            dib(&px, s, s)
        })
        .collect();
    let mut out = Vec::new();
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&(sizes.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * sizes.len();
    for (&s, image) in sizes.iter().zip(&images) {
        // (sizes are under 256: one byte each; 0 would mean 256)
        out.extend_from_slice(&[s as u8, s as u8, 0, 0]);
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&32u16.to_le_bytes());
        out.extend_from_slice(&(image.len() as u32).to_le_bytes());
        out.extend_from_slice(&(offset as u32).to_le_bytes());
        offset += image.len();
    }
    for image in &images {
        out.extend_from_slice(image);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 2 x 2 picture with its four pixels told apart: TL red, TR green, BL blue, BR white.
    fn four() -> Vec<u8> {
        vec![255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 255]
    }

    /// `icon_pixels` mirrors top to bottom: the top row becomes the bottom, the left stays left
    /// (the 180-degree turn and the left-right mirror together, the product owner's flip).
    #[test]
    fn the_icon_is_the_picture_mirrored_top_to_bottom() {
        let px = icon_pixels(&four(), 2, 2);
        assert_eq!(&px[0..4], &[0, 0, 255, 255], "the top-left pixel is the bottom-left's colour (blue)");
        assert_eq!(&px[12..16], &[0, 255, 0, 255], "the bottom-right pixel is the top-right's colour (green)");
        let t = turned(&four(), 2, 2);
        assert_eq!(&t[0..4], &[255, 255, 255, 255], "the 180-degree turn puts the bottom-right pixel first");
        assert_eq!(px, mirrored(&t, 2, 2), "the turn then the left-right mirror");
    }

    /// The box filter averages the four pixels into one, each channel.
    #[test]
    fn scaled_averages_a_box() {
        let px = scaled(&four(), 2, 2, 1, 1);
        assert_eq!(px, vec![128, 128, 128, 255], "red, green, blue and white average to 127.5, rounded to 128, opaque");
    }

    /// The sizes a 128 x 128 picture has: all six, small to large; a smaller picture only those
    /// it can hold.
    #[test]
    fn the_sizes_are_the_ones_the_picture_holds() {
        assert_eq!(sizes(128, 128), vec![16, 24, 32, 48, 64, 128]);
        assert_eq!(sizes(32, 32), vec![16, 24, 32]);
        assert!(sizes(8, 8).is_empty());
    }

    /// The .ico file holds ICONDIR, one ICONDIRENTRY per size (32-bit DIBs, offsets in order) and
    /// a DIB per size whose header names the size (twice the height for the mask) and whose
    /// colour is the 32-bit BGRA of the scaled picture.
    #[test]
    fn the_ico_file_lists_its_images() {
        let px = icon_pixels(&four(), 2, 2);
        let file = ico(&px, 2, 2, &[2, 1]);
        assert_eq!(&file[0..6], &[0, 0, 1, 0, 2, 0], "reserved 0, type 1, two images");
        let entry = |i: usize| &file[6 + 16 * i..6 + 16 * (i + 1)];
        assert_eq!(entry(0)[0..4], [2, 2, 0, 0]);
        assert_eq!(entry(1)[0..4], [1, 1, 0, 0]);
        let size0 = u32::from_le_bytes(entry(0)[8..12].try_into().unwrap()) as usize;
        let off0 = u32::from_le_bytes(entry(0)[12..16].try_into().unwrap()) as usize;
        let off1 = u32::from_le_bytes(entry(1)[12..16].try_into().unwrap()) as usize;
        assert_eq!((off0, off1), (6 + 32, 6 + 32 + size0), "the images follow the entries, one after the other");
        assert_eq!(file.len(), off1 + 40 + 4 + 4, "the 1 x 1 image (header, one BGRA pixel, the 4-byte mask row) ends the file");
        // the 2 x 2 DIB: 40-byte header, biWidth 2, biHeight 4 (2 * height), 32 bits, 1 plane
        let d = &file[off0..];
        assert_eq!(i32::from_le_bytes(d[4..8].try_into().unwrap()), 2);
        assert_eq!(i32::from_le_bytes(d[8..12].try_into().unwrap()), 4);
        assert_eq!(u16::from_le_bytes(d[14..16].try_into().unwrap()), 32);
        // mirrored top to bottom, the top row is blue then white and the bottom row red then
        // green; the DIB is bottom-up BGRA, so the bottom row comes first
        assert_eq!(&d[40..44], &[0, 0, 255, 255], "bottom-left: red as BGRA");
        assert_eq!(&d[44..48], &[0, 255, 0, 255], "bottom-right: green");
        assert_eq!(&d[48..52], &[255, 0, 0, 255], "top-left: blue as BGRA");
    }
}
