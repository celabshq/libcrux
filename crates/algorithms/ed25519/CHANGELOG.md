# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.0.12-pre.1] (2026-12-09)

### Changed

- [#1697](https://github.com/celabshq/libcrux/pull/1697): Declare MSRV (`rust-version`) 1.88.

## [0.0.11] (2026-11-19)

### Changed

- Update dependencies: `libcrux-hacl-rs`, `libcrux-sha2`

## [0.0.10] (2026-10-07)

### Changed

- [#1584](https://github.com/celabshq/libcrux/pull/1584): Widened the RNG bound on `generate_key_pair` from `CryptoRng` to
  `TryCryptoRng` to support fallible RNGs
- [#1603](https://github.com/celabshq/libcrux/pull/1603): Use `no_std` compatible feature configuration on `rand`-feature dependency `rand_core`

## [0.0.9] (2026-07-15)

### Changed

- [#1534](https://github.com/celabshq/libcrux/pull/1534): Update dependency `libcrux-sha2`

## [0.0.8] (2026-05-13)

### Changed

- [#1434](https://github.com/celabshq/libcrux/pull/1434): Update dependencies: `libcrux-hacl-rs`
- [#1433](https://github.com/celabshq/libcrux/pull/1433): Update dependencies: `libcrux-sha2`
- [#1385](https://github.com/celabshq/libcrux/pull/1385): Update trait bounds to use `rand` version 0.10

## [0.0.7] (2026-03-19)

### Fixed

- [#1349](https://github.com/celabshq/libcrux/pull/1349): Fix Ed25519 error when key generation loop exhausts retries

## [0.0.6] (2026-02-12)

### Fixed

- [#1320](https://github.com/celabshq/libcrux/pull/1320): Remove duplicated clamping step during key generation

### Changed

- [#1324](https://github.com/celabshq/libcrux/pull/1324): Update dependencies: `libcrux-sha2`

## [0.0.5] (2026-01-22)

- [#1297](https://github.com/celabshq/libcrux/pull/1297): Update dependencies
  
## [0.0.4] (2025-11-05)

## [0.0.3] (2025-06-30)

- [#922](https://github.com/celabshq/libcrux/pull/922): Upgrade `libcrux-sha2` dependency
- [#993](https://github.com/celabshq/libcrux/pull/993): Update dependencies `hacl-rs` and `macros`
