mod util;

#[cfg(feature = "rand")]
mod rand {
    use libcrux_ecdsa::{
        p256::{Nonce, PrivateKey, PublicKey},
        *,
    };
    use rand::rngs::SysRng;
    use rand_core::{TryRng, UnwrapErr};

    use crate::util::*;

    /// An RNG that always fails, to exercise the fallible-`TryCryptoRng`
    /// error path.
    pub(crate) struct AlwaysFailingRng;

    #[derive(Debug)]
    pub(crate) struct AlwaysFailingError;

    impl core::fmt::Display for AlwaysFailingError {
        fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            write!(f, "always fails")
        }
    }

    impl core::error::Error for AlwaysFailingError {}

    impl TryRng for AlwaysFailingRng {
        type Error = AlwaysFailingError;

        fn try_next_u32(&mut self) -> Result<u32, Self::Error> {
            Err(AlwaysFailingError)
        }

        fn try_next_u64(&mut self) -> Result<u64, Self::Error> {
            Err(AlwaysFailingError)
        }

        fn try_fill_bytes(&mut self, _dst: &mut [u8]) -> Result<(), Self::Error> {
            Err(AlwaysFailingError)
        }
    }

    impl rand::TryCryptoRng for AlwaysFailingRng {}

    #[test]
    fn generate_key_pair_and_sign_verify() {
        let mut rng = UnwrapErr(SysRng);

        let (sk, pk) = p256::rand::generate_key_pair(&mut rng).unwrap();
        assert_eq!(&sk.public_key().unwrap().0, &pk.0);

        let msg = b"a message to sign";
        let sig = p256::rand::sign(DigestAlgorithm::Sha256, msg, &sk, &mut rng).unwrap();
        p256::verify(DigestAlgorithm::Sha256, msg, &sig, &pk).unwrap();
    }

    #[test]
    fn fallible_rng_error_propagates() {
        let mut rng = AlwaysFailingRng;
        let error = match p256::rand::generate_key_pair(&mut rng) {
            Ok(_) => panic!("the RNG always fails, so key generation must fail too"),
            Err(error) => error,
        };
        assert!(matches!(error, Error::RandError));
    }

    #[test]
    fn test_self() {
        // From https://tools.ietf.org/html/rfc6979#appendix-A.2.5
        const PK_HEX: &str = "0460FED4BA255A9D31C961EB74C6356D68C049B8923B61FA6CE669622E60F29FB67903FE1008B8BC99A41AE9E95628BC64F2F1B20C2D7E9F5177A3C294D4462299";
        const SK_HEX: &str = "C9AFA9D845BA75166B5C215767B1D6934E50C3DB36E89B127B8A622B120F6721";

        let mut rng = UnwrapErr(SysRng);

        let pk = hex_str_to_bytes(PK_HEX);
        let pk = PublicKey::try_from(pk.as_slice()).unwrap();
        let sk: [u8; 32] = hex_str_to_array(SK_HEX);
        let sk = PrivateKey::try_from(&sk).unwrap();
        let nonce = Nonce::random(&mut rng).unwrap();
        let msg = b"sample";

        let sig = p256::sign(DigestAlgorithm::Sha256, &msg[..], &sk, &nonce).unwrap();
        p256::verify(DigestAlgorithm::Sha256, &msg[..], &sig, &pk).unwrap();

        let new_msg = b"a different message";
        let sig = p256::sign(DigestAlgorithm::Sha256, &new_msg[..], &sk, &nonce).unwrap();
        let error = p256::verify(DigestAlgorithm::Sha256, &msg[..], &sig, &pk)
            .expect_err("The message is wrong for the signature");
        assert!(matches!(error, Error::InvalidSignature));
    }
}

#[cfg(feature = "rand")]
mod rand_p384 {
    use libcrux_ecdsa::{
        p384::{Nonce, PrivateKey, PublicKey},
        *,
    };
    use rand::rngs::SysRng;
    use rand_core::UnwrapErr;

    use crate::rand::AlwaysFailingRng;

    #[test]
    fn generate_key_pair_and_sign_verify() {
        let mut rng = UnwrapErr(SysRng);

        let (sk, pk) = p384::rand::generate_key_pair(&mut rng).unwrap();
        let derived = sk.public_key().unwrap();
        assert_eq!(derived.as_ref() as &[u8; 96], pk.as_ref() as &[u8; 96]);

        let msg = b"a message to sign";
        let sig = p384::rand::sign(DigestAlgorithm::Sha384, msg, &sk, &mut rng).unwrap();
        p384::verify(DigestAlgorithm::Sha384, msg, &sig, &pk).unwrap();

        // The signature survives a DER round trip and still verifies.
        let der = sig.to_der();
        assert!(der.len() <= p384::DER_SIGNATURE_MAX_LEN);
        let decoded = p384::Signature::from_der(&der).unwrap();
        assert_eq!(decoded.as_bytes(), sig.as_bytes());
        p384::verify(DigestAlgorithm::Sha384, msg, &decoded, &pk).unwrap();
    }

    #[test]
    fn fallible_rng_error_propagates() {
        let mut rng = AlwaysFailingRng;
        assert!(matches!(
            p384::rand::generate_key_pair(&mut rng),
            Err(Error::RandError)
        ));
        assert!(matches!(
            PrivateKey::random(&mut rng),
            Err(Error::RandError)
        ));
        assert!(matches!(Nonce::random(&mut rng), Err(Error::RandError)));

        let sk = PrivateKey::random(&mut UnwrapErr(SysRng)).unwrap();
        assert!(matches!(
            p384::rand::sign(DigestAlgorithm::Sha384, b"msg", &sk, &mut rng),
            Err(Error::RandError)
        ));
    }

