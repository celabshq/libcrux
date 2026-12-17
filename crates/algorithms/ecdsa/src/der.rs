//! Minimal DER (ASN.1) codec for the ECDSA-Sig-Value structure.
//!
//! ```asn1
//! ECDSA-Sig-Value ::= SEQUENCE { r INTEGER, s INTEGER }
//! ```
//!
//! Signatures are commonly transported in this form, while `libcrux-ecdsa`
//! works with the raw `(r, s)` scalars. These helpers convert between the two
//! representations. For `N`-byte scalars each integer has at most `N + 1`
//! content bytes and the sequence at most `2 * (N + 3)`, which stays below 128
//! for P-256 and P-384, so short-form lengths are all that is supported. This
//! module deals purely with encoding, on stack buffers only, since this crate is
//! `no_std` without `alloc`.

const INTEGER_TAG: u8 = 0x02;
const SEQUENCE_TAG: u8 = 0x30;

const HIGH_BIT: u8 = 0x80;

/// A DER-encoded `ECDSA-Sig-Value`, held in a stack buffer of `CAP` bytes, the
/// maximum encoded size for the curve.
///
/// Use the per-curve alias, e.g. [`p256::DerSignature`](crate::p256::DerSignature).
/// Derefs to the encoded bytes, so it can be used anywhere a `&[u8]` is expected.
#[derive(Clone)]
pub struct DerSignature<const CAP: usize> {
    /// The encoding, followed by unused bytes. Its length is not stored
    /// separately: it is the SEQUENCE header plus the SEQUENCE length octet.
    buf: [u8; CAP],
}

impl<const CAP: usize> DerSignature<CAP> {
    /// The encoded bytes.
    pub fn as_bytes(&self) -> &[u8] {
        let len = 2 + self.buf[1] as usize;
        // `raw_to_der` never writes a length beyond `CAP`; the bound makes
        // the slice in range without relying on that.
        let len = if len > CAP { CAP } else { len };
        &self.buf[..len]
    }
}

// Prints only the encoding, not the unused bytes after it.
impl<const CAP: usize> core::fmt::Debug for DerSignature<CAP> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("DerSignature")
            .field(&self.as_bytes())
            .finish()
    }
}

impl<const CAP: usize> core::ops::Deref for DerSignature<CAP> {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        self.as_bytes()
    }
}

impl<const CAP: usize> AsRef<[u8]> for DerSignature<CAP> {
    fn as_ref(&self) -> &[u8] {
        self.as_bytes()
    }
}

/// Index of the first byte of the minimal big-endian representation of
/// `value`: leading zero bytes are skipped, but at least one byte is kept.
fn first_significant_byte<const N: usize>(value: &[u8; N]) -> usize {
    let mut start = 0;
    while start + 1 < N && value[start] == 0 {
        start += 1;
    }
    start
}

/// DER-encode the big-endian unsigned integer `value` as an ASN.1 `INTEGER`
/// into `buf` at `pos`, and return the position after it.
///
/// Writes at most `N + 3` bytes: tag, length, sign byte and `N` content bytes.
fn encode_integer<const N: usize, const CAP: usize>(
    buf: &mut [u8; CAP],
    pos: usize,
    value: &[u8; N],
) -> usize {
    let content = &value[first_significant_byte(value)..];

    // ASN.1 integers are signed. If the high bit is set, prepend a zero byte
    // so the value is interpreted as positive.
    let sign_len = if content[0] & HIGH_BIT != 0 { 1 } else { 0 };

    buf[pos] = INTEGER_TAG;
    buf[pos + 1] = (sign_len + content.len()) as u8; // below 128, see `raw_to_der`
    if sign_len == 1 {
        buf[pos + 2] = 0x00;
    }
    let start = pos + 2 + sign_len;
    let end = start + content.len();
    buf[start..end].copy_from_slice(content);
    end
}

