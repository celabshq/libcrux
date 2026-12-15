//! Arithmetic modulo the group order
//! L = 2^446 - 13818066809895115352007386748515426880336692474882178609894547503885.
//!
//! Scalars are reduced values below L in seven little-endian 64-bit limbs. All operations are
//! constant time; reduction and multiplication are bit-serial (Horner) and favour simplicity over
//! speed.
//!
//! Limbs are secret integers. The constants are public limbs; classify them to get a [`Scalar`].

use libcrux_secrets::{CastOps, Classify, Declassify, U64, U8};

pub type Scalar = [U64; 7];

pub const L: [u64; 7] = [
    0x2378c292ab5844f3,
    0x216cc2728dc58f55,
    0xc44edb49aed63690,
    0xffffffff7cca23e9,
    0xffffffffffffffff,
    0xffffffffffffffff,
    0x3fffffffffffffff,
];

pub const ZERO: [u64; 7] = [0; 7];

/// 2^64
const TWO_64: u128 = 18446744073709551616;

/// `a - L` and whether the subtraction borrowed (that is, whether `a < L`).
fn sub_l(a: &Scalar) -> (Scalar, U64) {
    let mut r = ZERO.classify();
    let mut borrow = 0u64.classify();
    for i in 0..7 {
        let t = a[i].as_u128() + TWO_64 - (L[i] as u128) - borrow.as_u128();
        r[i] = t.as_u64();
        borrow = (t >> 64).as_u64() ^ 1u64;
    }
    (r, borrow)
}

/// Reduce a value below 2L to a value below L.
fn cond_sub_l(a: &Scalar) -> Scalar {
    let (d, borrow) = sub_l(a);
    let keep_a = borrow.wrapping_neg();
    let mut r = ZERO.classify();
    for i in 0..7 {
        r[i] = (a[i] & keep_a) | (d[i] & !keep_a);
    }
    r
}

/// `2 * a + bit mod L` for `a < L`.
fn double_add_bit(a: &Scalar, bit: U64) -> Scalar {
    let mut r = ZERO.classify();
    let mut carry = bit;
    for i in 0..7 {
        r[i] = (a[i] << 1) | carry;
        carry = a[i] >> 63;
    }
    cond_sub_l(&r)
}

pub fn add(a: &Scalar, b: &Scalar) -> Scalar {
    let mut r = ZERO.classify();
    let mut carry = 0u64.classify();
    for i in 0..7 {
        let t = a[i].as_u128() + b[i].as_u128() + carry.as_u128();
        r[i] = t.as_u64();
        carry = (t >> 64).as_u64();
    }
    cond_sub_l(&r)
}

/// `a * b mod L`.
pub fn mul(a: &Scalar, b: &Scalar) -> Scalar {
    let mut acc = ZERO.classify();
    for n in 0..448usize {
        let i = 447 - n;
        let bit = (b[i / 64] >> (i % 64)) & 1u64;
        acc = double_add_bit(&acc, 0u64.classify());
        let mask = bit.wrapping_neg();
        let mut t = ZERO.classify();
        for j in 0..7 {
            t[j] = a[j] & mask;
        }
        acc = add(&acc, &t);
    }
    acc
}

/// Interpret the first `len` bytes of `bytes` as a little-endian integer and reduce it modulo L.
pub fn reduce_bytes(bytes: &[U8; 114], len: usize) -> Scalar {
    let mut acc = ZERO.classify();
    for n in 0..len {
        let byte = bytes[len - 1 - n];
        for k in 0..8usize {
            let bit = ((byte >> (7 - k)) & 1u8).as_u64();
            acc = double_add_bit(&acc, bit);
        }
    }
    acc
}

/// Parse a 57-byte little-endian scalar; the flag says whether it is below L.
///
/// For public data only (the S half of a signature): the flag is declassified.
pub fn from_canonical_bytes(bytes: &[U8; 57]) -> (bool, Scalar) {
    let mut r = ZERO.classify();
    for i in 0..7 {
        let mut v = 0u64.classify();
        for j in 0..8usize {
            v |= bytes[8 * i + j].as_u64() << (8 * j);
        }
        r[i] = v;
    }
    let (_, borrow) = sub_l(&r);
    (bytes[56].declassify() == 0 && borrow.declassify() == 1, r)
}

pub fn to_bytes(a: &Scalar) -> [U8; 57] {
    let mut out = [0u8; 57].classify();
    for i in 0..7 {
        for j in 0..8usize {
            out[8 * i + j] = (a[i] >> (8 * j)).as_u8();
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Round trip a public scalar through `to_bytes` and `reduce_bytes`.
    fn reduce(a: &[u64; 7]) -> [u64; 7] {
        let bytes = to_bytes(&a.classify());
        let mut wide = [0u8; 114].classify();
        wide[..57].copy_from_slice(&bytes);
        reduce_bytes(&wide, 57).declassify()
    }

    fn mul_public(a: &[u64; 7], b: &[u64; 7]) -> [u64; 7] {
        mul(&a.classify(), &b.classify()).declassify()
    }

    #[test]
    fn l_reduces_to_zero() {
        assert_eq!(reduce(&L), ZERO);
        let mut lm1 = L;
        lm1[0] -= 1;
        assert_eq!(reduce(&lm1), lm1);
    }

    #[test]
    fn mul_small_values() {
        let mut a = ZERO;
        a[0] = 1 << 40;
        let mut b = ZERO;
        b[0] = 1 << 40;
        let mut expect = ZERO;
        expect[1] = 1 << 16;
        assert_eq!(mul_public(&a, &b), expect);
        // (L - 1)^2 = 1 mod L
        let mut lm1 = L;
        lm1[0] -= 1;
        let mut one = ZERO;
        one[0] = 1;
        assert_eq!(mul_public(&lm1, &lm1), one);
    }

    #[test]
    fn canonical_check() {
        assert!(!from_canonical_bytes(&to_bytes(&L.classify())).0);
        let mut lm1 = L;
        lm1[0] -= 1;
        let (ok, s) = from_canonical_bytes(&to_bytes(&lm1.classify()));
        assert!(ok);
        assert_eq!(s.declassify(), lm1);
    }
}
