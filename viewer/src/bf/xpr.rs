//! XPR0 packed resources (#790): the Xbox's resource file, here the Game Demos launcher's pictures,
//! `cdxmedia\cdx.xpr`. A 12-byte header (`XPR0`, the file's size, the header's size), then the
//! resources' D3D headers from byte 12, 20 bytes each for a texture (its `Common` word, its data's
//! offset from the header's end, its lock, its `Format` word, its `Size` word), until one whose
//! `Common` is 0xFFFFFFFF; the textures' texels follow the header. tools/convert_demos.py reads it
//! the same way (`extract_xpr`).
//!
//! cdx.xpr (1,710,080 bytes, a 2,048-byte header) has eight textures: the background and the Xbox
//! logo in DXT3 (1024 x 512), the two arrows (32 x 16), the select bar and the bar (256 x 64) and the
//! two LOADING cards (256 x 256) in swizzled A8R8G8B8; its end marker is at byte 172.

use super::texture::{self, Expand};

/// The file's signature.
const MAGIC: &[u8; 4] = b"XPR0";
/// Where the resources' headers start: after the signature, the file's size and the header's size.
const FIRST: usize = 12;
/// A texture's header: `Common`, `Data`, `Lock`, `Format`, `Size` (D3DTexture).
const ENTRY: usize = 20;
/// `Common`'s value that ends the list.
const END: u32 = 0xFFFF_FFFF;
/// A texture's type in `Common`'s bits 16-18 (D3DCOMMON_TYPE_TEXTURE, 0x00040000: cdx.xpr's are all
/// 0x00040001, a texture with one reference).
const TEXTURE: u32 = 4;

/// A texture of the file: its format, its size, where its texels are.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Texture {
    /// its D3DFORMAT (`Format`'s bits 8-15): 0x0E DXT3, 0x06 swizzled A8R8G8B8 in cdx.xpr
    pub fmt: u32,
    /// its width: 2 to the power of `Format`'s bits 20-23, or, when they are 0, `Size`'s bits 0-11
    /// plus 1 (a linear texture's)
    pub w: u32,
    /// its height: 2 to the power of `Format`'s bits 24-27, or `Size`'s bits 12-23 plus 1
    pub h: u32,
    /// where its top level's texels start in the file: the header's end plus `Data`
    pub at: usize,
}

/// The textures of an XPR0 file, in the file's order; or why it isn't one. The list ends at the end
/// marker, at the header's end, or at a resource that isn't a texture (the others' headers have other
/// sizes, and cdx.xpr has none).
pub fn textures(bytes: &[u8]) -> Result<Vec<Texture>, String> {
    let word = |o: usize| bytes.get(o..o + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    if bytes.get(..4) != Some(MAGIC.as_slice()) {
        return Err("it isn't an XPR0 file".into());
    }
    let header = word(8).ok_or("it is cut short")? as usize;
    let mut out = Vec::new();
    let mut at = FIRST;
    while at + ENTRY <= header {
        let (Some(common), Some(data), Some(format), Some(size)) = (word(at), word(at + 4), word(at + 12), word(at + 16)) else {
            return Err("it is cut short".into());
        };
        if common == END || (common >> 16) & 7 != TEXTURE {
            break;
        }
        let (wl, hl) = ((format >> 20) & 15, (format >> 24) & 15);
        let w = if wl > 0 { 1 << wl } else { (size & 0xFFF) + 1 };
        let h = if hl > 0 { 1 << hl } else { ((size >> 12) & 0xFFF) + 1 };
        out.push(Texture { fmt: (format >> 8) & 0xFF, w, h, at: header + data as usize });
        at += ENTRY;
    }
    Ok(out)
}

/// A texture's top level as RGBA8, rows top to bottom (bf/texture.rs `decode_level_with`), its DXT
/// colours widened as PIL widens them (`Expand::Replicated`: the pictures tools/convert_demos.py made,
/// pixel for pixel). None for a format not handled, or texels past the file's end.
pub fn decode(bytes: &[u8], t: &Texture) -> Option<Vec<u8>> {
    texture::decode_level_with(t.fmt, t.w, t.h, bytes.get(t.at..)?, Expand::Replicated)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A file of two textures made by hand (a 4 x 4 DXT3 and a 2 x 2 swizzled A8R8G8B8), its end marker
    /// after them: the list, their sizes and places, and their texels.
    #[test]
    fn two_textures() {
        let header = 64u32;
        let mut b = b"XPR0".to_vec();
        b.extend_from_slice(&0u32.to_le_bytes());
        b.extend_from_slice(&header.to_le_bytes());
        let format = |fmt: u32, wl: u32, hl: u32| 0x29 | (fmt << 8) | (1 << 16) | (wl << 20) | (hl << 24);
        for (data, fmt, wl, hl) in [(0u32, 0x0E, 2, 2), (16, 0x06, 1, 1)] {
            for v in [0x0004_0001, data, 0, format(fmt, wl, hl), 0] {
                b.extend_from_slice(&u32::to_le_bytes(v));
            }
        }
        b.extend_from_slice(&END.to_le_bytes());
        b.resize(header as usize, 0xAD);
        // (a DXT3 block: alpha 15 everywhere, both ends pure red 0xF800, every index 0)
        b.extend_from_slice(&[0xFF; 8]);
        b.extend_from_slice(&[0x00, 0xF8, 0x00, 0xF8, 0, 0, 0, 0]);
        // (2 x 2 texels B G R A, swizzled: for 2 x 2 the order is the rows')
        b.extend_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]);
        let t = textures(&b).unwrap();
        assert_eq!(t, [Texture { fmt: 0x0E, w: 4, h: 4, at: 64 }, Texture { fmt: 0x06, w: 2, h: 2, at: 80 }]);
        let red = decode(&b, &t[0]).unwrap();
        assert_eq!(&red[..4], &[255, 0, 0, 255], "31 widens to 255 either way");
        assert_eq!(decode(&b, &t[1]).unwrap(), [3, 2, 1, 4, 7, 6, 5, 8, 11, 10, 9, 12, 15, 14, 13, 16]);
        assert!(textures(b"XPR1").is_err());
    }

    /// PIL's widening, not the game textures' (`Expand`): 5-bit 16 is 132, not 131; 6-bit 33 is 134.
    #[test]
    fn widened_as_pil_widens() {
        let mut block = vec![0xFF; 8];
        // (c0 = c1 = r 16, g 33, b 1)
        let c = (16u16 << 11) | (33 << 5) | 1;
        block.extend_from_slice(&c.to_le_bytes());
        block.extend_from_slice(&c.to_le_bytes());
        block.extend_from_slice(&[0; 4]);
        let px = texture::decode_level_with(0x0E, 4, 4, &block, Expand::Replicated).unwrap();
        assert_eq!(&px[..4], &[132, 134, 8, 255]);
        let scaled = texture::decode_level_with(0x0E, 4, 4, &block, Expand::Scaled).unwrap();
        assert_eq!(&scaled[..4], &[131, 133, 8, 255]);
    }
}