/// Encode a raw `(r, s)` signature with `N`-byte scalars as a DER
/// `ECDSA-Sig-Value`.
pub(crate) fn raw_to_der<const N: usize, const CAP: usize>(
    r: &[u8; N],
    s: &[u8; N],
) -> DerSignature<CAP> {
    const {
        // `CAP` is the largest encoding: a 2-byte SEQUENCE header and two
        // INTEGERs of tag, length, sign byte and `N` content bytes. The body
        // length must fit the short form.
        assert!(N > 0 && CAP == 2 + 2 * (N + 3) && CAP - 2 < 0x80);
    }

    let mut buf = [0u8; CAP];
    let end = encode_integer(&mut buf, 2, r);
    let end = encode_integer(&mut buf, end, s);

    buf[0] = SEQUENCE_TAG;
    buf[1] = (end - 2) as u8;

    DerSignature { buf }
}

/// Decode a DER short-form length octet, rejecting lengths above `max`.
///
/// Long-form lengths are rejected outright. DER requires the minimal encoding,
/// so the long form only ever encodes a length of at least 128, which no
/// supported `ECDSA-Sig-Value` can reach: an INTEGER that long has more than
/// `N + 1` content bytes, and a SEQUENCE that long cannot be filled by two
/// such INTEGERs.
fn read_len(octet: u8, max: usize) -> Option<usize> {
    if octet & HIGH_BIT == 0 && octet as usize <= max {
        Some(octet as usize)
    } else {
        None
    }
}

/// Read a DER `INTEGER` from the front of `bytes`, returning it left-padded to
/// `N` bytes together with the bytes that follow it.
fn read_integer<const N: usize>(bytes: &[u8]) -> Option<([u8; N], &[u8])> {
    if bytes.len() < 2 || bytes[0] != INTEGER_TAG {
        return None;
    }
    let len = read_len(bytes[1], N + 1)?;
    if len == 0 || len > bytes.len() - 2 {
        return None;
    }
    let (content, rest) = bytes[2..].split_at(len);
    let value = integer_value(content)?;
    Some((value, rest))
}

/// The value of the content octets of a DER `INTEGER`, left-padded to `N`
/// bytes.
///
/// Rejects non-canonical encodings: a redundant leading zero byte (one not
/// needed to keep the value non-negative), and a negative value (ECDSA `r`
/// and `s` are always non-negative).
fn integer_value<const N: usize>(content: &[u8]) -> Option<[u8; N]> {
    if content.is_empty() {
        return None;
    }

    let value = if content[0] == 0x00 {
        if content.len() > 1 && content[1] & HIGH_BIT == 0 {
            // Redundant zero-padding byte: not the minimal DER encoding.
            return None;
        }
        &content[1..]
    } else {
        if content[0] & HIGH_BIT != 0 {
            // High bit set with no zero-padding byte encodes a negative value.
            return None;
        }
        content
    };

    if value.len() > N {
        return None;
    }

    let mut out = [0u8; N];
    out[N - value.len()..].copy_from_slice(value);
    Some(out)
}

/// Decode a DER `ECDSA-Sig-Value` into raw `(r, s)` scalars of `N` bytes each.
///
/// Returns `None` if the input is not a well-formed signature for `N`-byte
/// scalars.
pub(crate) fn der_to_raw<const N: usize>(der: &[u8]) -> Option<([u8; N], [u8; N])> {
    const {
        assert!(N > 0 && 2 * (N + 3) < 0x80);
    }

    if der.len() < 2 || der[0] != SEQUENCE_TAG {
        return None;
    }

    let seq_len = read_len(der[1], 2 * (N + 3))?;
    if seq_len != der.len() - 2 {
        return None;
    }

    let (r, rest) = read_integer(&der[2..])?;
    let (s, rest) = read_integer(rest)?;
    if !rest.is_empty() {
        return None;
    }

    Some((r, s))
}

