use core::array::from_fn;

use libcrux_secrets::Zeroize;

use ind_cpa::unpacked::IndCpaPublicKeyUnpacked;

use super::*;
use crate::{
    constants::BYTES_PER_RING_ELEMENT,
    ind_cca::unpacked::MlKemKeyPairUnpacked,
    ind_cpa::{deserialize_vector, serialize_vector},
    polynomial::{vec_from_bytes, vec_to_bytes},
    vector::FIELD_MODULUS,
};

/// Errors
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// Invalid input byte length
    InvalidInputLength,

    /// Invalid output byte length
    InvalidOutputLength,

    /// The public key is not consistent, or a coefficient of `pk2` is not
    /// less than q.
    InvalidPublicKey,

    /// Insufficient randomness.
    InsufficientRandomness,

    /// The encapsulation state belongs to a different parameter set, or a
    /// serialized state has coefficients outside the range that `encapsulate1`
    /// writes.
    InvalidState,

    /// The key pair belongs to a different parameter set, or a serialized key
    /// pair has secret key or matrix coefficients outside the range that key
    /// generation writes, or its public key hash is not the hash of its
    /// public key.
    InvalidKeyPair,
}

/// The largest absolute value of a coefficient after Barrett reduction:
/// `secret_as_ntt` and `r_as_ntt` are written with coefficients in
/// `[-FIELD_ELEMENT_BOUND, FIELD_ELEMENT_BOUND]`.
const FIELD_ELEMENT_BOUND: i16 = FIELD_MODULUS - 1;

/// The bound 𝜂₂ of the centered binomial distribution `error2` is sampled from.
/// It is 2 for all ML-KEM parameter sets (FIPS 203, Table 2).
const ETA2: i16 = 2;

/// The serialized public key `ek = pk2 || seed`.
#[inline(always)]
pub(super) fn public_key<const PK_LEN: usize>(seed: &[u8], pk2: &[u8]) -> [u8; PK_LEN] {
    let mut pk = [0u8; PK_LEN];
    pk[..pk2.len()].copy_from_slice(pk2);
    pk[pk2.len()..].copy_from_slice(seed);
    pk
}

/// Whether every little-endian `i16` in `bytes` lies in `[min, max]`.
///
/// The coefficients checked here are secret, so this runs in constant time:
/// it looks at every coefficient and does not branch on them. Only the result
/// depends on them, and it is `true` for anything this crate serialized.
#[inline(always)]
fn i16s_in_range(bytes: &[u8], min: i16, max: i16) -> bool {
    let mut out_of_range = 0u32;
    for c in bytes.chunks_exact(2) {
        let x = i16::from_le_bytes([c[0], c[1]]) as i32;
        // One of the two differences is negative iff `x` is out of range,
        // which sets bit 31.
        out_of_range |= ((x - min as i32) | (max as i32 - x)) as u32;
    }
    out_of_range >> 31 == 0
}

/// Whether every 12-bit coefficient in the `ByteEncode_12` encoding `bytes`
/// is less than q, i.e. whether `bytes` is a canonical encoding.
///
/// The public key is not secret, so this need not run in constant time.
#[inline(always)]
fn coefficients_below_q(bytes: &[u8]) -> bool {
    let q = FIELD_MODULUS as u16;
    bytes.chunks_exact(3).all(|b| {
        let (b0, b1, b2) = (b[0] as u16, b[1] as u16, b[2] as u16);
        let c0 = b0 | ((b1 & 0x0f) << 8);
        let c1 = (b1 >> 4) | (b2 << 4);
        c0 < q && c1 < q
    })
}

/// Incremental trait for unpacked key pairs.
//<const K: usize, Vector: Operations>
pub trait IncrementalKeyPair {
    /// Get the [`PublicKey1`] from this key pair as bytes.
    ///
    /// The output `bytes` have to be at least 64 bytes long.
    ///
    /// A party that receives the public key has to validate both parts with
    /// `validate_pk`.
    fn pk1_bytes(&self, bytes: &mut [u8]) -> Result<(), Error>;

