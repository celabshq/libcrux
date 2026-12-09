//! Tests of the incremental API on inputs that are not produced by this crate: arbitrary state
//! and key pair bytes, non-canonical public keys, short buffers, and keys and states of another
//! parameter set.
#![cfg(feature = "incremental")]

const Q: i16 = 3329;

/// Byte patterns for "arbitrary" inputs: the extremes of `i16` and a few mixed ones.
const PATTERNS: [u8; 6] = [0x00, 0x7f, 0x80, 0xff, 0x13, 0xa5];

/// Fill `len` bytes from a pattern, varying it so neighbouring `i16`s differ.
fn bytes<const N: usize>(pattern: u8) -> [u8; N] {
    core::array::from_fn(|i| pattern.wrapping_mul(i as u8 | 1).wrapping_add(i as u8 >> 3))
}

/// The bound on `r_as_ntt`, the secret key and the matrix coefficients.
const BOUND: i16 = Q - 1;

/// The bound 𝜂₂ on the `error2` coefficients.
const ETA2: i16 = 2;

/// Whether every little-endian `i16` in `bytes` lies in `min..=max`.
fn i16s_in_range(bytes: &[u8], min: i16, max: i16) -> bool {
    bytes
        .chunks_exact(2)
        .map(|c| i16::from_le_bytes([c[0], c[1]]))
        .all(|x| (min..=max).contains(&x))
}

/// Set the `i`-th little-endian `i16` in `bytes`.
fn set_i16(bytes: &mut [u8], i: usize, value: i16) {
    bytes[2 * i..2 * i + 2].copy_from_slice(&value.to_le_bytes());
}

/// Set the `i`-th 12-bit coefficient of an encoded vector.
fn set_12(bytes: &mut [u8], i: usize, value: u16) {
    let mut coefficients = decode_12(bytes);
    coefficients[i] = value;
    encode_12(&coefficients, bytes);
}

/// The 12-bit coefficients of an encoded vector.
fn decode_12(bytes: &[u8]) -> Vec<u16> {
    bytes
        .chunks_exact(3)
        .flat_map(|b| {
            let (b0, b1, b2) = (u16::from(b[0]), u16::from(b[1]), u16::from(b[2]));
            [b0 | ((b1 & 0x0f) << 8), (b1 >> 4) | (b2 << 4)]
        })
        .collect()
}

fn encode_12(coefficients: &[u16], out: &mut [u8]) {
    for (c, o) in coefficients.chunks_exact(2).zip(out.chunks_exact_mut(3)) {
        o[0] = c[0] as u8;
        o[1] = ((c[0] >> 8) as u8 & 0x0f) | ((c[1] & 0x0f) as u8) << 4;
        o[2] = (c[1] >> 4) as u8;
    }
}

