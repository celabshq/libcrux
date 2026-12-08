#![no_main]
//! Decapsulation with an arbitrary serialized key pair (of any length) and arbitrary
//! ciphertexts. It must not panic, and must accept exactly the key pairs that are long enough
//! whose coefficients are in the range key generation writes, and whose public key hash matches
//! their public key. Key pairs are sometimes forced into range and given a matching hash, as
//! arbitrary bytes almost never are.

mod common;

use common::*;
use libfuzzer_sys::fuzz_target;

macro_rules! run {
    ($m:ident, $input:expr) => {{
        use libcrux_ml_kem::$m::incremental::*;
        let len = $input.len(key_pair_len(), key_pair_len() + 16);
        let mut key = $input.vec(len);
        let ct1 = Ciphertext1 {
            value: $input.array(),
        };
        let ct2 = Ciphertext2 {
            value: $input.array(),
        };

        // Layout: pk1 (64) | pk2 (K * 384) | sk (K * 512) | z (32) | matrix (K * K * 512).
        let k = pk2_len() / 384;
        let pk2 = 64..64 + k * 384;
        let sk = pk2.end..pk2.end + k * 512;
        let matrix = sk.end + 32..sk.end + 32 + k * k * 512;
        let valid = if len >= key_pair_len() {
            if $input.byte() & 1 != 0 {
                force_below_q(&mut key[pk2.clone()]);
                force_i16s_into(
                    &mut key[sk.clone()],
                    -FIELD_ELEMENT_BOUND,
                    FIELD_ELEMENT_BOUND,
                );
                force_i16s_into(&mut key[matrix.clone()], 0, FIELD_ELEMENT_BOUND);
                if $input.byte() & 1 != 0 {
                    let hash = pk_hash(&key[pk2.clone()], &key[..32]);
                    key[32..64].copy_from_slice(&hash);
                }
            }
            below_q(&key[pk2.clone()])
                && i16s_in_range(&key[sk], -FIELD_ELEMENT_BOUND, FIELD_ELEMENT_BOUND)
                && i16s_in_range(&key[matrix], 0, FIELD_ELEMENT_BOUND)
                && key[32..64] == pk_hash(&key[pk2], &key[..32])
        } else {
            false
        };
        let result = core::hint::black_box(decapsulate_incremental_key(&key, &ct1, &ct2));
        assert_eq!(result.is_ok(), valid);
        let sk = $input.array::<{ key_pair_compressed_len() }>();
        core::hint::black_box(decapsulate_compressed_key(&sk, &ct1, &ct2));
    }};
}

fuzz_target!(|data: &[u8]| {
    let mut input = Input::new(data);
    match input.byte() % 3 {
        0 => run!(mlkem512, input),
        1 => run!(mlkem768, input),
        _ => run!(mlkem1024, input),
    }
});
