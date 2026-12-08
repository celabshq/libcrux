# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.0.11-pre.1] (2026-12-09)

### Changed

- [#1697](https://github.com/celabshq/libcrux/pull/1697): Declare MSRV (`rust-version`) 1.88.

## [0.0.10] (2026-11-19)

### Changed

- Update dependencies: `libcrux-curve25519`, `libcrux-p256`

## [0.0.9] (2026-10-07)

### Changed

- [#1584](https://github.com/celabshq/libcrux/pull/1584): Widened the RNG bound on key generation functions from `CryptoRng` to
  `TryCryptoRng` to support fallible RNGs

## [0.0.8] (2026-07-15)

### Added

- [#1534](https://github.com/celabshq/libcrux/pull/1534): Update dependencies: `libcrux-curve25519`, `libcrux-p256`

## [0.0.7] (2026-05-13)

### Changed

- [#1434](https://github.com/celabshq/libcrux/pull/1434): Update dependencies: `libcrux-curve25519`
- [#1433](https://github.com/celabshq/libcrux/pull/1433): Update dependencies: `libcrux-p256`, `libcrux-curve25519`
- [#1385](https://github.com/celabshq/libcrux/pull/1385): Update RNG trait bounds on key generation functions from rand v0.9 `Rng` trait to rand v0.10 `Rng` trait

## [0.0.6] (2026-02-12)

### Changed

- [#1324](https://github.com/celabshq/libcrux/pull/1324): Update dependencies: `libcrux-curve25519`, `libcrux-p256`
- [#1301](https://github.com/celabshq/libcrux/pull/1301): Check length and clamping in X25519 secret validation. This is a breaking change since errors are now raised on unclamped X25519 secrets or inputs of the wrong length

## [0.0.5] (2026-01-22)

- [#1297](https://github.com/celabshq/libcrux/pull/1297): Update dependencies
  
## [0.0.4] (2025-11-05)

## [0.0.3] (2025-06-30)

-  [#920](https://github.com/celabshq/libcrux/pull/920): Export `p256_secret_to_public()` and `x25519_secret_to_public()`
-  [#922](https://github.com/celabshq/libcrux/pull/922): Make `no_std` optional using default `std` feature

