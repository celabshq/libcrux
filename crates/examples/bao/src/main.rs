#![cfg_attr(target_os = "none", no_std, no_main)]

use core::fmt::Write;

use libcrux_curve25519::ecdh_api::EcdhArrayref;
use libcrux_curve25519::{DK_LEN, EK_LEN, SS_LEN, X25519};
use libcrux_ml_kem::mlkem768;

// Fixed randomness so the demo runs without an RNG dependency.
// Do not use fixed seeds in practice.
const SK_A: [u8; DK_LEN] = [
    0x10, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11,
    0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x51,
];
const PK_B: [u8; EK_LEN] = [
    0x0f, 0xaa, 0x68, 0x4e, 0xd2, 0x88, 0x67, 0xb9, 0x7f, 0x4a, 0x6a, 0x2d, 0xee, 0x5d, 0xf8, 0xce,
    0x97, 0x4e, 0x76, 0xb7, 0x01, 0x8e, 0x3f, 0x22, 0xa1, 0xc4, 0xcf, 0x26, 0x78, 0x57, 0x0f, 0x20,
];
const MLKEM_KEYGEN_SEED: [u8; libcrux_ml_kem::KEY_GENERATION_SEED_SIZE] =
    [0x33; libcrux_ml_kem::KEY_GENERATION_SEED_SIZE];
const MLKEM_ENCAPS_SEED: [u8; libcrux_ml_kem::SHARED_SECRET_SIZE] =
    [0x44; libcrux_ml_kem::SHARED_SECRET_SIZE];

/// X25519 ECDH between two parties.
fn ecdh_x25519(_out: &mut impl Write) -> Option<[u8; SS_LEN]> {
    let mut shared_a = [0u8; SS_LEN];
    X25519::derive_ecdh(&mut shared_a, &PK_B, &SK_A).ok()?;

    Some(shared_a)
}

/// ML-KEM-768 keygen, encapsulation and decapsulation. Returns the shared secret if both sides agree.
fn mlkem768(_out: &mut impl Write) -> Option<[u8; 32]> {
    let key_pair = mlkem768::generate_key_pair(MLKEM_KEYGEN_SEED);
    let (ciphertext, ss_sender) = mlkem768::encapsulate(key_pair.public_key(), MLKEM_ENCAPS_SEED);
    let ss_receiver = mlkem768::decapsulate(key_pair.private_key(), &ciphertext);

    (ss_sender == ss_receiver).then_some(ss_sender)
}

fn report(out: &mut impl Write, name: &str, result: Option<[u8; 32]>) {
    match result {
        Some(ss) => {
            write!(out, "{name}: ok, shared secret ").unwrap();
            write_bytes(out, ss);
            write!(out, "\r\n").unwrap();
        }
        None => {
            write!(out, "{name}: FAILED\r\n").unwrap();
        }
    }
}

fn write_bytes(out: &mut impl Write, ss: [u8; 32]) {
    for b in ss {
        write!(out, "{b:02x}").unwrap();
    }
}

// fn write_array(out: &mut impl Write, ss: [u8; 32]) {
//     write!(out, "[").unwrap();
//     for b in ss {
//         write!(out, "0x{b:02x}, ").unwrap();
//     }
//     write!(out, "]").unwrap();
//     write!(out, "\r\n").unwrap();
// }

fn run(out: &mut impl Write) {
    let x25519 = ecdh_x25519(out);
    report(out, "X25519", x25519);
    let mlkem = mlkem768(out);
    report(out, "ML-KEM-768", mlkem);
}

#[cfg(not(target_os = "none"))]
fn main() {
    struct Stdout;
    impl Write for Stdout {
        fn write_str(&mut self, s: &str) -> core::fmt::Result {
            print!("{s}");
            Ok(())
        }
    }
    run(&mut Stdout);
}

#[cfg(target_os = "none")]
mod baochip;

#[cfg(target_os = "none")]
#[unsafe(no_mangle)]
extern "C" fn rust_main() -> ! {
    let mut uart = baochip::Duart;
    let _ = write!(uart, "\r\nlibcrux on Baochip-1x\r\n");
    run(&mut uart);
    let _ = write!(uart, "done\r\n");
    loop {
        core::hint::spin_loop();
    }
}
