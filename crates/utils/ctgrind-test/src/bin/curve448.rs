use ctgrind_test::{classify, declassify};
use std::hint::black_box;

#[inline(never)]
fn test_secret_to_public() {
    let sk = black_box([0x42u8; 56]);
    classify(&sk);

    let mut pk = [0u8; 56];
    libcrux_curve448::secret_to_public(&mut pk, &sk);
    declassify(&pk);
    println!("x448 public key: {:02x?}", &pk[..4]);
}

/// `ecdh` reveals only whether the shared secret is zero.
#[inline(never)]
fn test_ecdh() {
    let their_sk = black_box([0x24u8; 56]);
    let mut their_pk = [0u8; 56];
    libcrux_curve448::secret_to_public(&mut their_pk, &their_sk);

    let sk = black_box([0x42u8; 56]);
    classify(&sk);

    let mut ss = [0u8; 56];
    let ok = libcrux_curve448::ecdh(&mut ss, &their_pk, &sk).is_ok();
    declassify(&ss);
    println!("x448 ecdh ({ok}): {:02x?}", &ss[..4]);
}

pub fn main() {
    test_secret_to_public();
    test_ecdh();
}
