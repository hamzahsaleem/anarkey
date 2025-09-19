use p256::{AffinePoint, Scalar};
use p256::elliptic_curve::Field;
use p256::elliptic_curve::group::GroupEncoding;
use sha2::{Digest};
use rand_chacha::ChaCha20Rng;
use rand_chacha::rand_core::SeedableRng;

pub struct Guardian<H: Digest>{
    pub sk: Scalar,
    pub pk: AffinePoint,
    pub password: Vec<u8>,
    pub _phantom: std::marker::PhantomData<H>, // Marker to use H as a type parameter
}

impl<H: Digest> Guardian<H>{

    // yi = Hash(pk0 || ski || pwi)
    pub fn create_share(&self, waller_owner_pk: &AffinePoint) -> Scalar{

        let mut hasher = H::new();
        hasher.update(waller_owner_pk.to_bytes());
        hasher.update(self.sk.to_bytes());
        hasher.update(self.password.clone());

        // read hash digest and consume hasher
        let result = hasher.finalize().to_vec();
        let mut array = [0u8; 32];
        array.copy_from_slice(&result[0..32]);
        let rng = &mut ChaCha20Rng::from_seed(array);
        Scalar::random(rng)
    }

}