    /// Get the [`PublicKey2`] from this key pair as bytes.
    ///
    /// The output `bytes` have to be at least K * 12 * 32 bytes long.
    ///
    /// A party that receives the public key has to validate both parts with
    /// `validate_pk`.
    fn pk2_bytes(&self, bytes: &mut [u8]) -> Result<(), Error>;
}

impl<const K: usize, Vector: Operations> IncrementalKeyPair for MlKemKeyPairUnpacked<K, Vector> {
    fn pk1_bytes(&self, bytes: &mut [u8]) -> Result<(), Error> {
        if bytes.len() < 64 {
            return Err(Error::InvalidOutputLength);
        }

        bytes[0..32].copy_from_slice(&self.public_key().ind_cpa_public_key.seed_for_A);
        bytes[32..64].copy_from_slice(&self.public_key().public_key_hash);

        Ok(())
    }

    fn pk2_bytes(&self, bytes: &mut [u8]) -> Result<(), Error> {
        let len = K * BYTES_PER_RING_ELEMENT;
        if bytes.len() < len {
            return Err(Error::InvalidOutputLength);
        }

        serialize_vector(
            &self.public_key.ind_cpa_public_key.t_as_ntt,
            &mut bytes[..len],
        );

        Ok(())
    }
}

/// The incremental public key that allows generating [`Ciphertext1`].
///
/// # Key validation
///
/// `PublicKey1` is not guaranteed to be valid since it cannot be
///  checked without [`PublicKey2`]. Validate a public key from
///  another party with `validate_pk` before using a shared secret
///  from `encapsulate1`.
#[derive(Default)]
pub struct PublicKey1 {
    pub(super) seed: [u8; 32],
    pub(super) hash: [u8; 32],
}

impl PublicKey1 {
    /// Get the size of the first public key in bytes.
    pub const fn len() -> usize {
        32 + 32
    }
}

/// Read a [`PublicKey1`] from the first 64 bytes of `value`.
///
/// Returns [`Error::InvalidInputLength`] if `value` is shorter. The key is not
/// validated; see [`PublicKey1`].
impl TryFrom<&[u8]> for PublicKey1 {
    type Error = Error;

    fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
        if value.len() < 64 {
            return Err(Error::InvalidInputLength);
        }

        let mut seed = [0u8; 32];
        seed.copy_from_slice(&value[0..32]);
        let mut hash = [0u8; 32];
        hash.copy_from_slice(&value[32..64]);
        Ok(Self { seed, hash })
    }
}

/// Read a [`PublicKey1`] from `value`.
///
/// The key is not validated; see [`PublicKey1`].
impl From<&[u8; 64]> for PublicKey1 {
    fn from(value: &[u8; 64]) -> Self {
        let mut seed = [0u8; 32];
        seed.copy_from_slice(&value[0..32]);
        let mut hash = [0u8; 32];
        hash.copy_from_slice(&value[32..64]);
        Self { seed, hash }
    }
}

/// The incremental public key that allows generating [`Ciphertext2`].
///
/// This public key is serialized to safe bytes on the wire.
///
/// # Key validation
///
/// Building a `PublicKey2` from bytes performs the modulus check of FIPS 203,
/// 7.2, but does not check that it belongs to a [`PublicKey1`]. Validate a
/// public key from another party with `validate_pk` before using a shared
/// secret from `encapsulate1`.
#[repr(transparent)]
pub struct PublicKey2<const LEN: usize> {
    pub(super) t_as_ntt: [u8; LEN],
}

impl<const LEN: usize> PublicKey2<LEN> {
    /// Get the size of the second public key in bytes.
    pub const fn len() -> usize {
        LEN
    }

    /// Deserialize the public key.
    ///
    /// Every way to build a [`PublicKey2`] checks that its coefficients are
    /// less than q.
    pub(crate) fn deserialize<const K: usize, Vector: Operations>(
        &self,
    ) -> [PolynomialRingElement<Vector>; K] {
        let mut out = from_fn(|_| PolynomialRingElement::<Vector>::ZERO());
        deserialize_vector(&self.t_as_ntt, &mut out);
        out
    }
}

