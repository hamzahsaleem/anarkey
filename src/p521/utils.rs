use std::ops::{Mul, MulAssign};
use p521::elliptic_curve::Field;
use p521::{AffinePoint, FieldBytes, Scalar};
use p521::elliptic_curve::group::GroupEncoding;
use p521::elliptic_curve::group::prime::PrimeCurveAffine;
use rand::Rng;
use rand_chacha::ChaCha20Rng;
use rand_chacha::rand_core::SeedableRng;
use rayon::iter::{IntoParallelRefIterator, IntoParallelRefMutIterator};
use rayon::prelude::*;
pub fn point_to_scalar(point: &AffinePoint) -> Scalar{
    let mut point_bytes_vec = point.to_bytes();
    let point_bytes = &mut point_bytes_vec[..66];
    // Clear the most significant bit to ensure the scalar is within the p521 group order
    point_bytes[0] = 0;
    Scalar::from_bytes(FieldBytes::from_slice(point_bytes)).unwrap()
}

pub fn gen_key_pair() -> (Scalar, AffinePoint) {
    let seed = rand::thread_rng().gen::<[u8; 32]>();
    let mut rng = &mut ChaCha20Rng::from_seed(seed);
    let sk = Scalar::random(&mut rng);
    let mut pk = AffinePoint::generator();
    pk = pk.mul(sk).to_affine();
    return (sk,pk);
}

pub fn contains_duplicates(scalars: &[Scalar]) -> bool {
    let mut set = std::collections::HashSet::new();

    for scalar in scalars {
        if !set.insert(scalar.to_bytes()) {
            return true;
        }
    }

    false
}

/// Interpolation failed because of duplicate x-coordinates.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum InterpolationError {
    DuplicateX,
}

pub fn lagrange_coefficients_at_point(samples: &[Scalar], x: &Scalar) -> Result<Vec<Scalar>, InterpolationError> {
    let len = samples.len();
    if len == 0 {
        return Ok(Vec::new());
    }
    if len == 1 {
        return Ok(vec![Scalar::ONE]);
    }

    if contains_duplicates(samples) {
        return Err(InterpolationError::DuplicateX);
    }

    // Compute prefix products
    let mut prefix = vec![Scalar::ONE; len];
    for i in 1..len {
        let diff = x.sub(&samples[i - 1]);
        prefix[i] = prefix[i - 1].mul(&diff);
    }

    // Compute suffix products
    let mut suffix = vec![Scalar::ONE; len];
    for i in (0..len - 1).rev() {
        let diff = x.sub(&samples[i + 1]);
        suffix[i] = suffix[i + 1].mul(&diff);
    }

    let mut lagrange = vec![Scalar::ZERO; len];
    for i in 0..len {
        // Denominator is product of (samples[i] - samples[j]) for j != i
        let mut denom = Scalar::ONE;
        for j in 0..len {
            if i == j {
                continue;
            }
            denom.mul_assign(samples[i].sub(&samples[j]));
        }

        let inv_denom = denom.invert();
        if inv_denom.is_some().into() {
            // The numerator is prefix[i] * suffix[i].
            lagrange[i] = prefix[i].mul(&suffix[i]).mul(&inv_denom.unwrap());
        } else {
            return Err(InterpolationError::DuplicateX);
        }
    }

    Ok(lagrange)
}

pub fn evaluate_at(samples: &[(Scalar, Scalar)], point: &Scalar) -> Result<Scalar, InterpolationError> {
    let all_x: Vec<_> = samples.iter().map(|(x, _)| *x).collect();
    let coefficients = lagrange_coefficients_at_point(&all_x, point)?;
    let result = coefficients
        .iter()
        .zip(samples.iter().map(|(_, y)| y))
        .fold(Scalar::ZERO, |acc, (coefficient, sample)| acc.add(&sample.mul(coefficient)));

    Ok(result)
}