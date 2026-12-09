use libcrux_ml_kem::{MlKemCiphertext, MlKemPrivateKey};
use libcrux_sha3::shake256;
use rand::{rng, rngs::SysRng, TryRng};

const SHARED_SECRET_SIZE: usize = 32;

fn random_array<const L: usize>() -> [u8; L] {
    let mut rng = SysRng;
    let mut seed = [0; L];
    rng.try_fill_bytes(&mut seed).unwrap();
    seed
}

macro_rules! impl_consistency {
    ($name:ident, $key_gen:expr, $encaps:expr, $decaps:expr) => {
        #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
        #[test]
        fn $name() {
            let randomness = random_array();
            let key_pair = $key_gen(randomness);
            let randomness = random_array();
            let (ciphertext, shared_secret) = $encaps(key_pair.public_key(), randomness);
            let shared_secret_decapsulated = $decaps(key_pair.private_key(), &ciphertext);
            assert_eq!(
                shared_secret, shared_secret_decapsulated,
                "lhs: shared_secret, rhs: shared_secret_decapsulated"
            );

            // If the randomness was not enough for the rejection sampling step
            // in key-generation and encapsulation, simply return without
            // failing.
        }
    };
}

macro_rules! impl_consistency_unpacked {
    ($name:ident, $modp:path) => {
        #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
        #[test]
        fn $name() {
            use $modp as p;

            let randomness = random_array();

            // Generate unpacked key
            let key_pair_unpacked = p::unpacked::generate_key_pair(randomness);

            // Generate regular key
            let key_pair = p::generate_key_pair(randomness);

            // Ensure the two keys are the same
            let serialized_public_key =
                p::unpacked::key_pair_serialized_public_key(&key_pair_unpacked);
            assert_eq!(
                key_pair.public_key().as_slice(),
                serialized_public_key.as_slice()
            );
            let mut re_unpacked_public_key = Default::default();
            p::unpacked::unpacked_public_key(key_pair.public_key(), &mut re_unpacked_public_key);
            let mut serialized_public_key = Default::default();
            p::unpacked::serialized_public_key(&re_unpacked_public_key, &mut serialized_public_key);
            assert_eq!(
                serialized_public_key.as_slice(),
                key_pair.public_key().as_slice()
            );
            let mut serialized_private_key = Default::default();
            p::unpacked::key_pair_serialized_private_key_mut(
                &key_pair_unpacked,
                &mut serialized_private_key,
            );
            assert_eq!(
                serialized_private_key.as_slice(),
                key_pair.private_key().as_slice()
            );

            // Unpacked key from the serialized private key
            let mut new_kp = Default::default();
            p::unpacked::key_pair_from_private_mut(&serialized_private_key, &mut new_kp);

            let randomness = random_array();
            let (ciphertext, shared_secret) = p::encapsulate(key_pair.public_key(), randomness);
            let (ciphertext_unpacked, shared_secret_unpacked) =
                p::unpacked::encapsulate(&key_pair_unpacked.public_key, randomness);
            assert_eq!(
                shared_secret, shared_secret_unpacked,
                "lhs: shared_secret, rhs: shared_secret_unpacked"
            );
            assert_eq!(
                ciphertext.as_slice(),
                ciphertext_unpacked.as_slice(),
                "lhs: ciphertext, rhs: ciphertext_unpacked"
            );

            // Check with re-assembled new_kp
            let (ciphertext_unpacked, shared_secret_unpacked) =
                p::unpacked::encapsulate(&new_kp.public_key, randomness);
            assert_eq!(
                shared_secret, shared_secret_unpacked,
                "lhs: shared_secret, rhs: shared_secret_unpacked"
            );
            assert_eq!(
                ciphertext.as_slice(),
                ciphertext_unpacked.as_slice(),
                "lhs: ciphertext, rhs: ciphertext_unpacked"
            );

            let shared_secret_decapsulated =
                p::unpacked::decapsulate(&key_pair_unpacked, &ciphertext);
            let shared_secret = p::decapsulate(key_pair.private_key(), &ciphertext);
            assert_eq!(
                shared_secret_unpacked, shared_secret_decapsulated,
                "lhs: shared_secret_unpacked, rhs: shared_secret_decapsulated"
            );
            assert_eq!(
                shared_secret, shared_secret_decapsulated,
                "lhs: shared_secret, rhs: shared_secret_decapsulated"
            );

            // Check with re-assembled new_kp
            let shared_secret_decapsulated = p::unpacked::decapsulate(&new_kp, &ciphertext);
            assert_eq!(
                shared_secret_unpacked, shared_secret_decapsulated,
                "lhs: shared_secret_unpacked, rhs: shared_secret_decapsulated"
            );

            // If the randomness was not enough for the rejection sampling step
            // in key-generation and encapsulation, simply return without
            // failing.
        }
    };
}

