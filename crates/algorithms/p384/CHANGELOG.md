# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.0.4-pre.1] (2026-12-17)

### Added

- [#1705](https://github.com/celabshq/libcrux/pull/1705): ECDSA signing and verification over pre-hashed messages (`ecdsa_sign`, `ecdsa_verify`, `EcdsaError`).

### Changed

- [#1705](https://github.com/celabshq/libcrux/pull/1705): `PublicKey::ecdh` returns `Result<SharedSecret, EcdhError>`, and `From<&PrivateKey> for PublicKey` is now `TryFrom<&PrivateKey>`. Both return an error instead of panicking if the result is the point at infinity, which cannot happen for valid keys.

## [0.0.3] (2026-12-09)

### Changed

- [#1697](https://github.com/celabshq/libcrux/pull/1697): Lower MSRV (`rust-version`) from 1.89 to 1.88.

### Added

- [#1667](https://github.com/celabshq/libcrux/pull/1667): Zeroize `PrivateKey` and `SharedSecret` on drop, and the intermediate values of scalar multiplication and field inversion.

## [0.0.2] (2026-11-19)

### Changed

- `PrivateKey::generate` follows SP 800-56A r3, Section 5.6.1.2.2 (Key Pair Generation by
  Testing Candidates): candidates `c > n - 2` are rejected and the private key is `c + 1`.
  The same random input now yields a different key.

## [0.0.1]

### Added

- [#1601](https://github.com/celabshq/libcrux/pull/1601): Initial version of this crate.
