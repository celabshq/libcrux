# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.0.14] (Unreleased)

### Changed

- [#XXX](https://github.com/celabshq/libcrux/pull/XXX): (Breaking, wire format) Handshake messages now starts with a protocol version byte
  (`1`). Unknown versions are rejected with the new `HandshakeError::UnsupportedVersion`.
- [#XXX](https://github.com/celabshq/libcrux/pull/XXX): (Breaking, transcript) The responder hashes its PQ KEM key into `tx1` based on the
  negotiated ciphersuite instead of on whether a PQ ciphertext was received. PQ ciphersuite messages without PQ encapsulation (and vice versa) are rejected.
- [#XXX](https://github.com/celabshq/libcrux/pull/XXX): (Breaking, transcript) `tx0` now also hashes a protocol label, the protocol version, the  ciphersuite name, the responder PQ KEM key of the negotiated ciphersuite and the outer AAD.
- [#XXX](https://github.com/celabshq/libcrux/pull/XXX): (Breaking, transcript) `tx1` now also hashes the inner AAD.
- [#XXX](https://github.com/celabshq/libcrux/pull/XXX): (Breaking, transcript) `tx2` now also hashes the responder's AAD.
- [#XXX](https://github.com/celabshq/libcrux/pull/XXX): (Breaking, wire) Initiators restore their state when reading a response fails, so a valid response can still be processed afterwards.
- [#XXX](https://github.com/celabshq/libcrux/pull/XXX): (Breaking) Initiator rejects response under different ciphersuite than first message. 
- [#XXX](https://github.com/celabshq/libcrux/pull/XXX): (Breaking) Serialized protocol version with `Session`s and check on deserialization; Increase public key binder length to 16 bytes (was 8).
- [#XXX](https://github.com/celabshq/libcrux/pull/XXX): (Breaking) The `nonce-control` feature is replaced by a separate channel type: `Session::nonce_controlled_channel` returns a `NonceControlledTransport`, whose `write_message` / `read_message` (and `*_external_encoding`) take the AEAD nonce for each message. `Transport` no longer has `set_sender_nonce` / `set_receiver_nonce` / `sender_nonce` / `receiver_nonce`. The wire format is unchanged, and the two channel types interoperate.

## [0.0.13] (2026-12-09)

### Changed

- [#1697](https://github.com/celabshq/libcrux/pull/1697): Declare MSRV (`rust-version`) 1.94.

## [0.0.12] (2026-11-19)

### Changed

- [#1674](https://github.com/celabshq/libcrux/pull/1674): Add hax annotations for ProVerif extraction

## [0.0.11] (2026-10-07)

### Changed

- [#1584](https://github.com/celabshq/libcrux/pull/1584): (Breaking) Widened the RNG bound throughout
  the crate from `CryptoRng` to `TryCryptoRng` to support fallible RNGs. This affects
  `DHPrivateKey::new`, `DHKeyPair::new`, `classic_mceliece::KeyPair::generate_key_pair`,
  `PrincipalBuilder`, `RegistrationInitiator`, `Responder`, `QueryInitiator`, and the
  builders (`build_query_initiator`, `build_registration_initiator`, `build_responder`), all of
  which now return a `Result` (or propagate one) instead of panicking or being infallible
- [#1584](https://github.com/celabshq/libcrux/pull/1584): Added a
  `HandshakeError::InsufficientRandomness` variant, now used instead of the generic
  `HandshakeError::CryptoError` when a `TryCryptoRng` fails to provide randomness
- [#1579](https://github.com/celabshq/libcrux/pull/1579): (Breaking) Align `nonce-control` handshake nonces with default nonces. Breaking, because it changes the wire format of `nonce-control` handshake messages, aligning it with the default one
- [#1594](https://github.com/celabshq/libcrux/pull/1594): Introduce `SessionError::ReachedMaxMessages` error variant for transport channel exhaustion

### Fixed

- [#1594](https://github.com/celabshq/libcrux/pull/1594): Clamp `recent_keys_upper_bound(0)` to `1` so it can no longer silently disable the responder's replay/rate-limit cache

## [0.0.10] (2026-07-15)

### Changed

- [#1534](https://github.com/celabshq/libcrux/pull/1534): Update dependencies: `libcrux-traits`, `libcrux-sha2`, `libcrux-aes`, `libcrux-chacha20poly1305`, `libcrux-ml-dsa`, `libcrux-ml-kem`, `libcrux-ed25519`, `libcrux-hmac`, `libcrux-hkdf`, `libcrux-ecdh`, `libcrux-kem`

## [0.0.9] (2026-05-13)

### Changed

- [#1433](https://github.com/celabshq/libcrux/pull/1433): Update dependencies: `libcrux-traits`, `libcrux-ed25519`, `libcrux-ml-kem`, `libcrux-kem`, `libcrux-aesgcm`, `libcrux-chacha20poly1305`, `libcrux-sha2`, `libcrux-hmac`, `libcrux-hkdf`, `libcrux-ecdh`, `libcrux-ml-dsa`
- [#1412](https://github.com/celabshq/libcrux/pull/1412): Update dependencies: `libcrux-chacha20poly1305`, `libcrux-hmac`, `libcrux-aesgcm`, `libcrux-ecdh`, `libcrux-ml-dsa`

### Removed

- [#1417](https://github.com/celabshq/libcrux/pull/1417): Remove PSQv1

## [0.0.8] (2026-03-19)

### Added 

- [#1364](https://github.com/celabshq/libcrux/pull/1364): Add functions for external message encoding to `Channel` trait
- [#1339](https://github.com/celabshq/libcrux/pull/1339): Expose `Transport` struct and add external nonce-control feature

### Changed

- [#1368](https://github.com/celabshq/libcrux/pull/1368): Update dependencies: `libcrux-sha3`, `libcrux-ed25519`, `libcrux-ml-dsa`, `libcrux-ml-kem`, `libcrux-kem`, `libcrux-chacha20poly1305`
- [#1364](https://github.com/celabshq/libcrux/pull/1364): 
    - Return `RateLimit` error in handshake responder on receiving a recently seen initiator key
    - Always error on ciphersuite mismatch in handshake responder
    - Remove `tls_codec` types from `HandshakeMessage` and `TransportMessage` types
- [#1339](https://github.com/celabshq/libcrux/pull/1339): Leave receiver nonce unchanged on decryption failure

### Fixed

- [#1364](https://github.com/celabshq/libcrux/pull/1364): Make `Transport::receiver_nonce` return the receiver nonce instead of the sender nonce

## [0.0.7] (2026-02-12)

### Added

- [#1307](https://github.com/celabshq/libcrux/pull/1307): Expose additional functionalities on the DHKEM (https://github.com/jstuczyn)
- [#1298](https://github.com/celabshq/libcrux/pull/1298): Propagate import/export functions from CMC crate (https://github.com/georgio)

### Fixed

- [#1319](https://github.com/celabshq/libcrux/pull/1319): Propagate AEADError instead of panicking
- [#1301](https://github.com/celabshq/libcrux/pull/1301): Fix broken clamping check for imported X25519 secret keys

### Changed

- [#1324](https://github.com/celabshq/libcrux/pull/1324): Update dependencies: `libcrux-traits`, `libcrux-ecdh`, `libcrux-ml-kem`, `libcrux-ed25519`, `libcrux-kem`, `libcrux-chacha20poly1305`, `libcrux-aesgcm`, `libcrux-sha2`, `libcrux-hmac` `libcrux-ml-dsa`, `libcrux-hkdf`

## [0.0.6] (2026-01-22)

- [#1294](https://github.com/celabshq/libcrux/pull/1294): Allow import of X25519 private and public keys (https://github.com/georgio)
- [#1278](https://github.com/celabshq/libcrux/pull/1278): Allow import of secrets into sessions. (Breaking, since session binding to principal public keys is now optional.)
- [#1280](https://github.com/celabshq/libcrux/pull/1280): Update dependencies `libcrux-sha3`, `libcrux-ml-kem`, `libcrux-ml-dsa`
- [#1248](https://github.com/celabshq/libcrux/pull/1248):
    - Add signature-based authentication (breaking because ciphersuite IDs have changed)
    - Add AES-GCM 128 ciphersuite support
    - Add secret export API to `Session`
    - Add support for retrieving initiator authenticator mid-handshake from Responder
    - Update `Session` deserialization API to accept initiator authenticator instead of initiator DH public key only (breaking)
    - Update `Session` serialization API to require initiator authenticator and responder public keys as inputs to enforce serializer has access to all information needed to deserialize

## [0.0.5] (2025-11-05)

- [#1108](https://github.com/celabshq/libcrux/pull/1108): Allow using Classic McEliece for PQ KEM
- [#1091](https://github.com/celabshq/libcrux/pull/1091): Allow derivation of an Unregistered PSK
- [#1081](https://github.com/celabshq/libcrux/pull/1081): Session storage
- [#1079](https://github.com/celabshq/libcrux/pull/1079): Use TLSCodec for Serialization/Deserialization in PSQv1
- [#1048](https://github.com/celabshq/libcrux/pull/1048): PSQv2
