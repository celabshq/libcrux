//! The X448 function of RFC 7748, section 5.

use crate::field::*;
use libcrux_secrets::{CastOps, Classify, U64, U8};

const A24: u64 = 39081;

/// The base point u = 5. Public; classify before passing it to [`x448`].
pub(crate) const BASE_POINT: [u8; 56] = [
    5, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];

/// One step of the Montgomery ladder: differential addition and doubling.
fn ladder_step(x1: &Fe, x2: &Fe, z2: &Fe, x3: &Fe, z3: &Fe) -> (Fe, Fe, Fe, Fe) {
    let a = fe_add(x2, z2);
    let aa = fe_sqr(&a);
    let b = fe_sub(x2, z2);
    let bb = fe_sqr(&b);
    let e = fe_sub(&aa, &bb);
    let c = fe_add(x3, z3);
    let d = fe_sub(x3, z3);
    let da = fe_mul(&d, &a);
    let cb = fe_mul(&c, &b);
    let x3 = fe_sqr(&fe_add(&da, &cb));
    let z3 = fe_mul(x1, &fe_sqr(&fe_sub(&da, &cb)));
    let x2 = fe_mul(&aa, &bb);
    let z2 = fe_mul(&e, &fe_add(&aa, &fe_mul_small(&e, A24)));
    (x2, z2, x3, z3)
}

/// One bit of the scalar: swap, step. State is `(x2, z2, x3, z3, swap)`.
#[allow(clippy::too_many_arguments)]
fn ladder_bit(
    k: &[U8; 56],
    t: usize,
    x1: &Fe,
    x2: &Fe,
    z2: &Fe,
    x3: &Fe,
    z3: &Fe,
    swap: U64,
) -> (Fe, Fe, Fe, Fe, U64) {
    let k_t = ((k[t / 8] >> (t % 8)) & 1u8).as_u64();
    let swap = swap ^ k_t;
    let (sx2, sx3) = fe_cswap(swap, x2, x3);
    let (sz2, sz3) = fe_cswap(swap, z2, z3);
    let (nx2, nz2, nx3, nz3) = ladder_step(x1, &sx2, &sz2, &sx3, &sz3);
    (nx2, nz2, nx3, nz3, k_t)
}

/// X448(k, u): clamps `k` (decodeScalar448), decodes `u` (reducing
/// non-canonical values) and runs the Montgomery ladder.
pub(crate) fn x448(k: &[U8; 56], u: &[U8; 56]) -> [U8; 56] {
    let mut k = *k;
    k[0] &= 252u8;
    k[55] |= 128u8;

    let x1 = fe_carry(&fe_from_bytes(u));
    let mut x2 = ONE.classify();
    let mut z2 = ZERO.classify();
    let mut x3 = x1;
    let mut z3 = ONE.classify();
    let mut swap = 0u64.classify();

    for s in 0..448 {
        let (nx2, nz2, nx3, nz3, nswap) = ladder_bit(&k, 447 - s, &x1, &x2, &z2, &x3, &z3, swap);
        x2 = nx2;
        z2 = nz2;
        x3 = nx3;
        z3 = nz3;
        swap = nswap;
    }
    let (x2, _) = fe_cswap(swap, &x2, &x3);
    let (z2, _) = fe_cswap(swap, &z2, &z3);

    fe_to_bytes(&fe_mul(&x2, &fe_inv(&z2)))
}
