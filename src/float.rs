//! The float trait of the crate: the operations that the formulas need, for `f32` and `f64`.
//!
//! Design point M1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic (`sqrt`, `ln`, `ln_1p`, `exp`,
//! `exp_m1`, `powf`) goes through the crate `libm`, so a function gives the same bits on
//! every platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed: Sized {
        fn axpy(acc: &mut [Self], s: Self, x: &[Self]) -> bool;
        fn mul3(a: &[Self], b: &[Self], c: &[Self], out: &mut [Self]) -> bool;
        fn sub_div(a: &[Self], b: &[Self], d: &[Self], out: &mut [Self]) -> bool;
    }
    macro_rules! hooks {
        ($t:ty, $axpy:ident, $mul3:ident, $sub_div:ident) => {
            impl Sealed for $t {
                fn axpy(acc: &mut [Self], s: Self, x: &[Self]) -> bool {
                    #[cfg(feature = "simd")]
                    {
                        crate::simd::$axpy(acc, s, x)
                    }
                    #[cfg(not(feature = "simd"))]
                    {
                        let _ = (acc, s, x);
                        false
                    }
                }
                fn mul3(a: &[Self], b: &[Self], c: &[Self], out: &mut [Self]) -> bool {
                    #[cfg(feature = "simd")]
                    {
                        crate::simd::$mul3(a, b, c, out)
                    }
                    #[cfg(not(feature = "simd"))]
                    {
                        let _ = (a, b, c, out);
                        false
                    }
                }
                fn sub_div(a: &[Self], b: &[Self], d: &[Self], out: &mut [Self]) -> bool {
                    #[cfg(feature = "simd")]
                    {
                        crate::simd::$sub_div(a, b, d, out)
                    }
                    #[cfg(not(feature = "simd"))]
                    {
                        let _ = (a, b, d, out);
                        false
                    }
                }
            }
        };
    }
    hooks!(f32, axpy_f32, mul3_f32, sub_div_f32);
    hooks!(f64, axpy_f64, mul3_f64, sub_div_f64);
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
pub trait Float:
    num_core::measured::MeasuredFloat
    + Copy
    + Debug
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The largest finite value.
    const MAX: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;

    /// The value nearest to `v`.
    fn from_f64(v: f64) -> Self;
    /// The value nearest to `v`.
    fn from_u32(v: u32) -> Self;
    /// The value as `f64` (exact).
    fn to_f64(self) -> f64;
    /// The absolute value.
    #[must_use]
    fn abs(self) -> Self;
    /// The square root (libm).
    #[must_use]
    fn sqrt(self) -> Self;
    /// The natural logarithm (libm).
    #[must_use]
    fn ln(self) -> Self;
    /// `ln(1 + self)`, exact also for small `self` (libm).
    #[must_use]
    fn ln_1p(self) -> Self;
    /// `e` raised to the power `self` (libm).
    #[must_use]
    fn exp(self) -> Self;
    /// `exp(self) - 1`, exact also for small `self` (libm).
    #[must_use]
    fn exp_m1(self) -> Self;
    /// `self` raised to the power `e` (libm).
    #[must_use]
    fn powf(self, e: Self) -> Self;
    /// True for NaN.
    fn is_nan(self) -> bool;
    /// True when the value is neither infinite nor NaN.
    fn is_finite(self) -> bool;
}

/// The low word of a bit pattern, without a narrowing numeric cast.
fn low_word(bits: u64) -> u32 {
    let [a, b, c, d, _, _, _, _] = bits.to_le_bytes();
    u32::from_le_bytes([a, b, c, d])
}

/// Rounds to the nearest `f32`, with ties to even, including subnormals and overflow.
fn f64_to_f32(v: f64) -> f32 {
    let bits = v.to_bits();
    let sign = low_word(bits >> 32) & 0x8000_0000;
    let exponent = (bits >> 52) & 0x7ff;
    let fraction = bits & 0x000f_ffff_ffff_ffff;
    let magnitude = if exponent == 0x7ff {
        // Preserve the sign and high payload bits; quiet a signaling NaN like a cast.
        0x7f80_0000
            | if fraction == 0 {
                0
            } else {
                low_word(fraction >> 29) | 0x0040_0000
            }
    } else if exponent >= 1151 {
        0x7f80_0000
    } else if exponent < 873 {
        0
    } else {
        let significand = fraction | (1 << 52);
        // Subnormals use a fixed 2^-149 unit; normal values retain 24 bits.
        let shift = if exponent < 897 { 926 - exponent } else { 29 };
        let retained = significand >> shift;
        let remainder = significand & ((1 << shift) - 1);
        let halfway = 1 << (shift - 1);
        let round_up = remainder > halfway || (remainder == halfway && retained & 1 != 0);
        let rounded = low_word(retained) + u32::from(round_up);
        if exponent < 897 {
            rounded
        } else {
            (low_word(exponent - 897) << 23) + rounded
        }
    };
    f32::from_bits(sign | magnitude)
}

