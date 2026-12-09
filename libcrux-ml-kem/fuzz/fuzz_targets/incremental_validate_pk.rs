#![no_main]
//! Public key validation of arbitrary `pk1` and `pk2` of arbitrary lengths.

mod common;

use common::Input;
use libfuzzer_sys::fuzz_target;

macro_rules! run {
    ($m:ident, $input:expr) => {{
        use libcrux_ml_kem::$m::incremental::*;
        let pk1_len = $input.len(pk1_len(), 80);
        let pk1 = $input.vec(pk1_len);
        let pk2_len = $input.len(pk2_len(), pk2_len() + 8);
        let pk2 = $input.vec(pk2_len);
        let _ = core::hint::black_box(validate_pk_bytes(&pk1, &pk2));
        if let Ok(pk1) = PublicKey1::try_from(&pk1 as &[u8]) {
            let _ = core::hint::black_box(validate_pk(&pk1, &pk2));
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
