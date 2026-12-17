use libcrux_p384::{ecdsa_sign, ecdsa_verify, EcdsaError, PrivateKey, PublicKey};

// From https://www.rfc-editor.org/rfc/rfc6979#appendix-A.2.6, SHA-384, message "sample".
const SK: &str = "6b9d3dad2e1b8c1c05b19875b6659f4de23c3b667bf297ba9aa47740787137d896d5724e4c70a825f872c9ea60d2edf5";
const K: &str = "94ed910d1a099dad3254e9242ae85abde4ba15168eaf0ca87a555fd56d10fbca2907e3e83ba95368623b8c4686915cf9";
const R: &str = "94edbb92a5ecb8aad4736e56c691916b3f88140666ce9fa73d64c4ea95ad133c81a648152e44acf96e36dd1e80fabe46";
const S: &str = "99ef4aeb15f178cea1fe40db2603138f130e740a19624526203b6351d0a3a94fa329c145786e679e7b82c71a38628ac8";

const N: &str = "ffffffffffffffffffffffffffffffffffffffffffffffffc7634d81f4372ddf581a0db248b0a77aecec196accc52973";

fn arr(hex_str: &str) -> [u8; 48] {
    hex::decode(hex_str).unwrap().try_into().unwrap()
}

fn setup() -> ([u8; 48], PrivateKey, PublicKey) {
    let digest = libcrux_sha2::sha384(b"sample");
    let sk = PrivateKey::try_from(arr(SK).as_slice()).unwrap();
    let pk = PublicKey::try_from(&sk).unwrap();
    (digest, sk, pk)
}

#[test]
fn rfc6979_kat() {
    let (digest, sk, pk) = setup();
    let (r, s) = ecdsa_sign(&digest, &sk, &arr(K)).unwrap();
    assert_eq!(r, arr(R));
    assert_eq!(s, arr(S));
    ecdsa_verify(&digest, &pk, &r, &s).unwrap();
}

#[test]
fn invalid_nonce() {
    let (digest, sk, _) = setup();
    for k in [[0u8; 48], arr(N), [0xff; 48]] {
        assert_eq!(
            ecdsa_sign(&digest, &sk, &k).unwrap_err(),
            EcdsaError::InvalidNonce
        );
    }
}

#[test]
fn verify_rejects() {
    let (digest, _, pk) = setup();
    let (r, s) = (arr(R), arr(S));

    // r and s out of range
    for bad in [[0u8; 48], arr(N), [0xff; 48]] {
        assert!(ecdsa_verify(&digest, &pk, &bad, &s).is_err());
        assert!(ecdsa_verify(&digest, &pk, &r, &bad).is_err());
    }

    // wrong digest
    let mut digest2 = digest;
    digest2[0] ^= 1;
    assert!(ecdsa_verify(&digest2, &pk, &r, &s).is_err());

    // wrong key
    let mut sk2 = arr(SK);
    sk2[47] ^= 1;
    let pk2 = PublicKey::try_from(&PrivateKey::try_from(sk2.as_slice()).unwrap()).unwrap();
    assert!(ecdsa_verify(&digest, &pk2, &r, &s).is_err());
}
