//! # Secure Transport Channels
use std::io::Cursor;

use tls_codec::{
    Deserialize, Serialize, SerializeBytes, Size, TlsDeserialize, TlsSerialize, TlsSerializeBytes,
    TlsSize, VLByteSlice,
};

use super::{Session, SessionError as Error};
use crate::{
    aead::{AEADKeyNonce, NONCE_LEN},
    traits::Channel,
};

#[derive(TlsSerialize, TlsSize)]
/// A message to be sent on the transport channel. (Serialization helper)
struct TransportMessageOut<'a> {
    /// The channel identifier
    channel_identifier: u64,
    /// AEAD ciphertext containing the message payload
    ciphertext: VLByteSlice<'a>,
    /// AEAD message authentication tag over the cipertext.
    tag: [u8; 16],
}

#[derive(TlsDeserialize, TlsSize)]
/// A message to be sent on the transport channel.
pub struct TransportMessage {
    /// The channel identifier
    channel_identifier: u64,
    /// AEAD ciphertext containing the message payload
    ciphertext: Vec<u8>,
    /// AEAD message authentication tag over the cipertext.
    tag: [u8; 16],
}

/// A secure channel derived from a long-term session.
///
/// Each channel derived from a session is identified by a monotonically
/// increasing `u64`. The channel identifier is included in every
/// `TransportMessage` sent on the channel.
///
/// Receiving a `TransportMessage` without matching channel identifier
/// results in an error.
///
/// To prevent de-syncing of states between sender and receiver a
/// failed decryption (e.g. due to transmission errors) will leave the
/// receiver nonce unchanged, meaning the decrypting party can ask for
/// retransmission of the faulty ciphertext and re-attempt decryption.
pub struct Transport {
    /// Key used for AEAD-encrypting messages to be sent
    send_key: AEADKeyNonce,
    /// Key used for AEAD-decrypting received messages
    recv_key: AEADKeyNonce,
    /// Identifier sent with each message on this channel. Stays constant
    /// during the lifetime of the channel
    channel_identifier: u64,
}

/// The maximum payload length of a transport message. We match the
/// maximum payload length of Noise.
const MAX_PAYLOAD_LEN: usize = 65535;

/// Derive the `(send_key, recv_key)` pair for the next channel of
/// `session`.
fn derive_channel_keys(
    session: &Session,
    is_initiator: bool,
) -> Result<(AEADKeyNonce, AEADKeyNonce), Error> {
    if is_initiator {
        Ok((
            derive_i2r_channel_key(session)?,
            derive_r2i_channel_key(session)?,
        ))
    } else {
        Ok((
            derive_r2i_channel_key(session)?,
            derive_i2r_channel_key(session)?,
        ))
    }
}

fn check_payload_len(payload: &[u8]) -> Result<(), Error> {
    if payload.len() > MAX_PAYLOAD_LEN {
        return Err(Error::PayloadTooLong(payload.len()));
    }
    Ok(())
}

fn serialize_message(
    channel_identifier: u64,
    ciphertext: &[u8],
    tag: [u8; 16],
    out: &mut [u8],
) -> Result<usize, Error> {
    TransportMessageOut {
        channel_identifier,
        ciphertext: VLByteSlice(ciphertext),
        tag,
    }
    .tls_serialize(&mut &mut out[..])
    .map_err(Error::Serialize)
}

/// Deserialize a message, returning it and the number of bytes read.
fn deserialize_message(message: &[u8]) -> Result<(TransportMessage, usize), Error> {
    let message =
        TransportMessage::tls_deserialize(&mut Cursor::new(message)).map_err(Error::Deserialize)?;
    let bytes_deserialized = message.tls_serialized_len();
    Ok((message, bytes_deserialized))
}

/// Check that `message` belongs to the channel and that its payload fits
/// into `out`.
fn check_message(
    channel_identifier: u64,
    message: &TransportMessage,
    out: &[u8],
) -> Result<(), Error> {
    if channel_identifier != message.channel_identifier {
        return Err(Error::IdentifierMismatch);
    }
    if out.len() < message.ciphertext.len() {
        return Err(Error::OutputBufferShort);
    }
    Ok(())
}

