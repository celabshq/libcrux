# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.0.12-pre.1] (2026-12-09)

### Changed

- [#1697](https://github.com/celabshq/libcrux/pull/1697): Declare MSRV (`rust-version`) 1.88.

### Added

- [#1667](https://github.com/celabshq/libcrux/pull/1667): Zeroize the expanded key, GHASH state, tag mask and intermediate key expansion values.

## [0.0.11] (2026-11-19)

### Added

- `acvp` feature exposing single-block AES-128 and AES-256 encryption (`libcrux_aes::acvp`) for ACVP
  testing of the block cipher.

## [0.0.10] (2026-10-07)

### Changed

- [#1632](https://github.com/celabshq/libcrux/pull/1632): Update workspace dependencies

## [0.0.9] (2026-07-15)

### Added

- [#1474](https://github.com/celabshq/libcrux/pull/1474): Add support for AES-CCM

### Fixed

- [#1474](https://github.com/celabshq/libcrux/pull/1474): Enforce limits on plaintext and AAD lengths for AES-GCM, according to RFC 5116.
- [#1528](https://github.com/celabshq/libcrux/pull/1528): Use constant time comparison for AES-GCM and AES-CCM tag check

### Changed

- [#1534](https://github.com/celabshq/libcrux/pull/1534): Update dependencies: `libcrux-secrets`, `libcrux-traits`, `libcrux-intrinsics`
- [#1474](https://github.com/celabshq/libcrux/pull/1474): Change crate name from `libcrux-aesgcm` to `libcrux-aes`

## [0.0.8] (2026-05-13)

### Changed

- [#1434](https://github.com/celabshq/libcrux/pull/1434): Update dependencies: `libcrux-intrinsics`
- [#1433](https://github.com/celabshq/libcrux/pull/1433): Update dependencies: `libcrux-traits`

### Removed

- [#1385](https://github.com/celabshq/libcrux/pull/1385): Remove empty cargo feature `rand`

## [0.0.7] (2026-02-12)

### Changed

- [#1324](https://github.com/celabshq/libcrux/pull/1324): Update dependencies: `libcrux-traits`, `libcrux-intrinsics`

## [0.0.6] (2026-01-22)

- [#1297](https://github.com/celabshq/libcrux/pull/1297): Update dependencies
  
## [0.0.5] (2026-01-12)

- [#1280](https://github.com/celabshq/libcrux/pull/1280): Update dependency `libcrux-platform`

## [0.0.4] (2025-11-05)

- [#1185](https://github.com/celabshq/libcrux/pull/1185): Initial version of `libcrux-aesgcm`
