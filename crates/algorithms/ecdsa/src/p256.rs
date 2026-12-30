//! ECDSA on P-256

use libcrux_p256::{
    compressed_to_raw, dh_initiator, ecdsa_sign_p256_sha2, ecdsa_sign_p256_sha384,
    ecdsa_sign_p256_sha512, ecdsa_verif_p256_sha2, ecdsa_verif_p256_sha384,
    ecdsa_verif_p256_sha512, uncompressed_to_raw, validate_private_key, validate_public_key,
};

use libcrux_secrets::Zeroize;

use super::Error;
use crate::DigestAlgorithm;

/// The maximum length of a DER-encoded P-256 `ECDSA-Sig-Value`, as produced by
/// [`Signature::to_der`]: a 2-byte SEQUENCE header and two INTEGERs of at
/// most 2 (tag + length) + 1 (sign byte) + 32 (content) bytes each.
pub const DER_SIGNATURE_MAX_LEN: usize = 72;

/// A DER-encoded P-256 `ECDSA-Sig-Value`.
pub type DerSignature = crate::DerSignature<DER_SIGNATURE_MAX_LEN>;

/// A P-256 Signature
#[derive(Clone, Default)]
pub struct Signature {
    r: [u8; 32],
    s: [u8; 32],
}

/// An ECDSA P-256 nonce
///
/// The nonce is wiped when it is dropped.
pub struct Nonce([u8; 32]);

impl Drop for Nonce {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

/// An ECDSA P-256 private key
pub struct PrivateKey([u8; 32]);

/// An ECDSA P-256 public key
#[derive(Debug)]
pub struct PublicKey(pub [u8; 64]);

mod conversions {
    use super::*;
    use crate::der::{der_to_raw, raw_to_der};

    impl Signature {
        /// Generate a signature from the raw values r and s.
        pub fn from_raw(r: [u8; 32], s: [u8; 32]) -> Self {
            Self { r, s }
        }

        /// Generate a signature from the raw values r || s.
        pub fn from_bytes(signature_bytes: [u8; 64]) -> Self {
            Self {
                r: signature_bytes[0..32].try_into().unwrap(),
                s: signature_bytes[32..].try_into().unwrap(),
            }
        }

        /// Get the signature as the two raw 32 bytes `(r, s)`.
        pub fn as_bytes(&self) -> (&[u8; 32], &[u8; 32]) {
            (&self.r, &self.s)
        }

        /// Encode this signature as a DER `ECDSA-Sig-Value`.
        ///
        /// The result derefs to the encoded bytes, which are never longer than
        /// [`DER_SIGNATURE_MAX_LEN`].
        ///
        /// ```
        /// use libcrux_ecdsa::p256::Signature;
        ///
        /// let signature = Signature::from_raw([0x01; 32], [0x80; 32]);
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
        /// P-256 `ECDSA-Sig-Value`.
        pub fn from_der(der: &[u8]) -> Result<Self, Error> {
            let (r, s) = der_to_raw(der).ok_or(Error::InvalidEncoding)?;
            Ok(Self { r, s })
        }
    }

    impl TryFrom<&[u8; 32]> for PrivateKey {
        type Error = Error;

        fn try_from(value: &[u8; 32]) -> Result<Self, Self::Error> {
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
            &self.0
        }
    }

    impl AsRef<[u8; 32]> for PrivateKey {
        fn as_ref(&self) -> &[u8; 32] {
            &self.0
        }
    }

    impl PrivateKey {
        /// Compute the [`PublicKey`] corresponding to this [`PrivateKey`].
        pub fn public_key(&self) -> Result<PublicKey, Error> {
            let mut public_key = [0u8; 64];
            let valid = dh_initiator(&mut public_key, &self.0);
            // Whether the private key is valid is public. Declassify it for the valgrind CT test.
            libcrux_secrets::mem_requests::ct_declassify(&valid);
            if valid {
                Ok(PublicKey(public_key))
            } else {
                Err(Error::InvalidScalar)
            }
        }
    }

    impl TryFrom<&[u8; 64]> for PublicKey {
        type Error = Error;

        fn try_from(value: &[u8; 64]) -> Result<Self, Self::Error> {
            validate_raw_pk(*value)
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
            &self.0
        }
    }

