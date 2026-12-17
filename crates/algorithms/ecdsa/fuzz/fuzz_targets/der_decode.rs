//! Fuzz the DER decoder of each curve with arbitrary, likely-malformed input.
//!
//! `Signature::from_der` must never panic or exhibit UB on any input,
//! whether malformed or a well-formed `ECDSA-Sig-Value`. When decoding
//! succeeds, re-encoding the result must reproduce the input byte for byte:
//! the decoder accepts only canonical DER, which is exactly what `to_der`
//! produces.
#![no_main]

use libcrux_ecdsa::{p256, p384};
use libfuzzer_sys::fuzz_target;

macro_rules! decode {
    ($curve:ident, $data:expr) => {
        if let Ok(sig) = $curve::Signature::from_der($data) {
            let der = sig.to_der();
            assert!(
                der.len() <= $curve::DER_SIGNATURE_MAX_LEN,
                "DER encoding exceeded its stated maximum"
            );
            assert_eq!(
                der.as_bytes(),
                $data,
                "decode -> encode did not reproduce the canonical input"
            );
        }
    };
}

fuzz_target!(|data: &[u8]| {
    decode!(p256, data);
    decode!(p384, data);
});
