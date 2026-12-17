//! Fuzz the DER encoder of each curve against its own decoder.
//!
//! The first `2 * N` bytes of the input are used directly as the raw `(r, s)`
//! scalars of `N` bytes each (including degenerate values like all-zero or
//! all-0xff, and values with the high bit set, which need extra sign-byte
//! handling in the encoder). Encoding a signature and decoding it back must
//! always succeed and reproduce the original `(r, s)`, and the encoding must
//! never exceed the encoder's own stated maximum size, without panicking or
//! triggering UB for any input.
#![no_main]

use libcrux_ecdsa::{p256, p384};
use libfuzzer_sys::fuzz_target;

macro_rules! roundtrip {
    ($curve:ident, $n:literal, $data:expr) => {
        if $data.len() >= 2 * $n {
            let mut r = [0u8; $n];
            let mut s = [0u8; $n];
            r.copy_from_slice(&$data[0..$n]);
            s.copy_from_slice(&$data[$n..2 * $n]);

            let sig = $curve::Signature::from_raw(r, s);
            let der = sig.to_der();
            assert!(
                der.len() <= $curve::DER_SIGNATURE_MAX_LEN,
                "DER encoding exceeded its stated maximum"
            );

            let decoded =
                $curve::Signature::from_der(&der).expect("a freshly encoded signature must decode");
            assert_eq!(
                decoded.as_bytes(),
                sig.as_bytes(),
                "DER round-trip did not preserve (r, s)"
            );
        }
    };
}

fuzz_target!(|data: &[u8]| {
    roundtrip!(p256, 32, data);
    roundtrip!(p384, 48, data);
});
