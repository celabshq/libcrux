#![cfg(feature = "incremental")]

//! Top level entry points for ML-KEM
//!
//! For now this is only used for the incremental API.

// This should be replaced with a nicer proc macro later.

macro_rules! impl_incr_key_size {
    () => {
        use crate::ind_cca::incremental::multiplexing;

        use self::incremental::types;
        pub use self::incremental::types::{Error, PublicKey1, PublicKey2};

        use super::*;
        use ind_cca::incremental;

        /// Ciphertext 1
        pub type Ciphertext1 = types::Ciphertext1<C1_SIZE>;

        /// Ciphertext 2
        pub type Ciphertext2 = types::Ciphertext2<C2_SIZE>;

        /// Get the size of the first public key in bytes.
        pub const fn pk1_len() -> usize {
            PublicKey1::len()
        }

        /// Get the size of the second public key in bytes.
        pub const fn pk2_len() -> usize {
            RANKED_BYTES_PER_RING_ELEMENT
        }

        /// The size of a compressed key pair in bytes.
        pub const COMPRESSED_KEYPAIR_LEN: usize = SECRET_KEY_SIZE;

        /// The size of the key pair in bytes.
        pub const fn key_pair_len() -> usize {
            // Because const generics are too limited, we compute it here from scratch.

            // PK1
            pk1_len()
            // PK2
            + pk2_len()
            // SK
            + RANK * 16 * 32 + 32
            // Matrix
            + RANK * RANK * 16 * 32
        }


        /// The size of the compressed key pair in bytes.
        pub const fn key_pair_compressed_len() -> usize {
            COMPRESSED_KEYPAIR_LEN
        }

        /// The size of the encaps state in bytes.
        pub const fn encaps_state_len() -> usize {
            // Because const generics are too limited, we compute it here from scratch.

            // r_as_ntt
            RANK * 16 * 32
            // error2
            + 16 * 32
            // randomness
            + 32
        }

        /// The size of the shared secret.
        pub const fn shared_secret_size() -> usize {
            SHARED_SECRET_SIZE
        }

        /// Functions in this module require an allocator to use [`Box`](::alloc::boxed::Box).
        ///
        /// Instead of serializing keys and state, the functions in this module return
        /// the platform dependent keys and state types for immediate use.
        #[cfg(feature = "alloc")]
        pub mod alloc {
            use super::*;
            use super::incremental::types::alloc::{State, Keys};
            use ::alloc::boxed::Box;

            /// Generate a new key pair for incremental encapsulation.
            ///
            /// The keys can be used with [`decapsulate`] without further validation.
            pub fn generate_key_pair(mut randomness: [u8; KEY_GENERATION_SEED_SIZE]) -> Box<dyn Keys> {
                let result = multiplexing::alloc::generate_keypair::<
                    RANK,
                    CPA_PKE_SECRET_KEY_SIZE,
                    SECRET_KEY_SIZE,
                    CPA_PKE_PUBLIC_KEY_SIZE,
                    RANKED_BYTES_PER_RING_ELEMENT,
                    ETA1,
                    ETA1_RANDOMNESS_SIZE,
                >(&randomness);
                randomness.zeroize();
                result
            }

            /// Encapsulate the first part of the ciphertext.
            ///
            /// # Key validation
            ///
            /// `public_key_part` is validated by [`encapsulate2`]. Do not use the shared
            /// secret before [`encapsulate2`] succeeded.
            pub fn encapsulate1(
                public_key_part: &PublicKey1,
                mut randomness: [u8; SHARED_SECRET_SIZE],
            ) -> (Ciphertext1, Box<dyn State>, [u8; SHARED_SECRET_SIZE]) {
                let result = multiplexing::alloc::encapsulate1::<
                    RANK,
                    CPA_PKE_CIPHERTEXT_SIZE,
                    C1_SIZE,
                    VECTOR_U_COMPRESSION_FACTOR,
                    C1_BLOCK_SIZE,
                    ETA1,
                    ETA1_RANDOMNESS_SIZE,
                    ETA2,
                    ETA2_RANDOMNESS_SIZE,
                >(public_key_part, &randomness);
                randomness.zeroize();
                result
            }

            /// Encapsulate the second part of the ciphertext.
            ///
            /// `pk1` must be the [`PublicKey1`] passed to [`encapsulate1`]. The second
            /// part of the public key is passed in as byte slice.
            ///
            /// [`Error::InvalidState`] is returned if `state` was created for a different
            /// parameter set, [`Error::InvalidInputLength`] if `public_key_part` does not
            /// have length [`pk2_len`](super::pk2_len), and [`Error::InvalidPublicKey`] if
            /// `public_key_part` does not belong to `pk1` or one of its coefficients is
            /// not less than q.
            ///
            /// # Key validation
            ///
            /// This validates the public key `pk1`, `public_key_part` as
            /// [`validate_pk`](super::validate_pk) does, so a shared secret from
            /// [`encapsulate1`] can be used once this succeeds.
            pub fn encapsulate2(state: &dyn State, pk1: &PublicKey1, public_key_part: &[u8]) -> Result<Ciphertext2, Error> {
                multiplexing::alloc::encapsulate2::<RANK, RANKED_BYTES_PER_RING_ELEMENT, CPA_PKE_PUBLIC_KEY_SIZE, C2_SIZE, VECTOR_V_COMPRESSION_FACTOR>(
                    state,
                    pk1,
                    public_key_part,
                )
            }

            /// Decapsulate incremental ciphertexts.
            ///
            /// [`Error::InvalidKeyPair`] is returned if `private_key` was generated
            /// for a different parameter set.
            ///
            /// # Key validation
            ///
            /// `private_key` is not validated. Keys from [`generate_key_pair`] need no
            /// validation. An unpacked key pair of the non-incremental API can be used
            /// as well; if it was built from a serialized private key, validate it with
            /// [`validate_private_key_only`](super::super::portable::validate_private_key_only).
            pub fn decapsulate(
                private_key: &dyn Keys,
                ciphertext1: &Ciphertext1,
                ciphertext2: &Ciphertext2,
            ) -> Result<MlKemSharedSecret, Error> {
                multiplexing::alloc::decapsulate::<
                    RANK,
                    SECRET_KEY_SIZE,
                    CPA_PKE_SECRET_KEY_SIZE,
                    CPA_PKE_PUBLIC_KEY_SIZE,
                    CPA_PKE_CIPHERTEXT_SIZE,
                    T_AS_NTT_ENCODED_SIZE,
                    C1_SIZE,
                    C2_SIZE,
                    VECTOR_U_COMPRESSION_FACTOR,
                    VECTOR_V_COMPRESSION_FACTOR,
                    C1_BLOCK_SIZE,
                    ETA1,
                    ETA1_RANDOMNESS_SIZE,
                    ETA2,
                    ETA2_RANDOMNESS_SIZE,
                    IMPLICIT_REJECTION_HASH_INPUT_SIZE,
                >(private_key, ciphertext1, ciphertext2)
            }
        }

        /// An encoded, incremental key pair.
        ///
        /// [`decapsulate_incremental_key`] validates the key pair when it is used.
        pub struct KeyPairBytes {
            value: [u8; key_pair_len()]
        }

        #[cfg(not(eurydice))]
        #[cfg_attr(hax, hax_lib::exclude)]
        impl Drop for KeyPairBytes {
            fn drop(&mut self) {
                use libcrux_secrets::Zeroize;
                self.value.zeroize();
            }
        }

        #[cfg(all(not(eurydice), feature = "rand"))]
        use ::rand::TryCryptoRng;

        impl KeyPairBytes {
            /// Generate a new key pair.
            /// This uses unpacked keys and does not compress the keys.
            ///
            /// [`decapsulate_incremental_key`] validates the key pair when it is used.
            pub fn from_seed(mut randomness: [u8; KEY_GENERATION_SEED_SIZE]) -> Self {
                let mut out = Self {
                    value: [0u8; key_pair_len()]
                };
                generate_key_pair(randomness, &mut out.value).unwrap();
                randomness.zeroize();
                out
            }

            /// Generate a new key pair.
            /// This uses unpacked keys and does not compress the keys.
            ///
            /// [`decapsulate_incremental_key`] validates the key pair when it is used.
            #[cfg(all(not(eurydice), feature = "rand"))]
            pub fn generate(rng: &mut impl TryCryptoRng) -> Result<Self, Error> {
                let mut randomness = libcrux_secrets::Zeroizing::new([0u8; KEY_GENERATION_SEED_SIZE]);
                rng.try_fill_bytes(&mut *randomness)
                    .map_err(|_| Error::InsufficientRandomness)?;
                let mut out = Self {
                    value: [0u8; key_pair_len()]
                };
                generate_key_pair(*randomness, &mut out.value).unwrap();
                Ok(out)
            }

            /// Get the raw bytes.
            pub fn to_bytes(self) -> [u8; key_pair_len()] {
                self.value
            }

            /// Get the PK1 bytes from the serialized key pair bytes
            ///
            /// `encapsulate2` validates both parts of the public key.
            pub fn pk1(&self) -> &[u8; pk1_len()] {
                // The unwrap here is ok because that's exactly what we take
                // and we know that `self.value` is long enough.
                <&[u8; pk1_len()]>::try_from(&self.value[0..pk1_len()]).unwrap()
            }

            /// Get the PK2 bytes from the serialized key pair bytes
            ///
            /// `encapsulate2` validates both parts of the public key.
            pub fn pk2(&self) -> &[u8; pk2_len()] {
                // The unwrap here is ok because that's exactly what we take
                // and we know that `self.value` is long enough.
                <&[u8; pk2_len()]>::try_from(&self.value[pk1_len()..pk1_len() + pk2_len()]).unwrap()
            }
        }

        impl AsRef<[u8]> for KeyPairBytes {
            fn as_ref(&self) -> &[u8] {
                &self.value
            }
        }

        /// Generate a key pair and write it into `key_pair`.
        /// This uses unpacked keys and does not compress the keys.
        ///
        /// `key_pair.len()` must be of size `key_pair_len()`.
        /// The function returns an error if this is not the case.
        ///
        /// [`decapsulate_incremental_key`] validates the key pair when it is used.
        pub fn generate_key_pair(mut randomness: [u8; KEY_GENERATION_SEED_SIZE], key_pair: &mut [u8]) -> Result<(), Error> {
            let result = multiplexing::generate_keypair::<
                RANK,
                RANKED_BYTES_PER_RING_ELEMENT,
                CPA_PKE_SECRET_KEY_SIZE,
                SECRET_KEY_SIZE,
                CPA_PKE_PUBLIC_KEY_SIZE,
                RANKED_BYTES_PER_RING_ELEMENT,
                ETA1,
                ETA1_RANDOMNESS_SIZE,
            >(&randomness, key_pair);
            randomness.zeroize();
            result
        }
        /// An encoded, compressed, incremental key pair.
        ///
        /// Layout: dk | (t | ⍴) | H(ek) | z
        ///
        /// [`decapsulate_compressed_key`] does not validate the key pair. If it is
        /// stored where it could be modified, validate it as described there.
        pub struct KeyPairCompressedBytes {
            value: [u8; key_pair_compressed_len()]
        }

        #[cfg(not(eurydice))]
        #[cfg_attr(hax, hax_lib::exclude)]
        impl Drop for KeyPairCompressedBytes {
            fn drop(&mut self) {
                use libcrux_secrets::Zeroize;
                self.value.zeroize();
            }
        }

        impl KeyPairCompressedBytes {
            /// Generate a new key pair.
            /// This uses unpacked keys and does not compress the keys.
            ///
            /// [`decapsulate_compressed_key`] does not validate the key pair; see there.
            pub fn from_seed(mut randomness: [u8; KEY_GENERATION_SEED_SIZE]) -> Self {
                let mut out = Self {
                    value: [0u8; key_pair_compressed_len()]
                };
                generate_key_pair_compressed(randomness, &mut out.value);
                randomness.zeroize();
                out
            }

            /// Generate a new key pair.
            /// This uses unpacked keys and does not compress the keys.
            ///
            /// [`decapsulate_compressed_key`] does not validate the key pair; see there.
            #[cfg(all(not(eurydice), feature = "rand"))]
            pub fn generate(rng: &mut impl TryCryptoRng) -> Result<Self, Error> {
                let mut randomness = libcrux_secrets::Zeroizing::new([0u8; KEY_GENERATION_SEED_SIZE]);
                rng.try_fill_bytes(&mut *randomness)
                    .map_err(|_| Error::InsufficientRandomness)?;
                let mut out = Self {
                    value: [0u8; key_pair_compressed_len()]
                };
                generate_key_pair_compressed(*randomness, &mut out.value);
                Ok(out)
            }

            /// Get the raw bytes.
            pub fn to_bytes(self) -> [u8; key_pair_compressed_len()] {
                self.value
            }

            /// Get the PK1 bytes from the serialized key pair bytes
            ///
            /// `encapsulate2` validates both parts of the public key.
            pub fn pk1(&self) -> &[u8; pk1_len()] {
                // The unwrap here is ok because that's exactly what we take
                // and we know that `self.value` is long enough.
                const START: usize = 2 *  RANKED_BYTES_PER_RING_ELEMENT;
                <&[u8; pk1_len()]>::try_from(&self.value[START..START + pk1_len()]).unwrap()
            }

            /// Get the PK2 bytes from the serialized key pair bytes
            ///
            /// `encapsulate2` validates both parts of the public key.
            pub fn pk2(&self) -> &[u8; pk2_len()] {
                // The unwrap here is ok because that's exactly what we take
                // and we know that `self.value` is long enough.
                const START: usize = RANKED_BYTES_PER_RING_ELEMENT;
                <&[u8; pk2_len()]>::try_from(&self.value[START..START + pk2_len()]).unwrap()
            }

            /// Get the serialized private for decapsulation.
            pub fn sk(&self) -> &[u8; SECRET_KEY_SIZE] {
                &self.value
            }
        }

        impl AsRef<[u8]> for KeyPairCompressedBytes {
            fn as_ref(&self) -> &[u8] {
                &self.value
            }
        }

        /// Generate a key pair and write it into `key_pair`.
        /// This compresses the keys.
        ///
        /// [`decapsulate_compressed_key`] does not validate the key pair. If it is
        /// stored where it could be modified, validate it as described there.
        pub fn generate_key_pair_compressed(mut randomness: [u8; KEY_GENERATION_SEED_SIZE], key_pair: &mut [u8; COMPRESSED_KEYPAIR_LEN]) {
            multiplexing::generate_keypair_compressed::<
                RANK,
                RANKED_BYTES_PER_RING_ELEMENT,
                CPA_PKE_SECRET_KEY_SIZE,
                SECRET_KEY_SIZE,
                CPA_PKE_PUBLIC_KEY_SIZE,
                RANKED_BYTES_PER_RING_ELEMENT,
                ETA1,
                ETA1_RANDOMNESS_SIZE,
                COMPRESSED_KEYPAIR_LEN,
            >(&randomness, key_pair);
            randomness.zeroize();
        }

        /// Get the PK1 bytes from the serialized key pair bytes
        ///
        /// `encapsulate2` validates both parts of the public key.
        pub fn pk1(
            keypair: &[u8; key_pair_len()],
        ) -> &[u8] {
            &keypair[0..pk1_len()]
        }

        /// Get the PK2 bytes from the serialized key pair bytes
        ///
        /// `encapsulate2` validates both parts of the public key.
        pub fn pk2(
            keypair: &[u8; key_pair_len()],
        ) -> &[u8] {
            &keypair[pk1_len()..pk1_len() + pk2_len()]
        }

        /// Validate that the two parts `pk1` and `pk2` are consistent.
        ///
        /// This checks that the hash in `pk1` is the hash of the public key
        /// `pk2 || seed`, and that every coefficient of `pk2` is less than q (the
        /// modulus check of FIPS 203, 7.2). [`Error::InvalidPublicKey`] is returned
        /// if either check fails.
        ///
        /// [`encapsulate2`] performs these checks as well. Use this to validate a
        /// public key before encapsulation, e.g. to reject it early.
        pub fn validate_pk(
            pk1: &PublicKey1,
            pk2: &[u8],
        ) -> Result<(), Error> {
            multiplexing::validate_pk::<RANK,  CPA_PKE_PUBLIC_KEY_SIZE>(pk1, pk2)
        }

        /// Validate that the two parts `pk1` and `pk2` are consistent.
        ///
        /// This performs the same checks as [`validate_pk`], and also returns
        /// [`Error::InvalidInputLength`] if `pk1` or `pk2` does not have the right length.
        pub fn validate_pk_bytes(
            pk1: &[u8],
            pk2: &[u8],
        ) -> Result<(), Error> {
            multiplexing::validate_pk_bytes::<RANK,  CPA_PKE_PUBLIC_KEY_SIZE>(pk1, pk2)
        }

        /// Encapsulate the first part of the ciphertext.
        ///
        /// Returns an [`Error`] if the provided input or output don't have
        /// the appropriate sizes.
        ///
        /// # Key validation
        ///
        /// `pk1` is validated by [`encapsulate2`]. Do not use the shared secret before
        /// [`encapsulate2`] succeeded.
        pub fn encapsulate1(
            pk1: &[u8],
            mut randomness: [u8; SHARED_SECRET_SIZE],
            state: &mut [u8],
            shared_secret: &mut [u8],
        ) -> Result<Ciphertext1, Error> {
            let result = match PublicKey1::try_from(&pk1 as &[u8]) {
                Err(e) => Err(e),
                Ok(public_key_part) => multiplexing::encapsulate1::<
                RANK,
                CPA_PKE_CIPHERTEXT_SIZE,
                C1_SIZE,
                VECTOR_U_COMPRESSION_FACTOR,
                C1_BLOCK_SIZE,
                ETA1,
                ETA1_RANDOMNESS_SIZE,
                ETA2,
                ETA2_RANDOMNESS_SIZE,
            >(&public_key_part, &randomness, state, shared_secret),
            };
            randomness.zeroize();
            result
        }

        /// Encapsulate the first part of the ciphertext.
        ///
        /// Returns an [`Error`] if the provided input or output don't have
        /// the appropriate sizes.
        #[cfg(feature = "rand")]
        pub mod rand {
            use super::*;

            /// Encapsulate the first part of the ciphertext.
            ///
            /// Returns an [`Error`] if the provided input or output don't have
            /// the appropriate sizes.
            ///
            /// # Key validation
            ///
            /// `pk1` is validated by [`encapsulate2`](super::encapsulate2). Do not use the
            /// shared secret before [`encapsulate2`](super::encapsulate2) succeeded.
            pub fn encapsulate1(
                pk1: &[u8],
                rng: &mut impl ::rand::TryCryptoRng,
                state: &mut [u8],
                shared_secret: &mut [u8],
            ) -> Result<Ciphertext1, Error> {
                let public_key_part = PublicKey1::try_from(&pk1 as &[u8])?;
                let mut randomness = libcrux_secrets::Zeroizing::new([0u8; SHARED_SECRET_SIZE]);
                rng.try_fill_bytes(&mut *randomness).map_err(|_| Error::InsufficientRandomness)?;

                multiplexing::encapsulate1::<
                    RANK,
                    CPA_PKE_CIPHERTEXT_SIZE,
                    C1_SIZE,
                    VECTOR_U_COMPRESSION_FACTOR,
                    C1_BLOCK_SIZE,
                    ETA1,
                    ETA1_RANDOMNESS_SIZE,
                    ETA2,
                    ETA2_RANDOMNESS_SIZE,
                >(&public_key_part, &*randomness, state, shared_secret)
            }
        }

        /// Encapsulate the second part of the ciphertext.
        ///
        /// `pk1` must be the first part of the public key passed to [`encapsulate1`].
        ///
        /// [`Error::InvalidPublicKey`] is returned if `public_key_part` does not belong
        /// to `pk1` or one of its coefficients is not less than q.
        /// [`Error::InvalidState`] is returned if one of the coefficients of `state`
        /// is outside the range [`encapsulate1`] writes.
        ///
        /// # Key validation
        ///
        /// This validates the public key `pk1`, `public_key_part` as [`validate_pk`]
        /// does, so a shared secret from [`encapsulate1`] can be used once this
        /// succeeds.
        pub fn encapsulate2(state: &[u8; encaps_state_len()], pk1: &[u8; pk1_len()], public_key_part: &[u8; pk2_len()]) -> Result<Ciphertext2, Error> {
            multiplexing::validate_pk_bytes::<RANK, CPA_PKE_PUBLIC_KEY_SIZE>(pk1, public_key_part)?;
            multiplexing::encapsulate2::<RANK, RANKED_BYTES_PER_RING_ELEMENT, C2_SIZE, VECTOR_V_COMPRESSION_FACTOR, {encaps_state_len()}>(state, public_key_part)
        }

        /// Decapsulate incremental ciphertexts.
        ///
        /// [`Error::InvalidInputLength`] is returned if `private_key` is too short,
        /// [`Error::InvalidPublicKey`] if a coefficient of its `pk2` is not less than q,
        /// and [`Error::InvalidKeyPair`] if a coefficient of its secret key or matrix is
        /// outside the range key generation writes, or if its public key hash is not
        /// the hash of its public key (the hash check of FIPS 203, 7.3).
        ///
        /// # Key validation
        ///
        /// No separate validation is needed: this performs the checks above on every
        /// call. It does not check that the matrix was sampled from the seed, or that
        /// the secret key belongs to the public key. These only fail to hold for a key
        /// pair that was modified after key generation.
        pub fn decapsulate_incremental_key(
            private_key: &[u8],
            ciphertext1: &Ciphertext1,
            ciphertext2: &Ciphertext2,
        ) -> Result<MlKemSharedSecret, Error> {
            multiplexing::decapsulate::<
                RANK,
                RANKED_BYTES_PER_RING_ELEMENT,
                SECRET_KEY_SIZE,
                CPA_PKE_SECRET_KEY_SIZE,
                CPA_PKE_PUBLIC_KEY_SIZE,
                CPA_PKE_CIPHERTEXT_SIZE,
                T_AS_NTT_ENCODED_SIZE,
                C1_SIZE,
                C2_SIZE,
                VECTOR_U_COMPRESSION_FACTOR,
                VECTOR_V_COMPRESSION_FACTOR,
                C1_BLOCK_SIZE,
                ETA1,
                ETA1_RANDOMNESS_SIZE,
                ETA2,
                ETA2_RANDOMNESS_SIZE,
                IMPLICIT_REJECTION_HASH_INPUT_SIZE,
            >(private_key, ciphertext1, ciphertext2)
        }

        /// Decapsulate incremental ciphertexts.
        ///
        /// # Key validation
        ///
        /// `private_key` is not validated. It has the layout of an ML-KEM private key,
        /// so the hash check of FIPS 203, 7.3 can be performed separately with
        /// [`validate_private_key_only`](super::portable::validate_private_key_only),
        /// once for each key. This is needed if the key comes from storage that
        /// could have been modified.
        pub fn decapsulate_compressed_key(
            private_key: &[u8; SECRET_KEY_SIZE],
            ciphertext1: &Ciphertext1,
            ciphertext2: &Ciphertext2,
        ) -> MlKemSharedSecret {
            multiplexing::decapsulate_compressed::<
                RANK,
                RANKED_BYTES_PER_RING_ELEMENT,
                SECRET_KEY_SIZE,
                CPA_PKE_SECRET_KEY_SIZE,
                CPA_PKE_PUBLIC_KEY_SIZE,
                CPA_PKE_CIPHERTEXT_SIZE,
                T_AS_NTT_ENCODED_SIZE,
                C1_SIZE,
                C2_SIZE,
                VECTOR_U_COMPRESSION_FACTOR,
                VECTOR_V_COMPRESSION_FACTOR,
                C1_BLOCK_SIZE,
                ETA1,
                ETA1_RANDOMNESS_SIZE,
                ETA2,
                ETA2_RANDOMNESS_SIZE,
                IMPLICIT_REJECTION_HASH_INPUT_SIZE,
            >(private_key, ciphertext1, ciphertext2)
        }
    };
}
pub(crate) use impl_incr_key_size;

