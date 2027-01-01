// SPDX-License-Identifier: GPL-3.0-or-later
// lucerna-math/src/spectrum.rs

use core::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Sub, SubAssign};
use glam::Vec3;

pub trait Spectrum:
    Copy
    + Clone
    + Default
    + Send
    + Sync
    + Add<Output = Self>
    + AddAssign
    + Sub<Output = Self>
    + SubAssign
    + Mul<Output = Self>
    + MulAssign
    + Mul<f32, Output = Self>
    + MulAssign<f32>
    + Div<f32, Output = Self>
    + DivAssign<f32>
{
    const ZERO: Self;
    const ONE: Self;

    fn splat(value: f32) -> Self;
    fn is_black(&self) -> bool;
    fn max_component(&self) -> f32;
    fn luminance(&self) -> f32;
    fn clamp_non_negative(&self) -> Self;
    fn exp(&self) -> Self;
    fn to_linear_rgb(&self) -> Vec3;
    fn from_linear_rgb(rgb: Vec3) -> Self;
}
macro_rules! impl_spectrum_ops {
    // 1. Non-generic wrapper types (e.g., RgbSpectrum(Vec3))
    ($ty:ident) => {
        impl Add for $ty {
            type Output = Self;
            #[inline]
            fn add(self, rhs: Self) -> Self {
                Self(self.0 + rhs.0)
            }
        }
        impl AddAssign for $ty {
            #[inline]
            fn add_assign(&mut self, rhs: Self) {
                self.0 += rhs.0;
            }
        }
        impl Sub for $ty {
            type Output = Self;
            #[inline]
            fn sub(self, rhs: Self) -> Self {
                Self(self.0 - rhs.0)
            }
        }
        impl SubAssign for $ty {
            #[inline]
            fn sub_assign(&mut self, rhs: Self) {
                self.0 -= rhs.0;
            }
        }
        impl Mul for $ty {
            type Output = Self;
            #[inline]
            fn mul(self, rhs: Self) -> Self {
                Self(self.0 * rhs.0)
            }
        }
        impl MulAssign for $ty {
            #[inline]
            fn mul_assign(&mut self, rhs: Self) {
                self.0 *= rhs.0;
            }
        }
        impl Mul<f32> for $ty {
            type Output = Self;
            #[inline]
            fn mul(self, rhs: f32) -> Self {
                Self(self.0 * rhs)
            }
        }
        impl Mul<$ty> for f32 {
            type Output = $ty;
            #[inline]
            fn mul(self, rhs: $ty) -> $ty {
                $ty(self * rhs.0)
            }
        }
        impl MulAssign<f32> for $ty {
            #[inline]
            fn mul_assign(&mut self, rhs: f32) {
                self.0 *= rhs;
            }
        }
        impl Div<f32> for $ty {
            type Output = Self;
            #[inline]
            fn div(self, rhs: f32) -> Self {
                Self(self.0 / rhs)
            }
        }
        impl DivAssign<f32> for $ty {
            #[inline]
            fn div_assign(&mut self, rhs: f32) {
                self.0 /= rhs;
            }
        }
    };

    // 2. Const-generic array wrappers (e.g., HeroWavelengthSpectrum<const N: usize>([f32; N]))
    ($ty:ident < const $n:ident : usize >) => {
        impl<const $n: usize> Add for $ty<$n> {
            type Output = Self;
            #[inline]
            fn add(self, rhs: Self) -> Self {
                Self(core::array::from_fn(|i| self.0[i] + rhs.0[i]))
            }
        }
        impl<const $n: usize> AddAssign for $ty<$n> {
            #[inline]
            fn add_assign(&mut self, rhs: Self) {
                for i in 0..$n {
                    self.0[i] += rhs.0[i];
                }
            }
        }
        impl<const $n: usize> Sub for $ty<$n> {
            type Output = Self;
            #[inline]
            fn sub(self, rhs: Self) -> Self {
                Self(core::array::from_fn(|i| self.0[i] - rhs.0[i]))
            }
        }
        impl<const $n: usize> SubAssign for $ty<$n> {
            #[inline]
            fn sub_assign(&mut self, rhs: Self) {
                for i in 0..$n {
                    self.0[i] -= rhs.0[i];
                }
            }
        }
        impl<const $n: usize> Mul for $ty<$n> {
            type Output = Self;
            #[inline]
            fn mul(self, rhs: Self) -> Self {
                Self(core::array::from_fn(|i| self.0[i] * rhs.0[i]))
            }
        }
        impl<const $n: usize> MulAssign for $ty<$n> {
            #[inline]
            fn mul_assign(&mut self, rhs: Self) {
                for i in 0..$n {
                    self.0[i] *= rhs.0[i];
                }
            }
        }
        impl<const $n: usize> Mul<f32> for $ty<$n> {
            type Output = Self;
            #[inline]
            fn mul(self, rhs: f32) -> Self {
                Self(core::array::from_fn(|i| self.0[i] * rhs))
            }
        }
        impl<const $n: usize> Mul<$ty<$n>> for f32 {
            type Output = $ty<$n>;
            #[inline]
            fn mul(self, rhs: $ty<$n>) -> $ty<$n> {
                $ty(core::array::from_fn(|i| self * rhs.0[i]))
            }
        }
        impl<const $n: usize> MulAssign<f32> for $ty<$n> {
            #[inline]
            fn mul_assign(&mut self, rhs: f32) {
                for i in 0..$n {
                    self.0[i] *= rhs;
                }
            }
        }
        impl<const $n: usize> Div<f32> for $ty<$n> {
            type Output = Self;
            #[inline]
            fn div(self, rhs: f32) -> Self {
                Self(core::array::from_fn(|i| self.0[i] / rhs))
            }
        }
        impl<const $n: usize> DivAssign<f32> for $ty<$n> {
            #[inline]
            fn div_assign(&mut self, rhs: f32) {
                for i in 0..$n {
                    self.0[i] /= rhs;
                }
            }
        }
    };
}

#[derive(Copy, Clone, Debug, Default, PartialEq)]
#[repr(transparent)]
pub struct RgbSpectrum(pub Vec3);

impl_spectrum_ops!(RgbSpectrum);

impl Spectrum for RgbSpectrum {
    const ZERO: Self = Self(Vec3::ZERO);
    const ONE: Self = Self(Vec3::ONE);

    #[inline]
    fn splat(value: f32) -> Self {
        Self(Vec3::splat(value))
    }

    #[inline]
    fn is_black(&self) -> bool {
        self.0.max_element() <= 0.0
    }

    #[inline]
    fn max_component(&self) -> f32 {
        self.0.max_element()
    }

    #[inline]
    fn luminance(&self) -> f32 {
        self.0.dot(Vec3::new(0.2126, 0.7152, 0.0722))
    }

    #[inline]
    fn clamp_non_negative(&self) -> Self {
        Self(self.0.max(Vec3::ZERO))
    }

    #[inline]
    fn exp(&self) -> Self {
        Self(Vec3::new(self.0.x.exp(), self.0.y.exp(), self.0.z.exp()))
    }

    #[inline]
    fn to_linear_rgb(&self) -> Vec3 {
        self.0
    }

    #[inline]
    fn from_linear_rgb(rgb: Vec3) -> Self {
        Self(rgb)
    }
}