#[cfg(feature = "incremental")]
macro_rules! impl_consistency_incremental {
    ($name:ident, $modp:path) => {
        #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
        #[cfg(feature = "alloc")]
        #[test]
        fn $name() {
            use $modp::{incremental::*, portable::unpacked};

            let key_gen_randomness = random_array();

            // Generate key pair.
            // Alloc (platform dependent keys)
            let key_pair = alloc::generate_key_pair(key_gen_randomness);
            // Serialized keys
            let mut key_pair_bytes = [0u8; key_pair_len()];
            generate_key_pair(key_gen_randomness, &mut key_pair_bytes).unwrap();
            // Compressed, serialized keys
            let key_pair_bytes_compressed = KeyPairCompressedBytes::from_seed(key_gen_randomness);

            // Get pk1 and pk2 to send out.
            let mut pk1_bytes = [0u8; 64];
            key_pair.pk1_bytes(&mut pk1_bytes).unwrap();

            let mut pk2_bytes = [0u8; pk2_len()];
            key_pair.pk2_bytes(&mut pk2_bytes).unwrap();

            // Check that the keys are the same
            assert_eq!(pk1_bytes, pk1(&key_pair_bytes));
            assert_eq!(pk2_bytes, pk2(&key_pair_bytes));
            // Same for the compressed key pair
            assert_eq!(&pk1_bytes, key_pair_bytes_compressed.pk1());
            assert_eq!(&pk2_bytes, key_pair_bytes_compressed.pk2());

            // The other party encapsulates to pk1 ...
            let encaps_randomness = random_array();
            let (ct1, ct2, shared_secret) = {
                let pk1 = PublicKey1::try_from(&pk1_bytes as &[u8]).unwrap();
                let (ct1, state, dyn_ss) = alloc::encapsulate1(&pk1, encaps_randomness);
                debug_assert_eq!(ct1.value.len(), Ciphertext1::len());

                // encaps1 with serialized state
                let mut serialized_state = [0u8; encaps_state_len()];
                let mut shared_secret_serialized = [0u8; SHARED_SECRET_SIZE];
                let ct12 = encapsulate1(
                    &pk1_bytes,
                    encaps_randomness,
                    &mut serialized_state,
                    &mut shared_secret_serialized,
                )
                .unwrap();
                assert_eq!(ct1.value, ct12.value);

                // Check the public key for consistency.
                assert!(validate_pk(&pk1, &pk2_bytes).is_ok());

                // ... and then to pk2.
                // pk2 is passed in as bytes because the deserializaiton is runtime
                // platform dependent.
                let ct2 = alloc::encapsulate2(state.as_ref(), &pk1, &pk2_bytes).unwrap();
                debug_assert_eq!(ct2.value.len(), Ciphertext2::len());

                // encaps2 with serialized state
                let ct22 = encapsulate2(&serialized_state, &pk1_bytes, &pk2_bytes).unwrap();
                assert_eq!(ct2.value, ct22.value);

                assert_eq!(dyn_ss, shared_secret_serialized);
                (ct1, ct2, dyn_ss)
            };

            // The initiator decapsulates the two ciphertexts.
            // Alloc (platform dependent keys)
            let shared_secret_decaps = alloc::decapsulate(key_pair.as_ref(), &ct1, &ct2).unwrap();
            // Serialized key
            let shared_secret_decaps2 =
                decapsulate_incremental_key(&key_pair_bytes, &ct1, &ct2).unwrap();
            // Compressed, serialized key
            let sk = key_pair_bytes_compressed.sk();
            let shared_secret_decaps3 = decapsulate_compressed_key(sk, &ct1, &ct2);

            // Check the shared secret.
            assert_eq!(shared_secret_decaps, shared_secret);
            assert_eq!(shared_secret_decaps2, shared_secret);
            assert_eq!(shared_secret_decaps3, shared_secret);

            // Compute comparison shared secrets and ciphertexts with the other APIs
            let key_pair = unpacked::generate_key_pair(key_gen_randomness);
            let (ciphertext_unpacked, shared_secret_unpacked) =
                unpacked::encapsulate(&key_pair.public_key, encaps_randomness);

            // Check c1 and c2
            let mut combined_ct = vec![0u8; ciphertext_unpacked.as_ref().len()];
            combined_ct[0..ct1.value.len()].copy_from_slice(&ct1.value);
            combined_ct[ct1.value.len()..].copy_from_slice(&ct2.value);
            assert_eq!(
                ciphertext_unpacked.as_ref(),
                &combined_ct,
                "Invalid ciphertexts"
            );

            // Check API consistency
            assert_eq!(
                shared_secret_unpacked, shared_secret,
                "Invalid encaps shared secret"
            );
        }
    };
}

