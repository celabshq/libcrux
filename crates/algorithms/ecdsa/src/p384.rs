//! ECDSA on P-384

use libcrux_p384::{ecdsa_sign, ecdsa_verify};
use libcrux_secrets::Zeroize;
use libcrux_sha2::{sha256, sha384, sha512};

use super::Error;
use crate::DigestAlgorithm;

/// The maximum length of a DER-encoded P-384 `ECDSA-Sig-Value`, as produced by
/// [`Signature::to_der`]: a 2-byte SEQUENCE header and two INTEGERs of at
/// most 2 (tag + length) + 1 (sign byte) + 48 (content) bytes each.
pub const DER_SIGNATURE_MAX_LEN: usize = 104;

/// A DER-encoded P-384 `ECDSA-Sig-Value`.
pub type DerSignature = crate::DerSignature<DER_SIGNATURE_MAX_LEN>;

/// A P-384 Signature
#[derive(Clone)]
pub struct Signature {
    r: [u8; 48],
    s: [u8; 48],
}

// `[u8; 48]` has no `Default`, so this cannot be derived.
impl Default for Signature {
    fn default() -> Self {
        Self {
            r: [0; 48],
            s: [0; 48],
        }
    }
}

/// An ECDSA P-384 nonce
///
/// The nonce is wiped when it is dropped.
pub struct Nonce([u8; 48]);

impl Drop for Nonce {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

/// An ECDSA P-384 private key
pub struct PrivateKey(libcrux_p384::PrivateKey);

/// An ECDSA P-384 public key
#[derive(Clone, Copy)]
pub struct PublicKey {
    /// The concatenation `X || Y` of the affine coordinates.
    raw: [u8; 96],
    key: libcrux_p384::PublicKey,
}

impl core::fmt::Debug for PublicKey {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("PublicKey").field(&self.raw).finish()
    }
}

mod conversions {
    use super::*;
    use crate::der::{der_to_raw, raw_to_der};

    impl Signature {
        /// Generate a signature from the raw values r and s.
        pub fn from_raw(r: [u8; 48], s: [u8; 48]) -> Self {
            Self { r, s }
        }

        /// Generate a signature from the raw values r || s.
        pub fn from_bytes(signature_bytes: [u8; 96]) -> Self {
            let mut r = [0u8; 48];
            let mut s = [0u8; 48];
            r.copy_from_slice(&signature_bytes[0..48]);
            s.copy_from_slice(&signature_bytes[48..96]);
            Self { r, s }
        }

        /// Get the signature as the two raw 48 bytes `(r, s)`.
        pub fn as_bytes(&self) -> (&[u8; 48], &[u8; 48]) {
            (&self.r, &self.s)
        }

        /// Encode this signature as a DER `ECDSA-Sig-Value`.
        ///
        /// The result derefs to the encoded bytes, which are never longer than
        /// [`DER_SIGNATURE_MAX_LEN`].
        ///
        /// ```
        /// use libcrux_ecdsa::p384::Signature;
        ///
        /// let signature = Signature::from_raw([0x01; 48], [0x80; 48]);
        /// let der = signature.to_der();
        ///
        /// // SEQUENCE, then `r` (no sign byte) and `s` (high bit set, so padded).
        /// assert_eq!(der[0], 0x30);
        /// assert_eq!(Signature::from_der(&der).unwrap().as_bytes(), signature.as_bytes());
        /// ```
        pub fn to_der(&self) -> DerSignature {
            raw_to_der(&self.r, &self.s)
        }

        /// Decode a signature from a DER `ECDSA-Sig-Value`.
        ///
        /// Returns [`Error::InvalidEncoding`] if `der` is not a well-formed
        /// P-384 `ECDSA-Sig-Value`.
        pub fn from_der(der: &[u8]) -> Result<Self, Error> {
            let (r, s) = der_to_raw(der).ok_or(Error::InvalidEncoding)?;
            Ok(Self { r, s })
        }
    }

    impl TryFrom<&[u8; 48]> for Nonce {
        type Error = Error;

        fn try_from(value: &[u8; 48]) -> Result<Self, Self::Error> {
            validate_scalar_(value).map(|_| Self(*value))
        }
    }

    impl TryFrom<&[u8; 48]> for PrivateKey {
        type Error = Error;

        fn try_from(value: &[u8; 48]) -> Result<Self, Self::Error> {
            validate_private_key_slice(value)
        }
    }

    impl TryFrom<&[u8]> for PrivateKey {
        type Error = Error;

        fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
            validate_private_key_slice(value)
        }
    }

    impl AsRef<[u8]> for PrivateKey {
        fn as_ref(&self) -> &[u8] {
            self.0.as_ref()
        }
    }

    impl AsRef<[u8; 48]> for PrivateKey {
        fn as_ref(&self) -> &[u8; 48] {
            self.0.as_ref()
        }
    }

    impl PrivateKey {
        /// Compute the [`PublicKey`] corresponding to this [`PrivateKey`].
        ///
        /// A [`PrivateKey`] is always a nonzero scalar below the group order,
        /// so its public key is never the point at infinity, and this does not
        /// fail unless the curve arithmetic does. Same as
        /// `PublicKey::try_from(&private_key)`.
        pub fn public_key(&self) -> Result<PublicKey, Error> {
            PublicKey::try_from(self)
        }
    }

    impl TryFrom<&[u8; 96]> for PublicKey {
        type Error = Error;

        fn try_from(value: &[u8; 96]) -> Result<Self, Self::Error> {
            validate_pk(value)
        }
    }

    impl TryFrom<&[u8]> for PublicKey {
        type Error = Error;

        fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
            validate_pk(value)
        }
    }

    impl AsRef<[u8]> for PublicKey {
        fn as_ref(&self) -> &[u8] {
            &self.raw
        }
    }

    impl AsRef<[u8; 96]> for PublicKey {
        fn as_ref(&self) -> &[u8; 96] {
            &self.raw
        }
    }

    impl TryFrom<&PrivateKey> for PublicKey {
        type Error = Error;

        fn try_from(value: &PrivateKey) -> Result<Self, Self::Error> {
            libcrux_p384::PublicKey::try_from(&value.0)
                .map(public_key_from_key)
                .map_err(|_| Error::InvalidScalar)
        }
    }
}

/// Build a [`PublicKey`] from a validated P-384 public key.
fn public_key_from_key(key: libcrux_p384::PublicKey) -> PublicKey {
    let mut uncompressed = [0u8; 97];
    key.to_uncompressed(&mut uncompressed);
    let mut raw = [0u8; 96];
    raw.copy_from_slice(&uncompressed[1..97]);
    PublicKey { raw, key }
}

/// Parse an uncompressed P384 point (`0x04 || X || Y`, exactly 97 bytes) and
/// return the 96 byte array with the concatenation of X||Y.
///
/// Returns [`Error::NoUnCompressedPoint`] if `point` is not 97 bytes long and
/// [`Error::InvalidInput`] if it is not a valid point on the curve.
pub fn uncompressed_to_coordinates(point: &[u8]) -> Result<[u8; 96], Error> {
    if point.len() != 97 {
        return Err(Error::NoUnCompressedPoint);
    }
    libcrux_p384::PublicKey::from_uncompressed(point)
        .map(|key| public_key_from_key(key).raw)
        .map_err(|_| Error::InvalidInput)
}

/// Parse a compressed P384 point (`0x02 || X` or `0x03 || X`, exactly 49
/// bytes) and return the 96 byte array with the concatenation of `X` and `Y`.
///
/// Returns [`Error::NoCompressedPoint`] if `point` is not 49 bytes long and
/// [`Error::InvalidInput`] if it is not a valid point on the curve.
pub fn compressed_to_coordinates(point: &[u8]) -> Result<[u8; 96], Error> {
    if point.len() != 49 {
        return Err(Error::NoCompressedPoint);
    }
    libcrux_p384::PublicKey::from_compressed(point)
        .map(|key| public_key_from_key(key).raw)
        .map_err(|_| Error::InvalidInput)
}

/// Validate a P384 point, where `point` is a 96 byte array with the
/// concatenation of `X` and `Y`.
///
/// Returns [`Error::InvalidPoint`] if the `point` is not valid.
pub fn validate_point(point: &[u8]) -> Result<(), Error> {
    if point.len() != 96 {
        return Err(Error::InvalidPoint);
    }
    let mut uncompressed = [0x04u8; 97];
    uncompressed[1..97].copy_from_slice(point);
    libcrux_p384::PublicKey::from_uncompressed(&uncompressed)
        .map(|_| ())
        .map_err(|_| Error::InvalidPoint)
}

/// Validate a P384 secret key (scalar).
///
/// Returns [`Error::InvalidScalar`] if the `scalar` is not valid.
pub fn validate_scalar(scalar: &impl AsRef<[u8; 48]>) -> Result<(), Error> {
    validate_scalar_(scalar.as_ref())
}

/// Validate a P384 secret key (scalar), i.e. check that it is in `[1, n-1]`.
///
/// Returns [`Error::InvalidScalar`] if the `scalar` is not valid.
fn validate_scalar_(scalar: &[u8; 48]) -> Result<(), Error> {
    libcrux_p384::PrivateKey::try_from(scalar.as_slice())
        .map(|_| ())
        .map_err(|_| Error::InvalidScalar)
}

fn validate_private_key_slice(scalar: &[u8]) -> Result<PrivateKey, Error> {
    libcrux_p384::PrivateKey::try_from(scalar)
        .map(PrivateKey)
        .map_err(|_| Error::InvalidScalar)
}

/// Prepare the nonce for EcDSA and validate the key
#[cfg(feature = "rand")]
pub mod rand {
    use ::rand::TryCryptoRng;

    use super::*;
    use crate::RAND_LIMIT;

    /// Generate a random scalar for ECDSA.
    ///
    /// This can be a raw nonce or a private key.
    ///
    /// Use [`Nonce::random`] or [`PrivateKey::random`] to generate a nonce or
    /// a private key instead.
    pub fn random_scalar(rng: &mut impl TryCryptoRng) -> Result<[u8; 48], Error> {
        random_nonce(rng).map(|nonce| nonce.0)
    }

