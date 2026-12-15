use ctgrind_test::{classify, declassify};
use std::hint::black_box;

#[inline(never)]
fn test_secret_to_public() {
    let sk = black_box([0x42u8; 57]);
    classify(&sk);

    let mut pk = [0u8; 57];
    libcrux_ed448::secret_to_public(&mut pk, &sk);
    declassify(&pk);
    println!("ed448 public key: {:02x?}", &pk[..4]);
}

#[inline(never)]
fn test_sign() {
    let sk = black_box([0x42u8; 57]);
    let msg = black_box(*b"test message");
    classify(&sk);

    let sig = libcrux_ed448::sign(&msg, &sk, b"").unwrap();
    declassify(&sig);
    println!("ed448 signature: {:02x?}", &sig[..4]);
}

pub fn main() {
    test_secret_to_public();
    test_sign();
}
