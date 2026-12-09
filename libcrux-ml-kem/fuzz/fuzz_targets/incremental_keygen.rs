#![no_main]
//! `generate_key_pair` into a buffer of arbitrary length (a short one is an error, not a panic),
//! then a full incremental round trip with the key pair it wrote.

mod common;

use common::Input;
use libfuzzer_sys::fuzz_target;

macro_rules! run {
    ($m:ident, $input:expr) => {{
        use libcrux_ml_kem::$m::incremental::*;
        let randomness = $input.array();
        let len = $input.len(key_pair_len(), key_pair_len() + 16);
        let mut key_pair = vec![0u8; len];
        if generate_key_pair(randomness, &mut key_pair).is_ok() {
            let mut state = [0u8; encaps_state_len()];
            let mut ss = [0u8; 32];
            let kp = KeyPairBytes::from_seed(randomness);
            let ct1 = encapsulate1(kp.pk1(), $input.array(), &mut state, &mut ss).unwrap();
            let ct2 = encapsulate2(&state, kp.pk1(), kp.pk2()).unwrap();
            let ss2 = decapsulate_incremental_key(&key_pair, &ct1, &ct2).unwrap();
            assert_eq!(ss, ss2);
        }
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