impl Transport {
    /// Create a new channel from a `Session`.
    ///
    /// The `is_initiator` argument decides which derived key is used for
    /// sending and which for receiving of messages.
    pub(crate) fn new(session: &Session, is_initiator: bool) -> Result<Self, Error> {
        let (send_key, recv_key) = derive_channel_keys(session, is_initiator)?;
        Ok(Self {
            send_key,
            recv_key,
            channel_identifier: session.channel_counter,
        })
    }

    /// Returns the channel identifier.
    pub fn identifier(&self) -> u64 {
        self.channel_identifier
    }

    fn prepare_message_contents(&mut self, payload: &[u8]) -> Result<(Vec<u8>, [u8; 16]), Error> {
        check_payload_len(payload)?;
        let mut ciphertext = vec![0u8; payload.len()];
        let tag = self.send_key.encrypt(payload, &[], &mut ciphertext)?;

        Ok((ciphertext, tag))
    }

    fn process_message(&mut self, message: &TransportMessage, out: &mut [u8]) -> Result<(), Error> {
        check_message(self.channel_identifier, message, out)?;

        self.recv_key.decrypt_out(
            message.ciphertext.as_slice(),
            &message.tag,
            &[],
            &mut out[..message.ciphertext.as_slice().len()],
        )?;

        Ok(())
    }
}

impl Channel<Error, TransportMessage> for Transport {
    fn write_message(&mut self, payload: &[u8], out: &mut [u8]) -> Result<usize, Error> {
        let (ciphertext, tag) = self.prepare_message_contents(payload)?;
        serialize_message(self.channel_identifier, &ciphertext, tag, out)
    }

    fn read_message(&mut self, message: &[u8], out: &mut [u8]) -> Result<(usize, usize), Error> {
        let (message, bytes_deserialized) = deserialize_message(message)?;

        self.process_message(&message, out)?;

        let out_bytes_written = message.ciphertext.as_slice().len();

        Ok((bytes_deserialized, out_bytes_written))
    }

    fn write_message_external_encoding(
        &mut self,
        payload: &[u8],
    ) -> Result<TransportMessage, Error> {
        let (ciphertext, tag) = self.prepare_message_contents(payload)?;

        Ok(TransportMessage {
            channel_identifier: self.channel_identifier,
            ciphertext,
            tag,
        })
    }

    fn read_message_external_encoding(
        &mut self,
        message: &TransportMessage,
    ) -> Result<Vec<u8>, Error> {
        let mut out = vec![0; message.ciphertext.len()];
        self.process_message(&message, &mut out)?;
        Ok(out)
    }
}

/// A secure channel derived from a long-term session, whose AEAD nonces
/// are chosen by the caller.
///
/// Every message is encrypted and decrypted under the nonce passed
/// with it; the channel keeps no nonce state. Interoperable with
/// [`Transport`] when nonces are manually matched to [`Transport`]s
/// increment.
///
/// The channel identifier is included in every `TransportMessage` sent
/// on the channel, and receiving a `TransportMessage` without matching
/// channel identifier results in an error.
///
/// **Warning**: Encrypting two messages under the same nonce on a
/// channel destroys confidentiality and integrity. The caller must use
/// each nonce for at most one message per direction.
pub struct NonceControlledTransport {
    /// Key used for AEAD-encrypting messages to be sent
    send_key: AEADKeyNonce,
    /// Key used for AEAD-decrypting received messages
    recv_key: AEADKeyNonce,
    /// Identifier sent with each message on this channel. Stays constant
    /// during the lifetime of the channel
    channel_identifier: u64,
}

impl NonceControlledTransport {
    /// Create a new channel from a `Session`.
    ///
    /// The `is_initiator` argument decides which derived key is used for
    /// sending and which for receiving of messages.
    pub(crate) fn new(session: &Session, is_initiator: bool) -> Result<Self, Error> {
        let (send_key, recv_key) = derive_channel_keys(session, is_initiator)?;
        Ok(Self {
            send_key,
            recv_key,
            channel_identifier: session.channel_counter,
        })
    }

    /// Returns the channel identifier.
    pub fn identifier(&self) -> u64 {
        self.channel_identifier
    }

    fn encrypt(
        &self,
        nonce: &[u8; NONCE_LEN],
        payload: &[u8],
    ) -> Result<(Vec<u8>, [u8; 16]), Error> {
        check_payload_len(payload)?;
        let mut ciphertext = vec![0u8; payload.len()];
        let tag = self
            .send_key
            .encrypt_with_nonce(nonce, payload, &[], &mut ciphertext)?;

        Ok((ciphertext, tag))
    }

