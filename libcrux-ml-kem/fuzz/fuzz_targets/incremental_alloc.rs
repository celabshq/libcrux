#![no_main]
//! The `alloc` incremental API: keys and states of one parameter set used with another (an
//! error, not a panic), and `pk1_bytes`/`pk2_bytes` into buffers of arbitrary lengths.

mod common;

use common::Input;
use libcrux_ml_kem::{mlkem1024, mlkem512, mlkem768};
use libfuzzer_sys::fuzz_target;

/// Keys and an encapsulation state of parameter set `$m`.
macro_rules! make {
    ($m:ident, $input:expr) => {{
        use $m::incremental::*;
        let keys = alloc::generate_key_pair($input.array());
        let n = $input.len(pk1_len(), 80);
        let mut pk1 = vec![0u8; n];
        let _ = keys.pk1_bytes(&mut pk1);
        let n = $input.len(pk2_len(), pk2_len() + 8);
        let mut pk2 = vec![0u8; n];
        let _ = keys.pk2_bytes(&mut pk2);
        let mut pk1 = [0u8; 64];
        keys.pk1_bytes(&mut pk1).unwrap();
        let pk1 = PublicKey1::try_from(&pk1 as &[u8]).unwrap();
        let (_, state, _) = alloc::encapsulate1(&pk1, $input.array());
        (keys, state)
    }};
}

/// Use keys and a state (of any parameter set) with parameter set `$m`.
macro_rules! consume {
    ($m:ident, $input:expr, $keys:expr, $state:expr) => {{
        use $m::incremental::*;
        let n = $input.len(pk2_len(), pk2_len() + 8);
        let pk2 = $input.vec(n);
        let pk1 = PublicKey1::from(&$input.array::<64>());
        let _ = core::hint::black_box(alloc::encapsulate2($state, &pk1, &pk2));
        let ct1 = Ciphertext1 {
            value: $input.array(),
        };
        let ct2 = Ciphertext2 {
            value: $input.array(),
        };
        let _ = core::hint::black_box(alloc::decapsulate($keys, &ct1, &ct2));
    }};
}

macro_rules! with_consumer {
    ($input:expr, $keys:expr, $state:expr) => {{
        match $input.byte() % 3 {
            0 => consume!(mlkem512, $input, $keys, $state),
            1 => consume!(mlkem768, $input, $keys, $state),
            _ => consume!(mlkem1024, $input, $keys, $state),
        }
    }};
}

fuzz_target!(|data: &[u8]| {
    let mut input = Input::new(data);
    match input.byte() % 3 {
        0 => {
            let (keys, state) = make!(mlkem512, input);
            with_consumer!(input, keys.as_ref(), state.as_ref());
        }
        1 => {
            let (keys, state) = make!(mlkem768, input);
            with_consumer!(input, keys.as_ref(), state.as_ref());
        }
        _ => {
            let (keys, state) = make!(mlkem1024, input);
            with_consumer!(input, keys.as_ref(), state.as_ref());
        }
    }
});
