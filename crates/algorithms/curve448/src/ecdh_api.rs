pub use libcrux_traits::ecdh::{arrayref::EcdhArrayref, owned::EcdhOwned, slice::EcdhSlice};

use crate::{clamp, ecdh};

use super::{DK_LEN, EK_LEN, X448};

const RAND_LEN: usize = DK_LEN;
const SECRET_LEN: usize = DK_LEN;
const PUBLIC_LEN: usize = EK_LEN;

use libcrux_secrets::{Classify, Declassify, U8};

impl libcrux_traits::ecdh::arrayref::EcdhArrayref<RAND_LEN, SECRET_LEN, PUBLIC_LEN> for X448 {
    fn generate_secret(
        secret: &mut [U8; SECRET_LEN],
        rand: &[U8; RAND_LEN],
    ) -> Result<(), libcrux_traits::ecdh::arrayref::GenerateSecretError> {
        *secret = *rand;
        clamp(secret);

        Ok(())
    }

    fn secret_to_public(
        public: &mut [u8; PUBLIC_LEN],
        secret: &[U8; SECRET_LEN],
    ) -> Result<(), libcrux_traits::ecdh::arrayref::SecretToPublicError> {
        // Not `crate::secret_to_public`: inside this method the Lean extraction would resolve that
        // name to the method itself.
        // The public key is public by definition.
        *public = crate::ladder::x448(secret, &crate::ladder::BASE_POINT.classify()).declassify();
        Ok(())
    }

    fn derive_ecdh(
        derived: &mut [U8; PUBLIC_LEN],
        public: &[u8; PUBLIC_LEN],
        secret: &[U8; SECRET_LEN],
    ) -> Result<(), libcrux_traits::ecdh::arrayref::DeriveError> {
        ecdh(derived, public, secret)
            .map_err(|_| libcrux_traits::ecdh::arrayref::DeriveError::Unknown)
    }

    fn validate_secret(
        secret: &[U8; SECRET_LEN],
    ) -> Result<(), libcrux_traits::ecdh::arrayref::ValidateSecretError> {
        let mut all_zero = 0u8.classify();
        for i in 0..SECRET_LEN {
            all_zero |= secret[i];
        }

        // Whether the key is zero is public: such a key is rejected.
        libcrux_secrets::mem_requests::ct_declassify(&all_zero);
        (all_zero.declassify() != 0)
            .then_some(())
            .ok_or(libcrux_traits::ecdh::arrayref::ValidateSecretError::InvalidSecret)
    }

    // The trait's default, restated: the Lean extraction cannot translate a default method that
    // calls the instance it belongs to.
    fn generate_pair(
        public: &mut [u8; PUBLIC_LEN],
        secret: &mut [U8; SECRET_LEN],
        rand: &[U8; RAND_LEN],
    ) -> Result<(), libcrux_traits::ecdh::arrayref::GenerateSecretError> {
        <Self as EcdhArrayref<RAND_LEN, SECRET_LEN, PUBLIC_LEN>>::generate_secret(secret, rand)?;
        <Self as EcdhArrayref<RAND_LEN, SECRET_LEN, PUBLIC_LEN>>::secret_to_public(public, secret)
            .map_err(|_| libcrux_traits::ecdh::arrayref::GenerateSecretError::Unknown)
    }
}

libcrux_traits::ecdh::slice::impl_ecdh_slice_trait!(X448 => RAND_LEN, SECRET_LEN, PUBLIC_LEN);
