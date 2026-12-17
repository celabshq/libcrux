//! # ECDSA
//!
//! A formally verified implementation of ECDSA on P-curves.
//!
//! P-256 and P-384 are supported.

#![no_std]
#![forbid(unsafe_code)]

mod der;
pub mod p256;
pub use der::DerSignature;
pub mod p384;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Error {
    InvalidInput,
    InvalidScalar,
    InvalidPoint,
    NoCompressedPoint,
    NoUnCompressedPoint,
    SigningError,
    InvalidSignature,
    RandError,
    UnsupportedHash,
    InvalidEncoding,
}

/// The hash algorithm used for signing or verifying.
pub type DigestAlgorithm = libcrux_sha2::Algorithm;

/// The number of iteration for rejection sampling.
#[cfg(feature = "rand")]
pub(crate) const RAND_LIMIT: usize = 100;
