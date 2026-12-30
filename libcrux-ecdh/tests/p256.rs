use libcrux_ecdh::{self, key_gen};
use rand::rngs::SysRng;
use rand_core::UnwrapErr;

#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn derive_rand() {
    let mut rng = UnwrapErr(SysRng);

    let (private_a, public_a) = key_gen(libcrux_ecdh::Algorithm::P256, &mut rng).unwrap();
    let (private_b, public_b) = key_gen(libcrux_ecdh::Algorithm::P256, &mut rng).unwrap();

    let shared_a =
        libcrux_ecdh::derive(libcrux_ecdh::Algorithm::P256, &public_b, &private_a).unwrap();
    let shared_b =
        libcrux_ecdh::derive(libcrux_ecdh::Algorithm::P256, &public_a, &private_b).unwrap();
    eprintln!("a = {}", hex::encode(&private_a));
    eprintln!("A = {}", hex::encode(&public_a));
    eprintln!("b = {}", hex::encode(&private_b));
    eprintln!("B = {}", hex::encode(&public_b));
    eprintln!("shared a = {}", hex::encode(&shared_a));
    eprintln!("shared b = {}", hex::encode(&shared_b));
    assert_eq!(shared_a, shared_b);
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn derive() {
    let private_a =
        hex::decode("0d5fb987f5d937379bd350a25e2903785f0750de4226bc7af06a9f6341ad1569").unwrap();
    let public_a = hex::decode("03f4b6536e2a4cb571df5a294d18e628fc69bf0db031af2681f2786e9aab993c93255f58e1aaa6664269622df89d621cc1a5c4848fe8b237b08a391b0b761a6d").unwrap();
    let private_b =
        hex::decode("17e1ebef41df589d0483aa0ec4302abbe2dcc3da2e87211e09f36eb40131f304").unwrap();
    let public_b = hex::decode("de9d41b163a0804b968b37ba21caec240e8191977ddf4d0594d656289a6cf96b260caee19e0e3b03bfa11361c9f02027c625a9f1ad4c832e0eb4684a8b32237b").unwrap();

    let public_a_comp =
        libcrux_ecdh::secret_to_public(libcrux_ecdh::Algorithm::P256, &private_a).unwrap();
    assert_eq!(public_a, public_a_comp);
    let public_b_comp =
        libcrux_ecdh::secret_to_public(libcrux_ecdh::Algorithm::P256, &private_b).unwrap();
    assert_eq!(public_b, public_b_comp);

    let expected_shared = hex::decode("9839a5cf9b295e385e274dad44a3acf9d285bfc7ba8cfbe36c132f1c6967ab081ce2d1405f436ba09810a9c89b6a407ca3aec13519dec058d487e89520d3ac5e").unwrap();

    let shared_a =
        libcrux_ecdh::derive(libcrux_ecdh::Algorithm::P256, &public_b, &private_a).unwrap();
    let shared_b =
        libcrux_ecdh::derive(libcrux_ecdh::Algorithm::P256, &public_a, &private_b).unwrap();
    eprintln!("a = {}", hex::encode(&private_a));
    eprintln!("A = {}", hex::encode(&public_a));
    eprintln!("b = {}", hex::encode(&private_b));
    eprintln!("B = {}", hex::encode(&public_b));
    eprintln!("shared a = {}", hex::encode(&shared_a));
    eprintln!("shared b = {}", hex::encode(&shared_b));
    assert_eq!(shared_a, shared_b);
    assert_eq!(expected_shared, shared_b);
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen_test::wasm_bindgen_test)]
#[test]
fn reject_trailing_bytes_in_public_key() {
    let private_a =
        hex::decode("0d5fb987f5d937379bd350a25e2903785f0750de4226bc7af06a9f6341ad1569").unwrap();
    let raw_b = hex::decode("de9d41b163a0804b968b37ba21caec240e8191977ddf4d0594d656289a6cf96b260caee19e0e3b03bfa11361c9f02027c625a9f1ad4c832e0eb4684a8b32237b").unwrap();

    // Valid uncompressed point (0x04 || X || Y, 65 bytes).
    let mut uncompressed = Vec::with_capacity(66);
    uncompressed.push(0x04);
    uncompressed.extend_from_slice(&raw_b);
    assert!(libcrux_ecdh::p256::uncompressed_to_coordinates(&uncompressed).is_ok());
    assert!(libcrux_ecdh::derive(libcrux_ecdh::Algorithm::P256, &uncompressed, &private_a).is_ok());

    // Valid compressed point (0x02/0x03 || X, 33 bytes; last byte 0x7b is odd -> 0x03).
    let mut compressed = Vec::with_capacity(34);
    compressed.push(0x03);
    compressed.extend_from_slice(&raw_b[..32]);
    assert!(libcrux_ecdh::p256::compressed_to_coordinates(&compressed).is_ok());
    assert!(libcrux_ecdh::derive(libcrux_ecdh::Algorithm::P256, &compressed, &private_a).is_ok());

    // Trailing byte on uncompressed (66 bytes) must be rejected.
    uncompressed.push(0x00);
    assert!(libcrux_ecdh::p256::uncompressed_to_coordinates(&uncompressed).is_err());
    assert!(
        libcrux_ecdh::derive(libcrux_ecdh::Algorithm::P256, &uncompressed, &private_a).is_err()
    );

    // Trailing byte on compressed (34 bytes) must be rejected.
    compressed.push(0x00);
    assert!(libcrux_ecdh::p256::compressed_to_coordinates(&compressed).is_err());
    assert!(libcrux_ecdh::derive(libcrux_ecdh::Algorithm::P256, &compressed, &private_a).is_err());

    // Empty and short slices must also be rejected.
    assert!(libcrux_ecdh::p256::uncompressed_to_coordinates(&[]).is_err());
    assert!(libcrux_ecdh::p256::compressed_to_coordinates(&[]).is_err());
    assert!(libcrux_ecdh::p256::compressed_to_coordinates(&compressed[..32]).is_err());
    assert!(libcrux_ecdh::p256::uncompressed_to_coordinates(&uncompressed[..64]).is_err());

    // Trailing byte on raw 64-byte concatenation (65 bytes not starting with 0x04) must also be rejected.
    let mut raw_trailing = raw_b.clone();
    raw_trailing.push(0x00);
    assert!(
        libcrux_ecdh::derive(libcrux_ecdh::Algorithm::P256, &raw_trailing, &private_a).is_err()
    );
}
