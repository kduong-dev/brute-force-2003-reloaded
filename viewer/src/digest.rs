//! Digests of the world's state, to compare two runs without looking at pictures (#240).
//!
//! `BF_STATE_LOG=1` (bf_play, play_determinism.rs) prints a line of digests for every frame the
//! simulation advanced; two runs of the same build and hooks that are deterministic print the same
//! lines, and the first line that differs names what first differed. The helpers here make the
//! numbers: a 64-bit FNV-1a hash (`Fnv`), fed the bits of what is hashed, so a digest changes if a
//! float changes by one bit, and `enabled`, the hook's switch.

use std::sync::OnceLock;

/// The hook that turns the digests on (`BF_STATE_LOG`, read once).
pub const STATE_LOG: &str = "BF_STATE_LOG";

/// Whether `BF_STATE_LOG` is set (read once, so the systems that fill the digests can check it
/// every frame at no cost).
pub fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var(STATE_LOG).is_ok())
}

/// A 64-bit FNV-1a hash (offset basis 0xcbf29ce484222325, prime 0x100000001b3: the published
/// constants), fed 32-bit words. Digests of many things (every particle) are summed with
/// `wrapping_add` so the order the things come in doesn't matter; a digest of a sequence is
/// the hash fed the sequence in order, so a different order is a different digest.
#[derive(Clone, Copy, Debug)]
pub struct Fnv(pub u64);

impl Default for Fnv {
    fn default() -> Self {
        Fnv(0xcbf2_9ce4_8422_2325)
    }
}

impl Fnv {
    /// A fresh hash.
    pub fn new() -> Fnv {
        Fnv::default()
    }

    /// Feeds one byte.
    fn byte(&mut self, b: u8) {
        self.0 ^= b as u64;
        self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
    }

    /// Feeds a 32-bit word (little-endian bytes).
    pub fn u32(&mut self, v: u32) -> &mut Self {
        for b in v.to_le_bytes() {
            self.byte(b);
        }
        self
    }

    /// Feeds a 64-bit word.
    pub fn u64(&mut self, v: u64) -> &mut Self {
        self.u32(v as u32).u32((v >> 32) as u32)
    }

    /// Feeds a float's bits (so -0.0 and 0.0 differ, and a change in the last bit shows).
    pub fn f32(&mut self, v: f32) -> &mut Self {
        self.u32(v.to_bits())
    }

    /// Feeds a slice of floats.
    pub fn floats(&mut self, v: &[f32]) -> &mut Self {
        for &x in v {
            self.f32(x);
        }
        self
    }

    /// Feeds a string's bytes and its length.
    pub fn text(&mut self, s: &str) -> &mut Self {
        for b in s.bytes() {
            self.byte(b);
        }
        self.u32(s.len() as u32)
    }

    /// The hash.
    pub fn done(&self) -> u64 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The published FNV-1a 64-bit test vectors ("a" and "foobar", Landon Curt Noll's page).
    #[test]
    fn fnv_matches_the_published_vectors() {
        let mut f = Fnv::new();
        f.byte(b'a');
        assert_eq!(f.done(), 0xaf63_dc4c_8601_ec8c);
        let mut f = Fnv::new();
        for b in *b"foobar" {
            f.byte(b);
        }
        assert_eq!(f.done(), 0x8594_4171_f739_67e8);
    }

    /// A float's last bit changes the hash, and so does the order of what is fed.
    #[test]
    fn fnv_sees_one_bit_and_the_order() {
        let x = 1.0f32;
        let next = f32::from_bits(x.to_bits() + 1);
        assert_ne!(Fnv::new().f32(x).done(), Fnv::new().f32(next).done());
        assert_ne!(Fnv::new().u32(1).u32(2).done(), Fnv::new().u32(2).u32(1).done());
        assert_eq!(Fnv::new().floats(&[x, next]).done(), Fnv::new().f32(x).f32(next).done());
    }
}