#[cfg(test)]
mod tests {
    use super::*;

    const P256_DER_LEN: usize = 2 + 2 * (32 + 3);
    const P384_DER_LEN: usize = 2 + 2 * (48 + 3);

    fn roundtrip<const N: usize, const CAP: usize>(r: [u8; N], s: [u8; N]) -> DerSignature<CAP> {
        let der: DerSignature<CAP> = raw_to_der(&r, &s);
        assert_eq!(der_to_raw::<N>(der.as_bytes()), Some((r, s)));
        der
    }

    #[test]
    fn roundtrip_high_bit() {
        // High bit set → needs sign padding.
        let der = roundtrip::<32, P256_DER_LEN>([0x80; 32], [0x01; 32]);
        assert_eq!(der.len(), 2 + (2 + 33) + (2 + 32));
        let der = roundtrip::<48, P384_DER_LEN>([0x80; 48], [0x01; 48]);
        assert_eq!(der.len(), 2 + (2 + 49) + (2 + 48));
    }

    #[test]
    fn roundtrip_max_len() {
        let der = roundtrip::<32, P256_DER_LEN>([0xff; 32], [0xff; 32]);
        assert_eq!(der.len(), P256_DER_LEN);
        let der = roundtrip::<48, P384_DER_LEN>([0xff; 48], [0xff; 48]);
        assert_eq!(der.len(), P384_DER_LEN);
    }

    #[test]
    fn roundtrip_leading_zeros() {
        // Small values with many leading zeros.
        let mut r = [0u8; 32];
        r[31] = 0x2a;
        roundtrip::<32, P256_DER_LEN>(r, [0xff; 32]);
        let mut r = [0u8; 48];
        r[47] = 0x2a;
        roundtrip::<48, P384_DER_LEN>(r, [0xff; 48]);
    }

    #[test]
    fn roundtrip_zero() {
        // Zero is encoded as a single zero content byte.
        let der = roundtrip::<32, P256_DER_LEN>([0; 32], [0; 32]);
        assert_eq!(
            der.as_bytes(),
            [SEQUENCE_TAG, 6, INTEGER_TAG, 1, 0, INTEGER_TAG, 1, 0]
        );
        roundtrip::<48, P384_DER_LEN>([0; 48], [0; 48]);
    }

    #[test]
    fn rejects_garbage() {
        assert!(der_to_raw::<32>(&[0x00, 0x01, 0x02]).is_none());
        assert!(der_to_raw::<32>(&[]).is_none());
        assert!(der_to_raw::<48>(&[0x00, 0x01, 0x02]).is_none());
        assert!(der_to_raw::<48>(&[]).is_none());
    }

    #[test]
    fn rejects_truncated() {
        let der = roundtrip::<48, P384_DER_LEN>([0x80; 48], [0x01; 48]);
        for len in 0..der.len() {
            assert!(der_to_raw::<48>(&der[..len]).is_none());
        }
    }

    #[test]
    fn rejects_redundant_leading_zero_byte() {
        // Our strict (DER, not BER-tolerant) decoder must reject this, since it
        // isn't the unique minimal encoding.
        // Wycheproof ecdsa_secp256r1_sha256_test.json (libcrux-kats), tcId 6
        // ("Legacy: ASN encoding of s misses leading 0"), result "invalid" with
        // flag "MissingZero": `s`'s high bit is not set, so it does not need a
        // leading zero byte, but the encoding includes one anyway.
        let sig = [
            0x30, 0x44, 0x02, 0x20, 0x2b, 0xa3, 0xa8, 0xbe, 0x6b, 0x94, 0xd5, 0xec, 0x80, 0xa6,
            0xd9, 0xd1, 0x19, 0x0a, 0x43, 0x6e, 0xff, 0xe5, 0x0d, 0x85, 0xa1, 0xee, 0xe8, 0x59,
            0xb8, 0xcc, 0x6a, 0xf9, 0xbd, 0x5c, 0x2e, 0x18, 0x02, 0x20, 0xb3, 0x29, 0xf4, 0x79,
            0xa2, 0xbb, 0xd0, 0xa5, 0xc3, 0x84, 0xee, 0x14, 0x93, 0xb1, 0xf5, 0x18, 0x6a, 0x87,
            0x13, 0x9c, 0xac, 0x5d, 0xf4, 0x08, 0x7c, 0x13, 0x4b, 0x49, 0x15, 0x68, 0x47, 0xdb,
        ];
        assert!(der_to_raw::<32>(&sig).is_none());
    }