#[cfg(all(feature = "mlkem512", feature = "incremental"))]
impl_consistency_incremental!(consistency_incremental_512, libcrux_ml_kem::mlkem512);

#[cfg(all(feature = "mlkem768", feature = "incremental"))]
impl_consistency_incremental!(consistency_incremental_768, libcrux_ml_kem::mlkem768);

#[cfg(all(feature = "mlkem1024", feature = "incremental"))]
impl_consistency_incremental!(consistency_incremental_1024, libcrux_ml_kem::mlkem1024);

/// Too short buffers are errors, also in debug builds.
#[cfg(all(feature = "mlkem768", feature = "incremental"))]
#[test]
fn incremental_short_buffers() {
    use libcrux_ml_kem::mlkem768::incremental::*;

    let key_pair = KeyPairBytes::from_seed([1u8; 64]);
    let pk1 = key_pair.pk1();
    let mut state = [0u8; encaps_state_len()];
    let mut shared_secret = [0u8; shared_secret_size()];
    assert!(encapsulate1(&[1u8; 10], [2u8; 32], &mut state, &mut shared_secret).is_err());
    assert!(encapsulate1(pk1, [2u8; 32], &mut state[..10], &mut shared_secret).is_err());
    assert!(encapsulate1(pk1, [2u8; 32], &mut state, &mut shared_secret[..10]).is_err());
    assert!(generate_key_pair([1u8; 64], &mut [0u8; 10]).is_err());

    let ct1 = Ciphertext1 {
        value: [0u8; Ciphertext1::len()],
    };
    let ct2 = Ciphertext2 {
        value: [0u8; Ciphertext2::len()],
    };
    assert!(decapsulate_incremental_key(&key_pair.as_ref()[..10], &ct1, &ct2).is_err());
}

