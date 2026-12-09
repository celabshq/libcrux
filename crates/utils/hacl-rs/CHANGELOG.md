# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.0.8-pre.1] (2026-12-09)

### Changed

- [#1697](https://github.com/celabshq/libcrux/pull/1697): Declare MSRV (`rust-version`) 1.85.

## [0.0.7] (2026-11-19)

### Changed

- [#1653](https://github.com/celabshq/libcrux/pull/1653): **breaking** Remove unused code: the `bignum::{bignum32, bignum64, bignum256, bignum256_32, bignum4096, bignum4096_32}` modules, the unused 32-bit and 64-bit functions in `bignum::{base, bignum_base}`, the `fstar::{uint16, uint32}` modules, `fstar::uint8::gte_mask`, and the unused `fstar::uint128` functions

### Fixed

- [#1653](https://github.com/celabshq/libcrux/pull/1653): Mark `fstar::uint{8,64}::{eq_mask, gte_mask}` as `#[inline(never)]`. Reported by Marco Bertoni (@timmykill) and Aymeric Fromherz (@R1kM), independently by Luke Curley (@kixelated).
- [#1653](https://github.com/celabshq/libcrux/pull/1653): Add optimisation barriers to the carry-based masked selects in `bignum::base` and `bignum25519_51::cswap2`. LLVM compiled some of these into secret-dependent branches. Reported by Marco Bertoni (@timmykill) and Aymeric Fromherz (@R1kM), independently by Luke Curley (@kixelated).

## [0.0.6] (2026-10-07)

### Changed

- [#1601](https://github.com/celabshq/libcrux/pull/1601): **breaking** Introduce feature `alloc` that gates any heap allocations

## [0.0.5] (2026-05-13)

### Changed

- [#1391](https://github.com/celabshq/libcrux/pull/1391): Remove some unnecessary allocations

## [0.0.4] (2025-11-05)

## [0.0.3] (2025-06-30)

- [#993](https://github.com/celabshq/libcrux/pull/993): Update dependency `macros`
