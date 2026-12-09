#![no_main]
//! `encapsulate2` on an arbitrary serialized state, an arbitrary `pk1` and an arbitrary (possibly
//! non-canonical) `pk2`. It must not panic, and must accept exactly the states whose coefficients
//! are in the range `encapsulate1` writes, with a `pk2` whose coefficients are less than q and
//! that belongs to `pk1`. Inputs are sometimes forced into range, and `pk1` sometimes given the
//! hash of `pk2`, as arbitrary bytes almost never are.

mod common;

use common::*;
use libfuzzer_sys::fuzz_target;

macro_rules! run {
    ($m:ident, $input:expr) => {{
        use libcrux_ml_kem::$m::incremental::*;
        let mut state = $input.array::<{ encaps_state_len() }>();
        let mut pk1 = $input.array::<{ pk1_len() }>();
        let mut pk2 = $input.array::<{ pk2_len() }>();
        let r_len = encaps_state_len() - 512 - 32;
        let force = $input.byte();
        if force & 1 != 0 {
            force_i16s_into(
                &mut state[..r_len],
                -FIELD_ELEMENT_BOUND,
                FIELD_ELEMENT_BOUND,
            );
        }
        if force & 2 != 0 {
            force_i16s_into(&mut state[r_len..r_len + 512], -ETA2, ETA2);
        }
        if force & 4 != 0 {
            force_below_q(&mut pk2);
        }
        if force & 8 != 0 {
            let hash = pk_hash(&pk2, &pk1[..32]);
            pk1[32..].copy_from_slice(&hash);
        }
        let valid_state = i16s_in_range(&state[..r_len], -FIELD_ELEMENT_BOUND, FIELD_ELEMENT_BOUND)
            && i16s_in_range(&state[r_len..r_len + 512], -ETA2, ETA2);
        let valid_pk = below_q(&pk2) && pk1[32..] == pk_hash(&pk2, &pk1[..32]);
        let result = core::hint::black_box(encapsulate2(&state, &pk1, &pk2));
        assert_eq!(result.is_ok(), valid_state && valid_pk);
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
