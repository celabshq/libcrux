//! Arithmetic modulo the group order
//! L = 2^446 - 13818066809895115352007386748515426880336692474882178609894547503885.
//!
//! Scalars are reduced values below L in seven little-endian 64-bit limbs. All operations are
//! constant time; reduction and multiplication are bit-serial (Horner) and favour simplicity over
//! speed.

pub type Scalar = [u64; 7];

pub const L: Scalar = [
    0x2378c292ab5844f3,
    0x216cc2728dc58f55,
    0xc44edb49aed63690,
    0xffffffff7cca23e9,
    0xffffffffffffffff,
    0xffffffffffffffff,
    0x3fffffffffffffff,
];

pub const ZERO: Scalar = [0; 7];

/// 2^64
const TWO_64: u128 = 18446744073709551616;

/// `a - L` and whether the subtraction borrowed (that is, whether `a < L`).
fn sub_l(a: &Scalar) -> (Scalar, u64) {
    let mut r = [0u64; 7];
    let mut borrow = 0u64;
    for i in 0..7 {
        let t = TWO_64 + (a[i] as u128) - (L[i] as u128) - (borrow as u128);
        r[i] = t as u64;
        borrow = 1 - ((t >> 64) as u64);
    }
    (r, borrow)
}

/// Reduce a value below 2L to a value below L.
fn cond_sub_l(a: &Scalar) -> Scalar {
    let (d, borrow) = sub_l(a);
    let keep_a = 0u64.wrapping_sub(borrow);
    let mut r = [0u64; 7];
    for i in 0..7 {
        r[i] = (a[i] & keep_a) | (d[i] & !keep_a);
    }
    r
}

/// `2 * a + bit mod L` for `a < L`.
fn double_add_bit(a: &Scalar, bit: u64) -> Scalar {
    let mut r = [0u64; 7];
    let mut carry = bit;
    for i in 0..7 {
        r[i] = (a[i] << 1) | carry;
        carry = a[i] >> 63;
    }
    cond_sub_l(&r)
}

pub fn add(a: &Scalar, b: &Scalar) -> Scalar {
    let mut r = [0u64; 7];
    let mut carry = 0u64;
    for i in 0..7 {
        let t = (a[i] as u128) + (b[i] as u128) + (carry as u128);
        r[i] = t as u64;
        carry = (t >> 64) as u64;
    }
    cond_sub_l(&r)
}

/// `a * b mod L`.
pub fn mul(a: &Scalar, b: &Scalar) -> Scalar {
    let mut acc = ZERO;
    for n in 0..448usize {
        let i = 447 - n;
        let bit = (b[i / 64] >> (i % 64)) & 1;
        acc = double_add_bit(&acc, 0);
        let mask = 0u64.wrapping_sub(bit);
        let mut t = [0u64; 7];
        for j in 0..7 {
            t[j] = a[j] & mask;
        }
        acc = add(&acc, &t);
    }
    acc
}

/// Interpret the first `len` bytes of `bytes` as a little-endian integer and reduce it modulo L.
pub fn reduce_bytes(bytes: &[u8; 114], len: usize) -> Scalar {
    let mut acc = ZERO;
    for n in 0..len {
        let byte = bytes[len - 1 - n];
        for k in 0..8usize {
            let bit = ((byte >> (7 - k)) & 1) as u64;
            acc = double_add_bit(&acc, bit);
        }
    }
    acc
}

/// Parse a 57-byte little-endian scalar; the flag says whether it is below L (public data).
pub fn from_canonical_bytes(bytes: &[u8; 57]) -> (bool, Scalar) {
    let mut r = [0u64; 7];
    for i in 0..7 {
        let mut v = 0u64;
        for j in 0..8usize {
            v |= (bytes[8 * i + j] as u64) << (8 * j);
        }
        r[i] = v;
    }
    let (_, borrow) = sub_l(&r);
    (bytes[56] == 0 && borrow == 1, r)
}

pub fn to_bytes(a: &Scalar) -> [u8; 57] {
    let mut out = [0u8; 57];
    for i in 0..7 {
        for j in 0..8usize {
            out[8 * i + j] = (a[i] >> (8 * j)) as u8;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reduce(bytes: &[u8; 57]) -> Scalar {
        let mut wide = [0u8; 114];
        wide[..57].copy_from_slice(bytes);
        reduce_bytes(&wide, 57)
    }

    #[test]
    fn l_reduces_to_zero() {
        assert_eq!(reduce(&to_bytes(&L)), ZERO);
        let mut lm1 = L;
        lm1[0] -= 1;
        assert_eq!(reduce(&to_bytes(&lm1)), lm1);
    }

    #[test]
    fn mul_small_values() {
        let mut a = ZERO;
        a[0] = 1 << 40;
        let mut b = ZERO;
        b[0] = 1 << 40;
        let mut expect = ZERO;
        expect[1] = 1 << 16;
        assert_eq!(mul(&a, &b), expect);
        // (L - 1)^2 = 1 mod L
        let mut lm1 = L;
        lm1[0] -= 1;
        let mut one = ZERO;
        one[0] = 1;
        assert_eq!(mul(&lm1, &lm1), one);
    }

    #[test]
    fn canonical_check() {
        assert!(!from_canonical_bytes(&to_bytes(&L)).0);
        let mut lm1 = L;
        lm1[0] -= 1;
        assert_eq!(from_canonical_bytes(&to_bytes(&lm1)), (true, lm1));
    }
}
