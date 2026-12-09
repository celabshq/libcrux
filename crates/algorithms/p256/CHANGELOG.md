# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.0.11-pre.1] (2026-12-09)

### Changed

- [#1697](https://github.com/celabshq/libcrux/pull/1697): Declare MSRV (`rust-version`) 1.88.

## [0.0.10] (2026-11-19)

### Fixed

- [#1653](https://github.com/celabshq/libcrux/pull/1653): Add optimisation barriers to the carry-based masks in `bn_is_lt_order_mask4`, `bn_is_lt_prime_mask4` and the modular subtraction select. Reported by Marco Bertoni (@timmykill) and Aymeric Fromherz (@R1kM).

## [0.0.9] (2026-10-07)

### Added

- [#1586](https://github.com/celabshq/libcrux/pull/1586): Expose constants used in `Ecdh*` trait implementations

## [0.0.8] (2026-07-15)

### Changed 

- [#1534](https://github.com/celabshq/libcrux/pull/1534): Update dependencies: `libcrux-secrets`, `libcrux-traits`, `libcrux-sha2`

## [0.0.7] (2026-05-13)

### Changed

- [#1434](https://github.com/celabshq/libcrux/pull/1434): Update dependencies: `libcrux-hacl-rs`
- [#1433](https://github.com/celabshq/libcrux/pull/1433): Update dependencies: `libcrux-traits`, `libcrux-sha2`

## [0.0.6] (2026-02-12)

### Changed

- [#1324](https://github.com/celabshq/libcrux/pull/1324): Update dependencies: `libcrux-traits`, `libcrux-sha2`


## [0.0.5] (2026-01-22)

- [#1297](https://github.com/celabshq/libcrux/pull/1297): Update dependencies
  
## [0.0.4] (2025-11-05)

- [#1190](https://github.com/celabshq/libcrux/pull/1190): Use secret types in kem traits
- [#1181](https://github.com/celabshq/libcrux/pull/1181): Basic ECDH traits
- [#1053](https://github.com/celabshq/libcrux/pull/1053): Add and implement KEM traits

## [0.0.3] (2025-06-30)

- [#922](https://github.com/celabshq/libcrux/pull/922): Add `#![no_std]` crate attribute and make crate `no_std`-compatible
- [#993](https://github.com/celabshq/libcrux/pull/993): Update dependencies `hacl-rs` and `macros`
