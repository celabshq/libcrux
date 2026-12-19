use libcrux_psq::handshake::HandshakeError;

fn unsupported() -> Result<(), HandshakeError> {
    Err(HandshakeError::UnsupportedCiphersuite)
}

#[test]
fn converts_into_boxed_error() {
    fn run() -> Result<(), Box<dyn std::error::Error>> {
        unsupported()?;
        Ok(())
    }

    let error = run().unwrap_err();
    assert_eq!(error.to_string(), "unsupported ciphersuite");
}

#[test]
fn display_includes_codec_error() {
    let codec_error = tls_codec::Error::EndOfStream;
    let expected = format!("deserialization failed: {codec_error}");

    let error = HandshakeError::Deserialize(codec_error);
    assert_eq!(error.to_string(), expected);
}