    #[test]
    fn test_self_p384() {
        let mut rng = UnwrapErr(SysRng);

        let sk = PrivateKey::random(&mut rng).unwrap();
        let pk = PublicKey::try_from(&sk).unwrap();
        let msg = b"sample";

        for hash in [
            DigestAlgorithm::Sha256,
            DigestAlgorithm::Sha384,
            DigestAlgorithm::Sha512,
        ] {
            let nonce = Nonce::random(&mut rng).unwrap();
            let sig = p384::sign(hash, &msg[..], &sk, &nonce).unwrap();
            p384::verify(hash, &msg[..], &sig, &pk).unwrap();

            let sig = p384::rand::sign(hash, &msg[..], &sk, &mut rng).unwrap();
            p384::verify(hash, &msg[..], &sig, &pk).unwrap();

            let error = p384::verify(hash, b"a different message", &sig, &pk)
                .expect_err("The message is wrong for the signature");
            assert!(matches!(error, Error::InvalidSignature));
        }

        // The public key round trips through its raw X || Y encoding.
        let raw: &[u8; 96] = pk.as_ref();
        let pk2 = PublicKey::try_from(raw).unwrap();
        assert_eq!(pk2.as_ref() as &[u8], raw.as_slice());
    }
}

mod rfc6979_p384 {
    use libcrux_ecdsa::{
        p384::{Nonce, PrivateKey, PublicKey},
        *,
    };

    use crate::util::*;

    // From https://www.rfc-editor.org/rfc/rfc6979#appendix-A.2.6
    const SK_HEX: &str = "6B9D3DAD2E1B8C1C05B19875B6659F4DE23C3B667BF297BA9AA47740787137D896D5724E4C70A825F872C9EA60D2EDF5";
    const PK_HEX: &str = "04EC3A4E415B4E19A4568618029F427FA5DA9A8BC4AE92E02E06AAE5286B300C64DEF8F0EA9055866064A254515480BC138015D9B72D7D57244EA8EF9AC0C621896708A59367F9DFB9F54CA84B3F1C9DB1288B231C3AE0D4FE7344FD2533264720";

    fn kat(hash: DigestAlgorithm, k: &str, r: &str, s: &str) {
        let sk: [u8; 48] = hex_str_to_bytes(SK_HEX).try_into().unwrap();
        let sk = PrivateKey::try_from(&sk).unwrap();
        let pk = PublicKey::try_from(hex_str_to_bytes(PK_HEX).as_slice()).unwrap();
        assert_eq!(
            AsRef::<[u8]>::as_ref(&PublicKey::try_from(&sk).unwrap()),
            AsRef::<[u8]>::as_ref(&pk)
        );

        let k: [u8; 48] = hex_str_to_bytes(k).try_into().unwrap();
        let nonce = Nonce::try_from(&k).unwrap();
        let sig = p384::sign(hash, b"sample", &sk, &nonce).unwrap();

        let (sig_r, sig_s) = sig.as_bytes();
        assert_eq!(sig_r.as_slice(), hex_str_to_bytes(r).as_slice());
        assert_eq!(sig_s.as_slice(), hex_str_to_bytes(s).as_slice());

        p384::verify(hash, b"sample", &sig, &pk).unwrap();
    }

    #[test]
    fn sha256() {
        kat(
            DigestAlgorithm::Sha256,
            "180AE9F9AEC5438A44BC159A1FCB277C7BE54FA20E7CF404B490650A8ACC414E375572342863C899F9F2EDF9747A9B60",
            "21B13D1E013C7FA1392D03C5F99AF8B30C570C6F98D4EA8E354B63A21D3DAA33BDE1E888E63355D92FA2B3C36D8FB2CD",
            "F3AA443FB107745BF4BD77CB3891674632068A10CA67E3D45DB2266FA7D1FEEBEFDC63ECCD1AC42EC0CB8668A4FA0AB0",
        );
    }

    #[test]
    fn sha384() {
        kat(
            DigestAlgorithm::Sha384,
            "94ED910D1A099DAD3254E9242AE85ABDE4BA15168EAF0CA87A555FD56D10FBCA2907E3E83BA95368623B8C4686915CF9",
            "94EDBB92A5ECB8AAD4736E56C691916B3F88140666CE9FA73D64C4EA95AD133C81A648152E44ACF96E36DD1E80FABE46",
            "99EF4AEB15F178CEA1FE40DB2603138F130E740A19624526203B6351D0A3A94FA329C145786E679E7B82C71A38628AC8",
        );
    }

    #[test]
    fn sha512() {
        kat(
            DigestAlgorithm::Sha512,
            "92FC3C7183A883E24216D1141F1A8976C5B0DD797DFA597E3D7B32198BD35331A4E966532593A52980D0E3AAA5E10EC3",
            "ED0959D5880AB2D869AE7F6C2915C6D60F96507F9CB3E047C0046861DA4A799CFE30F35CC900056D7C99CD7882433709",
            "512C8CCEEE3890A84058CE1E22DBC2198F42323CE8ACA9135329F03C068E5112DC7CC3EF3446DEFCEB01A45C2667FDD5",
        );
    }

    #[test]
    fn invalid_scalars() {
        assert!(Nonce::try_from(&[0u8; 48]).is_err());
        assert!(Nonce::try_from(&[0xffu8; 48]).is_err());
        assert!(PrivateKey::try_from(&[0u8; 48]).is_err());
    }
}

#[test]
fn validate_point_wrong_length() {
    for len in [0usize, 10, 95, 97] {
        let point = vec![1u8; len];
        assert!(libcrux_ecdsa::p384::validate_point(&point).is_err());
    }
}