macro_rules! incremental_tests {
    ($name:ident) => {
        mod $name {
            use super::*;
            use libcrux_ml_kem::$name::incremental::*;

            const STATE_LEN: usize = encaps_state_len();
            const PK2_LEN: usize = pk2_len();
            const KEY_PAIR_LEN: usize = key_pair_len();
            const K: usize = PK2_LEN / 384;

            fn ciphertexts(pattern: u8) -> (Ciphertext1, Ciphertext2) {
                let mut ct1 = Ciphertext1 {
                    value: [0u8; Ciphertext1::len()],
                };
                ct1.value
                    .iter_mut()
                    .enumerate()
                    .for_each(|(i, b)| *b = pattern ^ i as u8);
                let mut ct2 = Ciphertext2 {
                    value: [0u8; Ciphertext2::len()],
                };
                ct2.value
                    .iter_mut()
                    .enumerate()
                    .for_each(|(i, b)| *b = pattern ^ (i * 3) as u8);
                (ct1, ct2)
            }

            /// A key pair, an honest encapsulation state and the ciphertexts.
            fn honest(
                seed: u8,
            ) -> (
                KeyPairBytes,
                [u8; STATE_LEN],
                [u8; 32],
                Ciphertext1,
                Ciphertext2,
            ) {
                let key_pair = KeyPairBytes::from_seed([seed; 64]);
                let mut state = [0u8; STATE_LEN];
                let mut ss = [0u8; 32];
                let ct1 =
                    encapsulate1(key_pair.pk1(), [seed ^ 0x5a; 32], &mut state, &mut ss).unwrap();
                let ct2 = encapsulate2(&state, key_pair.pk1(), key_pair.pk2()).unwrap();
                (key_pair, state, ss, ct1, ct2)
            }

            /// Offsets into the serialized state and key pair.
            const R_LEN: usize = 512 * K;
            const E2: core::ops::Range<usize> = R_LEN..R_LEN + 512;
            const SK: usize = 64 + PK2_LEN;
            const MATRIX: usize = SK + 512 * K + 32;

            /// Whether `encapsulate2` should accept `state`.
            fn state_is_valid(state: &[u8]) -> bool {
                i16s_in_range(&state[..R_LEN], -BOUND, BOUND)
                    && i16s_in_range(&state[E2], -ETA2, ETA2)
            }

            /// `H(ek)` for the public key `ek = pk2 || seed` in the serialized `key`.
            fn pk_hash(key: &[u8]) -> [u8; 32] {
                libcrux_sha3::sha256(&[&key[64..SK], &key[..32]].concat())
            }

            /// A `pk1` that `pk2` belongs to, so that `encapsulate2` accepts or rejects
            /// `pk2` based on its coefficients alone.
            fn pk1_for(pk2: &[u8]) -> [u8; 64] {
                let seed = [0x42; 32];
                let mut pk1 = [0u8; 64];
                pk1[..32].copy_from_slice(&seed);
                pk1[32..].copy_from_slice(&libcrux_sha3::sha256(&[pk2, &seed].concat()));
                pk1
            }

            /// Set the public key hash in `key` to match its public key.
            fn rehash(key: &mut [u8]) {
                let hash = pk_hash(key);
                key[32..64].copy_from_slice(&hash);
            }

            /// Whether `decapsulate_incremental_key` should accept `key`.
            fn key_is_valid(key: &[u8]) -> bool {
                decode_12(&key[64..SK]).iter().all(|&c| c < Q as u16)
                    && i16s_in_range(&key[SK..SK + 512 * K], -BOUND, BOUND)
                    && i16s_in_range(&key[MATRIX..], 0, BOUND)
                    && key[32..64] == pk_hash(key)
            }

            #[test]
            fn arbitrary_state_and_pk2() {
                for p in PATTERNS {
                    for q in PATTERNS {
                        let state = bytes::<STATE_LEN>(p);
                        let pk2 = bytes::<PK2_LEN>(q);
                        let valid =
                            state_is_valid(&state) && decode_12(&pk2).iter().all(|&c| c < Q as u16);
                        let pk1 = pk1_for(&pk2);
                        assert_eq!(encapsulate2(&state, &pk1, &pk2).is_ok(), valid);
                    }
                }
            }

            #[test]
            fn arbitrary_key_pair_bytes() {
                for p in PATTERNS {
                    let (ct1, ct2) = ciphertexts(p);
                    let key = bytes::<KEY_PAIR_LEN>(p);
                    assert_eq!(
                        decapsulate_incremental_key(&key, &ct1, &ct2).is_ok(),
                        key_is_valid(&key)
                    );
                    let sk = bytes::<{ key_pair_compressed_len() }>(p);
                    let _ = decapsulate_compressed_key(&sk, &ct1, &ct2);
                }
            }

            #[test]
            fn honest_round_trip() {
                for seed in 0..4u8 {
                    let (key_pair, state, ss, ct1, ct2) = honest(seed);
                    assert!(state_is_valid(&state));
                    assert!(key_is_valid(key_pair.as_ref()));
                    let decapsulated =
                        decapsulate_incremental_key(key_pair.as_ref(), &ct1, &ct2).unwrap();
                    assert_eq!(decapsulated, ss);
                }
            }

            /// A state is accepted iff `r_as_ntt` is in `[-3328, 3328]` and `error2` in
            /// `[-2, 2]`, at either end of each. The randomness is not checked.
            #[test]
            fn state_out_of_range_is_rejected() {
                let (key_pair, state, _, _, _) = honest(1);
                let (pk1, pk2) = (key_pair.pk1(), key_pair.pk2());
                let r_last = R_LEN / 2 - 1;
                let e2_first = R_LEN / 2;
                let e2_last = e2_first + 255;
                for (i, min, max) in [
                    (0, -BOUND, BOUND),
                    (r_last, -BOUND, BOUND),
                    (e2_first, -ETA2, ETA2),
                    (e2_last, -ETA2, ETA2),
                ] {
                    for (value, ok) in [
                        (min, true),
                        (max, true),
                        (min - 1, false),
                        (max + 1, false),
                        (i16::MIN, false),
                        (i16::MAX, false),
                    ] {
                        let mut bad = state;
                        set_i16(&mut bad, i, value);
                        let expected = (!ok).then_some(Error::InvalidState);
                        assert_eq!(encapsulate2(&bad, pk1, pk2).err(), expected, "{i}: {value}");
                    }
                }

                let mut randomness = state;
                randomness[STATE_LEN - 32..].fill(0xff);
                assert!(encapsulate2(&randomness, pk1, pk2).is_ok());
            }

            /// `encapsulate2` rejects a `pk2` that does not belong to `pk1`.
            #[test]
            fn mismatched_pk2_is_rejected() {
                let (key_pair, state, _, _, _) = honest(6);
                let (other, _, _, _, _) = honest(7);
                let (pk1, pk2) = (key_pair.pk1(), key_pair.pk2());
                assert!(encapsulate2(&state, pk1, pk2).is_ok());
                for (pk1, pk2) in [(pk1, other.pk2()), (other.pk1(), pk2)] {
                    assert_eq!(
                        encapsulate2(&state, pk1, pk2).err(),
                        Some(Error::InvalidPublicKey)
                    );
                }
                // A wrong seed or hash.
                for i in [0, 31, 32, 63] {
                    let mut bad = *pk1;
                    bad[i] ^= 1;
                    assert_eq!(
                        encapsulate2(&state, &bad, pk2).err(),
                        Some(Error::InvalidPublicKey),
                        "{i}"
                    );
                }

                #[cfg(feature = "alloc")]
                {
                    let pk1 = PublicKey1::try_from(pk1 as &[u8]).unwrap();
                    let other_pk1 = PublicKey1::try_from(other.pk1() as &[u8]).unwrap();
                    let (_, a_state, _) = alloc::encapsulate1(&pk1, [6; 32]);
                    assert!(alloc::encapsulate2(a_state.as_ref(), &pk1, pk2).is_ok());
                    assert_eq!(
                        alloc::encapsulate2(a_state.as_ref(), &pk1, other.pk2()).err(),
                        Some(Error::InvalidPublicKey)
                    );
                    assert_eq!(
                        alloc::encapsulate2(a_state.as_ref(), &other_pk1, pk2).err(),
                        Some(Error::InvalidPublicKey)
                    );
                }
            }

            /// A key pair is accepted iff the secret key is in `[-3328, 3328]`, the matrix in
            /// `[0, 3328]` and `pk2` below q, at either end of each.
            #[test]
            fn key_pair_out_of_range_is_rejected() {
                let (key_pair, _, _, ct1, ct2) = honest(2);
                let key = key_pair.as_ref();
                let sk_first = SK / 2;
                let sk_last = sk_first + 256 * K - 1;
                let matrix_first = MATRIX / 2;
                let matrix_last = KEY_PAIR_LEN / 2 - 1;
                for (i, min, max) in [
                    (sk_first, -BOUND, BOUND),
                    (sk_last, -BOUND, BOUND),
                    (matrix_first, 0, BOUND),
                    (matrix_last, 0, BOUND),
                ] {
                    for (value, ok) in [
                        (min, true),
                        (max, true),
                        (min - 1, false),
                        (max + 1, false),
                        (i16::MIN, false),
                        (i16::MAX, false),
                    ] {
                        let mut bad = key.to_vec();
                        set_i16(&mut bad, i, value);
                        let expected = (!ok).then_some(Error::InvalidKeyPair);
                        let result = decapsulate_incremental_key(&bad, &ct1, &ct2);
                        assert_eq!(result.err(), expected, "{i}: {value}");
                    }
                }

                for (i, value, expected) in [
                    (0, Q as u16 - 1, None),
                    (0, Q as u16, Some(Error::InvalidPublicKey)),
                    (256 * K - 1, 4095, Some(Error::InvalidPublicKey)),
                ] {
                    let mut bad = key.to_vec();
                    set_12(&mut bad[64..SK], i, value);
                    rehash(&mut bad);
                    let result = decapsulate_incremental_key(&bad, &ct1, &ct2);
                    assert_eq!(result.err(), expected, "pk2 {i}: {value}");
                }
            }

            /// A key pair is accepted iff the hash in `pk1` is the hash of the public key
            /// `pk2 || seed` (FIPS 203, 7.3).
            #[test]
            fn key_pair_hash_is_checked() {
                let (key_pair, _, ss, ct1, ct2) = honest(4);
                let key = key_pair.as_ref();
                // Bytes of the seed, the hash and pk2.
                for i in [0, 31, 32, 63, 64, SK - 1] {
                    let mut bad = key.to_vec();
                    bad[i] ^= 1;
                    // A flipped bit in pk2 may also take a coefficient to q or above.
                    let canonical = decode_12(&bad[64..SK]).iter().all(|&c| c < Q as u16);
                    let expected = if canonical {
                        Error::InvalidKeyPair
                    } else {
                        Error::InvalidPublicKey
                    };
                    assert!(!key_is_valid(&bad), "{i}");
                    let result = decapsulate_incremental_key(&bad, &ct1, &ct2);
                    assert_eq!(result.err(), Some(expected), "{i}");

                    // With a matching hash, the seed and pk2 changes are accepted again.
                    if !(32..64).contains(&i) {
                        rehash(&mut bad);
                        assert_eq!(key_is_valid(&bad), canonical, "{i}");
                        let result = decapsulate_incremental_key(&bad, &ct1, &ct2);
                        assert_eq!(result.is_ok(), canonical, "{i}");
                    }
                }
                assert_eq!(decapsulate_incremental_key(key, &ct1, &ct2).unwrap(), ss);
            }

            /// The compressed key has the layout of an ML-KEM private key, so it can be
            /// validated with `validate_private_key_only`, as the documentation of
            /// `decapsulate_compressed_key` says.
            #[test]
            fn compressed_key_validates_as_private_key() {
                use libcrux_ml_kem::{$name::portable::validate_private_key_only, MlKemPrivateKey};

                let key_pair = KeyPairCompressedBytes::from_seed([11; 64]);
                let sk = *key_pair.sk();
                assert!(validate_private_key_only(&MlKemPrivateKey::from(sk)));

                // A changed bit in the public key or in its hash.
                let hash = 768 * K + 32;
                for i in [384 * K, hash - 1, hash, hash + 31] {
                    let mut bad = sk;
                    bad[i] ^= 1;
                    assert!(
                        !validate_private_key_only(&MlKemPrivateKey::from(bad)),
                        "{i}"
                    );
                }
            }

            /// A non-canonical `pk2` (a coefficient of at least q) is rejected by
            /// `encapsulate2` and `validate_pk`, even with a `pk1` it belongs to.
            #[test]
            fn non_canonical_pk2_is_rejected() {
                let (key_pair, state, _, _, _) = honest(3);
                let pk2 = key_pair.pk2();
                for (i, value, expected) in [
                    (0, Q as u16 - 1, None),
                    (0, Q as u16, Some(Error::InvalidPublicKey)),
                    (256 * K - 1, Q as u16, Some(Error::InvalidPublicKey)),
                    (256 * K - 1, 4095, Some(Error::InvalidPublicKey)),
                ] {
                    let mut bad = *pk2;
                    set_12(&mut bad, i, value);
                    let bad_pk1 = pk1_for(&bad);
                    assert_eq!(
                        encapsulate2(&state, &bad_pk1, &bad).err(),
                        expected,
                        "{i}: {value}"
                    );
                    #[cfg(feature = "alloc")]
                    {
                        let keys = alloc::generate_key_pair([3; 64]);
                        let mut pk1 = [0u8; 64];
                        keys.pk1_bytes(&mut pk1).unwrap();
                        let pk1 = PublicKey1::try_from(&pk1 as &[u8]).unwrap();
                        let (_, a_state, _) = alloc::encapsulate1(&pk1, [3; 32]);
                        let bad_pk1 = PublicKey1::try_from(&bad_pk1 as &[u8]).unwrap();
                        let result = alloc::encapsulate2(a_state.as_ref(), &bad_pk1, &bad);
                        assert_eq!(result.err(), expected, "alloc {i}: {value}");
                    }
                }

                // Every coefficient shifted by q where it still fits in 12 bits.
                let mut coefficients = decode_12(pk2);
                for c in coefficients.iter_mut() {
                    if *c + (Q as u16) < 4096 {
                        *c += Q as u16;
                    }
                }
                let mut non_canonical = [0u8; PK2_LEN];
                encode_12(&coefficients, &mut non_canonical);
                assert_ne!(&non_canonical, pk2);
                assert_eq!(
                    encapsulate2(&state, &pk1_for(&non_canonical), &non_canonical).err(),
                    Some(Error::InvalidPublicKey)
                );

                // Even with the hash of the non-canonical key, validation fails.
                let pk1 = key_pair.pk1();
                let mut ek = non_canonical.to_vec();
                ek.extend_from_slice(&pk1[..32]);
                let mut pk1_bad = *pk1;
                pk1_bad[32..].copy_from_slice(&libcrux_sha3::sha256(&ek));
                assert!(validate_pk_bytes(&pk1_bad, &non_canonical).is_err());
                assert!(validate_pk_bytes(pk1, pk2).is_ok());
            }

            #[test]
            fn validate_pk_checks() {
                let key_pair = KeyPairBytes::from_seed([4; 64]);
                let (pk1, pk2) = (key_pair.pk1(), key_pair.pk2());
                let pk1_struct = PublicKey1::try_from(pk1 as &[u8]).unwrap();
                assert!(validate_pk(&pk1_struct, pk2).is_ok());
                assert!(validate_pk_bytes(pk1, pk2).is_ok());

                // Wrong hash, wrong seed, wrong lengths.
                for i in [0, 31, 32, 63] {
                    let mut bad = *pk1;
                    bad[i] ^= 1;
                    assert!(validate_pk_bytes(&bad, pk2).is_err());
                }
                let mut bad_pk2 = *pk2;
                bad_pk2[7] ^= 1;
                assert!(validate_pk(&pk1_struct, &bad_pk2).is_err());
                assert!(validate_pk_bytes(&pk1[..63], pk2).is_err());
                assert!(validate_pk_bytes(pk1, &pk2[..PK2_LEN - 1]).is_err());
                assert!(validate_pk(&pk1_struct, &pk2[..PK2_LEN - 1]).is_err());
                let mut long = pk2.to_vec();
                long.push(0);
                assert!(validate_pk(&pk1_struct, &long).is_err());
                assert!(PublicKey1::try_from(&pk1[..63]).is_err());
            }

            #[test]
            fn short_buffers_are_errors() {
                let key_pair = KeyPairBytes::from_seed([5; 64]);
                let pk1 = key_pair.pk1();
                let mut state = [0u8; STATE_LEN];
                let mut ss = [0u8; 32];
                let output = Some(Error::InvalidOutputLength);
                let input = Some(Error::InvalidInputLength);
                for n in [0, 1, STATE_LEN - 1] {
                    let result = encapsulate1(pk1, [6; 32], &mut state[..n], &mut ss);
                    assert_eq!(result.err(), output, "state {n}");
                }
                for n in [0, 31] {
                    let result = encapsulate1(pk1, [6; 32], &mut state, &mut ss[..n]);
                    assert_eq!(result.err(), output, "ss {n}");
                }
                let result = encapsulate1(&pk1[..63], [6; 32], &mut state, &mut ss);
                assert_eq!(result.err(), input);
                // Longer buffers are fine.
                let mut long_state = vec![0u8; STATE_LEN + 7];
                let mut long_ss = [0u8; 40];
                assert!(encapsulate1(pk1, [6; 32], &mut long_state, &mut long_ss).is_ok());

                let mut out = vec![0u8; KEY_PAIR_LEN];
                for n in [0, 1, KEY_PAIR_LEN - 1] {
                    let result = generate_key_pair([5; 64], &mut out[..n]);
                    assert_eq!(result.err(), output, "key pair {n}");
                }
                assert!(generate_key_pair([5; 64], &mut out).is_ok());
                assert_eq!(&out[..], key_pair.as_ref());

                let (ct1, ct2) = ciphertexts(0);
                for n in [0, 1, KEY_PAIR_LEN - 1] {
                    let result = decapsulate_incremental_key(&key_pair.as_ref()[..n], &ct1, &ct2);
                    assert_eq!(result.err(), input, "decapsulate {n}");
                }
            }

            #[cfg(feature = "alloc")]
            #[test]
            fn alloc_pk_bytes() {
                let keys = alloc::generate_key_pair([7; 64]);
                let serialized = KeyPairBytes::from_seed([7; 64]);

                let mut pk2 = vec![0u8; PK2_LEN + 3];
                assert!(keys.pk2_bytes(&mut pk2[..PK2_LEN - 1]).is_err());
                assert!(keys.pk2_bytes(&mut pk2[..0]).is_err());
                keys.pk2_bytes(&mut pk2).unwrap();
                assert_eq!(&pk2[..PK2_LEN], serialized.pk2());
                assert_eq!(&pk2[PK2_LEN..], &[0, 0, 0]);

                let mut pk1 = [0u8; 64];
                assert!(keys.pk1_bytes(&mut pk1[..63]).is_err());
                keys.pk1_bytes(&mut pk1).unwrap();
                assert_eq!(&pk1, serialized.pk1());
            }

            /// The `alloc` encapsulation agrees with the serialized one.
            #[cfg(feature = "alloc")]
            #[test]
            fn alloc_round_trip() {
                let (key_pair, state, ss, ct1, ct2) = honest(8);
                let keys = alloc::generate_key_pair([8; 64]);
                let pk1 = PublicKey1::try_from(key_pair.pk1() as &[u8]).unwrap();
                let (a_ct1, a_state, a_ss) = alloc::encapsulate1(&pk1, [8 ^ 0x5a; 32]);
                assert_eq!(a_ct1.value, ct1.value);
                assert_eq!(a_ss, ss);
                let a_ct2 = alloc::encapsulate2(a_state.as_ref(), &pk1, key_pair.pk2()).unwrap();
                assert_eq!(a_ct2.value, ct2.value);
                assert!(alloc::encapsulate2(
                    a_state.as_ref(),
                    &pk1,
                    &key_pair.pk2()[..PK2_LEN - 1]
                )
                .is_err());
                assert_eq!(alloc::decapsulate(keys.as_ref(), &ct1, &ct2).unwrap(), ss);
                let _ = state;
            }
        }
    };
}

