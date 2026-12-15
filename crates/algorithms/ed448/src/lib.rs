//! Ed448 and Ed448ph signatures (RFC 8032).
#![no_std]
#![allow(clippy::needless_range_loop, clippy::manual_memcpy)]

#[cfg(feature = "codec")]
extern crate std;

#[cfg(feature = "codec")]
use std::format;

#[cfg(feature = "codec")]
use tls_codec::{TlsDeserialize, TlsSerialize, TlsSize};

use libcrux_secrets::{Classify, Declassify, DeclassifyRef, U8};
use libcrux_sha3::portable::incremental::{Shake256Xof, Xof};

mod edwards;
use libcrux_curve448::scalar;

/// Length of signing keys (secret seeds).
pub const SIGNING_KEY_LEN: usize = 57;
/// Length of verification keys (encoded points).
pub const VERIFICATION_KEY_LEN: usize = 57;
/// Length of signatures.
pub const SIGNATURE_LEN: usize = 114;
/// Maximum length of the context string.
pub const MAX_CONTEXT_LEN: usize = 255;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    InvalidSignature,
    KeyGen,
    ContextTooLong,
}

/// An Ed448 verification key
#[derive(Clone, Copy)]
#[cfg_attr(feature = "codec", derive(TlsSerialize, TlsDeserialize, TlsSize))]
pub struct VerificationKey {
    value: [u8; VERIFICATION_KEY_LEN],
}

impl Default for VerificationKey {
    fn default() -> Self {
        Self {
            value: [0u8; VERIFICATION_KEY_LEN],
        }
    }
}

impl VerificationKey {
    /// Get the raw bytes
    pub fn into_bytes(self) -> [u8; VERIFICATION_KEY_LEN] {
        self.value
    }

    /// Build a new verification key
    pub fn from_bytes(value: [u8; VERIFICATION_KEY_LEN]) -> Self {
        Self { value }
    }
}

impl AsRef<[u8; VERIFICATION_KEY_LEN]> for VerificationKey {
    fn as_ref(&self) -> &[u8; VERIFICATION_KEY_LEN] {
        &self.value
    }
}

/// An Ed448 signing key
pub struct SigningKey {
    value: [U8; SIGNING_KEY_LEN],
}

impl Default for SigningKey {
    fn default() -> Self {
        Self {
            value: [0u8; SIGNING_KEY_LEN].classify(),
        }
    }
}

impl SigningKey {
    /// Get the raw bytes
    pub fn into_bytes(self) -> [U8; SIGNING_KEY_LEN] {
        self.value
    }

    /// Build a new signing key
    pub fn from_bytes(value: [U8; SIGNING_KEY_LEN]) -> Self {
        Self { value }
    }
}

impl AsRef<[U8; SIGNING_KEY_LEN]> for SigningKey {
    fn as_ref(&self) -> &[U8; SIGNING_KEY_LEN] {
        &self.value
    }
}

/// SHAKE256(dom4(phflag, context) || a || b || c, 114).
fn hash(phflag: u8, context: &[u8], a: &[u8], b: &[u8], c: &[u8]) -> [u8; 114] {
    let mut xof = Shake256Xof::new();
    xof.absorb(b"SigEd448");
    xof.absorb(&[phflag, context.len() as u8]);
    xof.absorb(context);
    xof.absorb(a);
    xof.absorb(b);
    xof.absorb(c);
    xof.absorb_final(&[]);
    let mut out = [0u8; 114];
    xof.squeeze(&mut out);
    out
}

/// Expand a secret key into the (reduced) secret scalar and the nonce prefix.
fn expand(sk: &[U8; SIGNING_KEY_LEN]) -> (scalar::Scalar, [U8; 57]) {
    let mut xof = Shake256Xof::new();
    // libcrux-sha3 takes public bytes; it is trusted to process them in constant time.
    xof.absorb_final(sk.declassify_ref());
    let mut h = [0u8; 114];
    xof.squeeze(&mut h);
    let mut h = h.classify();
    h[0] &= 0xfcu8;
    h[55] |= 0x80u8;
    h[56] = 0u8.classify();
    // [s]B = [s mod L]B because B has order L.
    let s = scalar::reduce_bytes(&h, 57);
    let mut prefix = [0u8; 57].classify();
    for i in 0..57 {
        prefix[i] = h[57 + i];
    }
    (s, prefix)
}

/// Compute the public key for the given secret key.
pub fn secret_to_public(pk: &mut [u8; VERIFICATION_KEY_LEN], sk: &[U8; SIGNING_KEY_LEN]) {
    let (s, _) = expand(sk);
    // The public key is public by definition.
    *pk = edwards::encode(&edwards::scalar_mul(&s, &edwards::base_point())).declassify();
}

