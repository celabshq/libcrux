//! Tests for protocol versioning and for binding handshake keys into the transcript.

use libcrux_ml_kem::mlkem768::MlKem768KeyPair;
use libcrux_psq::{
    handshake::{builders::*, ciphersuites::*, types::*, HandshakeError},
    Channel,
};

const SUITE: CiphersuiteName = CiphersuiteName::X25519_MLKEM768_X25519_CHACHA20POLY1305_HKDFSHA256;

struct Keys {
    responder_x25519: DHKeyPair,
    initiator_x25519: DHKeyPair,
    responder_mlkem: MlKem768KeyPair,
    other_mlkem: MlKem768KeyPair,
}

fn keys() -> Keys {
    let mut rng = rand::rng();
    Keys {
        responder_x25519: DHKeyPair::new(&mut rng).unwrap(),
        initiator_x25519: DHKeyPair::new(&mut rng).unwrap(),
        responder_mlkem: libcrux_ml_kem::mlkem768::rand::generate_key_pair(&mut rng).unwrap(),
        other_mlkem: libcrux_ml_kem::mlkem768::rand::generate_key_pair(&mut rng).unwrap(),
    }
}

/// Run the first handshake message. `initiator_target` is the PQ key the
/// initiator encapsulates to. Returns the first message bytes and the result of
/// the responder reading it, along with both principals' state for further use.
fn first_message<'a>(
    keys: &'a Keys,
    initiator_target: &'a MlKem768KeyPair,
    tamper: impl FnOnce(&mut [u8]),
) -> (
    impl Channel<HandshakeError, libcrux_psq::handshake::HandshakeMessage> + 'a,
    impl Channel<HandshakeError, libcrux_psq::handshake::HandshakeMessage> + 'a,
    Result<(usize, usize), HandshakeError>,
    Vec<u8>,
) {
    let initiator_suite = CiphersuiteBuilder::new(SUITE)
        .longterm_x25519_keys(&keys.initiator_x25519)
        .peer_longterm_x25519_pk(&keys.responder_x25519.pk)
        .peer_longterm_mlkem_pk(initiator_target.public_key())
        .build_initiator_ciphersuite()
        .unwrap();
    let mut initiator = PrincipalBuilder::new(rand::rng())
        .outer_aad(b"outer")
        .inner_aad(b"inner")
        .context(b"ctx")
        .build_registration_initiator(initiator_suite)
        .unwrap();

    let responder_suite = CiphersuiteBuilder::new(SUITE)
        .longterm_x25519_keys(&keys.responder_x25519)
        .longterm_mlkem_encapsulation_key(keys.responder_mlkem.public_key())
        .longterm_mlkem_decapsulation_key(keys.responder_mlkem.private_key())
        .build_responder_ciphersuite()
        .unwrap();
    let mut responder = PrincipalBuilder::new(rand::rng())
        .context(b"ctx")
        .outer_aad(b"resp")
        .recent_keys_upper_bound(10)
        .build_responder(responder_suite)
        .unwrap();

    let mut msg = vec![0u8; 8192];
    let len = initiator.write_message(b"hello", &mut msg).unwrap();
    msg.truncate(len);
    tamper(&mut msg);

    let mut out = vec![0u8; 4096];
    let result = responder.read_message(&msg, &mut out);
    (initiator, responder, result, msg)
}

#[test]
fn matching_keys_and_version_succeed() {
    let keys = keys();
    let (_, _, result, _) = first_message(&keys, &keys.responder_mlkem, |_| {});
    assert!(result.is_ok());
}

#[test]
fn unknown_version_is_rejected_by_responder() {
    let keys = keys();
    // The version is the first byte of every handshake message.
    let (_, _, result, _) = first_message(&keys, &keys.responder_mlkem, |m| m[0] = 0xff);
    assert_eq!(result, Err(HandshakeError::UnsupportedVersion(0xff)));
}

#[test]
fn unknown_version_is_rejected_by_initiator() {
    let keys = keys();
    let (mut initiator, mut responder, result, _) =
        first_message(&keys, &keys.responder_mlkem, |_| {});
    result.unwrap();

    let mut reply = vec![0u8; 8192];
    let len = responder.write_message(b"world", &mut reply).unwrap();
    reply.truncate(len);
    reply[0] = 0x02;

    let mut out = vec![0u8; 4096];
    assert_eq!(
        initiator.read_message(&reply, &mut out),
        Err(HandshakeError::UnsupportedVersion(0x02))
    );
}

#[test]
fn pq_key_is_bound_into_transcript() {
    let keys = keys();
    // The initiator targets a different PQ key than the responder holds. The
    // keys are hashed into tx0, so the responder already fails to decrypt the
    // outer message.
    let (_, _, result, _) = first_message(&keys, &keys.other_mlkem, |_| {});
    assert!(result.is_err());
}