/// Keys and states of one parameter set are rejected by another.
#[cfg(all(
    feature = "mlkem512",
    feature = "mlkem768",
    feature = "incremental",
    feature = "alloc"
))]
#[test]
fn incremental_alloc_parameter_set_mismatch() {
    use libcrux_ml_kem::{mlkem512, mlkem768};

    /// A valid key pair, `pk2`, encapsulation state and ciphertexts of parameter set `$m`,
    /// checked by decapsulating with the matching parameter set.
    macro_rules! valid {
        ($m:ident) => {{
            use $m::incremental::{alloc, pk2_len, PublicKey1};

            let keys = alloc::generate_key_pair(random_array());
            let mut pk1 = [0u8; 64];
            keys.pk1_bytes(&mut pk1).unwrap();
            let pk1 = PublicKey1::try_from(&pk1 as &[u8]).unwrap();
            let mut pk2 = [0u8; pk2_len()];
            keys.pk2_bytes(&mut pk2).unwrap();

            let (ct1, state, shared_secret) = alloc::encapsulate1(&pk1, random_array());
            let ct2 = alloc::encapsulate2(state.as_ref(), &pk1, &pk2).unwrap();
            assert_eq!(
                alloc::decapsulate(keys.as_ref(), &ct1, &ct2).unwrap(),
                shared_secret
            );

            (keys, pk1, pk2, state, ct1, ct2)
        }};
    }

    let (keys512, pk1_512, pk2_512, state512, ct1_512, ct2_512) = valid!(mlkem512);
    let (keys768, pk1_768, pk2_768, state768, ct1_768, ct2_768) = valid!(mlkem768);

    // Only the keys or the state are of the other parameter set.
    assert!(
        mlkem768::incremental::alloc::encapsulate2(state512.as_ref(), &pk1_768, &pk2_768,).is_err()
    );
    assert!(
        mlkem768::incremental::alloc::decapsulate(keys512.as_ref(), &ct1_768, &ct2_768,).is_err()
    );
    assert!(
        mlkem512::incremental::alloc::encapsulate2(state768.as_ref(), &pk1_512, &pk2_512,).is_err()
    );
    assert!(
        mlkem512::incremental::alloc::decapsulate(keys768.as_ref(), &ct1_512, &ct2_512,).is_err()
    );
}

fn modify_ciphertext<const LEN: usize>(ciphertext: MlKemCiphertext<LEN>) -> MlKemCiphertext<LEN> {
    let mut raw_ciphertext = [0u8; LEN];
    raw_ciphertext.copy_from_slice(ciphertext.as_ref());

    let mut random_u32: usize = rng().try_next_u32().unwrap().try_into().unwrap();

    let mut random_byte: u8 = (random_u32 & 0xFF) as u8;
    if random_byte == 0 {
        random_byte += 1;
    }
    random_u32 >>= 8;

    let position = random_u32 % MlKemCiphertext::<LEN>::len();
    raw_ciphertext[position] ^= random_byte;

    let ciphertext: [u8; LEN] = raw_ciphertext[0..MlKemCiphertext::<LEN>::len()]
        .try_into()
        .unwrap();

    ciphertext.into()
}

macro_rules! impl_modified_ciphertext {
    ($name:ident, $key_gen:expr, $encaps:expr, $decaps:expr) => {
        #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
        #[test]
        fn $name() {
            let randomness = random_array();
            let key_pair = $key_gen(randomness);
            let randomness = random_array();
            let (ciphertext, shared_secret) = $encaps(key_pair.public_key(), randomness);

            let ciphertext = modify_ciphertext(ciphertext);
            let shared_secret_decapsulated = $decaps(key_pair.private_key(), &ciphertext);

            assert_ne!(shared_secret, shared_secret_decapsulated);

            // if the randomness was not enough for the rejection sampling step
            // in key-generation and encapsulation, simply return without
            // failing.
        }
    };
}

fn modify_secret_key<const LEN: usize>(
    secret_key: &MlKemPrivateKey<LEN>,
    modify_implicit_rejection_value: bool,
) -> MlKemPrivateKey<LEN> {
    let mut raw_secret_key = [0u8; LEN];
    raw_secret_key.copy_from_slice(secret_key.as_slice());

    let mut random_u32: usize = rng().try_next_u32().unwrap().try_into().unwrap();

    let mut random_byte: u8 = (random_u32 & 0xFF) as u8;
    if random_byte == 0 {
        random_byte += 1;
    }
    random_u32 >>= 8;

    let position = if modify_implicit_rejection_value {
        (MlKemPrivateKey::<LEN>::len() - SHARED_SECRET_SIZE) + (random_u32 % SHARED_SECRET_SIZE)
    } else {
        random_u32 % (MlKemPrivateKey::<LEN>::len() - SHARED_SECRET_SIZE)
    };

    raw_secret_key[position] ^= random_byte;

    let secret_key: [u8; LEN] = raw_secret_key[0..MlKemPrivateKey::<LEN>::len()]
        .try_into()
        .unwrap();

    secret_key.into()
}

