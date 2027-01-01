/*
 * Copyright 2026 Brian Hoff
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

use crate::rotation::Rotation;
use crate::stretch::Stretch;
use nalgebra::{Matrix3, RealField, UnitQuaternion, Vector3};

/// Decomposes a symmetric positive-definite 3x3 matrix `S` into `Stretch { scale, rotation }`
/// such that `S = U * diag(scale) * U^T` using cyclic Jacobi sweeps.
pub fn symmetric_to_stretch<T: RealField + Copy>(sym: &Matrix3<T>) -> Stretch<T> {
    let mut a = *sym;
    let mut v = Matrix3::<T>::identity();

    let zero = T::zero();
    let one = T::one();
    let two = one + one;
    let eps = T::from_f64(1e-15).unwrap();

    // 15 sweeps is plenty for quadratic convergence to machine precision on 3x3 matrices
    for _ in 0..15 {
        let off_diag = a[(0, 1)].abs() + a[(0, 2)].abs() + a[(1, 2)].abs();
        let diag_sum = a[(0, 0)].abs() + a[(1, 1)].abs() + a[(2, 2)].abs();
        if !(off_diag > eps * diag_sum) {
            break;
        }

        for &(p, q) in &[(0, 1), (0, 2), (1, 2)] {
            let apq = a[(p, q)];
            let app = a[(p, p)];
            let aqq = a[(q, q)];

            if !(apq.abs() > eps * (app.abs() + aqq.abs())) {
                a[(p, q)] = zero;
                a[(q, p)] = zero;
                continue;
            }

            let tau = (aqq - app) / (two * apq);
            let t = if tau >= zero {
                one / (tau + (one + tau * tau).sqrt())
            } else {
                -one / (-tau + (one + tau * tau).sqrt())
            };

            let c = one / (one + t * t).sqrt();
            let s = t * c;

            // Update diagonal entries
            a[(p, p)] = app - t * apq;
            a[(q, q)] = aqq + t * apq;
            a[(p, q)] = zero;
            a[(q, p)] = zero;

            // Rotate remaining off-diagonal row/col
            let r = 3 - p - q;
            let arp = a[(r, p)];
            let arq = a[(r, q)];
            a[(r, p)] = c * arp - s * arq;
            a[(p, r)] = a[(r, p)];
            a[(r, q)] = s * arp + c * arq;
            a[(q, r)] = a[(r, q)];

            // Accumulate eigenvectors
            for row in 0..3 {
                let vrp = v[(row, p)];
                let vrq = v[(row, q)];
                v[(row, p)] = c * vrp - s * vrq;
                v[(row, q)] = s * vrp + c * vrq;
            }
        }
    }

    // Ensure right-handed eigenvector basis (det(V) > 0) before converting to quaternion
    if v.determinant() < zero {
        v[(0, 2)] = -v[(0, 2)];
        v[(1, 2)] = -v[(1, 2)];
        v[(2, 2)] = -v[(2, 2)];
    }

    let rot3 = nalgebra::Rotation3::from_matrix_unchecked(v);
    let quat = UnitQuaternion::from_rotation_matrix(&rot3);

    Stretch {
        scale: Vector3::new(a[(0, 0)], a[(1, 1)], a[(2, 2)]),
        rotation: Rotation { quat },
    }
}

/// Computes the polar decomposition `M = Q * S` of an invertible 3x3 matrix `M` with `det(M) > 0`,
/// where `Q` is a proper orthogonal `Rotation` and `S` is a symmetric positive-definite `Stretch`.
/// Uses Higham's Frobenius-norm scaled Newton iteration.
pub fn polar_decompose<T: RealField + Copy>(m: &Matrix3<T>) -> (Rotation<T>, Stretch<T>) {
    let mut x = *m;
    let one = T::one();
    let two = one + one;
    let half = one / two;
    let tol = T::from_f64(1e-14).unwrap();

    for _ in 0..24 {
        let x_inv_t = match x.try_inverse() {
            Some(inv) => inv.transpose(),
            None => break,
        };

        // Frobenius-norm scaling accelerates convergence when singular values span orders of magnitude
        let norm_x = x.norm();
        let norm_inv_t = x_inv_t.norm();
        let gamma = if norm_x > T::zero() && norm_inv_t > T::zero() {
            (norm_inv_t / norm_x).sqrt()
        } else {
            one
        };

        let next_x = x * (half * gamma) + x_inv_t * (half / gamma);
        let diff = (next_x - x).norm();
        x = next_x;

        if !(diff > tol * x.norm()) {
            break;
        }
    }

    // Ensure proper rotation (det(Q) = +1)
    if x.determinant() < T::zero() {
        x = -x;
    }

    let rot3 = nalgebra::Rotation3::from_matrix_unchecked(x);
    let q = Rotation {
        quat: UnitQuaternion::from_rotation_matrix(&rot3),
    };

    // S = Q^T * M, symmetrized to eliminate floating-point skew
    let raw_s = x.transpose() * m;
    let sym_s = (raw_s + raw_s.transpose()) * half;
    let s = symmetric_to_stretch(&sym_s);

    (q, s)
}