/// Every `u32` is exact in `f64`; round once to the nearest `f32`.
fn u32_to_f32(v: u32) -> f32 {
    f64_to_f32(f64::from(v))
}

/// Converts a count or index, exactly through 2^53 and rounded to nearest above it.
pub(crate) fn count_to_f64(n: usize) -> f64 {
    #[cfg(target_pointer_width = "64")]
    {
        let [a, b, c, d, e, f, g, h] = n.to_le_bytes();
        let low = u32::from_le_bytes([a, b, c, d]);
        let high = u32::from_le_bytes([e, f, g, h]);
        // Both words and the scaling are exact; only the final addition can round.
        f64::from(high) * 4_294_967_296.0 + f64::from(low)
    }
    #[cfg(target_pointer_width = "32")]
    {
        f64::from(u32::from_le_bytes(n.to_le_bytes()))
    }
    #[cfg(target_pointer_width = "16")]
    {
        f64::from(u16::from_le_bytes(n.to_le_bytes()))
    }
}

macro_rules! impl_float {
    ($t:ty, $bits:ty, $from_f64:path, $from_u32:path, $to_f64:path, $sqrt:path, $ln:path, $ln1p:path, $exp:path, $expm1:path, $pow:path) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const EPSILON: Self = <$t>::EPSILON;
            const MAX: Self = <$t>::MAX;
            const MANTISSA_DIGITS: u32 = <$t>::MANTISSA_DIGITS;

            #[inline]
            fn from_f64(v: f64) -> Self {
                $from_f64(v)
            }
            #[inline]
            fn from_u32(v: u32) -> Self {
                $from_u32(v)
            }
            #[inline]
            fn to_f64(self) -> f64 {
                $to_f64(self)
            }
            #[inline]
            fn abs(self) -> Self {
                <$t>::from_bits(self.to_bits() & !(1 << (<$bits>::BITS - 1)))
            }
            #[inline]
            fn sqrt(self) -> Self {
                $sqrt(self)
            }
            #[inline]
            fn ln(self) -> Self {
                $ln(self)
            }
            #[inline]
            fn ln_1p(self) -> Self {
                $ln1p(self)
            }
            #[inline]
            fn exp(self) -> Self {
                $exp(self)
            }
            #[inline]
            fn exp_m1(self) -> Self {
                $expm1(self)
            }
            #[inline]
            fn powf(self, e: Self) -> Self {
                $pow(self, e)
            }
            #[inline]
            fn is_nan(self) -> bool {
                <$t>::is_nan(self)
            }
            #[inline]
            fn is_finite(self) -> bool {
                <$t>::is_finite(self)
            }
        }
    };
}

impl_float!(
    f32,
    u32,
    f64_to_f32,
    u32_to_f32,
    f64::from,
    libm::sqrtf,
    libm::logf,
    libm::log1pf,
    libm::expf,
    libm::expm1f,
    libm::powf
);
impl_float!(
    f64,
    u64,
    core::convert::identity::<f64>,
    f64::from,
    core::convert::identity::<f64>,
    libm::sqrt,
    libm::log,
    libm::log1p,
    libm::exp,
    libm::expm1,
    libm::pow
);

#[cfg(test)]
mod tests {
    use super::Float;

