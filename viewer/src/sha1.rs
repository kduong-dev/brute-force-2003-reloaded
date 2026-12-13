//! SHA-1 (FIPS 180-4, section 6.1), for the import of the disc's files (#763,
//! viewer/docs/import.md): the fingerprint disc dumps are listed by, and the one the analyst took
//! of the PAL disc's files (todo/44-release/pal-iso-sha1.txt). The import tells a known disc by its
//! `data/common.tgz`'s, and writes each file's into its manifest (`game\import.toml`), so a copy can
//! be checked against a dump's list with any tool (`certutil -hashfile <file> SHA1`).
//!
//! Our own, from the standard: no crate of the dependency tree has one, and the import needs no
//! more than this. It isn't used to keep anything secret (SHA-1 isn't safe for that), only to tell
//! one file from another.

/// The hash's starting value, H(0) (FIPS 180-4 5.3.1).
const START: [u32; 5] = [0x6745_2301, 0xEFCD_AB89, 0x98BA_DCFE, 0x1032_5476, 0xC3D2_E1F0];
/// The four round constants, one for each 20 of the 80 steps (FIPS 180-4 4.2.1).
const K: [u32; 4] = [0x5A82_7999, 0x6ED9_EBA1, 0x8F1B_BCDC, 0xCA62_C1D6];

/// A SHA-1 being fed: `update` with the bytes in order, then `finish` (or `hex`).
#[derive(Clone)]
pub struct Sha1 {
    /// the hash of the whole blocks so far
    state: [u32; 5],
    /// the bytes fed so far
    len: u64,
    /// the start of a block not yet whole
    block: [u8; 64],
    /// how much of `block` is filled
    used: usize,
}

impl Default for Sha1 {
    fn default() -> Self {
        Sha1::new()
    }
}

impl Sha1 {
    /// A hash of nothing yet.
    pub fn new() -> Sha1 {
        Sha1 { state: START, len: 0, block: [0; 64], used: 0 }
    }

    /// Feeds `data`, after what was fed before.
    pub fn update(&mut self, mut data: &[u8]) {
        self.len += data.len() as u64;
        if self.used > 0 {
            let take = (64 - self.used).min(data.len());
            self.block[self.used..self.used + take].copy_from_slice(&data[..take]);
            self.used += take;
            data = &data[take..];
            if self.used < 64 {
                return;
            }
            let block = self.block;
            compress(&mut self.state, &block);
            self.used = 0;
        }
        let mut blocks = data.chunks_exact(64);
        for b in &mut blocks {
            compress(&mut self.state, b.try_into().expect("64 bytes"));
        }
        let rest = blocks.remainder();
        self.block[..rest.len()].copy_from_slice(rest);
        self.used = rest.len();
    }

    /// The 20 bytes of the hash: the message padded with a 1 bit, zeros and its length in bits
    /// (FIPS 180-4 5.1.1).
    pub fn finish(mut self) -> [u8; 20] {
        let bits = self.len.wrapping_mul(8);
        let mut tail = [0u8; 72];
        tail[0] = 0x80;
        // (to 56 bytes into a block, then the 8 of the length)
        let pad = if self.used < 56 { 56 - self.used } else { 120 - self.used };
        let len = self.len;
        self.update(&tail[..pad]);
        self.update(&bits.to_be_bytes());
        debug_assert_eq!(self.used, 0);
        self.len = len;
        let mut out = [0u8; 20];
        for (o, s) in out.chunks_exact_mut(4).zip(self.state) {
            o.copy_from_slice(&s.to_be_bytes());
        }
        out
    }

    /// The hash written as 40 lower-case hex digits, as dump lists and `certutil` write it.
    pub fn hex(self) -> String {
        hex(&self.finish())
    }
}

/// `bytes` as lower-case hex digits, two a byte.
pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The hash of `data`, in hex (`Sha1::hex`).
pub fn of(data: &[u8]) -> String {
    let mut h = Sha1::new();
    h.update(data);
    h.hex()
}

/// One block into the state (FIPS 180-4 6.1.2): the 80 words of the message schedule and the 80
/// steps, Ch for the first 20, Parity, Maj, Parity.
fn compress(state: &mut [u32; 5], block: &[u8; 64]) {
    let mut w = [0u32; 80];
    for (i, word) in block.chunks_exact(4).enumerate() {
        w[i] = u32::from_be_bytes(word.try_into().expect("4 bytes"));
    }
    for t in 16..80 {
        w[t] = (w[t - 3] ^ w[t - 8] ^ w[t - 14] ^ w[t - 16]).rotate_left(1);
    }
    let [mut a, mut b, mut c, mut d, mut e] = *state;
    for (t, &wt) in w.iter().enumerate() {
        let f = match t / 20 {
            0 => (b & c) | (!b & d),
            2 => (b & c) | (b & d) | (c & d),
            _ => b ^ c ^ d,
        };
        let temp = a.rotate_left(5).wrapping_add(f).wrapping_add(e).wrapping_add(K[t / 20]).wrapping_add(wt);
        e = d;
        d = c;
        c = b.rotate_left(30);
        b = a;
        a = temp;
    }
    for (s, v) in state.iter_mut().zip([a, b, c, d, e]) {
        *s = s.wrapping_add(v);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The standard's examples (FIPS 180-4's "abc" and the 448-bit message) and the usual ones: the
    /// empty message, a million a's, and a message fed in pieces that cross the blocks.
    #[test]
    fn known_hashes() {
        assert_eq!(of(b""), "da39a3ee5e6b4b0d3255bfef95601890afd80709");
        assert_eq!(of(b"abc"), "a9993e364706816aba3e25717850c26c9cd0d89d");
        assert_eq!(of(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"), "84983e441c3bd26ebaae4aa1f95129e5e54670f1");
        assert_eq!(of(&vec![b'a'; 1_000_000]), "34aa973cd4c4daa4f61eeb2bdbad27316534016f");
        assert_eq!(of(b"The quick brown fox jumps over the lazy dog"), "2fd4e1c67a2d28fced849ee1bb76e7391b93eb12");
        // (pieces of 1, 63, 64 and 65 bytes and the rest, against the message in one go)
        let message: Vec<u8> = (0..1000u32).map(|i| (i * 7 + 3) as u8).collect();
        let mut fed = Sha1::new();
        let mut at = 0;
        for n in [1, 63, 64, 65, 0, 55, 56, 57] {
            fed.update(&message[at..at + n]);
            at += n;
        }
        fed.update(&message[at..]);
        assert_eq!(fed.hex(), of(&message));
        // (a message whose padding needs a second block: 56 to 63 bytes over a block)
        for n in 55..=65 {
            let m = vec![0x5Au8; n];
            let mut one = Sha1::new();
            for b in &m {
                one.update(std::slice::from_ref(b));
            }
            assert_eq!(one.hex(), of(&m), "{n} bytes");
        }
    }
}
