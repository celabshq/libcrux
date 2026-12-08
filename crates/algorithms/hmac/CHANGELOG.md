# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.0.11-pre.1] (2026-12-09)

### Changed

- [#1697](https://github.com/celabshq/libcrux/pull/1697): Declare MSRV (`rust-version`) 1.88.

### Added

- [#1667](https://github.com/celabshq/libcrux/pull/1667): Zeroize padded keys, intermediate hash states and inner hash values in the one-shot and streaming APIs.

## [0.0.10] (2026-11-19)

### Changed

- Update dependencies: `libcrux-hacl-rs`, `libcrux-sha2`, `libcrux-sha3`, `libcrux-traits`

## [0.0.9] (2026-10-07)

### Added

- [#1601](https://github.com/celabshq/libcrux/pull/1601): Add HMAC-SHA-3 support (SHA3-224, SHA3-256, SHA3-384, SHA3-512), including one-shot and streaming/incremental APIs

### Changed

- [#1603](https://github.com/celabshq/libcrux/pull/1603): Breaking - One-shot API takes a mutable output buffer instead of returning a `Vec`

## [0.0.8] (2026-07-15)

### Added

- [#1382](https://github.com/celabshq/libcrux/pull/1382): Add an incremental API

### Changed

- [#1534](https://github.com/celabshq/libcrux/pull/1534): Update dependencies: `libcrux-traits`, `libcrux-sha2`


## [0.0.7] (2026-05-13)

### Removed

- [#1391](https://github.com/celabshq/libcrux/pull/1391): Remove support for HMAC-SHA1

### Changed

- [#1434](https://github.com/celabshq/libcrux/pull/1434): Update dependencies: `libcrux-hacl-rs`
- [#1433](https://github.com/celabshq/libcrux/pull/1433): Update dependencies: `libcrux-sha2`

## [0.0.6] (2026-02-12)

### Changed

- [#1324](https://github.com/celabshq/libcrux/pull/1324): Update dependencies: `libcrux-sha2`

## [0.0.5] (2026-01-22)

- [#1297](https://github.com/celabshq/libcrux/pull/1297): Update dependencies
  
## [0.0.4] (2025-11-05)

## [0.0.3] (2025-06-30)

- [#922](https://github.com/celabshq/libcrux/pull/922): Make crate `no_std`-compatible by upgrading to latest, `no_std`-compatible version of `libcrux-sha2` dependency.
- [#993](https://github.com/celabshq/libcrux/pull/993): Update dependencies `hacl-rs` and `macros`