    /// Sample a valid scalar into a [`Nonce`], so that rejected candidates
    /// are wiped when it is dropped.
    fn random_nonce(rng: &mut impl TryCryptoRng) -> Result<Nonce, Error> {
        let mut nonce = Nonce([0u8; 48]);
        for _ in 0..RAND_LIMIT {
            rng.try_fill_bytes(&mut nonce.0)
                .map_err(|_| Error::RandError)?;

            // Make sure it's a valid nonce.
            if validate_scalar_(&nonce.0).is_ok() {
                return Ok(nonce);
            }
        }
        Err(Error::RandError)
    }

    impl Nonce {
        /// Generate a random nonce for ECDSA.
        pub fn random(rng: &mut impl TryCryptoRng) -> Result<Self, Error> {
            random_nonce(rng)
        }
    }

    impl PrivateKey {
        /// Generate a random [`PrivateKey`] for ECDSA.
        pub fn random(rng: &mut impl TryCryptoRng) -> Result<Self, Error> {
            let scalar = random_nonce(rng)?;
            validate_private_key_slice(&scalar.0)
        }
    }

    /// Generate a new ECDSA P-384 key pair.
    pub fn generate_key_pair(
        rng: &mut impl TryCryptoRng,
    ) -> Result<(PrivateKey, PublicKey), Error> {
        let private_key = PrivateKey::random(rng)?;
        let public_key = private_key.public_key()?;
        Ok((private_key, public_key))
    }

    /// Sign the `payload` with the `private_key`.
    pub fn sign(
        hash: DigestAlgorithm,
        payload: &[u8],
        private_key: &PrivateKey,
        rng: &mut impl TryCryptoRng,
    ) -> Result<Signature, Error> {
        let nonce = random_nonce(rng)?;

        super::_sign(hash, payload, private_key, &nonce)
    }
}

/// Hash the `payload` and convert the digest to a 48 byte big-endian
/// integer, i.e. `bits2int(H(payload))`.
///
/// Digests shorter than 384 bits are left-padded with zeros, longer ones
/// are truncated to their leftmost 384 bits.
fn digest(hash: DigestAlgorithm, payload: &[u8]) -> Result<[u8; 48], Error> {
    // The HACL SHA-2 implementation panics on payloads longer than `u32::MAX`.
    if payload.len() > u32::MAX as usize {
        return Err(Error::InvalidInput);
    }

    let mut e = [0u8; 48];
    match hash {
        DigestAlgorithm::Sha256 => e[16..48].copy_from_slice(&sha256(payload)),
        DigestAlgorithm::Sha384 => e = sha384(payload),
        DigestAlgorithm::Sha512 => e.copy_from_slice(&sha512(payload)[0..48]),
        DigestAlgorithm::Sha224 => return Err(Error::UnsupportedHash),
    }
    Ok(e)
}

/// Sign the `payload` with the `private_key` and `nonce`.
///
/// Returns an error if the `nonce` or `private_key` are invalid.
pub fn sign(
    hash: DigestAlgorithm,
    payload: &[u8],
    private_key: &PrivateKey,
    nonce: &Nonce,
) -> Result<Signature, Error> {
    _sign(hash, payload, private_key, nonce)
}

/// Internal sign
fn _sign(
    hash: DigestAlgorithm,
    payload: &[u8],
    private_key: &PrivateKey,
    nonce: &Nonce,
) -> Result<Signature, Error> {
    let e = digest(hash, payload)?;
    let (r, s) = ecdsa_sign(&e, &private_key.0, &nonce.0).map_err(|_| Error::SigningError)?;
    Ok(Signature { r, s })
}

/// Prepare the public key for EcDSA.
///
/// Accepts uncompressed (97 bytes), compressed (49 bytes) and raw `X
/// || Y` (96 bytes) encodings, distinguished by length.
///
/// Returns [`Error::InvalidPoint`] if `public_key` has any other length or
/// does not encode a point on the curve.
fn validate_pk(public_key: &[u8]) -> Result<PublicKey, Error> {
    let key = match public_key.len() {
        97 => libcrux_p384::PublicKey::from_uncompressed(public_key),
        49 => libcrux_p384::PublicKey::from_compressed(public_key),
        96 => {
            let mut uncompressed = [0x04u8; 97];
            uncompressed[1..97].copy_from_slice(public_key);
            libcrux_p384::PublicKey::from_uncompressed(&uncompressed)
        }
        _ => return Err(Error::InvalidPoint),
    }
    .map_err(|_| Error::InvalidPoint)?;

    Ok(public_key_from_key(key))
}

/// Verify the `payload` and `signature` with the `public_key`.
///
/// Return `()` or [`Error::InvalidSignature`].
pub fn verify(
    hash: DigestAlgorithm,
    payload: &[u8],
    signature: &Signature,
    public_key: &PublicKey,
) -> Result<(), Error> {
    let e = digest(hash, payload)?;
    ecdsa_verify(&e, &public_key.key, &signature.r, &signature.s)
        .map_err(|_| Error::InvalidSignature)
}