#[cfg(feature = "alloc")]
pub(crate) mod alloc {
    use super::*;
    use core::any::Any;

    /// Trait container for multiplexing over platform dependent [`MlKemKeyPairUnpacked`].
    pub trait Keys: IncrementalKeyPair {
        fn as_any(&self) -> &dyn Any;
    }
    impl<const K: usize, Vector: Operations + 'static> Keys for MlKemKeyPairUnpacked<K, Vector> {
        fn as_any(&self) -> &dyn Any {
            self
        }
    }

    /// Trait container for multiplexing over platform dependent [`EncapsState`].
    pub trait State {
        fn as_any(&self) -> &dyn Any;
    }

    impl<const K: usize, Vector: Operations + 'static> State for EncapsState<K, Vector> {
        fn as_any(&self) -> &dyn Any {
            self
        }
    }
}

/// The partial ciphertext c1 - first part.
#[repr(transparent)]
pub struct Ciphertext1<const LEN: usize> {
    pub value: [u8; LEN],
}

impl<const LEN: usize> Ciphertext1<LEN> {
    /// The size of the ciphertext.
    pub const fn len() -> usize {
        LEN
    }
}

/// The partial ciphertext c2 - second part.
#[repr(transparent)]
pub struct Ciphertext2<const LEN: usize> {
    pub value: [u8; LEN],
}

impl<const LEN: usize> Ciphertext2<LEN> {
    /// The size of the ciphertext.
    pub const fn len() -> usize {
        LEN
    }
}

/// The incremental state for encapsulate.
pub struct EncapsState<const K: usize, Vector: Operations> {
    pub(super) r_as_ntt: [PolynomialRingElement<Vector>; K],
    pub(super) error2: PolynomialRingElement<Vector>,
    pub(super) randomness: [u8; 32],
}

#[cfg(not(eurydice))]
#[cfg_attr(hax, hax_lib::exclude)]
impl<const K: usize, Vector: Operations> Drop for EncapsState<K, Vector> {
    fn drop(&mut self) {
        self.r_as_ntt.zeroize();
        self.error2.zeroize();
        self.randomness.zeroize();
    }
}

impl<const K: usize, Vector: Operations> EncapsState<K, Vector> {
    /// Get the number of bytes, required for the state.
    pub const fn num_bytes() -> usize {
        vec_len_bytes::<K, Vector>() + PolynomialRingElement::<Vector>::num_bytes() + 32
    }

    /// Get the state as bytes
    pub fn to_bytes(self, state: &mut [u8]) -> Result<(), Error> {
        if state.len() < Self::num_bytes() {
            return Err(Error::InvalidOutputLength);
        }

        let mut offset = 0;
        vec_to_bytes(&self.r_as_ntt, &mut state[offset..]);
        offset += vec_len_bytes::<K, Vector>();

        self.error2.to_bytes(&mut state[offset..]);
        offset += PolynomialRingElement::<Vector>::num_bytes();

        state[offset..offset + 32].copy_from_slice(&self.randomness);

        Ok(())
    }

