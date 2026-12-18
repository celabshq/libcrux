//! Tests for protocol versioning and for binding handshake keys into the transcript.

use libcrux_ml_kem::mlkem768::MlKem768KeyPair;
use libcrux_psq::{
    handshake::{builders::*, ciphersuites::*, types::*, HandshakeError},
    session::{Session, SessionBinding, SessionError},
    Channel, IntoSession,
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
    impl Channel<HandshakeError, libcrux_psq::handshake::HandshakeMessage> + IntoSession + 'a,
    impl Channel<HandshakeError, libcrux_psq::handshake::HandshakeMessage> + IntoSession + 'a,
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

/// Run the full handshake; `tamper` modifies the responder's reply. Returns the
/// initiator's results for the tampered and (if the first failed) the intact reply.
fn full_handshake(
    keys: &Keys,
    tamper: impl FnOnce(&mut Vec<u8>),
) -> (Result<(usize, usize), HandshakeError>, Session) {
    let (mut initiator, mut responder, result, _) =
        first_message(keys, &keys.responder_mlkem, |_| {});
    result.unwrap();

    let mut reply = vec![0u8; 8192];
    let len = responder.write_message(b"world", &mut reply).unwrap();
    reply.truncate(len);
    let mut bad = reply.clone();
    tamper(&mut bad);

    let mut out = vec![0u8; 4096];
    let first = initiator.read_message(&bad, &mut out);
    if first.is_err() {
        // A failed read must leave the initiator able to process the real reply.
        initiator.read_message(&reply, &mut out).unwrap();
    }
    (first, initiator.into_session().unwrap())
}

#[test]
fn initiator_survives_a_bad_response() {
    let keys = keys();
    let (first, _) = full_handshake(&keys, |m| m[0] = 0x02);
    assert_eq!(first, Err(HandshakeError::UnsupportedVersion(0x02)));

    // Flip a byte of the cleartext response AAD: the AEAD tag and the
    // transcript both cover it.
    let (first, _) = full_handshake(&keys, |m| {
        let pos = m.windows(4).position(|w| w == b"resp").unwrap();
        m[pos] ^= 1;
    });
    assert!(first.is_err());
}

/// Run a query; `tamper` modifies the responder's reply, which the query
/// initiator reads into a buffer of `out_len` bytes. Returns the result of
/// that read, after checking that the initiator still accepts the intact reply.
fn query_with_bad_response(
    tamper: impl FnOnce(&mut Vec<u8>),
    out_len: usize,
) -> Result<(usize, usize), HandshakeError> {
    let mut rng = rand::rng();
    let responder_x25519 = DHKeyPair::new(&mut rng).unwrap();

    let mut initiator = PrincipalBuilder::new(rand::rng())
        .outer_aad(b"query")
        .context(b"ctx")
        .build_query_initiator(&responder_x25519.pk)
        .unwrap();

    let responder_suite =
        CiphersuiteBuilder::new(CiphersuiteName::X25519_NONE_X25519_CHACHA20POLY1305_HKDFSHA256)
            .longterm_x25519_keys(&responder_x25519)
            .build_responder_ciphersuite()
            .unwrap();
    let mut responder = PrincipalBuilder::new(rand::rng())
        .context(b"ctx")
        .outer_aad(b"resp")
        .recent_keys_upper_bound(10)
        .build_responder(responder_suite)
        .unwrap();

    let mut msg = vec![0u8; 8192];
    let len = initiator.write_message(b"question", &mut msg).unwrap();
    let mut out = vec![0u8; 4096];
    responder.read_message(&msg[..len], &mut out).unwrap();

    let mut reply = vec![0u8; 8192];
    let len = responder.write_message(b"answer", &mut reply).unwrap();
    reply.truncate(len);
    let mut bad = reply.clone();
    tamper(&mut bad);

    let mut first_out = vec![0u8; out_len];
    let first = initiator.read_message(&bad, &mut first_out);
    assert!(first.is_err(), "the tampered reply must be rejected");

    // A failed read must leave the initiator able to process the real reply.
    let (_, n) = initiator.read_message(&reply, &mut out).unwrap();
    assert_eq!(&out[..n], b"answer");
    first
}

#[test]
fn query_initiator_survives_a_bad_response() {
    assert_eq!(
        query_with_bad_response(|m| m[0] = 0x02, 4096),
        Err(HandshakeError::UnsupportedVersion(0x02))
    );

    // The ciphersuite is the last byte of a handshake message.
    assert_eq!(
        query_with_bad_response(
            |m| {
                let last = m.len() - 1;
                m[last] = m[last].wrapping_add(1);
            },
            4096
        ),
        Err(HandshakeError::UnsupportedCiphersuite)
    );

    // Flip a byte of the cleartext response AAD.
    assert!(query_with_bad_response(
        |m| {
            let pos = m.windows(4).position(|w| w == b"resp").unwrap();
            m[pos] ^= 1;
        },
        4096
    )
    .is_err());

    // An intact reply that does not fit into the output buffer.
    assert_eq!(
        query_with_bad_response(|_| {}, 4),
        Err(HandshakeError::OutputBufferShort)
    );
}

#[test]
fn response_ciphersuite_must_match() {
    let keys = keys();
    // The ciphersuite is the last field of a handshake message.
    let (first, _) = full_handshake(&keys, |m| {
        let last = m.len() - 1;
        m[last] = m[last].wrapping_add(1);
    });
    assert_eq!(first, Err(HandshakeError::UnsupportedCiphersuite));
}

#[test]
fn session_version_is_checked_on_deserialize() {
    let keys = keys();
    let (first, session) = full_handshake(&keys, |_| {});
    first.unwrap();

    let initiator_pk = Authenticator::Dh(keys.initiator_x25519.pk.clone());
    let binding = || SessionBinding {
        initiator_authenticator: &initiator_pk,
        responder_ecdh_pk: &keys.responder_x25519.pk,
        responder_pq_pk: Some(PQEncapsulationKey::MlKem(keys.responder_mlkem.public_key())),
    };

    let mut buf = vec![0u8; 4096];
    let len = session.serialize(&mut buf, binding()).unwrap();
    buf.truncate(len);

    // The protocol version is the first byte of a serialized session.
    assert_eq!(buf[0], 1);
    assert!(Session::deserialize(&buf, binding()).is_ok());
    buf[0] = 0xff;
    assert_eq!(
        Session::deserialize(&buf, binding()).err(),
        Some(SessionError::UnsupportedVersion(0xff))
    );
}
