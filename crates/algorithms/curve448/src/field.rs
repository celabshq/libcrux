//! Arithmetic in GF(p) with p = 2^448 - 2^224 - 1.
//!
//! Elements are 8 limbs of 56 bits, little endian. Functions return limbs
//! `<= 2^56` and accept inputs with limbs `< 2^57` ("loose").
//!
//! Limbs are secret integers: field elements may depend on secret scalars.

use libcrux_secrets::{CastOps, Classify, U128, U64, U8};

pub type Fe = [U64; 8];

/// 2^56 - 1.
const MASK: u64 = 72057594037927935;

/// 4p limb-wise, used as a bias in subtraction (p = 2^448 - 2^224 - 1): every limb is
/// 2^58 - 4, except limb 4 which is 2^58 - 8.
const FOUR_P: [u64; 8] = [
    288230376151711740,
    288230376151711740,
    288230376151711740,
    288230376151711740,
    288230376151711736,
    288230376151711740,
    288230376151711740,
    288230376151711740,
];

/// The limbs of 1. Public; classify to get an [`Fe`].
pub const ONE: [u64; 8] = [1, 0, 0, 0, 0, 0, 0, 0];
/// The limbs of 0. Public; classify to get an [`Fe`].
pub const ZERO: [u64; 8] = [0, 0, 0, 0, 0, 0, 0, 0];

pub fn fe_from_bytes(b: &[U8; 56]) -> Fe {
    let mut r = ZERO.classify();
    for i in 0..8 {
        let mut v = 0u64.classify();
        for j in 0..7 {
            v = v * 256u64 + b[7 * i + 6 - j].as_u64();
        }
        r[i] = v;
    }
    r
}

/// One carry pass; returns the reduced limbs and the carry out of the top limb.
fn carry_pass(a: &Fe) -> (Fe, U64) {
    let mut r = *a;
    let mut c = 0u64.classify();
    for i in 0..8 {
        let t = r[i] + c;
        r[i] = t & MASK;
        c = t >> 56;
    }
    (r, c)
}

/// Weak reduction: limbs `<= 2^56` afterwards.
pub fn fe_carry(a: &Fe) -> Fe {
    // 2^448 = 2^224 + 1 (mod p)
    let (mut r, c) = carry_pass(a);
    r[0] += c;
    r[4] += c;
    let (mut r, c) = carry_pass(&r);
    r[0] += c;
    r[4] += c;
    r
}

pub fn fe_add(a: &Fe, b: &Fe) -> Fe {
    let mut r = ZERO.classify();
    for i in 0..8 {
        r[i] = a[i] + b[i];
    }
    fe_carry(&r)
}

pub fn fe_sub(a: &Fe, b: &Fe) -> Fe {
    let mut r = ZERO.classify();
    for i in 0..8 {
        r[i] = a[i] + FOUR_P[i] - b[i];
    }
    fe_carry(&r)
}

/// Schoolbook product: `t[i + j] += a[i] * b[j]`, as one loop over the 64 pairs.
fn mul_acc(a: &Fe, b: &Fe) -> [U128; 15] {
    let mut t = [0u128; 15].classify();
    for n in 0..64 {
        let i = n / 8;
        let j = n % 8;
        t[i + j] += a[i].as_u128() * b[j].as_u128();
    }
    t
}

/// Fold limbs 8..=14: 2^(56(8+i)) = 2^(56(i+4)) + 2^(56 i) (mod p).
/// Descending order so that folded-into limbs >= 8 are processed later.
fn mul_fold(t: &[U128; 15]) -> [U128; 15] {
    let mut t = *t;
    for s in 0..7 {
        let k = 14 - s;
        let v = t[k];
        t[k - 8] += v;
        t[k - 4] += v;
    }
    t
}

/// Two carry passes over limbs 0..=7 (the second one after folding the carry out of the top
/// limb back in), then narrowing to 64 bits.
fn mul_carry(t: &[U128; 15]) -> Fe {
    let mut t = *t;
    let mut c = 0u128.classify();
    for i in 0..8 {
        t[i] += c;
        c = t[i] >> 56;
        t[i] &= MASK as u128;
    }
    t[0] += c;
    t[4] += c;
    let mut c = 0u128.classify();
    for i in 0..8 {
        t[i] += c;
        c = t[i] >> 56;
        t[i] &= MASK as u128;
    }
    let mut r = ZERO.classify();
    for i in 0..8 {
        r[i] = t[i].as_u64();
    }
    r[0] += c.as_u64();
    r[4] += c.as_u64();
    r
}

pub fn fe_mul(a: &Fe, b: &Fe) -> Fe {
    mul_carry(&mul_fold(&mul_acc(a, b)))
}

pub fn fe_sqr(a: &Fe) -> Fe {
    fe_mul(a, a)
}

/// Multiply by a public constant `n < 2^56`.
pub fn fe_mul_small(a: &Fe, n: u64) -> Fe {
    let k = [n & MASK, 0, 0, 0, 0, 0, 0, 0].classify();
    fe_mul(a, &k)
}

/// Swap `a` and `b` iff `swap == 1`, in constant time.
pub fn fe_cswap(swap: U64, a: &Fe, b: &Fe) -> (Fe, Fe) {
    let mask = swap.wrapping_neg();
    let mut a = *a;
    let mut b = *b;
    for i in 0..8 {
        let x = mask & (a[i] ^ b[i]);
        a[i] ^= x;
        b[i] ^= x;
    }
    (a, b)
}

/// a^(p-2). The exponent is public, so branching on its bits is fine.
#[allow(clippy::manual_range_contains)]
pub fn fe_inv(a: &Fe) -> Fe {
    // p - 2 = [223 ones][0][222 ones][0][1], from the top bit down.
    let mut r = ONE.classify();
    for s in 0..448usize {
        let i = 447 - s;
        r = fe_sqr(&r);
        if i == 0 || (i >= 2 && i <= 223) || i >= 225 {
            r = fe_mul(&r, a);
        }
    }
    r
}

/// Fully reduce and serialise to the canonical little-endian encoding.
pub fn fe_to_bytes(a: &Fe) -> [U8; 56] {
    let mut v = fe_carry(a);
    // Make limbs strictly < 2^56 and value < 2^448.
    for _ in 0..3usize {
        let (mut r, c) = carry_pass(&v);
        r[0] += c;
        r[4] += c;
        v = r;
    }
    // v >= p  iff  v + 2^224 + 1 overflows 2^448.
    let mut w = v;
    w[0] += 1u64;
    w[4] += 1u64;
    let (w, c) = carry_pass(&w);
    let mask = c.wrapping_neg();
    let mut out = [0u8; 56].classify();
    for i in 0..8 {
        let limb = (w[i] & mask) | (v[i] & !mask);
        for j in 0..7 {
            out[7 * i + j] = (limb >> (8 * j)).as_u8();
        }
    }
    out
}
