//! Transport channels with caller-chosen nonces
//! ([`NonceControlledTransport`]) interoperate on the wire with channels
//! using automatic nonces ([`Transport`]).

use libcrux_psq::{
    handshake::{builders::*, ciphersuites::*, types::*},
    session::{NonceControlledTransport, Session, SessionError, Transport, NONCE_LEN},
    Channel, IntoSession,
};

const SUITE: CiphersuiteName = CiphersuiteName::X25519_NONE_X25519_CHACHA20POLY1305_HKDFSHA256;

/// The nonce a [`Transport`] uses for its `n`-th message in each direction
/// (counting from 1): `n` as a 12-byte big-endian integer.
fn nonce(n: u64) -> [u8; NONCE_LEN] {
    let mut nonce = [0u8; NONCE_LEN];
    nonce[NONCE_LEN - 8..].copy_from_slice(&n.to_be_bytes());
    nonce
}

/// Run a handshake and return the initiator's and the responder's session.
fn sessions() -> (Session, Session) {
    let mut rng = rand::rng();
    let responder_keys = DHKeyPair::new(&mut rng).unwrap();
    let initiator_keys = DHKeyPair::new(&mut rng).unwrap();

    let initiator_suite = CiphersuiteBuilder::new(SUITE)
        .longterm_x25519_keys(&initiator_keys)
        .peer_longterm_x25519_pk(&responder_keys.pk)
        .build_initiator_ciphersuite()
        .unwrap();
    let mut initiator = PrincipalBuilder::new(rand::rng())
        .outer_aad(b"o")
        .inner_aad(b"i")
        .context(b"ctx")
        .build_registration_initiator(initiator_suite)
        .unwrap();
    let responder_suite = CiphersuiteBuilder::new(SUITE)
        .longterm_x25519_keys(&responder_keys)
        .build_responder_ciphersuite()
        .unwrap();
    let mut responder = PrincipalBuilder::new(rand::rng())
        .context(b"ctx")
        .outer_aad(b"r")
        .recent_keys_upper_bound(10)
        .build_responder(responder_suite)
        .unwrap();

    let (mut msg, mut out) = (vec![0u8; 8192], vec![0u8; 4096]);
    let len = initiator.write_message(b"hi", &mut msg).unwrap();
    responder.read_message(&msg[..len], &mut out).unwrap();
    let len = responder.write_message(b"hello", &mut msg).unwrap();
    initiator.read_message(&msg[..len], &mut out).unwrap();

    (
        initiator.into_session().unwrap(),
        responder.into_session().unwrap(),
    )
}

/// Send `payload` from a nonce-controlled channel to a default one.
fn send_controlled(
    from: &NonceControlledTransport,
    nonce: &[u8; NONCE_LEN],
    to: &mut Transport,
    payload: &[u8],
) {
    let (mut msg, mut out) = (vec![0u8; 1024], vec![0u8; 1024]);
    let len = from.write_message(nonce, payload, &mut msg).unwrap();
    let (read, n) = to.read_message(&msg[..len], &mut out).unwrap();
    assert_eq!(read, len);
    assert_eq!(&out[..n], payload);
}

/// Send `payload` from a default channel to a nonce-controlled one.
fn receive_controlled(
    from: &mut Transport,
    to: &NonceControlledTransport,
    nonce: &[u8; NONCE_LEN],
    payload: &[u8],
) {
    let (mut msg, mut out) = (vec![0u8; 1024], vec![0u8; 1024]);
    let len = from.write_message(payload, &mut msg).unwrap();
    let (read, n) = to.read_message(nonce, &msg[..len], &mut out).unwrap();
    assert_eq!(read, len);
    assert_eq!(&out[..n], payload);
}

#[test]
fn nonce_controlled_initiator_interoperates_with_default_responder() {
    let (mut i, mut r) = sessions();
    let initiator = i.nonce_controlled_channel().unwrap();
    let mut responder = r.transport_channel().unwrap();
    assert_eq!(initiator.identifier(), responder.identifier());

    for n in 1..=3 {
        send_controlled(&initiator, &nonce(n), &mut responder, b"to responder");
        receive_controlled(&mut responder, &initiator, &nonce(n), b"to initiator");
    }
}