    /// Build a state from bytes.
    ///
    /// Returns [`Error::InvalidState`] if a coefficient is outside the range
    /// that [`Self::to_bytes`] writes for a state from `encapsulate1`:
    /// `[-3328, 3328]` for `r_as_ntt` and `[-𝜂₂, 𝜂₂]` for `error2`.
    pub fn try_from_bytes(bytes: &[u8]) -> Result<Self, Error> {
        if bytes.len() < Self::num_bytes() {
            return Err(Error::InvalidInputLength);
        }

        // Check both before failing, so that the time taken does not depend on
        // which of them is out of range.
        let r_len = vec_len_bytes::<K, Vector>();
        let e2_len = PolynomialRingElement::<Vector>::num_bytes();
        let r_valid = i16s_in_range(&bytes[..r_len], -FIELD_ELEMENT_BOUND, FIELD_ELEMENT_BOUND);
        let e2_valid = i16s_in_range(&bytes[r_len..r_len + e2_len], -ETA2, ETA2);
        if !(r_valid & e2_valid) {
            return Err(Error::InvalidState);
        }

        // Deserialize into r_as_ntt directly to avoid some intermediate copies
        // This doesn't guarantee that there are no copies for error2 or
        // for the state returned from the function
        let mut state = Self {
            r_as_ntt: from_fn(|_| PolynomialRingElement::<Vector>::ZERO()),
            error2: PolynomialRingElement::<Vector>::ZERO(),
            randomness: [0u8; 32],
        };

        let mut offset = 0;
        vec_from_bytes(&bytes[offset..], &mut state.r_as_ntt);
        offset += vec_len_bytes::<K, Vector>();

        state.error2 = PolynomialRingElement::<Vector>::from_bytes(&bytes[offset..]);
        offset += PolynomialRingElement::<Vector>::num_bytes();

        state
            .randomness
            .copy_from_slice(&bytes[offset..offset + 32]);

        Ok(state)
    }
}

// === Implementations

/// Convert [`MlKemPublicKeyUnpacked`] to a [`PublicKey1`]
///
/// If the unpacked public key was built from another party's public key,
/// validate that key before unpacking it, as for the non-incremental API
/// (`validate_public_key`).
impl<const K: usize, Vector: Operations> From<&MlKemPublicKeyUnpacked<K, Vector>> for PublicKey1 {
    fn from(pk: &MlKemPublicKeyUnpacked<K, Vector>) -> Self {
        Self {
            seed: pk.ind_cpa_public_key.seed_for_A,
            hash: pk.public_key_hash,
        }
    }
}

/// Convert [`MlKemPublicKeyUnpacked`] to a [`PublicKey2`].
///
/// If the unpacked public key was built from another party's public key,
/// validate that key before unpacking it, as for the non-incremental API
/// (`validate_public_key`).
impl<const K: usize, const LEN: usize, Vector: Operations> From<&MlKemPublicKeyUnpacked<K, Vector>>
    for PublicKey2<LEN>
{
    fn from(pk: &MlKemPublicKeyUnpacked<K, Vector>) -> Self {
        let mut out = Self {
            t_as_ntt: [0u8; LEN],
        };
        serialize_vector(&pk.ind_cpa_public_key.t_as_ntt, &mut out.t_as_ntt);
        out
    }
}

/// Convert a byte slice `&[u8]` to a [`PublicKey2`].
///
/// Returns [`Error::InvalidInputLength`] if `value` is shorter than `LEN`, and
/// [`Error::InvalidPublicKey`] if a coefficient is not less than q (the
/// modulus check of FIPS 203, Section 7.2).
///
/// This does not check that the key belongs to a [`PublicKey1`]; see
/// [`PublicKey2`].
impl<const LEN: usize> TryFrom<&[u8]> for PublicKey2<LEN> {
    type Error = Error;

    fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
        if value.len() < LEN {
            return Err(Error::InvalidInputLength);
        }

        let mut t_as_ntt = [0u8; LEN];
        t_as_ntt.copy_from_slice(&value[0..LEN]);
        if !coefficients_below_q(&t_as_ntt) {
            return Err(Error::InvalidPublicKey);
        }
        Ok(Self { t_as_ntt })
    }
}

// The key pair struct that we (de)serialize.
pub struct KeyPair<const K: usize, const PK2_LEN: usize, Vector: Operations> {
    pk1: PublicKey1,
    pk2: PublicKey2<PK2_LEN>,
    sk: MlKemPrivateKeyUnpacked<K, Vector>,
    matrix: [[PolynomialRingElement<Vector>; K]; K],
}

