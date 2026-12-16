//! P-384 scalar field arithmetic, i.e. arithmetic mod the group order
//! `n = 0xffffffffffffffffffffffffffffffffffffffffffffffffc7634d81f4372ddf581a0db248b0a77aecec196accc52973`.
//!
//! Field operations (add, mul, to/from Montgomery, to/from bytes, nonzero)
//! come from the auto-generated, machine-checked
//! `fiat-crypto/fiat-rust/src/p384_scalar_64.rs`. Constant-time modular
//! inversion comes from the Bernstein-Yang divstep port in
//! `safegcd-rs/src/safegcd_p384_order.rs`. The conditional subtraction of
//! `n` is taken from `catcrypt-p384/src/scalar.rs`
//! (<https://github.com/celabs-ext/libcrux-lean/blob/5dcddc5dd53728b3945ccf2bdbf6f56b50179baf/catcrypt-p384/src/scalar.rs>).
//!
//! 384-bit prime, 6×u64 saturated limb representation.

#![allow(non_camel_case_types)]

#[rustfmt::skip]
mod p384_scalar_64;
use p384_scalar_64::*;
pub(crate) use p384_scalar_64::{
    fiat_p384_scalar_montgomery_domain_field_element as Scalar,
    fiat_p384_scalar_non_montgomery_domain_field_element as ScalarRaw,
};

use crate::{
    constants::FP_NUM_BYTES,
    field::safegcd_p384_order::{p384_order_invert_divstep_sat, P384_N_6X64 as N},
};
use libcrux_secrets::Zeroize;

impl Zeroize for Scalar {
    #[inline]
    fn zeroize(&mut self) {
        self.0.zeroize();
    }
}

impl Zeroize for ScalarRaw {
    #[inline]
    fn zeroize(&mut self) {
        self.0.zeroize();
    }
}

/// `a - b - borrow_in`, returning the difference limb and the borrow out.
#[inline]
fn sbb(a: u64, b: u64, borrow: u64) -> (u64, u64) {
    let (t, b1) = a.overflowing_sub(b);
    let (t2, b2) = t.overflowing_sub(borrow);
    (t2, (b1 as u64) | (b2 as u64))
}

/// All-ones when `bit` is 1, all-zeros when it is 0.
#[inline]
fn mask_of(bit: u64) -> u64 {
    0u64.wrapping_sub(bit)
}

/// Subtracts `n` from `a` when `carry` is 1 or when `a >= n`, keeping `a`
/// otherwise.  `carry` is the carry out of the operation that produced `a`,
/// so the value being reduced is `carry * 2^384 + a`, known to be `< 2n`.
/// The select is a mask, so the same instructions run either way.
#[inline]
fn cond_sub_n(a: &mut [u64; 6], carry: u64) {
    let mut diff = [0u64; 6];
    let mut borrow = 0u64;
    for i in 0..6 {
        let (v, b) = sbb(a[i], N[i], borrow);
        diff[i] = v;
        borrow = b;
    }
    let take = carry | (1 ^ borrow);
    let m = mask_of(take);
    for i in 0..6 {
        a[i] = (a[i] & !m) | (diff[i] & m);
    }
    diff.zeroize();
}

/// Reads an arbitrary 384-bit big-endian integer and reduces it mod `n`,
/// returning it in the Montgomery domain.
///
/// `n > 2^383`, so any 384-bit value is below `2n` and a single
/// conditional subtraction reduces it.
#[inline]
pub(crate) fn sc_from_be_bytes_reduced(scalar: &[u8; FP_NUM_BYTES]) -> Scalar {
    let mut le = *scalar;
    le.reverse();
    let mut raw = ScalarRaw([0u64; 6]);
    fiat_p384_scalar_from_bytes(&mut raw.0, &le);
    // A plain 384-bit integer: there is no carry.
    cond_sub_n(&mut raw.0, 0);
    let mut out = Scalar([0u64; 6]);
    fiat_p384_scalar_to_montgomery(&mut out, &raw);
    le.zeroize();
    raw.zeroize();
    out
}