    impl AsRef<[u8; 64]> for PublicKey {
        fn as_ref(&self) -> &[u8; 64] {
            &self.0
        }
    }
}

/// Parse an uncompressed P256 point (`0x04 || X || Y`, 65 bytes) and return the
/// 64 byte array with the concatenation of X||Y
pub fn uncompressed_to_coordinates(point: &[u8]) -> Result<[u8; 64], Error> {
    let mut concat_point = [0u8; 64];
    if point.len() == 65 {
        if uncompressed_to_raw(point, &mut concat_point) {
            Ok(concat_point)
        } else {
            Err(Error::InvalidInput)
        }
    } else {
        Err(Error::NoCompressedPoint)
    }
}

/// Parse a compressed P256 point (`0x02 || X` or `0x03 || X`, 33 bytes) and
/// return the 64 byte array with the concatenation of `X` and `Y`.
pub fn compressed_to_coordinates(point: &[u8]) -> Result<[u8; 64], Error> {
    let mut concat_point = [0u8; 64];
    if point.len() == 33 {
        if compressed_to_raw(point, &mut concat_point) {
            Ok(concat_point)
        } else {
            Err(Error::InvalidInput)
        }
    } else {
        Err(Error::NoUnCompressedPoint)
    }
}

/// Validate a P256 point, where `point` is a 64 byte array with the
/// concatenation of `X` and `Y`.
///
/// Returns [`Error::InvalidPoint`] if the `point` is not valid.
pub fn validate_point(point: &[u8]) -> Result<(), Error> {
    if validate_public_key(point) {
        Ok(())
    } else {
        Err(Error::InvalidPoint)
    }
}

/// Validate a P256 secret key (scalar).
///
/// Returns [`Error::InvalidScalar`] if the `scalar` is not valid.
pub fn validate_scalar(scalar: &impl AsRef<[u8; 32]>) -> Result<(), Error> {
    validate_scalar_(scalar.as_ref())
}

/// Validate a P256 secret key (scalar).
///
/// Returns [`Error::InvalidScalar`] if the `scalar` is not valid.
fn validate_scalar_(scalar: &[u8; 32]) -> Result<(), Error> {
    // Ensure that the key is in range  [1, p-1]
    let valid = validate_private_key(scalar.as_ref());
    // Whether the scalar is valid is public: an invalid private key is rejected, and an invalid
    // nonce is resampled. Declassify it for the valgrind CT test.
    libcrux_secrets::mem_requests::ct_declassify(&valid);
    if valid {
        Ok(())
    } else {
        Err(Error::InvalidScalar)
    }
}

/// Validate a P256 secret key or nonce (scalar).
///
/// For inputs longer than 32 bytes, considers only the trailing 32
/// bytes. For inputs shorter than 32 bytes, the input is zero-padded
/// to 32 bytes. Returns an error on an empty slice input.
fn validate_scalar_slice(scalar: &[u8]) -> Result<[u8; 32], Error> {
    if scalar.is_empty() {
        return Err(Error::InvalidScalar);
    }

    let mut private = [0u8; 32];
    // Force the length of `sk` to 32 bytes.
    let sk_len = if scalar.len() >= 32 { 32 } else { scalar.len() };
    for i in 0..sk_len {
        private[31 - i] = scalar[scalar.len() - 1 - i];
    }

    validate_scalar_(&private).map(|_| private)
}

fn validate_private_key_slice(scalar: &[u8]) -> Result<PrivateKey, Error> {
    validate_scalar_slice(scalar).map(|a| PrivateKey(a))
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
    pub fn random_scalar(rng: &mut impl TryCryptoRng) -> Result<[u8; 32], Error> {
        random_nonce(rng).map(|nonce| nonce.0)
    }

    /// Sample a valid scalar into a [`Nonce`], so that rejected candidates
    /// are wiped when it is dropped.
    fn random_nonce(rng: &mut impl TryCryptoRng) -> Result<Nonce, Error> {
        let mut nonce = Nonce([0u8; 32]);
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
            Ok(PrivateKey(scalar.0))
        }
    }

    /// Generate a new ECDSA P-256 key pair.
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
        let nonce = Nonce::random(rng)?;

