# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.0.10] (Unreleased)

### Changed

- (hpke-rs) [#XXXX](https://github.com/celabshq/libcrux/pull/XXXX): Enabling `std`,
  `serialization` or `hazmat` no longer adds the provider crates to a consumer's
  `Cargo.lock`. `std` no longer enables `std` in the providers; `experimental` now
  enables `rustcrypto`; `libcrux-rustcrypto-p-curves` and
  `draft-connolly-cfrg-hpke-mlkem` now enable `libcrux-no-sys-rng`.

## [0.0.9] (2026-12-17)

### Changed

- Update dependencies: `hpke-rs`, `libcrux-ecdsa`

## [0.0.8] (2026-12-09)

### Changed

- [#1697](https://github.com/celabshq/libcrux/pull/1697): Document MSRV 1.94.

### Fixed

- (libcrux-aead) [#1697](https://github.com/celabshq/libcrux/pull/1697): Fix the build with `--no-default-features`
  and with only AES-GCM features enabled.

### Added

- (libcrux-secrets) [#1667](https://github.com/celabshq/libcrux/pull/1667): `Zeroize` trait and `Zeroizing` wrapper for wiping secrets
- (libcrux-secrets) [#1667](https://github.com/celabshq/libcrux/pull/1667): `libcrux_disable_zeroization` cfg that turns all zeroization into a no-op.
- (libcrux-secrets) [#1667](https://github.com/celabshq/libcrux/pull/1667): `ZEROIZATION_ENABLED` constant, `false` when zeroization is disabled.

## [0.0.7] (2026-11-19)

### Changed

- Update dependencies: `hpke-rs`, `libcrux-aead`, `libcrux-aes`, `libcrux-blake2`, `libcrux-chacha20poly1305`, `libcrux-curve25519`, `libcrux-digest`, `libcrux-ecdsa`, `libcrux-ed25519`, `libcrux-hkdf`, `libcrux-hmac`, `libcrux-hmac-drbg`, `libcrux-kem`, `libcrux-kmac`, `libcrux-ml-dsa`, `libcrux-ml-kem`, `libcrux-nist-kdf`, `libcrux-p256`, `libcrux-poly1305`, `libcrux-psq`, `libcrux-rsa`, `libcrux-sha2`, `libcrux-sha3`

## [0.0.6] (2026-10-07)

### Fixed

- (libcrux-hmac-drbg) [#1558](https://github.com/celabshq/libcrux/pull/1558): fix panic in reseeding wrappers fill_bytes method
- (libcrux-platform) [#1591](https://github.com/celabshq/libcrux/pull/1591): Avoid data races in x86 feature detection
- (libcrux-platform) [#1591](https://github.com/celabshq/libcrux/pull/1591): Handle feature detection on Intel SGX and CPUs without cpuid
- (libcrux-platform) [#1592](https://github.com/celabshq/libcrux/pull/1592): Check xgetbv output for AVX2 availability
- (libcrux-psq) [#1594](https://github.com/celabshq/libcrux/pull/1594): Introduce `SessionError::ReachedMaxMessages` error variant for transport channel exhaustion; clamp `recent_keys_upper_bound(0)` to `1` so it can no longer silently disable the responder's rate-limit cache
- (libcrux-kem) [#1595](https://github.com/celabshq/libcrux/pull/1595): Reject invalid/short seed lengths in `PublicKey::encapsulate_derand` without panicking; Return `Ss::MlKem512` variant instead of `Ss::MlKem768` variant when decapsulating `Ct::MlKem512` ciphertext

### Changed

- (hpke-rs-libcrux) [#1612](https://github.com/celabshq/libcrux/pull/1612): Use DRBG as the PRNG in the HPKE provider
- (hpke-rs, hpke-rs-libcrux, hpke-rs-crypto) [#1612](https://github.com/celabshq/libcrux/pull/1612): Caller-provided randomness. `HpkeLibcrux<R>` accepts any `TryCryptoRng` via `Hpke::new_with_rng`, and all HPKE randomness is drawn from it. `HpkeLibcruxPrng` is now opaque (`try_new`, `try_from_seed`, and a panicking `from_seed`). The system RNG sits behind the provider's `sys-rng` feature, which the `hpke-rs` `libcrux` feature enables; `libcrux-no-sys-rng` gives the provider without it. `HpkeCrypto::prng` and `HpkeTestRng` are replaced by `HpkeDefaultPrng::try_prng`, and the `deterministic-prng`/`hpke-test-prng` features are removed.
- (libcrux-hmac-drbg) [#1612](https://github.com/celabshq/libcrux/pull/1612): `HmacDrbg::new_from_sys_rng` is now behind the new `sys_rng` feature; enabling `rand` alone no longer pulls in `rand/sys_rng`, so platforms without a system RNG (e.g. wasm) can use the `rand` integration.
- (libcrux) [#1628](https://github.com/celabshq/libcrux/pull/1628): Make it possible to use `no_std` sub-crates when default features are turned off. Breaking for users with `default-features = false`.
- (libcrux-macros) [#1550](https://github.com/celabshq/libcrux/pull/1550): Update syn dependency to 3.0
- (libcrux-secrets) [#1551](https://github.com/celabshq/libcrux/pull/1551) Update crabgrind to 0.3.1
- (libcrux-hmac-drbg) [#1558](https://github.com/celabshq/libcrux/pull/1558): rename `GenerateError::RequestInvalid` to `GenerateError::OutputTooLarge
- (hpke-rs-rust-crypto) [#1602](https://github.com/celabshq/libcrux/pull/1602) Update the RustCrypto dependencies: `p256`, `k256` and `p384` to `0.14`, `x25519-dalek` to `3`, `chacha20poly1305` to `0.11`, `aes-gcm` to `0.11`, and the (experimental) `x-wing` and `ml-kem` to their `0.1`/`0.3` releases.

### Added

- (hpke-rs) [#1539](https://github.com/celabshq/libcrux/pull/1539): Support for the
  post-quantum and PQ/T-hybrid algorithms of
  [draft-ietf-hpke-pq](https://datatracker.ietf.org/doc/html/draft-ietf-hpke-pq-04),
  in the **libcrux provider only**, behind the new `draft-ietf-hpke-pq` feature.
- (libcrux-p256) [#1586](https://github.com/celabshq/libcrux/pull/1586): Expose constants used in `Ecdh*` trait implementations
- (libcrux-nist-kdf) [#1608](https://github.com/celabshq/libcrux/pull/1608): SP 800-108 feedback mode KDF and SP 800-56Cr2 two-step KDF


## [0.0.5] (2026-07-15)

### Fixed

- (libcrux-sha3) [#1493](https://github.com/celabshq/libcrux/pull/1493): Provide instantiable `libcrux-traits` incremental hashing API
- (libcrux-secrets) [#1460](https://github.com/celabshq/libcrux/pull/1461): Fix incorrect cmp in aarch64 select/swap implementation
- (libcrux-sha3) [#1456](https://github.com/celabshq/libcrux/pull/1456): Fix out of bounds indexing in avx2 SHAKE-256 implementation
- (libcrux-sha3) [#1389](https://github.com/celabshq/libcrux/pull/1389): Fix partial Block output of incremental XOF API
- (libcrux-aes) [#1474](https://github.com/celabshq/libcrux/pull/1474): Enforce limits on plaintext and AAD lengths for AES-GCM, according to RFC 5116.
- (libcrux-aes) [#1528](https://github.com/celabshq/libcrux/pull/1528): Use constant time comparison for AES-GCM and AES-CCM tag check

### Changed

- [#1534](https://github.com/celabshq/libcrux/pull/XYZ): Update dependencies: `libcrux-blake2`, `libcrux-sha3`, `libcrux-sha2`, `libcrux-curve25519`, `libcrux-aes`, `libcrux-chacha20poly1305`, `libcrux-ml-dsa`, `libcrux-ml-kem`, `libcrux-rsa`, `libcrux-ed25519`, `libcrux-digest`, `libcrux-hmac`, `libcrux-p256`, `libcrux-aead`, `libcrux-hkdf`, `libcrux-ecdsa`, `libcrux-ecdh`, `libcrux-kem`, `libcrux-psq`, `hpke-rs`
- [#1505](https://github.com/celabshq/libcrux/pull/1505): Update dependency: `hpke-rs`
- (libcrux-traits, libcrux-sha3, libcrux-sha2, libcrux-blake2) [#1493](https://github.com/celabshq/libcrux/pull/1493): `finish` methods on digest traits consume the hasher
- (libcrux-secrets) [#1446](https://github.com/celabshq/libcrux/pull/1446): Remove const qualifier of secret types constructors
- (libcrux-secrets) [#1462](https://github.com/celabshq/libcrux/pull/1462): More robust casts instead of transmutes when checking secret independence
- (libcrux-sha3) [1454](https://github.com/celabshq/libcrux/pull/1454): `debug_assert` that generic `LEN` matches algorithm in `hash` function
- (libcrux-secrets) [#1484](https://github.com/celabshq/libcrux/pull/1484): seal scalar trait and synchronize De-/Classify trait impls for public/secret types
- (libcrux-secrets) [#1499](https://github.com/celabshq/libcrux/pull/1499): Replace `IntOps` and `EncodeOps` traits with inherent methods on `Secret` (https://github.com/Arul-Sujith)

### Added

- [#1474](https://github.com/celabshq/libcrux/pull/1474): Add support for AES-CCM from `libcrux-aes`, rename feature `aes_gcm` to `aes_aead`
- [#1382](https://github.com/celabshq/libcrux/pull/1382): Add support for HMAC-DRBG
- (libcrux-secrets) [#1446](https://github.com/celabshq/libcrux/pull/1446): Integrate valgrind requests when cfg `valgrind_ct_test` is set
- (libcrux-ml-dsa) [#1457](https://github.com/celabshq/libcrux/pull/1457): Add dependency on libcrux-secrets for optional valgrind integration
- (libcrux-kmac) [#1292](https://github.com/celabshq/libcrux/pull/1292): Add support for KMAC (https://github.com/kraemv)
- (libcrux-sha3) [#1292](https://github.com/celabshq/libcrux/pull/1292): Add support for incremental CShake (https://github.com/kraemv)
- (libcrux-hmac) [#1382](https://github.com/celabshq/libcrux/pull/1382): Add an incremental API

## [0.0.4] (2026-05-13)

### Fixed

- (libcrux-ml-dsa) [#1398](https://github.com/celabshq/libcrux/pull/1398): Fix incorrect AVX2 use_hint implementation
- (libcrux-ml-dsa) [#1395](https://github.com/celabshq/libcrux/pull/1395): Fully reduce iNTT inputs on AVX2
- (libcrux-chacha20poly1305) [#1386](https://github.com/celabshq/libcrux/pull/1386): Fix potential panic in `libcrux_chacha20poly1305::encrypt` (reported by @fg0x0)

### Removed

- (libcrux-hmac) [#1391](https://github.com/celabshq/libcrux/pull/1391): Remove support for HMAC-SHA1

### Changed

- [#1434](https://github.com/celabshq/libcrux/pull/1434): Update dependencies: `libcrux-hacl-rs`, `libcrux-poly1305`, `libcrux-curve25519`
- [#1433](https://github.com/celabshq/libcrux/pull/1433): Update dependencies: `libcrux-traits`, `libcrux-ed25519`, `libcrux-ml-kem`, `libcrux-kem`, `libcrux-aesgcm`, `libcrux-blake2`, `libcrux-chacha20poly1305`, `libcrux-p256`, `libcrux-curve25519`, `libcrux-sha3`, `libcrux-sha2`, `libcrux-hmac`, `libcrux-hkdf`, `libcrux-rsa`, `libcrux-ecdsa`, `libcrux-ecdh`, `libcrux-digest`, `libcrux-psq`, `libcrux-ml-dsa`, `libcrux-aead`
- [#1412](https://github.com/celabshq/libcrux/pull/1412): Update dependencies: `libcrux-aead`, `libcrux-aesgcm`, `libcrux-chacha20poly1305`, `libcrux-ecdsa`, `libcrux-hkdf`, `libcrux-hmac`, `libcrux-kem`, `libcrux-ml-dsa`, `libcrux-psq`, `libcrux-ecdh`, `libcrux-hpke-rs`
- (libcrux-ecdh) [#1385](https://github.com/celabshq/libcrux/pull/1385): Update RNG trait bounds on key generation functions from rand v0.9 `Rng` trait to rand v0.10 `Rng` trait
- (libcrux-ecdsa) [#1385](https://github.com/celabshq/libcrux/pull/1385): Dropped `Rng` bounds on `rand` feature
- (libcrux-aesgcm) [#1385](https://github.com/celabshq/libcrux/pull/1385): Remove empty cargo feature `rand`

## [0.0.3] (2026-03-19)

### Changed

- [#1368](https://github.com/celabshq/libcrux/pull/1368): Update dependencies: `libcrux-sha3`, `libcrux-ed25519`, `libcrux-ml-dsa`, `libcrux-poly1305`, `libcrux-ml-kem`, `libcrux-kem`, `libcrux-digest`, `libcrux-chacha20poly1305`, `libcrux-aead`, `libcrux-psq`
- [#1259](https://github.com/celabshq/libcrux/pull/1259): Make this crate a pure Rust re-exporter of the `libcrux` sub-crates

## [0.0.2-alpha.3] (2024-07-23)
## [0.0.1] (2023-06-13)