    fn decrypt(
        &self,
        nonce: &[u8; NONCE_LEN],
        message: &TransportMessage,
        out: &mut [u8],
    ) -> Result<usize, Error> {
        check_message(self.channel_identifier, message, out)?;
        let len = message.ciphertext.len();
        self.recv_key.decrypt_with_nonce(
            nonce,
            message.ciphertext.as_slice(),
            &message.tag,
            &[],
            &mut out[..len],
        )?;
        Ok(len)
    }

    /// Encrypt `payload` under `nonce` and write the message to `out`.
    ///
    /// Returns the number of bytes written to `out`.
    pub fn write_message(
        &self,
        nonce: &[u8; NONCE_LEN],
        payload: &[u8],
        out: &mut [u8],
    ) -> Result<usize, Error> {
        let (ciphertext, tag) = self.encrypt(nonce, payload)?;
        serialize_message(self.channel_identifier, &ciphertext, tag, out)
    }

    /// Read the message in `message` and decrypt its payload under
    /// `nonce` into `out`.
    ///
    /// Returns a pair of `(bytes_deserialized, bytes_written)`, where
    /// `bytes_deserialized` is the number of bytes read from `message`
    /// and `bytes_written` is the number of bytes written to `out`.
    pub fn read_message(
        &self,
        nonce: &[u8; NONCE_LEN],
        message: &[u8],
        out: &mut [u8],
    ) -> Result<(usize, usize), Error> {
        let (message, bytes_deserialized) = deserialize_message(message)?;
        let out_bytes_written = self.decrypt(nonce, &message, out)?;
        Ok((bytes_deserialized, out_bytes_written))
    }

    /// Encrypt `payload` under `nonce`, leaving wire serialization to the
    /// caller.
    pub fn write_message_external_encoding(
        &self,
        nonce: &[u8; NONCE_LEN],
        payload: &[u8],
    ) -> Result<TransportMessage, Error> {
        let (ciphertext, tag) = self.encrypt(nonce, payload)?;
        Ok(TransportMessage {
            channel_identifier: self.channel_identifier,
            ciphertext,
            tag,
        })
    }

    /// Decrypt the payload of a message, deserialized from the wire by the
    /// caller, under `nonce`.
    pub fn read_message_external_encoding(
        &self,
        nonce: &[u8; NONCE_LEN],
        message: &TransportMessage,
    ) -> Result<Vec<u8>, Error> {
        let mut out = vec![0; message.ciphertext.len()];
        self.decrypt(nonce, message, &mut out)?;
        Ok(out)
    }
}

const I2R_CHANNEL_KEY_LABEL: &[u8] = b"i2r channel key";
const R2I_CHANNEL_KEY_LABEL: &[u8] = b"r2i channel key";

// skChanneli2r = KDF(skCS, "i2r channel key" | pk_binder | channel_counter)
// skChannelr2i = KDF(skCS, "r2i channel key" | pk_binder | channel_counter)
fn derive_channel_key<const IS_INITIATOR: bool>(session: &Session) -> Result<AEADKeyNonce, Error> {
    #[derive(TlsSerializeBytes, TlsSize)]
    struct ChannelKeyInfo<'a> {
        domain_separator: &'static [u8],
        pk_binder: Option<&'a [u8]>,
        counter: u64,
    }

    AEADKeyNonce::new(
        &session.session_key.key,
        &ChannelKeyInfo {
            domain_separator: if IS_INITIATOR {
                I2R_CHANNEL_KEY_LABEL
            } else {
                R2I_CHANNEL_KEY_LABEL
            },
            pk_binder: session
                .pk_binder
                .as_ref()
                .map(|pk_binder| pk_binder.as_slice()),
            counter: session.channel_counter,
        }
        .tls_serialize_bytes()
        .map_err(Error::Serialize)?,
        session.aead_type,
    )
    .map_err(|e| e.into())
}

pub(super) fn derive_i2r_channel_key(session: &Session) -> Result<AEADKeyNonce, Error> {
    derive_channel_key::<true>(session)
}

pub(super) fn derive_r2i_channel_key(session: &Session) -> Result<AEADKeyNonce, Error> {
    derive_channel_key::<false>(session)
}
