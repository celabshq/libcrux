# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.0.12-pre.1] (2026-12-09)

### Fixed

- [#1697](https://github.com/celabshq/libcrux/pull/1697): Fix the build with `--no-default-features` and with only AES-GCM features enabled.

### Changed

- [#1697](https://github.com/celabshq/libcrux/pull/1697): Declare MSRV (`rust-version`) 1.88.

## [0.0.11] (2026-11-19)

### Changed

- Update dependencies: `libcrux-aes`, `libcrux-chacha20poly1305`, `libcrux-secrets`, `libcrux-traits`

## [0.0.10] (2026-10-07)

### Changed

- [#1632](https://github.com/celabshq/libcrux/pull/1632): Update workspace dependencies

## [0.0.9] (2026-07-15)

### Changed

- [#1534](https://github.com/celabshq/libcrux/pull/1534): Update dependencies: `libcrux-secrets`, `libcrux-traits`, `libcrux-aes`, `libcrux-chacha20poly1305`

## [0.0.8] (2026-05-13)

- [#1433](https://github.com/celabshq/libcrux/pull/1433): Update dependencies: `libcrux-traits`, `libcrux-aesgcm`, `libcrux-chacha20poly1305`
- [#1412](https://github.com/celabshq/libcrux/pull/1412): Update dependencies: `libcrux-chacha20poly1305`, `libcrux-aesgcm`

## [0.0.7] (2026-03-19)

### Changed

- [#1368](https://github.com/celabshq/libcrux/pull/1368): Update dependencies: `libcrux-chacha20poly1305`

## [0.0.6] (2026-02-12)

### Changed

- [#1324](https://github.com/celabshq/libcrux/pull/1324): Update dependencies: `libcrux-traits`, `libcrux-chacha20poly1305`, `libcrux-aesgcm`

## [0.0.5] (2026-01-26)

- [#1297](https://github.com/celabshq/libcrux/pull/1297): Update dependencies
- [#1280](https://github.com/celabshq/libcrux/pull/1280): Update dependencies `libcrux-aesgcm`

## [0.0.4] (2025-11-05)

- [#1211](https://github.com/celabshq/libcrux/pull/1211): Integrate AES-GCM in the `libcrux-aead` crate
- [#1184](https://github.com/celabshq/libcrux/pull/1184): Make aead use secrets and add keygen functions
- [#1115](https://github.com/celabshq/libcrux/pull/1115): Initial version of `libcrux-aead`