    #[test]
    fn rejects_negative_integer() {
        // `s = 0x81` with no zero-padding byte: the high bit is set, so this
        // encodes a negative integer, which is invalid for an ECDSA scalar.
        let mut r = [0u8; 32];
        r[31] = 0x01;
        let der: DerSignature<P256_DER_LEN> = raw_to_der(&r, &r);
        let mut sig = der.as_bytes().to_vec();
        let s_content_start = sig.len() - 1;
        sig[s_content_start] = 0x81;
        assert!(der_to_raw::<32>(&sig).is_none());
    }

    #[test]
    fn rejects_non_minimal_length_encoding() {
        // Long-form length (0x81 0x01) for a length that fits in short form:
        // BER permits this, but DER requires the minimal-length encoding.
        let sig = [
            SEQUENCE_TAG,
            0x08,
            INTEGER_TAG,
            0x81,
            0x01,
            0x01,
            INTEGER_TAG,
            0x01,
            0x01,
        ];
        assert!(der_to_raw::<32>(&sig).is_none());
        assert!(der_to_raw::<48>(&sig).is_none());
    }

    /// A SEQUENCE of an INTEGER with `len` content bytes (`0x01` each) and the
    /// INTEGER 1.
    fn long_integer(len: usize) -> ([u8; 128], usize) {
        let mut sig = [0x01u8; 128];
        sig[0] = SEQUENCE_TAG;
        sig[1] = ((2 + len) + 3) as u8;
        sig[2] = INTEGER_TAG;
        sig[3] = len as u8;
        sig[4 + len] = INTEGER_TAG;
        sig[5 + len] = 1;
        (sig, 2 + (2 + len) + 3)
    }

    #[test]
    fn rejects_overly_long_integer() {
        // An INTEGER with more content bytes than a scalar has (plus the sign
        // byte). With a leading 0x01 the value has no zero padding, so it
        // genuinely does not fit.
        let (sig, len) = long_integer(32);
        assert!(der_to_raw::<32>(&sig[..len]).is_some());
        let (sig, len) = long_integer(33);
        assert!(der_to_raw::<32>(&sig[..len]).is_none());
        let (sig, len) = long_integer(34);
        assert!(der_to_raw::<32>(&sig[..len]).is_none());

        let (sig, len) = long_integer(48);
        assert!(der_to_raw::<48>(&sig[..len]).is_some());
        let (sig, len) = long_integer(49);
        assert!(der_to_raw::<48>(&sig[..len]).is_none());
        let (sig, len) = long_integer(50);
        assert!(der_to_raw::<48>(&sig[..len]).is_none());
    }

    #[test]
    fn rejects_overly_long_sequence() {
        // A SEQUENCE longer than the largest encoding.
        let mut sig = [0u8; P256_DER_LEN + 1];
        sig[0] = SEQUENCE_TAG;
        sig[1] = (P256_DER_LEN - 2 + 1) as u8;
        assert!(der_to_raw::<32>(&sig).is_none());

        let mut sig = [0u8; P384_DER_LEN + 1];
        sig[0] = SEQUENCE_TAG;
        sig[1] = (P384_DER_LEN - 2 + 1) as u8;
        assert!(der_to_raw::<48>(&sig).is_none());
    }
}
