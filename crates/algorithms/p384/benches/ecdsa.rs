use criterion::{criterion_group, criterion_main, Criterion};
use libcrux_p384::{ecdsa_sign, ecdsa_verify, PrivateKey, PublicKey};

// From https://www.rfc-editor.org/rfc/rfc6979#appendix-A.2.6
const SK: &str = "6b9d3dad2e1b8c1c05b19875b6659f4de23c3b667bf297ba9aa47740787137d896d5724e4c70a825f872c9ea60d2edf5";
const K: &str = "94ed910d1a099dad3254e9242ae85abde4ba15168eaf0ca87a555fd56d10fbca2907e3e83ba95368623b8c4686915cf9";

fn setup() -> ([u8; 48], PrivateKey, PublicKey, [u8; 48]) {
    let sk = PrivateKey::try_from(hex::decode(SK).unwrap().as_slice()).unwrap();
    let pk = PublicKey::try_from(&sk).unwrap();
    let k: [u8; 48] = hex::decode(K).unwrap().try_into().unwrap();
    (libcrux_sha2::sha384(b"sample"), sk, pk, k)
}

fn sign(c: &mut Criterion) {
    let (digest, sk, _, k) = setup();
    c.bench_function("P-384 ECDSA sign", |b| {
        b.iter(|| {
            core::hint::black_box(
                ecdsa_sign(
                    core::hint::black_box(&digest),
                    core::hint::black_box(&sk),
                    core::hint::black_box(&k),
                )
                .unwrap(),
            )
        })
    });
}

fn verify(c: &mut Criterion) {
    let (digest, sk, pk, k) = setup();
    let (r, s) = ecdsa_sign(&digest, &sk, &k).unwrap();
    c.bench_function("P-384 ECDSA verify", |b| {
        b.iter(|| {
            ecdsa_verify(
                core::hint::black_box(&digest),
                core::hint::black_box(&pk),
                core::hint::black_box(&r),
                core::hint::black_box(&s),
            )
            .unwrap()
        })
    });
}

criterion_group!(benches, sign, verify);
criterion_main!(benches);
