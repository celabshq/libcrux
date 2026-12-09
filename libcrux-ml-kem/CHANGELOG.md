# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.0.13] (Unreleased)

### Changed

- [#1697](https://github.com/celabshq/libcrux/pull/1697): Declare MSRV (`rust-version`) 1.88.
- [#1702](https://github.com/celabshq/libcrux/pull/1702): (Breaking) Incremental API:
  `alloc::decapsulate` now returns `Result<MlKemSharedSecret, Error>` and fails with
  `Error::InvalidKeyPair` instead of panicking when the keys belong to a different
  parameter set; `alloc::encapsulate2` fails with `Error::InvalidState` for a state of a
  different parameter set
- [#1702](https://github.com/celabshq/libcrux/pull/1702): (Breaking) Incremental
  API: `pk2_bytes` now returns `Result<(), Error>` and fails with
  `Error::InvalidOutputLength` on a short output buffer instead of panicking
- [#1702](https://github.com/celabshq/libcrux/pull/1702): Incremental API: Short buffers
  return an error in debug builds as well, instead of failing a `debug_assert!`
- [#1702](https://github.com/celabshq/libcrux/pull/1702): (Breaking) Incremental API:
  `encapsulate2` now returns `Result<Ciphertext2, Error>`
- [#1702](https://github.com/celabshq/libcrux/pull/1702): (Breaking) Incremental API:
  `encapsulate2` and `alloc::encapsulate2` take the `pk1` passed to `encapsulate1` as an
  additional argument, and fail with `Error::InvalidPublicKey` if `pk2` does not belong to
  it. `alloc::encapsulate2` fails with `Error::InvalidInputLength` if `pk2` is longer than
  `pk2_len()`, instead of ignoring the extra bytes

### Added

- [#1667](https://github.com/celabshq/libcrux/pull/1667): Zeroize private keys on drop and intermediate values in key generation, encapsulation and decapsulation.
- [#1702](https://github.com/celabshq/libcrux/pull/1702): Incremental API: Export the
  `Error` type from `mlkem512::incremental`, `mlkem768::incremental` and
  `mlkem1024::incremental`

### Removed

- [#1702](https://github.com/celabshq/libcrux/pull/1702): (Breaking) Incremental API:
  Removed `From<&[u8; LEN]>` for `PublicKey2`, which skipped the modulus check; use
  `TryFrom<&[u8]>` instead

### Fixed

- [#1702](https://github.com/celabshq/libcrux/pull/1702): Incremental API: `encapsulate2`
  computed a wrong ciphertext for a serialized state with coefficients outside the range
  the crate writes. Deserialization now rejects coefficients outside that range, returning
  an Error.
- [#1702](https://github.com/celabshq/libcrux/pull/1702): Incremental API:
  `decapsulate_incremental_key` did not perform the hash check of FIPS 203, 7.3 on the
  serialized key pair. It now returns `Error::InvalidKeyPair` if the public key hash does
  not match the public key.
- [#1702](https://github.com/celabshq/libcrux/pull/1702): Incremental API: `encapsulate2`
  did not check that `pk2` belongs to `pk1`. A caller that did not call `validate_pk`
  could encapsulate to a `pk2` chosen by an attacker (e.g. zero), which reveals the shared
  secret. `encapsulate2` now performs the checks of `validate_pk`.

## [0.0.12] (2026-11-19)

### Fixed

- [#1665](https://github.com/celabshq/libcrux/pull/1665): Introduce optimization barrier for C extraction of `is_non_zero`. This issue was reported and its fix suggested by Basavesh Ammanaghatta Shivakumar (@basavesh) and Swarn Priya (@swarnpriya).

## [0.0.11] (2026-10-07)

### Changed

- [#1584](https://github.com/celabshq/libcrux/pull/1584): Widened the RNG bound on `pqcp::crypto_kem_keypair`, `pqcp::crypto_kem_enc`,
  `pqcp::crypto_kem_enc_struct`, and `incremental::rand::encapsulate1` from
  `CryptoRng` to `TryCryptoRng` to support fallible RNGs
- [#1584](https://github.com/celabshq/libcrux/pull/1584): (Breaking) Widened the RNG bound on
  `incremental::KeyPairCompressedBytes::generate` from `CryptoRng` to `TryCryptoRng`; it now
  returns `Result<Self, Error>` instead of `Self`, matching `incremental::KeyPairBytes::generate`
- [#1584](https://github.com/celabshq/libcrux/pull/1584): (Breaking) Widened the RNG bound on
  `pqcp::crypto_kem_keypair_struct` from `CryptoRng` to `TryCryptoRng`; it now returns
  `Result<(), PQCPError>` instead of `()`, matching `pqcp::crypto_kem_keypair` and
  `pqcp::crypto_kem_enc_struct`
- [#1584](https://github.com/celabshq/libcrux/pull/1584): (Breaking) Widened the RNG bound on
  `mlkem512::rand::generate_key_pair`, `mlkem512::rand::encapsulate`,
  `mlkem768::rand::generate_key_pair`, `mlkem768::rand::encapsulate`,
  `mlkem1024::rand::generate_key_pair`, and `mlkem1024::rand::encapsulate` from `CryptoRng` to
  `TryCryptoRng`; they now return `Result<_, libcrux_traits::kem::KEMError>` instead of the bare
  value

### Fixed

- [#1584](https://github.com/celabshq/libcrux/pull/1584): Fixed a pre-existing build failure when combining the `incremental` and
  `rand` features, caused by `RngCore`/`TryRngCore` no longer being
  re-exported from `rand`'s crate root as of `rand` 0.10

## [0.0.10] (2026-07-15)

### Changed

- [#1534](https://github.com/celabshq/libcrux/pull/1534): Update dependencies: `libcrux-secrets`, `libcrux-traits`, `libcrux-sha3`, `libcrux-intrinsics`

## [0.0.9] (2026-05-13)

### Changed

- [#1434](https://github.com/celabshq/libcrux/pull/1434): Update dependencies: `libcrux-intrinsics`
- [#1433](https://github.com/celabshq/libcrux/pull/1433): Update dependencies: `libcrux-traits`, `libcrux-sha3`
- [#1385](https://github.com/celabshq/libcrux/pull/1385): Update trait bounds to use `rand` version 0.10

## [0.0.8] (2026-03-19)

### Changed

- [#1368](https://github.com/celabshq/libcrux/pull/1368): Update dependencies: `libcrux-sha3`

## [0.0.7] (2026-02-12)

### Changed

- [#1324](https://github.com/celabshq/libcrux/pull/1324): Update dependencies: `libcrux-sha3`, `libcrux-traits`, `libcrux-intrinsics`
- [#1242](https://github.com/celabshq/libcrux/pull/1242): In tests, use the latest versions of ACVP KATs exported by `libcrux-kats`.

## [0.0.6] (2026-01-22)

- [#1285](https://github.com/celabshq/libcrux/pull/1285): Update `hax-lib` dependency

## [0.0.5] (2026-01-12)

- [#1280](https://github.com/celabshq/libcrux/pull/1280): Update dependencies `libcrux-platform`, `libcrux-sha3`
- [#1276](https://github.com/celabshq/libcrux/pull/1276): (Breaking) Fix incorrect portable state serialization in incremental API (@GuuJiang)

## [0.0.4] (2025-11-05)

- [#1190](https://github.com/celabshq/libcrux/pull/1190): Use secret types in kem traits
- [#1165](https://github.com/celabshq/libcrux/pull/1165): PQCP APIs
- [#1053](https://github.com/celabshq/libcrux/pull/1053): Add and implement KEM traits

## [0.0.3] (2025-06-30)

- [#922](https://github.com/celabshq/libcrux/pull/922): Feature-gate `rand/std` feature behind the `std` feature in this crate
