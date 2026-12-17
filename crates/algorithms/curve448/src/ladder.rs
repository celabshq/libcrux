//! The X448 function of RFC 7748, section 5.

use crate::field::*;
use libcrux_secrets::{Classify, Swap};

const A24: u64 = 39081;

/// The base point u = 5.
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
    k: &[u8; 56],
    t: usize,
    x1: &Fe,
    x2: &Fe,
    z2: &Fe,
    x3: &Fe,
    z3: &Fe,
    swap: u8,
) -> (Fe, Fe, Fe, Fe, u8) {
    let k_t = (k[t / 8] >> (t % 8)) & 1;
    let swap = swap ^ k_t;
    let (mut x2, mut z2, mut x3, mut z3) = (*x2, *z2, *x3, *z3);
    x2.cswap(&mut x3, swap.classify());
    z2.cswap(&mut z3, swap.classify());
    let (x2, z2, x3, z3) = ladder_step(x1, &x2, &z2, &x3, &z3);
    (x2, z2, x3, z3, k_t)
}

/// X448(k, u): clamps `k` (decodeScalar448), decodes `u` (reducing
/// non-canonical values) and runs the Montgomery ladder.
pub(crate) fn x448(k: &[u8; 56], u: &[u8; 56]) -> [u8; 56] {
    let mut k = *k;
    k[0] &= 252;
    k[55] |= 128;

    let x1 = fe_carry(&fe_from_bytes(u));
    let mut x2 = ONE;
    let mut z2 = ZERO;
    let mut x3 = x1;
    let mut z3 = ONE;
    let mut swap = 0u8;

    for s in 0..448 {
        let (nx2, nz2, nx3, nz3, nswap) = ladder_bit(&k, 447 - s, &x1, &x2, &z2, &x3, &z3, swap);
        x2 = nx2;
        z2 = nz2;
        x3 = nx3;
        z3 = nz3;
        swap = nswap;
    }
    x2.cswap(&mut x3, swap.classify());
    z2.cswap(&mut z3, swap.classify());

    fe_to_bytes(&fe_mul(&x2, &fe_inv(&z2)))
}
