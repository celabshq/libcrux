# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.0.11-pre.1] (2026-12-09)

### Changed

- [#1697](https://github.com/celabshq/libcrux/pull/1697): Declare MSRV (`rust-version`) 1.88.

### Added

- [#1667](https://github.com/celabshq/libcrux/pull/1667): Zeroize the hash state, message schedule and padding buffers after one-shot hashing, and streaming states on drop.

## [0.0.10] (2026-11-19)

### Changed

- Update dependencies: `libcrux-hacl-rs`, `libcrux-traits`

## [0.0.9] (2026-10-07)

### Changed

- [#1632](https://github.com/celabshq/libcrux/pull/1632): Update workspace dependencies

## [0.0.8] (2026-07-15)

### Changed

- [#1534](https://github.com/celabshq/libcrux/pull/1534): Update dependency `libcrux-traits`
- [#1493](https://github.com/celabshq/libcrux/pull/1493): `finish` methods on digest traits consume the hasher

## [0.0.7] (2026-05-13)

### Changed

- [#1434](https://github.com/celabshq/libcrux/pull/1434): Update dependencies: `libcrux-hacl-rs`
- [#1433](https://github.com/celabshq/libcrux/pull/1433): Update dependencies: `libcrux-traits`

## [0.0.6] (2026-02-12)

### Changed

- [#1324](https://github.com/celabshq/libcrux/pull/1324): Update dependencies: `libcrux-traits`

## [0.0.5] (2026-01-22)

- [#1297](https://github.com/celabshq/libcrux/pull/1297): Update dependencies
  
## [0.0.4] (2025-11-05)

- [#1155](https://github.com/celabshq/libcrux/pull/1155): Add API for initializing digest state
- [#1078](https://github.com/celabshq/libcrux/pull/1078): Digest traits

## [0.0.3] (2025-06-30)

- [#922](https://github.com/celabshq/libcrux/pull/922): Make crate `no_std`-compatible using latest, `no_std`-compatible version of `libcrux-traits` dependency
- [#993](https://github.com/celabshq/libcrux/pull/993): Update dependencies `hacl-rs` and `macros`
