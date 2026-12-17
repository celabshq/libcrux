#![cfg(feature = "rand")]

use libcrux_ed448::*;

#[test]
fn self_test() {
    let mut rng = rand::rng();

    let (sk, vk) = generate_key_pair(&mut rng).unwrap();
    let msg = b"the message to be signed";

    let signature = sign(msg, sk.as_ref(), b"ctx").unwrap();
    assert!(verify(msg, vk.as_ref(), &signature, b"ctx").is_ok());

    // Wrong context, message, key.
    assert!(verify(msg, vk.as_ref(), &signature, b"other").is_err());
    assert!(verify(msg, vk.as_ref(), &signature, b"").is_err());
    assert!(verify(b"another message", vk.as_ref(), &signature, b"ctx").is_err());
    let (_, other_vk) = generate_key_pair(&mut rng).unwrap();
    assert!(verify(msg, other_vk.as_ref(), &signature, b"ctx").is_err());

    // Ed448 and Ed448ph are domain separated.
    assert!(verify_ph(msg, vk.as_ref(), &signature, b"ctx").is_err());
    let ph = sign_ph(msg, sk.as_ref(), b"").unwrap();
    assert!(verify_ph(msg, vk.as_ref(), &ph, b"").is_ok());
}

#[test]
fn tampering() {
    let mut rng = rand::rng();
    let (sk, vk) = generate_key_pair(&mut rng).unwrap();
    let msg = b"message";
    let signature = sign(msg, sk.as_ref(), &[]).unwrap();

    for i in [0usize, 28, 56, 57, 100, 113] {
        let mut bad = signature;
        bad[i] ^= 1;
        assert!(verify(msg, vk.as_ref(), &bad, &[]).is_err(), "byte {i}");
    }
    for i in [0usize, 30, 56] {
        let mut bad_pk = *vk.as_ref();
        bad_pk[i] ^= 1;
        assert!(
            verify(msg, &bad_pk, &signature, &[]).is_err(),
            "pk byte {i}"
        );
    }
}

#[test]
fn rejects_non_canonical_s() {
    // S + L is the same scalar mod L (so the equation still holds) but is not canonical.
    const L_LE: &str = "f34458ab92c27823558fc58d72c26c219036d6ae49db4ec4e923ca7cffffffffffffffffffffffffffffffffffffffffffffffffffffff3f00";
    let mut rng = rand::rng();
    let (sk, vk) = generate_key_pair(&mut rng).unwrap();
    let signature = sign(b"m", sk.as_ref(), &[]).unwrap();
    assert!(verify(b"m", vk.as_ref(), &signature, &[]).is_ok());

    let l = hex::decode(L_LE).unwrap();
    let mut bad = signature;
    let mut carry = 0u16;
    for i in 0..57 {
        let sum = bad[57 + i] as u16 + l[i] as u16 + carry;
        bad[57 + i] = sum as u8;
        carry = sum >> 8;
    }
    assert_eq!(carry, 0);
    assert!(verify(b"m", vk.as_ref(), &bad, &[]).is_err());
}

#[test]
fn rejects_long_context() {
    let mut rng = rand::rng();
    let (sk, _) = generate_key_pair(&mut rng).unwrap();
    let ctx = [0u8; 256];
    assert_eq!(sign(b"m", sk.as_ref(), &ctx), Err(Error::ContextTooLong));
    assert!(sign(b"m", sk.as_ref(), &ctx[..255]).is_ok());
}
