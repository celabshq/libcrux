#![no_main]
//! `encapsulate1` with an arbitrary `pk1` and output buffers of arbitrary lengths (short ones are
//! errors, not panics), followed by `encapsulate2` on the state it wrote.

mod common;

use common::Input;
use libfuzzer_sys::fuzz_target;

macro_rules! run {
    ($m:ident, $input:expr) => {{
        use libcrux_ml_kem::$m::incremental::*;
        let pk1_len = $input.len(pk1_len(), 80);
        let pk1 = $input.vec(pk1_len);
        let randomness = $input.array::<32>();
        let state_len = $input.len(encaps_state_len(), encaps_state_len() + 8);
        let mut state = vec![0u8; state_len];
        let ss_len = $input.len(shared_secret_size(), 40);
        let mut ss = vec![0u8; ss_len];
        if encapsulate1(&pk1, randomness, &mut state, &mut ss).is_ok() {
            let state: [u8; encaps_state_len()] = state[..encaps_state_len()].try_into().unwrap();
            let pk2 = $input.array::<{ pk2_len() }>();
            // The state is valid, so only a non-canonical pk2 is an error.
            let result = core::hint::black_box(encapsulate2(&state, &pk2));
            assert_eq!(result.is_ok(), common::below_q(&pk2));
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
