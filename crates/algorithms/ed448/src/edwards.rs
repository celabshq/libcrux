//! The edwards448 curve x^2 + y^2 = 1 + d x^2 y^2 with d = -39081 (RFC 8032, section 5.2), in
//! projective coordinates with the complete addition formulas of section 5.2.4.

use libcrux_curve448::field::{
    fe_add, fe_from_bytes, fe_inv, fe_mul, fe_mul_small, fe_sqr, fe_sub, fe_to_bytes, Fe,
};
use libcrux_curve448::scalar::Scalar;
use libcrux_secrets::{Classify, Declassify, U64, U8};

// Local rather than curve448's: a constant of another crate extracts as a computation.
// Public limbs; classify to get an `Fe`.
const ZERO: [u64; 8] = [0, 0, 0, 0, 0, 0, 0, 0];
const ONE: [u64; 8] = [1, 0, 0, 0, 0, 0, 0, 0];

/// |d|, with d = -39081.
const D_ABS: u64 = 39081;

pub(crate) struct Point {
    x: Fe,
    y: Fe,
    z: Fe,
}

const BASE_X: [u8; 56] = [
    94, 192, 12, 199, 43, 168, 38, 38, 142, 147, 0, 139, 225, 128, 59, 67, 17, 101, 182, 42, 247,
    26, 174, 18, 100, 164, 211, 163, 36, 227, 109, 234, 103, 23, 15, 71, 112, 101, 20, 158, 218,
    54, 191, 34, 166, 21, 29, 34, 237, 13, 237, 107, 198, 112, 25, 79,
];

const BASE_Y: [u8; 56] = [
    20, 250, 48, 242, 91, 121, 8, 152, 173, 200, 215, 78, 44, 19, 189, 253, 196, 57, 124, 230, 28,
    255, 211, 58, 215, 194, 160, 5, 30, 156, 120, 135, 64, 152, 163, 108, 115, 115, 234, 75, 98,
    199, 201, 86, 55, 32, 118, 136, 36, 188, 182, 110, 113, 70, 63, 105,
];

pub(crate) fn identity() -> Point {
    Point {
        x: ZERO.classify(),
        y: ONE.classify(),
        z: ONE.classify(),
    }
}

pub(crate) fn base_point() -> Point {
    Point {
        x: fe_from_bytes(&BASE_X.classify()),
        y: fe_from_bytes(&BASE_Y.classify()),
        z: ONE.classify(),
    }
}

fn fe_neg(a: &Fe) -> Fe {
    fe_sub(&ZERO.classify(), a)
}

/// `a` if `bit == 1`, else `b`, in constant time.
fn select(bit: U64, a: &Fe, b: &Fe) -> Fe {
    let mask = bit.wrapping_neg();
    let mut r = ZERO.classify();
    for i in 0..8 {
        r[i] = (a[i] & mask) | (b[i] & !mask);
    }
    r
}

fn point_select(bit: U64, a: &Point, b: &Point) -> Point {
    Point {
        x: select(bit, &a.x, &b.x),
        y: select(bit, &a.y, &b.y),
        z: select(bit, &a.z, &b.z),
    }
}

pub(crate) fn add(p: &Point, q: &Point) -> Point {
    let a = fe_mul(&p.z, &q.z);
    let b = fe_sqr(&a);
    let c = fe_mul(&p.x, &q.x);
    let d = fe_mul(&p.y, &q.y);
    let e = fe_neg(&fe_mul_small(&fe_mul(&c, &d), D_ABS));
    let f = fe_sub(&b, &e);
    let g = fe_add(&b, &e);
    let h = fe_mul(&fe_add(&p.x, &p.y), &fe_add(&q.x, &q.y));
    let x3 = fe_mul(&fe_mul(&a, &f), &fe_sub(&fe_sub(&h, &c), &d));
    let y3 = fe_mul(&fe_mul(&a, &g), &fe_sub(&d, &c));
    let z3 = fe_mul(&f, &g);
    Point {
        x: x3,
        y: y3,
        z: z3,
    }
}

pub(crate) fn double(p: &Point) -> Point {
    let b = fe_sqr(&fe_add(&p.x, &p.y));
    let c = fe_sqr(&p.x);
    let d = fe_sqr(&p.y);
    let e = fe_add(&c, &d);
    let h = fe_sqr(&p.z);
    let j = fe_sub(&e, &fe_add(&h, &h));
    Point {
        x: fe_mul(&fe_sub(&b, &e), &j),
        y: fe_mul(&e, &fe_sub(&c, &d)),
        z: fe_mul(&e, &j),
    }
}

