//! # P-384 ECDH
//!
//! This module provides ECDH operations over the mathematical objects
//! defined in [`curve`].
//!
//! Public keys are validated on deserialization and then stored in affine
//! coordinates to ensure we can never have the point at infinity for a
//! public key. Validity requirements for public keys are:
//! 0. Their encoding is either
//!
//! - SEC1 uncompressed: 97 bytes where the byte at index 0 is `0x04`
//!   and the bytes at indices 1..49 and 49..97 encode the affine X and Y
//!   coordinates of the public key in big-endian byte order, in
//!   particular the encoded coordinates are less than the P-384 field
//!   modulus, or
//! - SEC1 compressed: 49 bytes where the byte at index 0 is either
//!   `0x02` or `0x03` and the bytes at indices 1..49 encode the affine X
//!   coordinate of the public key in big-endian byte order, in
//!   particular the encoded coordinate is less than the P-384 field modulus.
//! 1. The encoded coordinates correspond to a valid public key, in
//!    particular
//!    - The encoded or reconstructed point coordinates correspond to a
//!      point on the P-384. We enforce this by either validating the curve
//!      equation if both coordinates are given or it holds by
//!      construction if a valid Y coordinate can be reconstructed from
//!      the X coordinate and the parity of Y encoded in the first byte of
//!      the compressed encoding.
//!    - They do not represent the point at infinity O. This holds by
//!      construction for deserialized points, since the point at infinity
//!      cannot be represented in affine coordinates.
//!
//! Private keys are stored as big endian byte arrays, instead of
//! converting them to the internal field element type. This makes avoids
//! unnecessary conversions before scalar multiplication. Validity
//! requirements for private keys are:
//! 0. They are field elements encoded as 48-byte big-endian arrays.
//! 1. They are non-zero.
//! 2. They are strictly less than the curve order.
//!
//!These requirements are checked on deserialization.
//!
//! When a public key is derived from a valid private key it is done by
//! scalar multiplication of the generator G with private key, after which
//! the result in projective coordinates is transformed into affine
//! coordinates. This is always possible, since P-384 is of prime order
//! and therefore we know that we can only have kG = O, iff k is the group
//! order which would make it an invalid private key.
//!
//! Shared secrets are the result of a scalar multiplication between a
//! valid public key and a valid private key. We don't need to worry about
//! the shared secret being the point at infinity, since if we have kP = O
//! for some scalar k and point P, it must either hold that k = 0, which
//! would make k an invalid private key or P = 0, which would make P an
//! invalid public key.
use crate::{
    constants::{COMPRESSED_POINT_LEN, FP_NUM_BYTES, UNCOMPRESSED_POINT_LEN},
    curve::{affine::AffinePoint, ProjectivePoint},
    EcdhError as Error,
};

pub(crate) mod private;

use libcrux_secrets::Zeroize;
use private::PrivateKey;

/// A P-384 shared secret.
///
/// The shared secret is wiped when it is dropped.
pub struct SharedSecret([u8; FP_NUM_BYTES]);

impl Drop for SharedSecret {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

impl AsRef<[u8; FP_NUM_BYTES]> for SharedSecret {
    fn as_ref(&self) -> &[u8; FP_NUM_BYTES] {
        &self.0
    }
}

/// An ECDH public key.
#[derive(Clone, Copy)]
pub struct PublicKey(pub(crate) AffinePoint);

impl PublicKey {
    /// Derives an ECDH shared secret from the public key and a scalar.
    ///
    /// Returns [`Error::InvalidPublicKey`] if the result is the point at infinity. That cannot
    /// happen for a valid public key and private key; the check guards against a fault in the
    /// curve arithmetic.
    pub fn ecdh(&self, private_key: &PrivateKey) -> Result<SharedSecret, Error> {
        let pk_projective = ProjectivePoint::from(self.0);

        // This can never be the point at infinity, since the public
        // key is not the point at infinity and the private key is a
        // non-zero scalar less than the group order.
        let mut ecdh_projective = pk_projective.scalar_mul(&private_key.0);
        let at_infinity = ecdh_projective.is_point_at_infinity();
        // The check never fails, so its outcome is public. Declassify it for the valgrind CT test.
        libcrux_secrets::mem_requests::ct_declassify(&at_infinity);
        if at_infinity {
            ecdh_projective.zeroize();
            return Err(Error::InvalidPublicKey);
        }

        let mut ecdh_affine = ecdh_projective.to_affine_non_inf();
        let shared_secret = SharedSecret(ecdh_affine.x.to_be_bytes());

        ecdh_projective.zeroize();
        ecdh_affine.zeroize();

        Ok(shared_secret)
    }
    /// Read the SEC1 uncompressed encoding of a public key from the input
    /// buffer.
    ///
    /// Returns an error if the buffer does not contain a valid encoding of a
    /// point on P-384.
    pub fn from_uncompressed(uncompressed_bytes: &[u8]) -> Result<Self, Error> {
        let p_affine = AffinePoint::from_uncompressed(uncompressed_bytes)
            .map_err(|_| Error::InvalidPublicKey)?;

        if p_affine.validate() {
            Ok(Self(p_affine))
        } else {
            Err(Error::InvalidPublicKey)
        }
    }