    #[test]
    fn conversion_rounding_boundaries() {
        // Given exact f64 midpoints, conversion chooses the even f32 significand.
        for bits in [
            0_u32,
            1,
            2,
            0x007f_fffe,
            0x007f_ffff,
            0x0080_0000,
            0x3f7f_ffff,
            0x3f80_0000,
            0x3f80_0001,
            0x7f7f_fffe,
        ] {
            let lower = f64::from(f32::from_bits(bits));
            let upper = f64::from(f32::from_bits(bits + 1));
            let midpoint = lower.midpoint(upper);
            let even = bits + (bits & 1);
            for (value, expected) in [
                (lower, bits),
                (upper, bits + 1),
                (midpoint, even),
                (f64::from_bits(midpoint.to_bits() - 1), bits),
                (f64::from_bits(midpoint.to_bits() + 1), bits + 1),
            ] {
                assert_eq!(super::f64_to_f32(value).to_bits(), expected);
                assert_eq!(super::f64_to_f32(-value).to_bits(), expected | 0x8000_0000);
            }
        }
        let overflow_midpoint = f64::from(f32::MAX) + f64::from_bits(1126 << 52);
        assert_eq!(
            super::f64_to_f32(overflow_midpoint).to_bits(),
            f32::INFINITY.to_bits()
        );
        assert_eq!(
            super::f64_to_f32(f64::from_bits(overflow_midpoint.to_bits() - 1)).to_bits(),
            f32::MAX.to_bits()
        );
    }

    #[test]
    fn conversion_special_values_and_payloads() {
        // Given special values, conversion preserves signs and quiets NaN payloads.
        for (input, expected) in [
            (0_u64, 0_u32),
            (1, 0),
            (0x7fef_ffff_ffff_ffff, 0x7f80_0000),
            (0x7ff0_0000_0000_0000, 0x7f80_0000),
            (0x7ff0_0000_0000_0001, 0x7fc0_0000),
            (0x7ff2_468a_c000_0000, 0x7fd2_3456),
            (0x7fff_ffff_ffff_ffff, 0x7fff_ffff),
        ] {
            for (sign64, sign32) in [(0, 0), (1 << 63, 1 << 31)] {
                assert_eq!(
                    super::f64_to_f32(f64::from_bits(input | sign64)).to_bits(),
                    expected | sign32
                );
            }
        }
    }

    #[test]
    fn integer_conversion_rounding() {
        // Given integers at precision boundaries, conversion rounds ties to even.
        for (input, expected) in [
            (0, 0.0_f32),
            (1, 1.0),
            (16_777_215, 16_777_215.0),
            (16_777_217, 16_777_216.0),
            (16_777_219, 16_777_220.0),
            (u32::MAX, f32::from_bits(159 << 23)),
        ] {
            assert_eq!(super::u32_to_f32(input).to_bits(), expected.to_bits());
        }
        assert_eq!(super::count_to_f64(0).to_bits(), 0.0_f64.to_bits());
        assert_eq!(super::count_to_f64(65_535), 65_535.0);
        #[cfg(target_pointer_width = "64")]
        for (input, expected) in [
            (4_294_967_297, 4_294_967_297.0_f64),
            (9_007_199_254_740_991, 9_007_199_254_740_991.0),
            (9_007_199_254_740_993, 9_007_199_254_740_992.0),
            (9_007_199_254_740_995, 9_007_199_254_740_996.0),
            (usize::MAX, f64::from_bits(1087 << 52)),
        ] {
            assert_eq!(super::count_to_f64(input).to_bits(), expected.to_bits());
        }
    }

    #[test]
    fn libm_functions_are_used() {
        assert_eq!(Float::sqrt(4.0_f64), 2.0);
        assert_eq!(Float::powf(2.0_f32, 10.0), 1024.0);
        assert_eq!(Float::ln(1.0_f64), 0.0);
        assert_eq!(Float::exp(0.0_f32), 1.0);
        assert_eq!(Float::ln_1p(0.0_f64), 0.0);
        assert_eq!(Float::exp_m1(0.0_f64), 0.0);
        assert_eq!(Float::exp_m1(1e-20_f64), 1e-20);
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
        assert_eq!(Float::abs(-2.5_f32), 2.5);
    }

    #[test]
    fn conversions_and_flags() {
        assert_eq!(<f32 as Float>::from_f64(0.1), 0.1_f32);
        assert_eq!(<f64 as Float>::from_u32(7), 7.0);
        assert_eq!(Float::to_f64(0.5_f32), 0.5);
        assert!(Float::is_nan(f64::NAN));
        assert!(!Float::is_finite(f32::INFINITY));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::MAX.to_bits(), f32::MAX.to_bits());
    }
}
