//! Wycheproof ECDSA P-256 and P-384 known answer tests.
//!
//! Signatures in the main test vectors are DER-encoded, so every case also
//! exercises `Signature::from_der` and, for anything that decodes,
//! `Signature::to_der`. The P1363 vectors carry raw `r || s` signatures and
//! exercise `Signature::from_bytes` and the range checks in verification
//! without the DER codec in between.

use libcrux_ecdsa::{p256, p384, DigestAlgorithm, Error};
use libcrux_kats::wycheproof::{ecdsa, TestResult};

/// Flags marking vectors that a strict DER decoder may legitimately reject.
///
/// Vectors carrying only *other* flags encode a well-formed signature that must
/// decode and then fail verification — `PointDuplication` and `Untruncatedhash`
/// are the notable ones.
const MAY_FAIL_TO_DECODE: &[&str] = &[
    "ArithmeticError",
    "BerEncodedSignature",
    "IntegerOverflow",
    "InvalidEncoding",
    "InvalidSignature",
    "InvalidTypesInSignature",
    "MissingZero",
    "ModifiedInteger",
    "ModifiedSignature",
    "RangeCheck",
];

/// Flags marking encodings that a strict DER decoder must never accept: BER
/// long-form and indefinite lengths, wrong tags, redundant leading zero bytes,
/// and integers that do not fit in a scalar.
///
/// This is the dual of [`MAY_FAIL_TO_DECODE`] and the assertion that catches the
/// decoder becoming *lax*. `RangeCheck` is deliberately absent: those vectors
/// (`r ± n`, `r + 256 * n`) are rejected today only because those particular
/// values need 33 bytes or are negative, not because the encoding is malformed.
/// A vector with `r == n` would be canonical DER and must be caught by the
/// range check in verification instead.
///
/// If a refreshed Wycheproof file trips this assertion, decide whether the new
/// vector really is a non-canonical *encoding* (then the decoder has a bug) or a
/// semantic problem that happens to carry an encoding flag (then drop the flag
/// from this list).
const MUST_FAIL_TO_DECODE: &[&str] = &[
    "BerEncodedSignature",
    "IntegerOverflow",
    "InvalidEncoding",
    "InvalidTypesInSignature",
    "MissingZero",
];

fn has_flag(test: &ecdsa::Test, flags: &[&str]) -> bool {
    test.flags.iter().any(|flag| flags.contains(&flag.as_str()))
}

/// The parts of a curve's API that the test drives.
trait Curve {
    type PublicKey;
    type Signature;

    fn public_key(uncompressed: &[u8]) -> Result<Self::PublicKey, Error>;
    fn from_der(der: &[u8]) -> Result<Self::Signature, Error>;
    fn to_der(signature: &Self::Signature) -> Vec<u8>;
    /// A raw `r || s` signature, or `None` if `raw` has the wrong length.
    fn from_p1363(raw: &[u8]) -> Option<Self::Signature>;
    fn verify(
        hash: DigestAlgorithm,
        msg: &[u8],
        signature: &Self::Signature,
        public_key: &Self::PublicKey,
    ) -> Result<(), Error>;
}

struct P256;

impl Curve for P256 {
    type PublicKey = p256::PublicKey;
    type Signature = p256::Signature;

    fn public_key(uncompressed: &[u8]) -> Result<Self::PublicKey, Error> {
        p256::PublicKey::try_from(uncompressed)
    }

    fn from_der(der: &[u8]) -> Result<Self::Signature, Error> {
        p256::Signature::from_der(der)
    }

    fn to_der(signature: &Self::Signature) -> Vec<u8> {
        signature.to_der().to_vec()
    }

    fn from_p1363(raw: &[u8]) -> Option<Self::Signature> {
        <[u8; 64]>::try_from(raw)
            .ok()
            .map(p256::Signature::from_bytes)
    }

    fn verify(
        hash: DigestAlgorithm,
        msg: &[u8],
        signature: &Self::Signature,
        public_key: &Self::PublicKey,
    ) -> Result<(), Error> {
        p256::verify(hash, msg, signature, public_key)
    }
}

struct P384;

impl Curve for P384 {
    type PublicKey = p384::PublicKey;
    type Signature = p384::Signature;

    fn public_key(uncompressed: &[u8]) -> Result<Self::PublicKey, Error> {
        p384::PublicKey::try_from(uncompressed)
    }

    fn from_der(der: &[u8]) -> Result<Self::Signature, Error> {
        p384::Signature::from_der(der)
    }

    fn to_der(signature: &Self::Signature) -> Vec<u8> {
        signature.to_der().to_vec()
    }

    fn from_p1363(raw: &[u8]) -> Option<Self::Signature> {
        <[u8; 96]>::try_from(raw)
            .ok()
            .map(p384::Signature::from_bytes)
    }

    fn verify(
        hash: DigestAlgorithm,
        msg: &[u8],
        signature: &Self::Signature,
        public_key: &Self::PublicKey,
    ) -> Result<(), Error> {
        p384::verify(hash, msg, signature, public_key)
    }
}