fn compute_implicit_rejection_shared_secret<const CLEN: usize, const LEN: usize>(
    ciphertext: MlKemCiphertext<CLEN>,
    secret_key: MlKemPrivateKey<LEN>,
) -> [u8; SHARED_SECRET_SIZE] {
    let mut to_hash = secret_key[MlKemPrivateKey::<LEN>::len() - SHARED_SECRET_SIZE..].to_vec();
    to_hash.extend_from_slice(ciphertext.as_ref());

    shake256(&to_hash)
}

macro_rules! impl_modified_secret_key {
    ($name:ident, $key_gen:expr, $encaps:expr, $decaps:expr) => {
        #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
        #[test]
        fn $name() {
            let randomness = random_array();
            let key_pair = $key_gen(randomness);
            let randomness = random_array();
            let (ciphertext, _) = $encaps(key_pair.public_key(), randomness);

            let secret_key = modify_secret_key(key_pair.private_key(), false);
            let shared_secret_decapsulated = $decaps(&secret_key, &ciphertext);

            assert_eq!(
                shared_secret_decapsulated,
                compute_implicit_rejection_shared_secret(ciphertext, secret_key)
            );

            // if the randomness was not enough for the rejection sampling step
            // in key-generation and encapsulation, simply return without
            // failing.
        }
    };
}

macro_rules! impl_modified_ciphertext_and_implicit_rejection_value {
    ($name:ident, $key_gen:expr, $encaps:expr, $decaps:expr) => {
        #[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
        #[test]
        fn $name() {
            let randomness = random_array();
            let key_pair = $key_gen(randomness);
            let randomness = random_array();
            let (ciphertext, _) = $encaps(key_pair.public_key(), randomness);

            let ciphertext = modify_ciphertext(ciphertext);
            let shared_secret_decapsulated = $decaps(key_pair.private_key(), &ciphertext);

            let secret_key = modify_secret_key(key_pair.private_key(), true);
            let shared_secret_decapsulated_ms = $decaps(&secret_key, &ciphertext);

            assert_ne!(shared_secret_decapsulated, shared_secret_decapsulated_ms);

            assert_eq!(
                shared_secret_decapsulated_ms,
                compute_implicit_rejection_shared_secret(ciphertext, secret_key)
            );

            // if the randomness was not enough for the rejection sampling step
            // in key-generation and encapsulation, simply return without
            // failing.
        }
    };
}

#[cfg(feature = "mlkem512")]
impl_consistency!(
    consistency_512,
    libcrux_ml_kem::mlkem512::generate_key_pair,
    libcrux_ml_kem::mlkem512::encapsulate,
    libcrux_ml_kem::mlkem512::decapsulate
);
#[cfg(feature = "mlkem768")]
impl_consistency!(
    consistency_768,
    libcrux_ml_kem::mlkem768::generate_key_pair,
    libcrux_ml_kem::mlkem768::encapsulate,
    libcrux_ml_kem::mlkem768::decapsulate
);
#[cfg(feature = "mlkem1024")]
impl_consistency!(
    consistency_1024,
    libcrux_ml_kem::mlkem1024::generate_key_pair,
    libcrux_ml_kem::mlkem1024::encapsulate,
    libcrux_ml_kem::mlkem1024::decapsulate
);

#[cfg(all(feature = "mlkem512"))]
impl_consistency_unpacked!(
    consistency_unpacked_512_portable,
    libcrux_ml_kem::mlkem512::portable
);

#[cfg(all(feature = "mlkem512", feature = "simd128",))]
impl_consistency_unpacked!(
    consistency_unpacked_512_neon,
    libcrux_ml_kem::mlkem512::neon
);

#[cfg(all(feature = "mlkem512", feature = "simd256",))]
impl_consistency_unpacked!(
    consistency_unpacked_512_avx2,
    libcrux_ml_kem::mlkem512::avx2
);

#[cfg(all(feature = "mlkem1024"))]
impl_consistency_unpacked!(
    consistency_unpacked_1024_portable,
    libcrux_ml_kem::mlkem1024::portable
);

