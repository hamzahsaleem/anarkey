use std::ops::Neg;
use std::sync::Mutex;
use k256::{AffinePoint, Scalar};
use rayon::prelude::*;
use crate::k256::params::Params;
use crate::k256::utils::{gen_key_pair, evaluate_at, point_to_scalar};
pub struct WalletOwner{
    pub sk: Scalar,
    pub pk: AffinePoint,
}

impl WalletOwner{

    pub fn new() -> WalletOwner {
        let (sk,pk) = gen_key_pair();

        WalletOwner{
            sk,
            pk,
        }
    }

    pub fn create_backup(&self, params: &Params, points: &Vec<(AffinePoint, Scalar)>) -> Result<Vec<(Scalar, Scalar)>,()>{

        /// todo: should be > t instead of n since it is possible not all n guardians respond
        if points.len() != params.n as usize {
            return Err(());
        }

        let mut poly_points = Vec::new();
        let pk0_big = point_to_scalar(&self.pk);

        poly_points.push((pk0_big, self.sk));

        for pair in points{
            let pk_big = point_to_scalar(&pair.0);
            poly_points.push((pk_big, pair.1));
        }

        let limit = (params.n+1-params.t) as usize;

        let w = Mutex::new(vec![(Scalar::ZERO, Scalar::ZERO); limit]);
        (1..=limit).into_par_iter().for_each(|i| {
            let mut xi = Scalar::from(i as u32);
            xi = xi.neg();
            let yi = evaluate_at(&poly_points, &xi).expect("interpolation failed");
            let mut w_guard = w.lock().unwrap();
            w_guard[i - 1] = (xi, yi);
        });
        let w = w.into_inner().unwrap();

        /*let mut w = vec![(Scalar::ZERO, Scalar::ZERO); limit];
        for i in 1..=limit{
            let mut xi = Scalar::from(i as u32);
            xi = xi.neg();
            let yi = evaluate_at(&poly_points, &xi).expect("interpolation failed");
            w[i - 1] = (xi, yi);
        }*/

        Ok(w)
    }

    /// todo: take the public points and guardian points separately as input
    /// todo: The key owner should take t out of n guardian points to recover sk
    /// todo: verify the recovered sk is correct, otherwise use a different subset of guardian points
    pub fn recover_key(&mut self, params: &Params, points: &Vec<(Scalar, Scalar)>) -> Result<Scalar,String>{

        if points.len() < (params.n+1) as usize {
            return Err(format!("Expected {} points, but got {}", params.n + 1, points.len()));
        }
        let mut points_clone = points.clone();
        points_clone.truncate((params.n + 1) as usize);

        let sk = evaluate_at(&points_clone, &point_to_scalar(&self.pk)).expect("interpolation failed");
        self.sk = sk;

        Ok(sk)
    }

}

#[cfg(test)]
mod test {
    use sha2::Sha256;
    use crate::k256::guardian::Guardian;
    use crate::k256::utils::point_to_scalar;
    use super::*;

    #[test]
    fn test_key_recovery() {

        let params = Params{ n: 20, t: 10 };
        let mut wallet_owner = WalletOwner::new();
        let mut guardian_shares = Vec::new();

        for _i in 0..params.n{

            let (sk, pk) = gen_key_pair();
            let guardian: Guardian<Sha256> = Guardian{
                sk,
                pk,
                // in actual deployment, password should be taken as input from the guardian
                // there should be some checks to ensure password is strong enough
                password: Vec::from("test-password"),
                _phantom: std::marker::PhantomData,
            };

            let yi = guardian.create_share(&wallet_owner.pk);
            guardian_shares.push((guardian.pk, yi));
        }

        let mut w = wallet_owner.create_backup(&params, &guardian_shares).expect("Interpolation error!");

        assert_eq!(w.len(), (params.n+1-params.t) as usize);

        for i in (params.n-params.t)..params.n{
            let pk_big = point_to_scalar(&guardian_shares[i as usize].0);
            w.push((pk_big, guardian_shares[i as usize].1));
        }

        for i in 0..(params.n-params.t){
            let pk_big = point_to_scalar(&guardian_shares[i as usize].0);
            let yi = evaluate_at(&w, &pk_big).expect("interpolation failed");
            assert!(yi.eq(&guardian_shares[i as usize].1));
        }

        let old_sk = wallet_owner.sk.clone();
        let sk = wallet_owner.recover_key(&params, &w).unwrap();
        assert!(old_sk.eq(&sk));
    }
}