impl<const K: usize, const PK2_LEN: usize, Vector: Operations> From<MlKemKeyPairUnpacked<K, Vector>>
    for KeyPair<K, PK2_LEN, Vector>
{
    fn from(kp: MlKemKeyPairUnpacked<K, Vector>) -> Self {
        KeyPair {
            pk1: PublicKey1::from(kp.public_key()),
            pk2: PublicKey2::from(kp.public_key()),
            sk: kp.private_key,
            matrix: kp.public_key.ind_cpa_public_key.A,
        }
    }
}

impl<const K: usize, const PK2_LEN: usize, Vector: Operations> From<KeyPair<K, PK2_LEN, Vector>>
    for MlKemKeyPairUnpacked<K, Vector>
{
    fn from(value: KeyPair<K, PK2_LEN, Vector>) -> Self {
        let mut t_as_ntt = from_fn(|_| PolynomialRingElement::<Vector>::ZERO());
        deserialize_vector(&value.pk2.t_as_ntt, &mut t_as_ntt);

        MlKemKeyPairUnpacked {
            private_key: value.sk,
            public_key: MlKemPublicKeyUnpacked {
                ind_cpa_public_key: IndCpaPublicKeyUnpacked {
                    t_as_ntt,
                    seed_for_A: value.pk1.seed,
                    A: value.matrix,
                },
                public_key_hash: value.pk1.hash,
            },
        }
    }
}

/// Write `value` into `out` at `offset`.
#[inline(always)]
fn write(out: &mut [u8], value: &[u8], offset: &mut usize) {
    let new_offset = *offset + value.len();
    out[*offset..new_offset].copy_from_slice(value);
    *offset = new_offset;
}

impl<const K: usize, const PK2_LEN: usize, Vector: Operations> KeyPair<K, PK2_LEN, Vector> {
    /// Get [`PublicKey1`] as bytes.
    pub fn pk1_bytes(&self, pk1: &mut [u8]) -> Result<(), Error> {
        if pk1.len() < PublicKey1::len() {
            return Err(Error::InvalidOutputLength);
        }

        pk1[0..32].copy_from_slice(&self.pk1.seed);
        pk1[32..64].copy_from_slice(&self.pk1.hash);

        Ok(())
    }

    /// Get [`PublicKey2`] as bytes.
    pub fn pk2_bytes(&self, pk2: &mut [u8]) -> Result<(), Error> {
        if pk2.len() < PK2_LEN {
            return Err(Error::InvalidOutputLength);
        }

        pk2[0..PK2_LEN].copy_from_slice(&self.pk2.t_as_ntt);

        Ok(())
    }

    /// The byte size of this key pair.
    pub const fn num_bytes() -> usize {
        PublicKey1::len() + PublicKey2::<PK2_LEN>::len()
        // sk length
        + vec_len_bytes::<K, Vector>() + 32
        // matrix length
        + K * vec_len_bytes::<K, Vector>()
    }

    /// Write this key pair into the `key` bytes.
    ///
    /// `key` must be at least of length `num_bytes()`
    pub fn to_bytes(&self, key: &mut [u8]) -> Result<(), Error> {
        if key.len() < Self::num_bytes() {
            return Err(Error::InvalidOutputLength);
        }

        let mut offset = 0;

        // PK1
        write(key, &self.pk1.seed, &mut offset);
        write(key, &self.pk1.hash, &mut offset);

        // PK2
        write(key, &self.pk2.t_as_ntt, &mut offset);

        // SK
        vec_to_bytes(
            &self.sk.ind_cpa_private_key.secret_as_ntt,
            &mut key[offset..],
        );
        offset += vec_len_bytes::<K, Vector>();
        write(key, &self.sk.implicit_rejection_value, &mut offset);

        // Matrix
        for i in 0..self.matrix.len() {
            vec_to_bytes(&self.matrix[i], &mut key[offset..]);
            offset += vec_len_bytes::<K, Vector>();
        }

        Ok(())
    }