#[cfg(feature = "mlkem512")]
incremental_tests!(mlkem512);
#[cfg(feature = "mlkem768")]
incremental_tests!(mlkem768);
#[cfg(feature = "mlkem1024")]
incremental_tests!(mlkem1024);

/// Keys and states of one parameter set are rejected by every other one.
#[cfg(all(
    feature = "alloc",
    feature = "mlkem512",
    feature = "mlkem768",
    feature = "mlkem1024"
))]
#[test]
fn alloc_parameter_set_mismatch() {
    use libcrux_ml_kem::{mlkem1024, mlkem512, mlkem768};

    macro_rules! keys_and_state {
        ($m:ident) => {{
            let keys = $m::incremental::alloc::generate_key_pair([9; 64]);
            let mut pk1 = [0u8; 64];
            keys.pk1_bytes(&mut pk1).unwrap();
            let pk1 = $m::incremental::PublicKey1::try_from(&pk1 as &[u8]).unwrap();
            let (_, state, _) = $m::incremental::alloc::encapsulate1(&pk1, [10; 32]);
            (keys, state)
        }};
    }
    macro_rules! rejects {
        ($m:ident, $keys:expr, $state:expr) => {{
            let pk1 = $m::incremental::PublicKey1::try_from(&[0u8; 64] as &[u8]).unwrap();
            let pk2 = [0u8; $m::incremental::pk2_len()];
            assert_eq!(
                $m::incremental::alloc::encapsulate2($state, &pk1, &pk2).err(),
                Some($m::incremental::Error::InvalidState)
            );
            let ct1 = $m::incremental::Ciphertext1 {
                value: [0u8; $m::incremental::Ciphertext1::len()],
            };
            let ct2 = $m::incremental::Ciphertext2 {
                value: [0u8; $m::incremental::Ciphertext2::len()],
            };
            assert_eq!(
                $m::incremental::alloc::decapsulate($keys, &ct1, &ct2).err(),
                Some($m::incremental::Error::InvalidKeyPair)
            );
        }};
    }

    let (k512, s512) = keys_and_state!(mlkem512);
    let (k768, s768) = keys_and_state!(mlkem768);
    let (k1024, s1024) = keys_and_state!(mlkem1024);

    rejects!(mlkem512, k768.as_ref(), s768.as_ref());
    rejects!(mlkem512, k1024.as_ref(), s1024.as_ref());
    rejects!(mlkem768, k512.as_ref(), s512.as_ref());
    rejects!(mlkem768, k1024.as_ref(), s1024.as_ref());
    rejects!(mlkem1024, k512.as_ref(), s512.as_ref());
    rejects!(mlkem1024, k768.as_ref(), s768.as_ref());
}