fn sign_inner(
    phflag: u8,
    message: &[u8],
    sk: &[U8; SIGNING_KEY_LEN],
    context: &[u8],
) -> Result<[u8; SIGNATURE_LEN], Error> {
    if context.len() > MAX_CONTEXT_LEN {
        return Err(Error::ContextTooLong);
    }
    let (s, prefix) = expand(sk);
    let base = edwards::base_point();
    // A and R are public: the public key and the first half of the signature.
    let a = edwards::encode(&edwards::scalar_mul(&s, &base)).declassify();

    // libcrux-sha3 takes public bytes; it is trusted to process the secret prefix in constant
    // time. The hash output is the secret nonce r.
    let r = scalar::reduce_bytes(
        &hash(phflag, context, prefix.declassify_ref(), message, &[]).classify(),
        114,
    );
    let big_r = edwards::encode(&edwards::scalar_mul(&r, &base)).declassify();
    let k = scalar::reduce_bytes(&hash(phflag, context, &big_r, &a, message).classify(), 114);
    let big_s = scalar::add(&r, &scalar::mul(&k, &s));
    // S is the second half of the signature.
    let s_bytes = scalar::to_bytes(&big_s).declassify();

    let mut sig = [0u8; SIGNATURE_LEN];
    for i in 0..57 {
        sig[i] = big_r[i];
        sig[57 + i] = s_bytes[i];
    }
    Ok(sig)
}

fn verify_inner(
    phflag: u8,
    message: &[u8],
    pk: &[u8; VERIFICATION_KEY_LEN],
    signature: &[u8; SIGNATURE_LEN],
    context: &[u8],
) -> Result<(), Error> {
    if context.len() > MAX_CONTEXT_LEN {
        return Err(Error::ContextTooLong);
    }
    let mut r_bytes = [0u8; 57];
    let mut s_bytes = [0u8; 57];
    for i in 0..57 {
        r_bytes[i] = signature[i];
        s_bytes[i] = signature[57 + i];
    }

    let (a_ok, a) = edwards::decode(pk);
    let (r_ok, r) = edwards::decode(&r_bytes);
    let (s_ok, s) = scalar::from_canonical_bytes(&s_bytes.classify());
    if !(a_ok && r_ok && s_ok) {
        return Err(Error::InvalidSignature);
    }

    let k = scalar::reduce_bytes(
        &hash(phflag, context, &r_bytes, pk, message).classify(),
        114,
    );
    let lhs = edwards::scalar_mul(&s, &edwards::base_point());
    let rhs = edwards::add(&r, &edwards::scalar_mul(&k, &a));
    if edwards::equal(&lhs, &rhs) {
        Ok(())
    } else {
        Err(Error::InvalidSignature)
    }
}

fn prehash(message: &[u8]) -> [u8; 64] {
    let mut xof = Shake256Xof::new();
    xof.absorb_final(message);
    let mut out = [0u8; 64];
    xof.squeeze(&mut out);
    out
}

/// Ed448 signature of `payload` with the given `context` (at most 255 bytes, may be empty).
pub fn sign(
    payload: &[u8],
    private_key: &[U8; SIGNING_KEY_LEN],
    context: &[u8],
) -> Result<[u8; SIGNATURE_LEN], Error> {
    sign_inner(0, payload, private_key, context)
}

/// Verify an Ed448 signature.
pub fn verify(
    payload: &[u8],
    public_key: &[u8; VERIFICATION_KEY_LEN],
    signature: &[u8; SIGNATURE_LEN],
    context: &[u8],
) -> Result<(), Error> {
    verify_inner(0, payload, public_key, signature, context)
}

/// Ed448ph signature: `payload` is hashed with SHAKE256 (64 bytes) before signing.
pub fn sign_ph(
    payload: &[u8],
    private_key: &[U8; SIGNING_KEY_LEN],
    context: &[u8],
) -> Result<[u8; SIGNATURE_LEN], Error> {
    sign_inner(1, &prehash(payload), private_key, context)
}

/// Verify an Ed448ph signature.
pub fn verify_ph(
    payload: &[u8],
    public_key: &[u8; VERIFICATION_KEY_LEN],
    signature: &[u8; SIGNATURE_LEN],
    context: &[u8],
) -> Result<(), Error> {
    verify_inner(1, &prehash(payload), public_key, signature, context)
}

#[cfg(feature = "rand")]
pub fn generate_key_pair(
    rng: &mut impl rand_core::TryCryptoRng,
) -> Result<(SigningKey, VerificationKey), Error> {
    const LIMIT: usize = 100;
    let mut sk = [0u8; SIGNING_KEY_LEN].classify();
    let mut pk = [0u8; VERIFICATION_KEY_LEN];

    let mut found = false;
    for _ in 0..LIMIT {
        let mut bytes = [0u8; SIGNING_KEY_LEN];
        rng.try_fill_bytes(&mut bytes).map_err(|_| Error::KeyGen)?;
        sk = bytes.classify();

        // We don't want a 0 key. Whether the key is zero is public: such a key is rejected.
        let mut acc = 0u8.classify();
        for i in 0..SIGNING_KEY_LEN {
            acc |= sk[i];
        }
        libcrux_secrets::mem_requests::ct_declassify(&acc);
        if acc.declassify() == 0 {
            continue;
        }

        found = true;
        break;
    }

    if !found {
        return Err(Error::KeyGen);
    }

    secret_to_public(&mut pk, &sk);

    Ok((SigningKey { value: sk }, VerificationKey { value: pk }))
}
