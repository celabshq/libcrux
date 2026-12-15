//! # Curve448
//!
//! This crate implements elliptic-curve Diffie-Hellman (ECDH) based on Curve448, as specified in [RFC
//! 7748](https://www.rfc-editor.org/rfc/rfc7748.html).

#![no_std]
#![allow(clippy::needless_range_loop)]

#[doc(hidden)]
pub mod field;
mod ladder;
#[cfg(feature = "scalar")]
#[doc(hidden)]
pub mod scalar;

/// ECDH API traits.
pub mod ecdh_api;

use libcrux_secrets::{Classify, Declassify, U8};

/// The length of Curve448 secret keys.
pub const DK_LEN: usize = 56;

/// The length of Curve448 public keys.
pub const EK_LEN: usize = 56;

/// The length of Curve448 shared secrets.
pub const SS_LEN: usize = 56;

/// Opaque error type.
pub struct Error;

/// ECDH implementation.
pub struct X448;

/// Computes a public key from a secret key.
pub fn secret_to_public(pk: &mut [u8; EK_LEN], sk: &[U8; DK_LEN]) {
    // The public key is public by definition.
    *pk = ladder::x448(sk, &ladder::BASE_POINT.classify()).declassify();
}

/// Computes the scalar multiplication between the provided public and secret keys. Returns an
/// error if the result is 0 (RFC 7748, section 6.2).
pub fn ecdh(out: &mut [U8; SS_LEN], pk: &[u8; EK_LEN], sk: &[U8; DK_LEN]) -> Result<(), Error> {
    *out = ladder::x448(sk, &(*pk).classify());
    let mut acc = 0u8.classify();
    for i in 0..SS_LEN {
        acc |= out[i];
    }
    // Whether the shared secret is zero is public: the protocol aborts on it.
    libcrux_secrets::mem_requests::ct_declassify(&acc);
    if acc.declassify() == 0 {
        Err(Error)
    } else {
        Ok(())
    }
}

impl libcrux_traits::kem::arrayref::Kem<DK_LEN, EK_LEN, EK_LEN, SS_LEN, DK_LEN, DK_LEN> for X448 {
    fn keygen(
        ek: &mut [u8; DK_LEN],
        dk: &mut [U8; EK_LEN],
        rand: &[U8; DK_LEN],
    ) -> Result<(), libcrux_traits::kem::arrayref::KeyGenError> {
        *dk = *rand;
        clamp(dk);
        secret_to_public(ek, dk);
        Ok(())
    }

    fn encaps(
        ct: &mut [u8; EK_LEN],
        ss: &mut [U8; SS_LEN],
        ek: &[u8; EK_LEN],
        rand: &[U8; DK_LEN],
    ) -> Result<(), libcrux_traits::kem::arrayref::EncapsError> {
        let mut eph_dk = *rand;
        clamp(&mut eph_dk);
        secret_to_public(ct, &eph_dk);

        ecdh(ss, ek, &eph_dk).map_err(|_| libcrux_traits::kem::arrayref::EncapsError::Unknown)
    }

    fn decaps(
        ss: &mut [U8; SS_LEN],
        ct: &[u8; DK_LEN],
        dk: &[U8; EK_LEN],
    ) -> Result<(), libcrux_traits::kem::arrayref::DecapsError> {
        ecdh(ss, ct, dk).map_err(|_| libcrux_traits::kem::arrayref::DecapsError::Unknown)
    }
}

libcrux_traits::kem::slice::impl_trait!(X448 => EK_LEN, DK_LEN, EK_LEN, EK_LEN, DK_LEN, DK_LEN);

/// Clamp a scalar (RFC 7748, decodeScalar448).
pub fn clamp(scalar: &mut [U8; DK_LEN]) {
    scalar[0] &= 252u8;
    scalar[55] |= 128u8;
}

/// Test whether a scalar is already clamped, error indicating that it is not.
pub fn is_clamped(scalar: &[U8; DK_LEN]) -> Result<(), Error> {
    // Only the clamping bits are revealed, which are fixed for every valid key.
    let low = scalar[0] & 3u8;
    let high = scalar[55] & 128u8;
    libcrux_secrets::mem_requests::ct_declassify(&low);
    libcrux_secrets::mem_requests::ct_declassify(&high);
    let low = low.declassify();
    let high = high.declassify();
    if low != 0 || high != 128 {
        Err(Error)
    } else {
        Ok(())
    }
}