    /// Write this key pair into the `key` bytes.
    /// This is the compressed private key.
    ///
    /// `key` must be at least of length secret key size
    ///
    /// Layout: dk | ek | H(ek) | z
    pub fn to_bytes_compressed<const KEY_SIZE: usize, const VEC_SIZE: usize>(
        &self,
        key: &mut [u8; KEY_SIZE],
    ) {
        // Write the private key.
        // This is a manual version of serialize_kem_secret_key_mut that skips
        // the hash.
        serialize_vector(&self.sk.ind_cpa_private_key.secret_as_ntt, key);
        let mut offset = VEC_SIZE;

        // ek = t | ⍴
        write(key, &self.pk2.t_as_ntt, &mut offset);
        write(key, &self.pk1.seed, &mut offset);

        write(key, &self.pk1.hash, &mut offset);
        write(key, &self.sk.implicit_rejection_value, &mut offset);
    }

    /// Read a key pair from the `key` bytes.
    ///
    /// `key` must be at least of length `num_bytes()`.
    ///
    /// Returns [`Error::InvalidPublicKey`] if a coefficient of `pk2` is not less
    /// than q, and [`Error::InvalidKeyPair`] if a coefficient is outside the
    /// range that key generation writes (`[-3328, 3328]` for the secret key and
    /// `[0, 3328]` for the matrix), or if the hash in `pk1` is not `H(ek)` for
    /// the public key `ek = pk2 || seed` (the hash check of FIPS 203, 7.3).
    pub(crate) fn from_bytes<const PK_LEN: usize, Hasher: Hash<K>>(
        key: &[u8],
    ) -> Result<Self, Error> {
        if key.len() < Self::num_bytes() {
            return Err(Error::InvalidInputLength);
        }

        // PK1
        let pk1 = PublicKey1::try_from(key)?;
        let mut offset = PublicKey1::len();

        // PK2
        let pk2 = PublicKey2::try_from(&key[offset..])?;
        offset += PublicKey2::<PK2_LEN>::len();

        // Check both before failing, so that the time taken does not depend on
        // which of them is out of range.
        let vec_len = vec_len_bytes::<K, Vector>();
        let sk_bytes = &key[offset..offset + vec_len];
        let matrix_offset = offset + vec_len + 32;
        let matrix_bytes = &key[matrix_offset..matrix_offset + K * vec_len];
        let sk_valid = i16s_in_range(sk_bytes, -FIELD_ELEMENT_BOUND, FIELD_ELEMENT_BOUND);
        let matrix_valid = i16s_in_range(matrix_bytes, 0, FIELD_ELEMENT_BOUND);
        if !(sk_valid & matrix_valid) {
            return Err(Error::InvalidKeyPair);
        }

        // Hash check (FIPS 203, 7.3): the hash in `pk1` must be the hash of
        // the public key. Both are public, so this does not need to be
        // constant time.
        if Hasher::H(&public_key::<PK_LEN>(&pk1.seed, &pk2.t_as_ntt)) != pk1.hash {
            return Err(Error::InvalidKeyPair);
        }

        // SK
        let implicit_rejection_value = [0u8; 32];
        let mut sk: MlKemPrivateKeyUnpacked<K, Vector> = MlKemPrivateKeyUnpacked {
            ind_cpa_private_key: IndCpaPrivateKeyUnpacked::default(),
            implicit_rejection_value,
        };
        vec_from_bytes(&key[offset..], &mut sk.ind_cpa_private_key.secret_as_ntt);
        offset += vec_len_bytes::<K, Vector>();
        sk.implicit_rejection_value
            .copy_from_slice(&key[offset..offset + 32]);
        offset += sk.implicit_rejection_value.len();

        // Matrix
        let mut matrix = [[PolynomialRingElement::<Vector>::ZERO(); K]; K];
        for i in 0..matrix.len() {
            vec_from_bytes(&key[offset..], &mut matrix[i]);
            offset += vec_len_bytes::<K, Vector>();
        }

        Ok(Self {
            pk1,
            pk2,
            sk,
            matrix,
        })
    }
}