macro_rules! impl_incr_platform {
    ($vector:path, $hash:path $(, $unsafe:ident)? $(, #[$meta:meta])*) => {
        /// Downcast [`Keys`] to a platform dependent [`MlKemKeyPairUnpacked`].
        ///
        /// Returns `None` if the keys are for a different parameter set.
        #[cfg(feature = "alloc")]
        pub(super) fn as_keypair<const K: usize>(
            k: &dyn core::any::Any,
        ) -> Option<&MlKemKeyPairUnpacked<K, $vector>> {
            k.downcast_ref()
        }

        /// Downcast [`State`] to a  platform dependent [`EncapsState`].
        ///
        /// Returns `None` if the state is for a different parameter set.
        #[cfg(feature = "alloc")]
        pub(super) fn as_state<const K: usize>(s: &dyn core::any::Any) -> Option<&EncapsState<K, $vector>> {
            s.downcast_ref()
        }

        #[cfg(feature = "alloc")]
        $(#[$meta])*
        pub(crate) $($unsafe)? fn generate_keypair<
            const K: usize,
            const CPA_PRIVATE_KEY_SIZE: usize,
            const PRIVATE_KEY_SIZE: usize,
            const PUBLIC_KEY_SIZE: usize,
            const BYTES_PER_RING_ELEMENT: usize,
            const ETA1: usize,
            const ETA1_RANDOMNESS_SIZE: usize,
        >(
            randomness: &[u8; KEY_GENERATION_SEED_SIZE],
        ) -> MlKemKeyPairUnpacked<K, $vector> {
            super::generate_keypair::<
                K,
                CPA_PRIVATE_KEY_SIZE,
                PRIVATE_KEY_SIZE,
                PUBLIC_KEY_SIZE,
                ETA1,
                ETA1_RANDOMNESS_SIZE,
                $vector,
                $hash,
            >(randomness)
        }

        $(#[$meta])*
        pub(crate) $($unsafe)? fn generate_keypair_serialized<
            const K: usize,
            const PK2_LEN: usize,
            const CPA_PRIVATE_KEY_SIZE: usize,
            const PRIVATE_KEY_SIZE: usize,
            const PUBLIC_KEY_SIZE: usize,
            const BYTES_PER_RING_ELEMENT: usize,
            const ETA1: usize,
            const ETA1_RANDOMNESS_SIZE: usize,
        >(
            randomness: &[u8; KEY_GENERATION_SEED_SIZE],
            key_pair: &mut [u8],
        ) -> Result<(), Error> {
            if key_pair.len() < KeyPair::<K, PK2_LEN, $vector>::num_bytes() {
                Err(Error::InvalidOutputLength)
            } else {
                super::generate_keypair_serialized::<
                K,
                PK2_LEN,
                CPA_PRIVATE_KEY_SIZE,
                PRIVATE_KEY_SIZE,
                PUBLIC_KEY_SIZE,
                ETA1,
                ETA1_RANDOMNESS_SIZE,
                $vector,
                $hash,
            >(randomness, key_pair)
            }
        }

        $(#[$meta])*
        pub(crate) $($unsafe)? fn generate_keypair_compressed<
            const K: usize,
            const PK2_LEN: usize,
            const CPA_PRIVATE_KEY_SIZE: usize,
            const PRIVATE_KEY_SIZE: usize,
            const PUBLIC_KEY_SIZE: usize,
            const BYTES_PER_RING_ELEMENT: usize,
            const ETA1: usize,
            const ETA1_RANDOMNESS_SIZE: usize,
            const COMPRESSED_KEYPAIR_LEN: usize,
        >(
            randomness: &[u8; KEY_GENERATION_SEED_SIZE],
            key_pair: &mut [u8; COMPRESSED_KEYPAIR_LEN],
        ) {
            super::generate_keypair_compressed::<
                K,
                PK2_LEN,
                CPA_PRIVATE_KEY_SIZE,
                PRIVATE_KEY_SIZE,
                PUBLIC_KEY_SIZE,
                ETA1,
                ETA1_RANDOMNESS_SIZE,
                COMPRESSED_KEYPAIR_LEN,
                $vector,
                $hash,
            >(randomness, key_pair);
        }

        $(#[$meta])*
        pub(crate) $($unsafe)? fn validate_pk<const K: usize, const PK_LEN: usize>(
            pk1: &PublicKey1,
            pk2: &[u8],
        ) -> Result<(), Error> {
            super::validate_pk::<K, PK_LEN, $hash, $vector>(pk1, pk2)
        }

        $(#[$meta])*
        pub(crate) $($unsafe)? fn validate_pk_bytes<const K: usize, const PK_LEN: usize>(
            pk1: &[u8],
            pk2: &[u8],
        ) -> Result<(), Error> {
            super::validate_pk_bytes::<K, PK_LEN, $hash, $vector>(pk1, pk2)
        }

        #[cfg(feature = "alloc")]
        $(#[$meta])*
        pub(crate) $($unsafe)? fn encapsulate1<
            const K: usize,
            const CIPHERTEXT_SIZE: usize,
            const C1_SIZE: usize,
            const VECTOR_U_COMPRESSION_FACTOR: usize,
            const VECTOR_U_BLOCK_LEN: usize,
            const ETA1: usize,
            const ETA1_RANDOMNESS_SIZE: usize,
            const ETA2: usize,
            const ETA2_RANDOMNESS_SIZE: usize,
        >(
            public_key_part: &PublicKey1,
            randomness: &[u8; SHARED_SECRET_SIZE],
        ) -> (
            Ciphertext1<C1_SIZE>,
            EncapsState<K, $vector>,
            [u8; SHARED_SECRET_SIZE],
        ) {
            super::encapsulate1::<
                K,
                CIPHERTEXT_SIZE,
                C1_SIZE,
                VECTOR_U_COMPRESSION_FACTOR,
                VECTOR_U_BLOCK_LEN,
                ETA1,
                ETA1_RANDOMNESS_SIZE,
                ETA2,
                ETA2_RANDOMNESS_SIZE,
                $vector,
                $hash,
            >(public_key_part, randomness)
        }

        $(#[$meta])*
        pub(crate) $($unsafe)? fn encapsulate1_serialized<
            const K: usize,
            const CIPHERTEXT_SIZE: usize,
            const C1_SIZE: usize,
            const VECTOR_U_COMPRESSION_FACTOR: usize,
            const VECTOR_U_BLOCK_LEN: usize,
            const ETA1: usize,
            const ETA1_RANDOMNESS_SIZE: usize,
            const ETA2: usize,
            const ETA2_RANDOMNESS_SIZE: usize,
        >(
            public_key_part: &PublicKey1,
            randomness: &[u8; SHARED_SECRET_SIZE],
            state: &mut [u8],
            shared_secret: &mut [u8],
        ) -> Result<Ciphertext1<C1_SIZE>, Error> {
            super::encapsulate1_serialized::<
                K,
                CIPHERTEXT_SIZE,
                C1_SIZE,
                VECTOR_U_COMPRESSION_FACTOR,
                VECTOR_U_BLOCK_LEN,
                ETA1,
                ETA1_RANDOMNESS_SIZE,
                ETA2,
                ETA2_RANDOMNESS_SIZE,
                $vector,
                $hash,
            >(public_key_part, randomness, state, shared_secret)
        }

        #[cfg(feature = "alloc")]
        $(#[$meta])*
        pub(crate) $($unsafe)? fn encapsulate2<
            const K: usize,
            const PK2_LEN: usize,
            const C2_SIZE: usize,
            const VECTOR_V_COMPRESSION_FACTOR: usize,
        >(
            state: &EncapsState<K, $vector>,
            public_key_part: &[u8; PK2_LEN],
        ) -> Ciphertext2<C2_SIZE> {
            super::encapsulate2::<K, PK2_LEN, C2_SIZE, VECTOR_V_COMPRESSION_FACTOR, $vector>(
                state,
                public_key_part,
            )
        }

        $(#[$meta])*
        pub(crate) $($unsafe)? fn encapsulate2_serialized<
            const K: usize,
            const PK2_LEN: usize,
            const C2_SIZE: usize,
            const VECTOR_V_COMPRESSION_FACTOR: usize,
            const STATE_LEN: usize,
        >(
            state: &[u8; STATE_LEN],
            public_key_part: &[u8; PK2_LEN],
        ) -> Result<Ciphertext2<C2_SIZE>, Error> {
            super::encapsulate2_serialized::<
                K,
                PK2_LEN,
                C2_SIZE,
                VECTOR_V_COMPRESSION_FACTOR,
                STATE_LEN,
                $vector,
            >(state, public_key_part)
        }

        #[cfg(feature = "alloc")]
        $(#[$meta])*
        pub(crate) $($unsafe)? fn decapsulate<
            const K: usize,
            const SECRET_KEY_SIZE: usize,
            const CPA_SECRET_KEY_SIZE: usize,
            const PUBLIC_KEY_SIZE: usize,
            const CIPHERTEXT_SIZE: usize,
            const T_AS_NTT_ENCODED_SIZE: usize,
            const C1_SIZE: usize,
            const C2_SIZE: usize,
            const VECTOR_U_COMPRESSION_FACTOR: usize,
            const VECTOR_V_COMPRESSION_FACTOR: usize,
            const C1_BLOCK_SIZE: usize,
            const ETA1: usize,
            const ETA1_RANDOMNESS_SIZE: usize,
            const ETA2: usize,
            const ETA2_RANDOMNESS_SIZE: usize,
            const IMPLICIT_REJECTION_HASH_INPUT_SIZE: usize,
        >(
            private_key: &MlKemKeyPairUnpacked<K, $vector>,
            ciphertext1: &Ciphertext1<C1_SIZE>,
            ciphertext2: &Ciphertext2<C2_SIZE>,
        ) -> MlKemSharedSecret {
            super::decapsulate::<
                K,
                SECRET_KEY_SIZE,
                CPA_SECRET_KEY_SIZE,
                PUBLIC_KEY_SIZE,
                CIPHERTEXT_SIZE,
                T_AS_NTT_ENCODED_SIZE,
                C1_SIZE,
                C2_SIZE,
                VECTOR_U_COMPRESSION_FACTOR,
                VECTOR_V_COMPRESSION_FACTOR,
                C1_BLOCK_SIZE,
                ETA1,
                ETA1_RANDOMNESS_SIZE,
                ETA2,
                ETA2_RANDOMNESS_SIZE,
                IMPLICIT_REJECTION_HASH_INPUT_SIZE,
                $vector,
                $hash,
            >(private_key, ciphertext1, ciphertext2)
        }

        $(#[$meta])*
        pub(crate) $($unsafe)? fn decapsulate_incremental_key<
            const K: usize,
            const PK2_LEN: usize,
            const SECRET_KEY_SIZE: usize,
            const CPA_SECRET_KEY_SIZE: usize,
            const PUBLIC_KEY_SIZE: usize,
            const CIPHERTEXT_SIZE: usize,
            const T_AS_NTT_ENCODED_SIZE: usize,
            const C1_SIZE: usize,
            const C2_SIZE: usize,
            const VECTOR_U_COMPRESSION_FACTOR: usize,
            const VECTOR_V_COMPRESSION_FACTOR: usize,
            const C1_BLOCK_SIZE: usize,
            const ETA1: usize,
            const ETA1_RANDOMNESS_SIZE: usize,
            const ETA2: usize,
            const ETA2_RANDOMNESS_SIZE: usize,
            const IMPLICIT_REJECTION_HASH_INPUT_SIZE: usize,
        >(
            private_key: &[u8],
            ciphertext1: &Ciphertext1<C1_SIZE>,
            ciphertext2: &Ciphertext2<C2_SIZE>,
        ) -> Result<MlKemSharedSecret, Error> {
            super::decapsulate_incremental_key::<
                K,
                PK2_LEN,
                SECRET_KEY_SIZE,
                CPA_SECRET_KEY_SIZE,
                PUBLIC_KEY_SIZE,
                CIPHERTEXT_SIZE,
                T_AS_NTT_ENCODED_SIZE,
                C1_SIZE,
                C2_SIZE,
                VECTOR_U_COMPRESSION_FACTOR,
                VECTOR_V_COMPRESSION_FACTOR,
                C1_BLOCK_SIZE,
                ETA1,
                ETA1_RANDOMNESS_SIZE,
                ETA2,
                ETA2_RANDOMNESS_SIZE,
                IMPLICIT_REJECTION_HASH_INPUT_SIZE,
                $vector,
                $hash,
            >(private_key, ciphertext1, ciphertext2)
        }

        $(#[$meta])*
        pub(crate) $($unsafe)? fn decapsulate_compressed_key<
            const K: usize,
            const PK2_LEN: usize,
            const SECRET_KEY_SIZE: usize,
            const CPA_SECRET_KEY_SIZE: usize,
            const PUBLIC_KEY_SIZE: usize,
            const CIPHERTEXT_SIZE: usize,
            const T_AS_NTT_ENCODED_SIZE: usize,
            const C1_SIZE: usize,
            const C2_SIZE: usize,
            const VECTOR_U_COMPRESSION_FACTOR: usize,
            const VECTOR_V_COMPRESSION_FACTOR: usize,
            const C1_BLOCK_SIZE: usize,
            const ETA1: usize,
            const ETA1_RANDOMNESS_SIZE: usize,
            const ETA2: usize,
            const ETA2_RANDOMNESS_SIZE: usize,
            const IMPLICIT_REJECTION_HASH_INPUT_SIZE: usize,
        >(
            private_key: &[u8; SECRET_KEY_SIZE],
            ciphertext1: &Ciphertext1<C1_SIZE>,
            ciphertext2: &Ciphertext2<C2_SIZE>,
        ) -> MlKemSharedSecret {
            super::decapsulate_compressed_key::<
                K,
                PK2_LEN,
                SECRET_KEY_SIZE,
                CPA_SECRET_KEY_SIZE,
                PUBLIC_KEY_SIZE,
                CIPHERTEXT_SIZE,
                T_AS_NTT_ENCODED_SIZE,
                C1_SIZE,
                C2_SIZE,
                VECTOR_U_COMPRESSION_FACTOR,
                VECTOR_V_COMPRESSION_FACTOR,
                C1_BLOCK_SIZE,
                ETA1,
                ETA1_RANDOMNESS_SIZE,
                ETA2,
                ETA2_RANDOMNESS_SIZE,
                IMPLICIT_REJECTION_HASH_INPUT_SIZE,
                $vector,
                $hash,
            >(private_key, ciphertext1, ciphertext2)
        }
    };
}
pub(crate) use impl_incr_platform;