#[test]
fn default_initiator_interoperates_with_nonce_controlled_responder() {
    let (mut i, mut r) = sessions();
    let mut initiator = i.transport_channel().unwrap();
    let responder = r.nonce_controlled_channel().unwrap();

    for n in 1..=3 {
        receive_controlled(&mut initiator, &responder, &nonce(n), b"to responder");
        send_controlled(&responder, &nonce(n), &mut initiator, b"to initiator");
    }
}

#[test]
fn messages_can_be_read_in_any_order() {
    let (mut i, mut r) = sessions();
    let initiator = i.nonce_controlled_channel().unwrap();
    let responder = r.nonce_controlled_channel().unwrap();

    let mut messages = Vec::new();
    for n in [5u64, 7, 9] {
        let mut msg = vec![0u8; 1024];
        let len = initiator
            .write_message(&nonce(n), &n.to_be_bytes(), &mut msg)
            .unwrap();
        msg.truncate(len);
        messages.push((n, msg));
    }

    let mut out = vec![0u8; 1024];
    for (n, msg) in messages.iter().rev() {
        let (_, len) = responder.read_message(&nonce(*n), msg, &mut out).unwrap();
        assert_eq!(&out[..len], &n.to_be_bytes());
    }
}

#[test]
fn wrong_nonce_fails_and_leaves_the_channel_usable() {
    let (mut i, mut r) = sessions();
    let initiator = i.nonce_controlled_channel().unwrap();
    let responder = r.nonce_controlled_channel().unwrap();

    let mut msg = vec![0u8; 1024];
    let len = initiator
        .write_message(&nonce(1), b"payload", &mut msg)
        .unwrap();

    let mut out = vec![0u8; 1024];
    assert_eq!(
        responder.read_message(&nonce(2), &msg[..len], &mut out),
        Err(SessionError::CryptoError)
    );
    let (_, n) = responder
        .read_message(&nonce(1), &msg[..len], &mut out)
        .unwrap();
    assert_eq!(&out[..n], b"payload");
}

#[test]
fn external_encoding_round_trip() {
    let (mut i, mut r) = sessions();
    let initiator = i.nonce_controlled_channel().unwrap();
    let mut responder = r.transport_channel().unwrap();

    let message = initiator
        .write_message_external_encoding(&nonce(1), b"external")
        .unwrap();
    assert_eq!(
        responder.read_message_external_encoding(&message).unwrap(),
        b"external"
    );

    let reply = responder.write_message_external_encoding(b"reply").unwrap();
    assert_eq!(
        initiator
            .read_message_external_encoding(&nonce(1), &reply)
            .unwrap(),
        b"reply"
    );
}

#[test]
fn channels_share_the_channel_counter() {
    let (mut i, mut r) = sessions();
    // Channel 0 of the initiator is a default one, channel 1 nonce-controlled.
    let _ = i.transport_channel().unwrap();
    let initiator = i.nonce_controlled_channel().unwrap();
    assert_eq!(initiator.identifier(), 1);

    // The responder's channel 0 does not accept messages of channel 1.
    let responder = r.nonce_controlled_channel().unwrap();
    let mut msg = vec![0u8; 1024];
    let len = initiator.write_message(&nonce(1), b"x", &mut msg).unwrap();
    let mut out = vec![0u8; 1024];
    assert_eq!(
        responder.read_message(&nonce(1), &msg[..len], &mut out),
        Err(SessionError::IdentifierMismatch)
    );

    // Its channel 1 does.
    let responder = r.nonce_controlled_channel().unwrap();
    let (_, n) = responder
        .read_message(&nonce(1), &msg[..len], &mut out)
        .unwrap();
    assert_eq!(&out[..n], b"x");
}
