#![allow(dead_code)]
//! Reading structured values from a fuzzer input.

/// Bytes of the fuzzer input, read in order. Reading past the end starts over at the beginning,
/// so every input produces a full set of arguments. Repeating rather than zero padding matters:
/// the arithmetic is branch free, so coverage gives the fuzzer no reason to grow an input until
/// the bytes reach the decoded coefficients.
pub struct Input<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Input<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    pub fn byte(&mut self) -> u8 {
        let b = match self.data.len() {
            0 => 0,
            n => self.data[self.pos % n],
        };
        self.pos += 1;
        b
    }

    pub fn array<const N: usize>(&mut self) -> [u8; N] {
        core::array::from_fn(|_| self.byte())
    }

    pub fn vec(&mut self, len: usize) -> Vec<u8> {
        (0..len).map(|_| self.byte()).collect()
    }

    /// A length in `0..=max`, biased towards `exact` (the length the API expects) and its
    /// neighbours, where the boundary checks are.
    pub fn len(&mut self, exact: usize, max: usize) -> usize {
        match self.byte() % 4 {
            0 => exact,
            1 => exact.saturating_sub(1),
            2 => (exact + 1).min(max),
            _ => (usize::from(self.byte()) << 8 | usize::from(self.byte())) % (max + 1),
        }
    }
}

/// The bound on `r_as_ntt`, the secret key and the matrix coefficients.
pub const FIELD_ELEMENT_BOUND: i16 = 3328;

/// The bound on `error2` coefficients (𝜂₂).
pub const ETA2: i16 = 2;

/// `H(ek)` for the public key `ek = pk2 || seed`.
pub fn pk_hash(pk2: &[u8], seed: &[u8]) -> [u8; 32] {
    libcrux_sha3::sha256(&[pk2, seed].concat())
}

/// Reference check: every little-endian `i16` in `bytes` lies in `[min, max]`.
pub fn i16s_in_range(bytes: &[u8], min: i16, max: i16) -> bool {
    bytes
        .chunks_exact(2)
        .map(|c| i16::from_le_bytes([c[0], c[1]]))
        .all(|x| (min..=max).contains(&x))
}

/// Reference check: every 12-bit coefficient of a `ByteEncode_12` encoding is less than q.
pub fn below_q(bytes: &[u8]) -> bool {
    bytes.chunks_exact(3).all(|b| {
        let (b0, b1, b2) = (u16::from(b[0]), u16::from(b[1]), u16::from(b[2]));
        (b0 | ((b1 & 0x0f) << 8)) < 3329 && ((b1 >> 4) | (b2 << 4)) < 3329
    })
}

/// Map every little-endian `i16` in `bytes` into `[min, max]`.
pub fn force_i16s_into(bytes: &mut [u8], min: i16, max: i16) {
    let span = (i32::from(max) - i32::from(min) + 1) as u32;
    for c in bytes.chunks_exact_mut(2) {
        let x = u32::from(u16::from_le_bytes([c[0], c[1]]));
        let y = (i32::from(min) + (x % span) as i32) as i16;
        c.copy_from_slice(&y.to_le_bytes());
    }
}

/// Map every 12-bit coefficient of a `ByteEncode_12` encoding below q.
pub fn force_below_q(bytes: &mut [u8]) {
    for b in bytes.chunks_exact_mut(3) {
        let c0 = (u16::from(b[0]) | (u16::from(b[1] & 0x0f) << 8)) % 3329;
        let c1 = ((u16::from(b[1]) >> 4) | (u16::from(b[2]) << 4)) % 3329;
        b[0] = c0 as u8;
        b[1] = ((c0 >> 8) as u8 & 0x0f) | ((c1 & 0x0f) as u8) << 4;
        b[2] = (c1 >> 4) as u8;
    }
}
