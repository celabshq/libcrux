mod util;

use libcrux_ecdsa::p256::{self, PrivateKey, PublicKey};

use crate::util::*;

/// Private keys whose public keys have an `X` starting with `0x02` and `0x03`,
/// so that the first 33 bytes of `X || Y` are also a valid compressed point.
const SK_HEX: [&str; 2] = [
    "42000000000000000000000000000000000000000000000000000000000001AA",
    "4200000000000000000000000000000000000000000000000000000000000106",
];

fn private_keys() -> [PrivateKey; 2] {
    SK_HEX.map(|sk| PrivateKey::try_from(&hex_str_to_array::<[u8; 32]>(sk)).unwrap())
}

fn raw(pk: &PublicKey) -> [u8; 64] {
    *AsRef::<[u8; 64]>::as_ref(pk)
}

/// The encodings of `pk`: uncompressed, compressed and `X || Y`.
fn encodings(pk: &[u8; 64]) -> [Vec<u8>; 3] {
    let mut uncompressed = vec![0x04];
    uncompressed.extend_from_slice(pk);
    let mut compressed = vec![0x02 | (pk[63] & 1)];
    compressed.extend_from_slice(&pk[..32]);
    [uncompressed, compressed, pk.to_vec()]
}

#[test]
fn raw_public_key() {
    for (sk, prefix) in private_keys().iter().zip([0x02, 0x03]) {
        let pk = raw(&sk.public_key().unwrap());
        assert_eq!(pk[0], prefix);
        assert!(p256::compressed_to_coordinates(&pk[..33]).is_ok());

        // `X || Y` must not be read as a compressed point.
        assert_eq!(raw(&PublicKey::try_from(&pk).unwrap()), pk);
    }
}

#[test]
fn all_encodings() {
    for sk in private_keys() {
        let pk = raw(&sk.public_key().unwrap());

        for encoded in encodings(&pk) {
            let parsed = PublicKey::try_from(encoded.as_slice()).unwrap();
            assert_eq!(raw(&parsed), pk);
        }
    }
}

#[test]
fn wrong_length() {
    let [sk, _] = private_keys();
    let pk = raw(&sk.public_key().unwrap());

    // Each encoding with a trailing byte.
    let too_long = encodings(&pk).map(|mut encoded| {
        encoded.push(0);
        encoded
    });

    for encoded in too_long.iter().map(Vec::as_slice).chain([&pk[..63], &[]]) {
        assert!(
            PublicKey::try_from(encoded).is_err(),
            "accepted a public key of {} bytes",
            encoded.len()
        );
    }

    assert!(p256::uncompressed_to_coordinates(&too_long[0]).is_err());
    assert!(p256::compressed_to_coordinates(&too_long[1]).is_err());
}

mod p384_public_key {
    use libcrux_ecdsa::{
        p384::{self, PrivateKey, PublicKey},
        Error,
    };

    fn private_key() -> PrivateKey {
        let mut sk = [0u8; 48];
        sk[0] = 0x42;
        sk[47] = 0x01;
        PrivateKey::try_from(&sk).unwrap()
    }

    fn raw(pk: &PublicKey) -> [u8; 96] {
        *AsRef::<[u8; 96]>::as_ref(pk)
    }

    /// The encodings of `pk`: uncompressed, compressed and `X || Y`.
    fn encodings(pk: &[u8; 96]) -> [Vec<u8>; 3] {
        let mut uncompressed = vec![0x04];
        uncompressed.extend_from_slice(pk);
        let mut compressed = vec![0x02 | (pk[95] & 1)];
        compressed.extend_from_slice(&pk[..48]);
        [uncompressed, compressed, pk.to_vec()]
    }

    #[test]
    fn all_encodings() {
        let pk = raw(&private_key().public_key().unwrap());

        for encoded in encodings(&pk) {
            let parsed = PublicKey::try_from(encoded.as_slice()).unwrap();
            assert_eq!(raw(&parsed), pk);
        }

        let [uncompressed, compressed, _] = encodings(&pk);
        assert_eq!(p384::uncompressed_to_coordinates(&uncompressed), Ok(pk));
        assert_eq!(p384::compressed_to_coordinates(&compressed), Ok(pk));
    }

    #[test]
    fn wrong_parity() {
        let pk = raw(&private_key().public_key().unwrap());
        let [_, mut compressed, _] = encodings(&pk);
        compressed[0] ^= 1;

        // The other parity decodes to the negated point, never to `pk`.
        let negated = p384::compressed_to_coordinates(&compressed).unwrap();
        assert_eq!(negated[..48], pk[..48]);
        assert_ne!(negated[48..], pk[48..]);
    }

    #[test]
    fn wrong_length() {
        let pk = raw(&private_key().public_key().unwrap());

        // Each encoding with a trailing byte.
        let too_long = encodings(&pk).map(|mut encoded| {
            encoded.push(0);
            encoded
        });

        for encoded in too_long.iter().map(Vec::as_slice).chain([&pk[..95], &[]]) {
            assert_eq!(
                PublicKey::try_from(encoded).map(|_| ()),
                Err(Error::InvalidPoint),
                "accepted a public key of {} bytes",
                encoded.len()
            );
        }

        assert_eq!(
            p384::uncompressed_to_coordinates(&too_long[0]),
            Err(Error::NoUnCompressedPoint)
        );
        assert_eq!(
            p384::compressed_to_coordinates(&too_long[1]),
            Err(Error::NoCompressedPoint)
        );
        assert_eq!(
            p384::uncompressed_to_coordinates(&too_long[0][..96]),
            Err(Error::NoUnCompressedPoint)
        );
        assert_eq!(
            p384::compressed_to_coordinates(&too_long[1][..48]),
            Err(Error::NoCompressedPoint)
        );
    }

    #[test]
    fn invalid_point() {
        let mut pk = raw(&private_key().public_key().unwrap());
        pk[95] ^= 1;
        let [uncompressed, _, raw_xy] = encodings(&pk);

        for encoded in [uncompressed.as_slice(), raw_xy.as_slice()] {
            assert_eq!(
                PublicKey::try_from(encoded).map(|_| ()),
                Err(Error::InvalidPoint)
            );
        }
        assert_eq!(
            p384::uncompressed_to_coordinates(&uncompressed),
            Err(Error::InvalidInput)
        );
    }
}