#[cfg(all(feature = "mlkem1024", feature = "simd128",))]
impl_consistency_unpacked!(
    consistency_unpacked_1024_neon,
    libcrux_ml_kem::mlkem1024::neon
);

#[cfg(all(feature = "mlkem1024", feature = "simd256",))]
impl_consistency_unpacked!(
    consistency_unpacked_1024_avx2,
    libcrux_ml_kem::mlkem1024::avx2
);

#[cfg(all(feature = "mlkem768",))]
impl_consistency_unpacked!(
    consistency_unpacked_768_portable,
    libcrux_ml_kem::mlkem768::portable
);

#[cfg(all(feature = "mlkem768", feature = "simd128",))]
impl_consistency_unpacked!(
    consistency_unpacked_768_neon,
    libcrux_ml_kem::mlkem768::neon
);

#[cfg(all(feature = "mlkem768", feature = "simd256",))]
impl_consistency_unpacked!(
    consistency_unpacked_768_avx2,
    libcrux_ml_kem::mlkem768::avx2
);

#[cfg(feature = "mlkem512")]
impl_modified_ciphertext!(
    modified_ciphertext_512,
    libcrux_ml_kem::mlkem512::generate_key_pair,
    libcrux_ml_kem::mlkem512::encapsulate,
    libcrux_ml_kem::mlkem512::decapsulate
);
#[cfg(feature = "mlkem768")]
impl_modified_ciphertext!(
    modified_ciphertext_768,
    libcrux_ml_kem::mlkem768::generate_key_pair,
    libcrux_ml_kem::mlkem768::encapsulate,
    libcrux_ml_kem::mlkem768::decapsulate
);
#[cfg(feature = "mlkem1024")]
impl_modified_ciphertext!(
    modified_ciphertext_1024,
    libcrux_ml_kem::mlkem1024::generate_key_pair,
    libcrux_ml_kem::mlkem1024::encapsulate,
    libcrux_ml_kem::mlkem1024::decapsulate
);
#[cfg(feature = "mlkem512")]
impl_modified_secret_key!(
    modified_secret_key_512,
    libcrux_ml_kem::mlkem512::generate_key_pair,
    libcrux_ml_kem::mlkem512::encapsulate,
    libcrux_ml_kem::mlkem512::decapsulate
);
#[cfg(feature = "mlkem768")]
impl_modified_secret_key!(
    modified_secret_key_768,
    libcrux_ml_kem::mlkem768::generate_key_pair,
    libcrux_ml_kem::mlkem768::encapsulate,
    libcrux_ml_kem::mlkem768::decapsulate
);
#[cfg(feature = "mlkem1024")]
impl_modified_secret_key!(
    modified_secret_key_1024,
    libcrux_ml_kem::mlkem1024::generate_key_pair,
    libcrux_ml_kem::mlkem1024::encapsulate,
    libcrux_ml_kem::mlkem1024::decapsulate
);

#[cfg(feature = "mlkem512")]
impl_modified_ciphertext_and_implicit_rejection_value!(
    modified_ciphertext_and_implicit_rejection_value_512,
    libcrux_ml_kem::mlkem512::generate_key_pair,
    libcrux_ml_kem::mlkem512::encapsulate,
    libcrux_ml_kem::mlkem512::decapsulate
);
#[cfg(feature = "mlkem768")]
impl_modified_ciphertext_and_implicit_rejection_value!(
    modified_ciphertext_and_implicit_rejection_value_768,
    libcrux_ml_kem::mlkem768::generate_key_pair,
    libcrux_ml_kem::mlkem768::encapsulate,
    libcrux_ml_kem::mlkem768::decapsulate
);
#[cfg(feature = "mlkem1024")]
impl_modified_ciphertext_and_implicit_rejection_value!(
    modified_ciphertext_and_implicit_rejection_value_1024,
    libcrux_ml_kem::mlkem1024::generate_key_pair,
    libcrux_ml_kem::mlkem1024::encapsulate,
    libcrux_ml_kem::mlkem1024::decapsulate
);