/// Converts a Montgomery-domain scalar to big-endian bytes.
pub(crate) fn sc_to_be_bytes(x: &Scalar) -> [u8; FP_NUM_BYTES] {
    let mut raw = ScalarRaw([0u64; 6]);
    fiat_p384_scalar_from_montgomery(&mut raw, x);
    let mut out = [0u8; FP_NUM_BYTES];
    fiat_p384_scalar_to_bytes(&mut out, &raw.0);
    out.reverse();
    out
}

#[inline]
pub(crate) fn sc_add(x: &Scalar, y: &Scalar) -> Scalar {
    let mut out = Scalar([0u64; 6]);
    fiat_p384_scalar_add(&mut out, x, y);
    out
}

#[inline]
pub(crate) fn sc_mul(x: &Scalar, y: &Scalar) -> Scalar {
    let mut out = Scalar([0u64; 6]);
    fiat_p384_scalar_mul(&mut out, x, y);
    out
}

#[inline]
pub(crate) fn sc_is_zero(x: &Scalar) -> bool {
    let mut test = 0;
    fiat_p384_scalar_nonzero(&mut test, &x.0);
    test == 0
}

/// Constant-time modular inverse via the Bernstein–Yang divstep port,
/// and 0 for 0. Input/output are in Montgomery form.
pub(crate) fn sc_inv(x: &Scalar) -> Scalar {
    let mut raw_in = ScalarRaw([0u64; 6]);
    fiat_p384_scalar_from_montgomery(&mut raw_in, x);
    let mut raw_inv = ScalarRaw([0u64; 6]);
    p384_order_invert_divstep_sat(&mut raw_inv.0, &raw_in.0);
    let mut out = Scalar([0u64; 6]);
    fiat_p384_scalar_to_montgomery(&mut out, &raw_inv);
    raw_in.zeroize();
    raw_inv.zeroize();
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::NIST_P384_CURVE_ORDER_BE_BYTES as N_BE;

    fn one_be() -> [u8; 48] {
        let mut b = [0u8; 48];
        b[47] = 1;
        b
    }

    #[test]
    fn reduce() {
        // n mod n = 0
        assert!(sc_is_zero(&sc_from_be_bytes_reduced(&N_BE)));

        // (n - 1) mod n = n - 1
        let mut n_minus_1 = N_BE;
        n_minus_1[47] -= 1;
        assert_eq!(
            sc_to_be_bytes(&sc_from_be_bytes_reduced(&n_minus_1)),
            n_minus_1
        );

        // (n + 1) mod n = 1
        let mut n_plus_1 = N_BE;
        n_plus_1[47] += 1;
        assert_eq!(
            sc_to_be_bytes(&sc_from_be_bytes_reduced(&n_plus_1)),
            one_be()
        );

        // (2^384 - 1) mod n = 2^384 - 1 - n
        let max = [0xffu8; 48];
        let mut expected = [0u8; 48];
        let mut borrow = 0i16;
        for i in (0..48).rev() {
            let v = 0xff_i16 - N_BE[i] as i16 - borrow;
            expected[i] = v.rem_euclid(256) as u8;
            borrow = (v < 0) as i16;
        }
        assert_eq!(sc_to_be_bytes(&sc_from_be_bytes_reduced(&max)), expected);
    }

    #[test]
    fn inverse() {
        let mut n_minus_1 = N_BE;
        n_minus_1[47] -= 1;
        let mut big = [0u8; 48];
        big[0] = 0x12;
        big[20] = 0x34;
        big[47] = 0x56;
        for x in [one_be(), n_minus_1, big] {
            let x = sc_from_be_bytes_reduced(&x);
            let prod = sc_mul(&x, &sc_inv(&x));
            assert_eq!(sc_to_be_bytes(&prod), one_be());
        }
        assert!(sc_is_zero(&sc_inv(&Scalar([0u64; 6]))));
    }

    #[test]
    fn add() {
        // (n - 1) + 1 = 0 mod n
        let mut n_minus_1 = N_BE;
        n_minus_1[47] -= 1;
        let sum = sc_add(
            &sc_from_be_bytes_reduced(&n_minus_1),
            &sc_from_be_bytes_reduced(&one_be()),
        );
        assert!(sc_is_zero(&sum));
    }
}