    /// Read the SEC1 compressed encoding of a public key from the input
    /// buffer.
    ///
    /// Returns an error if the buffer does not contain a valid encoding of a
    /// point on P-384.
    pub fn from_compressed(compressed_bytes: &[u8]) -> Result<Self, Error> {
        let p_affine =
            AffinePoint::from_compressed(compressed_bytes).map_err(|_| Error::InvalidPublicKey)?;

        Ok(Self(p_affine))
    }

    /// Write the SEC1 uncompressed encoding of the public key into the
    /// provided buffer `out`.
    pub fn to_uncompressed(self, out: &mut [u8; UNCOMPRESSED_POINT_LEN]) {
        self.0.to_uncompressed(out);
    }

    /// Write the SEC1 compressed encoding of the public key into the provided
    /// buffer `out`.
    pub fn to_compressed(self, out: &mut [u8; COMPRESSED_POINT_LEN]) {
        self.0.to_compressed(out);
    }
}

impl TryFrom<&[u8]> for PublicKey {
    type Error = Error;

    /// Attempt decoding if input length matches either compressed or
    /// uncompressed encoding lengths.
    fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
        match value.len() {
            COMPRESSED_POINT_LEN => Self::from_compressed(value),
            UNCOMPRESSED_POINT_LEN => Self::from_uncompressed(value),
            _ => Err(Error::InvalidPublicKey),
        }
    }
}

impl TryFrom<&PrivateKey> for PublicKey {
    type Error = Error;

    /// For a given private key `x`, the corresponding public key is
    /// `xG`, where `G` is the group generator.
    ///
    /// Returns [`Error::InvalidPrivateKey`] if the result is the point at infinity. That cannot
    /// happen for a valid private key; the check guards against a fault in the curve arithmetic.
    fn try_from(value: &PrivateKey) -> Result<Self, Self::Error> {
        // This can never be the point at infinity, since the
        // generator is not the point at infinity, and the private
        // key is a non-zero scalar less than the group order.
        let pk_projective = ProjectivePoint::generator().scalar_mul(&value.0);

        let at_infinity = pk_projective.is_point_at_infinity();
        // The check never fails, so its outcome is public. Declassify it for the valgrind CT test.
        libcrux_secrets::mem_requests::ct_declassify(&at_infinity);
        if at_infinity {
            return Err(Error::InvalidPrivateKey);
        }
        Ok(Self(pk_projective.to_affine_non_inf()))
    }
}

#[cfg(test)]
#[allow(unsafe_code)]
mod zeroize_tests {
    use super::*;
    use core::mem::{size_of, ManuallyDrop};
    use libcrux_secrets::testing::wiped_on_drop;

    // `wiped_on_drop` reads every byte, so the types must not contain padding
    // (reading padding is undefined behaviour).
    const _: () = assert!(size_of::<PrivateKey>() == FP_NUM_BYTES);
    const _: () = assert!(size_of::<SharedSecret>() == FP_NUM_BYTES);

    #[test]
    fn keys_and_shared_secrets_are_wiped_on_drop() {
        if !libcrux_secrets::ZEROIZATION_ENABLED {
            return;
        }
        let sk = PrivateKey::try_from(&[0x42u8; FP_NUM_BYTES][..]).unwrap();
        let pk = PublicKey::try_from(&sk).unwrap();
        let mut ss = ManuallyDrop::new(pk.ecdh(&sk).unwrap());
        let mut sk = ManuallyDrop::new(sk);

        // SAFETY: `ManuallyDrop` never drops the values itself.
        unsafe {
            assert!(wiped_on_drop::<PrivateKey>(&mut *sk));
            assert!(wiped_on_drop::<SharedSecret>(&mut *ss));
        }
    }
}
