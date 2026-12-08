# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.0.12-pre.1] (2026-12-09)

### Changed

- [#1697](https://github.com/celabshq/libcrux/pull/1697): Declare MSRV (`rust-version`) 1.88.

## [0.0.11] (2026-11-19)

### Changed

- Update dependencies: `libcrux-hacl-rs`, `libcrux-poly1305`, `libcrux-secrets`, `libcrux-traits`

## [0.0.10] (2026-10-07)

### Changed

- [#1603](https://github.com/celabshq/libcrux/pull/1603): Crate is free of heap allocations

## [0.0.9] (2026-07-15)

### Changed

- [#1534](https://github.com/celabshq/libcrux/pull/1534): Update dependencies: `libcrux-secrets`, `libcrux-traits`

## [0.0.8] (2026-05-13)

### Fixed

- [#1386](https://github.com/celabshq/libcrux/pull/1386): Fix potential panic in `libcrux_chacha20poly1305::encrypt` (reported by @fg0x0)

### Changed

- [#1434](https://github.com/celabshq/libcrux/pull/1434): Update dependencies: `libcrux-hacl-rs`, `libcrux-poly1305`
- [#1433](https://github.com/celabshq/libcrux/pull/1433): Update dependencies: `libcrux-traits`

## [0.0.7] (2026-03-19)

### Changed

- [#1368](https://github.com/celabshq/libcrux/pull/1368): Update dependencies: `libcrux-poly1305`

## [0.0.6] (2026-02-12)

### Changed

- [#1324](https://github.com/celabshq/libcrux/pull/1324): Update dependencies: `libcrux-traits`

## [0.0.5] (2026-01-22)

- [#1297](https://github.com/celabshq/libcrux/pull/1297): Update dependencies
  
## [0.0.4] (2025-11-05)

- [#1184](https://github.com/celabshq/libcrux/pull/1184): Make aead use secrets and add keygen functions
- [#1115](https://github.com/celabshq/libcrux/pull/1115): AEAD: Key-Centric API with Multiplexing Support
- [#1057](https://github.com/celabshq/libcrux/pull/1057): Add AEAD traits
- [#1052](https://github.com/celabshq/libcrux/pull/1052): `libcrux_chacha20poly1305::encrypt_detached()`: add error handling for invalid ciphertext buffer length

## [0.0.3] (2025-06-30)

- [#896](https://github.com/celabshq/libcrux/pull/896): Add support for XChacha20Poly1305
- [#993](https://github.com/celabshq/libcrux/pull/993): Update dependencies `hacl-rs` and `macros`