fn wycheproof_ecdsa<C: Curve>(test_set: ecdsa::TestSet, hash: DigestAlgorithm) {
    let mut tests_run = 0;
    let mut decoding_sig_failed = 0;

    for test_group in &test_set.test_groups {
        // Uncompressed point, `04 || X || Y`.
        let pk = C::public_key(test_group.key.key.as_slice()).unwrap_or_else(|e| {
            panic!(
                "test group with invalid public key ({e:?}). Key (DER): {}",
                test_group.public_key_der
            )
        });

        for test in &test_group.tests {
            let signature = match C::from_der(&test.sig) {
                Ok(signature) => signature,
                Err(_) => {
                    assert_eq!(
                        TestResult::Invalid,
                        test.result,
                        "tc_id {}: signature failed to decode but the test is not invalid",
                        test.tc_id
                    );
                    assert!(
                        has_flag(test, MAY_FAIL_TO_DECODE),
                        "tc_id {}: signature failed to decode for an unexpected reason: {:?}",
                        test.tc_id,
                        test.flags
                    );
                    decoding_sig_failed += 1;
                    tests_run += 1;
                    continue;
                }
            };

            assert!(
                !has_flag(test, MUST_FAIL_TO_DECODE),
                "tc_id {}: non-canonical encoding was accepted: {:?}",
                test.tc_id,
                test.flags
            );

            // Anything the strict decoder accepts is already canonical DER, so
            // re-encoding it must reproduce the input byte for byte.
            assert_eq!(
                C::to_der(&signature),
                test.sig.as_slice(),
                "tc_id {}: re-encoding the signature did not reproduce the input",
                test.tc_id
            );

            match (C::verify(hash, &test.msg, &signature, &pk), &test.result) {
                (Ok(()), TestResult::Valid) => {}
                (Err(Error::InvalidSignature), TestResult::Invalid) => {}
                (result, expected) => panic!(
                    "tc_id {}: verify returned {result:?} but the test result is {expected:?}",
                    test.tc_id
                ),
            }

            tests_run += 1;
        }
    }

    assert_eq!(test_set.number_of_tests, tests_run, "did not run all tests");
    // Guard against a decoder that accepts everything; the converse (one that
    // rejects everything) is caught by the `TestResult::Invalid` assertion above.
    assert!(
        decoding_sig_failed > 0,
        "no signature was rejected while decoding"
    );
    println!("Ran {tests_run} tests, {decoding_sig_failed} of which were rejected while decoding");
}

fn wycheproof_ecdsa_p1363<C: Curve>(test_set: ecdsa::TestSet, hash: DigestAlgorithm) {
    let mut tests_run = 0;
    let mut wrong_length = 0;

    for test_group in &test_set.test_groups {
        // Uncompressed point, `04 || X || Y`.
        let pk = C::public_key(test_group.key.key.as_slice()).unwrap_or_else(|e| {
            panic!(
                "test group with invalid public key ({e:?}). Key (DER): {}",
                test_group.public_key_der
            )
        });

        for test in &test_group.tests {
            tests_run += 1;
            let Some(signature) = C::from_p1363(&test.sig) else {
                assert_eq!(
                    TestResult::Invalid,
                    test.result,
                    "tc_id {}: signature has the wrong length but the test is not invalid",
                    test.tc_id
                );
                wrong_length += 1;
                continue;
            };

            match (C::verify(hash, &test.msg, &signature, &pk), &test.result) {
                (Ok(()), TestResult::Valid) => {}
                (Err(Error::InvalidSignature), TestResult::Invalid) => {}
                (result, expected) => panic!(
                    "tc_id {}: verify returned {result:?} but the test result is {expected:?}",
                    test.tc_id
                ),
            }
        }
    }

    assert_eq!(test_set.number_of_tests, tests_run, "did not run all tests");
    println!("Ran {tests_run} tests, {wrong_length} of which had a signature of the wrong length");
}

#[test]
fn ecdsa_secp256r1_sha256() {
    wycheproof_ecdsa::<P256>(
        ecdsa::TestSet::load_secp256r1_sha256(),
        DigestAlgorithm::Sha256,
    );
}

#[test]
fn ecdsa_secp256r1_sha512() {
    wycheproof_ecdsa::<P256>(
        ecdsa::TestSet::load_secp256r1_sha512(),
        DigestAlgorithm::Sha512,
    );
}

#[test]
fn ecdsa_secp384r1_sha384() {
    wycheproof_ecdsa::<P384>(
        ecdsa::TestSet::load_secp384r1_sha384(),
        DigestAlgorithm::Sha384,
    );
}

#[test]
fn ecdsa_secp384r1_sha512() {
    wycheproof_ecdsa::<P384>(
        ecdsa::TestSet::load_secp384r1_sha512(),
        DigestAlgorithm::Sha512,
    );
}

#[test]
fn ecdsa_secp384r1_sha384_p1363() {
    wycheproof_ecdsa_p1363::<P384>(
        ecdsa::TestSet::load_secp384r1_sha384_p1363(),
        DigestAlgorithm::Sha384,
    );
}

#[test]
fn ecdsa_secp384r1_sha512_p1363() {
    wycheproof_ecdsa_p1363::<P384>(
        ecdsa::TestSet::load_secp384r1_sha512_p1363(),
        DigestAlgorithm::Sha512,
    );
}