/// `[k] p`, constant time in `k` (always 448 double-and-add rounds).
pub(crate) fn scalar_mul(k: &Scalar, p: &Point) -> Point {
    let mut acc = identity();
    for n in 0..448usize {
        let i = 447 - n;
        let bit = (k[i / 64] >> (i % 64)) & 1u64;
        acc = double(&acc);
        let sum = add(&acc, p);
        acc = point_select(bit, &sum, &acc);
    }
    acc
}

/// Constant-time comparison. The result is declassified: only used on public data
/// (decoding and the verification equation).
fn bytes_eq(a: &[U8; 56], b: &[U8; 56]) -> bool {
    let mut acc = 0u8.classify();
    for i in 0..56 {
        acc |= a[i] ^ b[i];
    }
    acc.declassify() == 0
}

pub(crate) fn encode(p: &Point) -> [U8; 57] {
    let zi = fe_inv(&p.z);
    let x = fe_to_bytes(&fe_mul(&p.x, &zi));
    let y = fe_to_bytes(&fe_mul(&p.y, &zi));
    let mut out = [0u8; 57].classify();
    for i in 0..56 {
        out[i] = y[i];
    }
    out[56] = (x[0] & 1u8) << 7;
    out
}

/// `a^((p-3)/4)` where (p-3)/4 = 2^446 - 2^222 - 1 is public: 223 ones, a zero, 222 ones.
fn pow_p3_div4(a: &Fe) -> Fe {
    let mut r = ONE.classify();
    for s in 0..446usize {
        let i = 445 - s;
        r = fe_sqr(&r);
        if i != 222 {
            r = fe_mul(&r, a);
        }
    }
    r
}

/// Decode a point (RFC 8032, section 5.2.3). The flag says whether the encoding is valid; the
/// point is only meaningful if it is. Not constant time: only used on public data (verification
/// keys and the R half of signatures), so it declassifies the values it branches on.
pub(crate) fn decode(bytes: &[u8; 57]) -> (bool, Point) {
    // Bits 448..=454 must be zero, otherwise y >= 2^448 > p.
    let mut ok = (bytes[56] & 0x7f) == 0;
    let x0 = bytes[56] >> 7;
    let mut yb = [0u8; 56];
    for i in 0..56 {
        yb[i] = bytes[i];
    }
    let yb = yb.classify();
    let y = fe_from_bytes(&yb);
    ok = ok && bytes_eq(&fe_to_bytes(&y), &yb);
    let y2 = fe_sqr(&y);
    let u = fe_sub(&y2, &ONE.classify());
    let v = fe_sub(&fe_neg(&fe_mul_small(&y2, D_ABS)), &ONE.classify());
    // x = u^3 v (u^5 v^3)^((p-3)/4)
    let u2 = fe_sqr(&u);
    let u3 = fe_mul(&u2, &u);
    let u5 = fe_mul(&u3, &u2);
    let v3 = fe_mul(&fe_sqr(&v), &v);
    let x = fe_mul(&fe_mul(&u3, &v), &pow_p3_div4(&fe_mul(&u5, &v3)));
    ok = ok && bytes_eq(&fe_to_bytes(&fe_mul(&v, &fe_sqr(&x))), &fe_to_bytes(&u));
    let xb = fe_to_bytes(&x).declassify();
    let mut acc = 0u8;
    for i in 0..56 {
        acc |= xb[i];
    }
    // x = 0 with the sign bit set is not a valid encoding.
    ok = ok && !(acc == 0 && x0 == 1);
    let x = if (xb[0] & 1) != x0 { fe_neg(&x) } else { x };
    (
        ok,
        Point {
            x,
            y,
            z: ONE.classify(),
        },
    )
}

/// Projective equality.
pub(crate) fn equal(p: &Point, q: &Point) -> bool {
    bytes_eq(
        &fe_to_bytes(&fe_mul(&p.x, &q.z)),
        &fe_to_bytes(&fe_mul(&q.x, &p.z)),
    ) && bytes_eq(
        &fe_to_bytes(&fe_mul(&p.y, &q.z)),
        &fe_to_bytes(&fe_mul(&q.y, &p.z)),
    )
}
