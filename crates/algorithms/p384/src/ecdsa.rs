//! # P-384 ECDSA
//!
//! ECDSA signing and verification over pre-hashed messages, following
//! FIPS 186-5, Section 6.4.
//!
//! The message digest is passed in as `e = bits2int(H(m))`, i.e. as the
//! leftmost 384 bits of the hash, as a 48-byte big-endian integer. It is
//! reduced mod `n` internally. Hashing and truncation are left to the caller.
//!
//! Signing is secret-independent on a source code level: the nonce and
//! private key only enter the constant-time Montgomery ladder, fiat-crypto
//! scalar arithmetic and the constant-time divstep inversion. The only
//! branches are on the public values `r` and `s`.

use crate::{
    constants::{FP_NUM_BYTES, NIST_P384_CURVE_ORDER_BE_BYTES},
    curve::ProjectivePoint,
    ecdh::{private::PrivateKey, PublicKey},
    scalar::{sc_add, sc_from_be_bytes_reduced, sc_inv, sc_is_zero, sc_mul, sc_to_be_bytes},
    util::{be_bytes_lt, be_bytes_nonzero},
};
use libcrux_secrets::Zeroize;

/// Errors that can occur during P-384 ECDSA operations.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum EcdsaError {
    /// The nonce is zero or not less than the group order.
    InvalidNonce,
    /// The nonce produced `r = 0` or `s = 0`; sign again with a fresh nonce.
    SigningError,
    /// The signature is invalid.
    InvalidSignature,
}

/// Is `x` a scalar in `[1, n - 1]`?
#[inline]
fn is_valid_scalar(x: &[u8; FP_NUM_BYTES]) -> bool {
    core::hint::black_box(be_bytes_nonzero(x))
        & core::hint::black_box(be_bytes_lt(x, &NIST_P384_CURVE_ORDER_BE_BYTES))
}

/// Sign the pre-hashed message `digest` with `private_key`, using `nonce`
/// as the per-signature secret `k`.
///
/// `nonce` must be uniformly random (or derived deterministically as in
/// RFC 6979) and must never be reused.
///
/// Returns the signature `(r, s)` as big-endian bytes.
pub fn ecdsa_sign(
    digest: &[u8; FP_NUM_BYTES],
    private_key: &PrivateKey,
    nonce: &[u8; FP_NUM_BYTES],
) -> Result<([u8; FP_NUM_BYTES], [u8; FP_NUM_BYTES]), EcdsaError> {
    let valid_nonce = is_valid_scalar(nonce);
    // Declassification: Whether the nonce is valid is public.
    libcrux_secrets::mem_requests::ct_declassify(&valid_nonce);
    if !valid_nonce {
        return Err(EcdsaError::InvalidNonce);
    }

    // R = kG is never the point at infinity for 0 < k < n. The projective
    // coordinates of R leak information about k, so they are wiped.
    let mut r_projective = ProjectivePoint::generator().scalar_mul(nonce);
    let at_infinity = r_projective.is_point_at_infinity();
    // Declassification: The check never fails, so its outcome is public.
    libcrux_secrets::mem_requests::ct_declassify(&at_infinity);
    if at_infinity {
        r_projective.zeroize();
        return Err(EcdsaError::SigningError);
    }
    let mut r_point = r_projective.to_affine_non_inf();
    r_projective.zeroize();
    let r = sc_from_be_bytes_reduced(&r_point.x.to_be_bytes());
    r_point.zeroize();
    let r_is_zero = sc_is_zero(&r);
    // Declassification: `r` is part of the signature, so whether it is zero is public.
    libcrux_secrets::mem_requests::ct_declassify(&r_is_zero);
    if r_is_zero {
        return Err(EcdsaError::SigningError);
    }

    let e = sc_from_be_bytes_reduced(digest);
    let mut d = sc_from_be_bytes_reduced(&private_key.0);
    let mut k = sc_from_be_bytes_reduced(nonce);

    // s = k^-1 (e + r d)
    let mut k_inv = sc_inv(&k);
    let mut rd = sc_mul(&r, &d);
    let mut e_plus_rd = sc_add(&e, &rd);
    let s = sc_mul(&k_inv, &e_plus_rd);

    // Wipe everything derived from `d` or `k` before any return.
    d.zeroize();
    k.zeroize();
    k_inv.zeroize();
    rd.zeroize();
    e_plus_rd.zeroize();

    let s_is_zero = sc_is_zero(&s);
    // Declassification: `s` is part of the signature, so whether it is zero is public.
    libcrux_secrets::mem_requests::ct_declassify(&s_is_zero);
    if s_is_zero {
        return Err(EcdsaError::SigningError);
    }

    Ok((sc_to_be_bytes(&r), sc_to_be_bytes(&s)))
}

/// Verify the signature `(r, s)` on the pre-hashed message `digest` with
/// `public_key`.
///
/// `r` and `s` are big-endian bytes.
pub fn ecdsa_verify(
    digest: &[u8; FP_NUM_BYTES],
    public_key: &PublicKey,
    r: &[u8; FP_NUM_BYTES],
    s: &[u8; FP_NUM_BYTES],
) -> Result<(), EcdsaError> {
    // XXX: Optimization potential in using non-ct arithmetic and
    // avoiding some unnecessary reductions.
    if !(is_valid_scalar(r) && is_valid_scalar(s)) {
        return Err(EcdsaError::InvalidSignature);
    }

    let e = sc_from_be_bytes_reduced(digest);
    let r_sc = sc_from_be_bytes_reduced(r);
    let w = sc_inv(&sc_from_be_bytes_reduced(s));
    let u1 = sc_to_be_bytes(&sc_mul(&e, &w));
    let u2 = sc_to_be_bytes(&sc_mul(&r_sc, &w));

    // X = u1 G + u2 Q
    let q = ProjectivePoint::from(public_key.0);
    let x_point = ProjectivePoint::generator()
        .scalar_mul(&u1)
        .add(&q.scalar_mul(&u2))
        .to_affine()
        .ok_or(EcdsaError::InvalidSignature)?;

    let v = sc_to_be_bytes(&sc_from_be_bytes_reduced(&x_point.x.to_be_bytes()));
    if v == *r {
        Ok(())
    } else {
        Err(EcdsaError::InvalidSignature)
    }
}