        super::_sign(hash, payload, private_key, &nonce)
    }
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
    let mut signature = [0u8; 64];
    let len = u32_len(payload)?;

    let success = match hash {
        DigestAlgorithm::Sha256 => {
            ecdsa_sign_p256_sha2(&mut signature, len, payload, private_key.as_ref(), &nonce.0)
        }
        DigestAlgorithm::Sha384 => {
            ecdsa_sign_p256_sha384(&mut signature, len, payload, private_key.as_ref(), &nonce.0)
        }
        DigestAlgorithm::Sha512 => {
            ecdsa_sign_p256_sha512(&mut signature, len, payload, private_key.as_ref(), &nonce.0)
        }
        libcrux_sha2::Algorithm::Sha224 => return Err(Error::UnsupportedHash),
    };

    // Whether signing succeeded is public. Declassify it for the valgrind CT test.
    libcrux_secrets::mem_requests::ct_declassify(&success);
    if !success {
        return Err(Error::SigningError);
    }

    Ok(Signature {
        r: signature[..32]
            .try_into()
            .map_err(|_| Error::SigningError)?,
        s: signature[32..]
            .try_into()
            .map_err(|_| Error::SigningError)?,
    })
}

fn u32_len(bytes: &[u8]) -> Result<u32, Error> {
    if bytes.len() > u32::MAX as usize {
        return Err(Error::InvalidInput);
    } else {
        Ok(bytes.len() as u32)
    }
}

/// Prepare the public key for EcDSA
fn validate_pk(public_key: &[u8]) -> Result<PublicKey, Error> {
    if public_key.is_empty() {
        return Err(Error::SigningError);
    }

    // Parse the public key.
    let pk = match public_key.len() {
        65 => uncompressed_to_coordinates(public_key),
        33 => compressed_to_coordinates(public_key),
        64 => public_key.try_into().map_err(|_| Error::InvalidInput),
        _ => Err(Error::InvalidInput),
    }
    .map_err(|_| Error::InvalidSignature)?;

    validate_raw_pk(pk)
}

/// Validate a public key given as the concatenation `X || Y`.
fn validate_raw_pk(pk: [u8; 64]) -> Result<PublicKey, Error> {
    let pk = PublicKey(pk);
    validate_point(&pk.0).map(|_| pk)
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
    let len = u32_len(payload)?;

    let success = match hash {
        libcrux_sha2::Algorithm::Sha256 => {
            ecdsa_verif_p256_sha2(len, payload, &public_key.0, &signature.r, &signature.s)
        }
        libcrux_sha2::Algorithm::Sha384 => {
            ecdsa_verif_p256_sha384(len, payload, &public_key.0, &signature.r, &signature.s)
        }
        libcrux_sha2::Algorithm::Sha512 => {
            ecdsa_verif_p256_sha512(len, payload, &public_key.0, &signature.r, &signature.s)
        }
        libcrux_sha2::Algorithm::Sha224 => return Err(Error::UnsupportedHash),
    };

    if success {
        Ok(())
    } else {
        Err(Error::InvalidSignature)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nonce_has_drop_glue() {
        // The crate enforces `#![forbid(unsafe_code)]`, so post-drop raw memory
        // cannot be read directly here; verify that `Nonce` carries custom drop glue
        // (unlike bare `[u8; 32]`) and exercises `Drop` cleanly.
        assert!(core::mem::needs_drop::<Nonce>());
        assert!(!core::mem::needs_drop::<[u8; 32]>());
        let nonce = Nonce([0x42u8; 32]);
        drop(nonce);
    }

    #[cfg(feature = "rand")]
    #[test]
    fn random_nonce_retries_rejected_candidate() {
        use ::rand::{TryCryptoRng, TryRng};

        struct ScriptedRng {
            step: usize,
        }

        impl TryCryptoRng for ScriptedRng {}

        impl TryRng for ScriptedRng {
            type Error = core::convert::Infallible;

            fn try_next_u32(&mut self) -> Result<u32, Self::Error> {
                Ok(0)
            }

            fn try_next_u64(&mut self) -> Result<u64, Self::Error> {
                Ok(0)
            }

            fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), Self::Error> {
                self.step += 1;
                if self.step == 1 {
                    // Invalid scalar (all zero), must be rejected and resampled.
                    dest.fill(0x00);
                } else {
                    // Valid non-zero scalar < n.
                    dest.fill(0x11);
                }
                Ok(())
            }
        }

        let mut rng = ScriptedRng { step: 0 };
        let nonce = Nonce::random(&mut rng).unwrap();
        assert_eq!(rng.step, 2);
        assert_eq!(nonce.0, [0x11u8; 32]);
    }
}
