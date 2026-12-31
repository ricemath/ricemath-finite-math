//! Bond price, yield and duration, and zero-coupon bonds.
//!
//! Notation: `c` is the coupon rate a year, `f` the coupons a year, `n` the coupons left, `F`
//! the face value, `R` the redemption value, `w` the fraction of a period from the settlement
//! day to the next coupon (`0 < w <= 1`) and `y` the yield a year, compounded `f` times a year.
//! With `v = 1 / (1 + y/f)` the dirty price is
//! `P = sum_{i=0}^{n-1} (F c / f) v^(w+i) + R v^(w+n-1)`.
//! Amounts are in one currency, rates are decimals (0.05 is 5 %), times are in periods or years
//! as each function says. The equations are in `spec/bond_price.yaml`.
//!
//! This is mathematics, not advice: a contract can have other rules (day counts,
//! ex-coupon periods, call dates, taxes). The functions need no work memory: the sums of the
//! coupons have a closed form, so nothing is allocated and the caller gives no buffer.

use crate::Float;
use crate::input::{Error, check_non_negative, check_positive, value};

/// The terms of a bond. Fields are public; the functions check them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bond<T> {
    /// The face value `F`, greater than 0.
    pub face: T,
    /// The coupon rate `c` a year, at least 0.
    pub coupon_rate: T,
    /// The coupons a year `f`, at least 1.
    pub frequency: u32,
    /// The coupons left `n`, at least 1.
    pub periods: u32,
    /// The redemption value `R` paid with the last coupon, at least 0.
    pub redemption: T,
    /// The fraction `w` of a period from the settlement day to the next coupon, `0 < w <= 1`.
    pub next_coupon_fraction: T,
}

/// The prices of a bond at one yield.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BondPrice<T> {
    /// The dirty price `P`: the value of all the coming cash flows.
    pub dirty: T,
    /// The accrued interest `(F c / f)(1 - w)`.
    pub accrued: T,
    /// The clean price: dirty minus accrued.
    pub clean: T,
}

/// The measures of the yield risk of a bond.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BondDuration<T> {
    /// The Macaulay duration in years.
    pub macaulay: T,
    /// The modified duration in years: Macaulay divided by `1 + y/f`.
    pub modified: T,
    /// The convexity `(1/P) d2P/dy2` in years squared.
    pub convexity: T,
    /// The first-order price change for a rise of the yield by 1 basis point (0.0001), in
    /// currency units: `-modified * P * 0.0001`.
    pub price_change_1bp: T,
}

fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

fn check_bond<T: Float>(b: &Bond<T>) -> Result<(), Error> {
    check_positive("face", b.face)?;
    check_non_negative("coupon_rate", b.coupon_rate)?;
    check_non_negative("redemption", b.redemption)?;
    if b.frequency == 0 {
        return Err(invalid("frequency", "must be at least 1"));
    }
    if b.periods == 0 {
        return Err(invalid("periods", "must be at least 1"));
    }
    let w = b.next_coupon_fraction;
    if !(w > T::ZERO && w <= T::ONE) {
        return Err(invalid("next_coupon_fraction", "must be in (0, 1]"));
    }
    Ok(())
}

fn check_yield<T: Float>(b: &Bond<T>, y: T) -> Result<T, Error> {
    if !y.is_finite() {
        return Err(invalid("yield", "must be finite"));
    }
    let i = y / T::from_u32(b.frequency);
    if i <= -T::ONE {
        return Err(invalid("yield", "must be greater than -frequency"));
    }
    Ok(i)
}

/// `(exp(z) - 1) / z`, 1 at 0.
fn g<T: Float>(z: T) -> T {
    if z == T::ZERO { T::ONE } else { z.exp_m1() / z }
}

/// Coefficients `B(2j) / (2j)!` for `j = 1..=10` (Bernoulli numbers).
const K_SERIES: [f64; 10] = [
    0.083_333_333_333_333_33,
    -0.001_388_888_888_888_889,
    3.306_878_306_878_307e-5,
    -8.267_195_767_195_768e-7,
    2.087_675_698_786_81e-8,
    -5.284_190_138_687_493e-10,
    1.338_253_653_068_467_9e-11,
    -3.389_680_296_322_582_7e-13,
    8.586_062_056_277_845e-15,
    -2.174_868_698_558_062e-16,
];

/// `h(z) = 1/expm1(z) - 1/z` and `k(z) = (h(z) + 1/2) / z`, both smooth at 0.
fn hk<T: Float>(z: T) -> (T, T) {
    if z.abs() < T::ONE {
        let z2 = z * z;
        let k = K_SERIES
            .iter()
            .rev()
            .fold(T::ZERO, |acc, &c| acc * z2 + T::from_f64(c));
        (T::from_f64(-0.5) + z * k, k)
    } else {
        let h = T::ONE / z.exp_m1() - T::ONE / z;
        (h, (h + T::from_f64(0.5)) / z)
    }
}

/// `h'(z) = 1/2 - (z + 2) k(z) - h(z)^2`.
fn hp<T: Float>(z: T) -> T {
    let (h, k) = hk(z);
    T::from_f64(0.5) - (z + T::from_f64(2.0)) * k - h * h
}

/// With `x = ln(1 + y/f)`: the price `P`, `-dP/dx` and `d2P/dx2` (unchecked, may overflow).
fn moments<T: Float>(b: &Bond<T>, x: T) -> (T, T, T) {
    let n = T::from_u32(b.periods);
    let w = b.next_coupon_fraction;
    let coupon = b.face * b.coupon_rate / T::from_u32(b.frequency);
    let nx = n * x;
    let s = (-w * x).exp() * n * g(-nx) / g(-x);
    let (hn, _) = hk(nx);
    let (h1, _) = hk(x);
    let m = n * hn - h1;
    let mp = n * n * hp(nx) - hp(x);
    let s1 = s * (w - m);
    let s2 = s * ((w - m) * (w - m) + mp);
    let tau = w + n - T::ONE;
    let e = (-tau * x).exp();
    (
        coupon * s + b.redemption * e,
        coupon * s1 + b.redemption * tau * e,
        coupon * s2 + b.redemption * tau * tau * e,
    )
}

/// Tells you what a bond is worth at a given yield: dirty price, accrued interest, clean price.
///
/// `P = sum_{i=0}^{n-1} (F c / f) v^(w+i) + R v^(w+n-1)`, `v = 1 / (1 + y/f)`. The sum uses
/// the closed form of the annuity with `expm1`, so `y` near 0 keeps full precision. Accrued
/// interest is `(F c / f)(1 - w)`.
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening. The steps round in `T`, and the result is rounded once more by the last operation; the measured error is in `docs/expansion/bonds-and-day-counts.md`.
///
/// # Usage
/// `bond` holds the terms (see [`Bond`]); `yield_rate` is the yearly yield, compounded
/// `frequency` times a year, a decimal, greater than `-frequency`. Prices are in the currency of
/// `face`. A bond with `c = y`, `w = 1` and `R = F` has the dirty price `F`.
/// This is mathematics, not advice; a contract can have other rules.
///
/// # Errors
/// [`Error::InvalidInput`] if a term is outside its range or `yield_rate` is not finite or is at
/// most `-frequency`; [`Error::NoValue`] if the result is not finite.
///
/// # Examples
/// ```
/// use ricemath_finite_math::bonds::{bond_price, Bond};
/// let b = Bond { face: 100.0_f64, coupon_rate: 0.05, frequency: 2, periods: 10,
///     redemption: 100.0, next_coupon_fraction: 1.0 };
/// let p = bond_price(&b, 0.05).unwrap();
/// assert!((p.dirty - 100.0).abs() < 1e-12 && p.accrued == 0.0);
/// ```
///
/// # See also
/// [`bond_yield`] inverts it; [`bond_duration`] gives the risk; [`crate::npv`] values flows.
///
/// # References
///
/// Method: `docs/methods/bonds.md#bond_price`.
pub fn bond_price<T: Float>(bond: &Bond<T>, yield_rate: T) -> Result<BondPrice<T>, Error> {
    check_bond(bond)?;
    let i = check_yield(bond, yield_rate)?;
    let (p, _, _) = moments(bond, i.ln_1p());
    let dirty = value(p)?;
    let accrued = bond.face * bond.coupon_rate / T::from_u32(bond.frequency)
        * (T::ONE - bond.next_coupon_fraction);
    Ok(BondPrice {
        dirty,
        accrued,
        clean: dirty - accrued,
    })
}

/// Tells you the yield at which a bond has a given dirty price.
///
/// Solves `bond_price(bond, y).dirty = dirty_price`. The price falls as `y` rises, so the root
/// is unique. The solver brackets it in `ln(1 + y/f)` from just above `-f` (to `-80` in
/// that variable) and keeps Newton steps inside the bracket, with bisection when a step leaves it.
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening. The steps round in `T`, and the result is rounded once more by the last operation; the measured error is in `docs/expansion/bonds-and-day-counts.md`.
///
/// # Usage
/// `dirty_price` is in the currency of `face`, greater than 0. The result is a yearly yield,
/// compounded `frequency` times a year, as a decimal. The bond needs `coupon_rate > 0` or
/// `redemption > 0`.
///
/// # Errors
/// [`Error::InvalidInput`] for a term or price outside its range, or a bond with no cash flow;
/// [`Error::NoSolution`] if no yield in the bracket gives the price.
///
/// # Examples
/// ```
/// use ricemath_finite_math::bonds::{bond_price, bond_yield, Bond};
/// let b = Bond { face: 100.0_f64, coupon_rate: 0.04, frequency: 2, periods: 8,
///     redemption: 100.0, next_coupon_fraction: 0.5 };
/// let p = bond_price(&b, 0.06).unwrap().dirty;
/// assert!((bond_yield(p, &b).unwrap() - 0.06).abs() < 1e-12);
/// ```
///
/// # See also
/// [`bond_price`] is the inverse; [`crate::irr`] solves a general cash flow list.
///
/// # References
///
/// Method: `docs/methods/bonds.md#bond_yield`.
/// Not complete: an algorithm of this repository (a search or a series); no source was read and the section has no full derivation yet.
pub fn bond_yield<T: Float>(dirty_price: T, bond: &Bond<T>) -> Result<T, Error> {
    check_bond(bond)?;
    check_positive("dirty_price", dirty_price)?;
    if bond.coupon_rate == T::ZERO && bond.redemption == T::ZERO {
        return Err(invalid(
            "redemption",
            "a bond with no cash flow has no yield",
        ));
    }
    let no_root = Error::NoSolution {
        reason: "no yield gives this price",
    };
    let price = |x: T| -> Result<T, Error> {
        let (p, _, _) = moments(bond, x);
        if p.is_nan() {
            Err(Error::NoValue {
                reason: "price is not a number",
            })
        } else {
            Ok(p)
        }
    };
    let mut lo = T::from_f64(-0.5);
    while price(lo)? <= dirty_price {
        lo = lo + lo;
        if lo < T::from_f64(-80.0) {
            return Err(no_root);
        }
    }
    let mut hi = T::from_f64(0.5);
    while price(hi)? >= dirty_price {
        hi = hi + hi;
        if hi > T::from_f64(700.0) {
            return Err(no_root);
        }
    }
    let mut x = T::from_f64(0.5) * (lo + hi);
    for _ in 0..200 {
        let (p, q1, _) = moments(bond, x);
        if p > dirty_price {
            lo = x;
        } else if p < dirty_price {
            hi = x;
        } else {
            break;
        }
        let mut next = x + (p - dirty_price) / q1;
        if !(next > lo && next < hi) {
            next = T::from_f64(0.5) * (lo + hi);
        }
        let step = (next - x).abs();
        x = next;
        if step <= T::from_f64(2.0) * T::EPSILON * x.abs() + T::EPSILON * T::EPSILON {
            break;
        }
    }
    value(T::from_u32(bond.frequency) * x.exp_m1())
}

/// Tells you how sensitive a bond price is to the yield: durations, convexity, 1 basis point.
///
/// Macaulay duration `sum t_i CF_i v^(t_i f) / P` in years, with `t_i = (w + i) / f` (the
/// redemption at `t = (w + n - 1) / f`); modified duration is Macaulay divided by `1 + y/f`;
/// convexity is `(1/P) d2P/dy2`. The sums use closed forms with series near `y = 0`.
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening. The steps round in `T`, and the result is rounded once more by the last operation; the measured error is in `docs/expansion/bonds-and-day-counts.md`.
///
/// # Usage
/// Same inputs as [`bond_price`]. Results are in years (durations), years squared (convexity) and
/// currency units (`price_change_1bp`, first order, for a yield rise of 0.0001). This is
/// mathematics, not advice.
///
/// # Errors
/// As [`bond_price`]; also [`Error::NoValue`] if the price is 0.
///
/// # Examples
/// ```
/// use ricemath_finite_math::bonds::{bond_duration, Bond};
/// let b = Bond { face: 100.0_f64, coupon_rate: 0.0, frequency: 1, periods: 5,
///     redemption: 100.0, next_coupon_fraction: 1.0 };
/// let d = bond_duration(&b, 0.05).unwrap();
/// assert!((d.macaulay - 5.0).abs() < 1e-12); // a zero-coupon bond
/// ```
///
/// # See also
/// [`bond_price`] gives the price; [`zero_coupon_price`] prices a bond without coupons.
///
/// # References
///
/// Method: `docs/methods/bonds.md#bond_duration`.
/// Not complete: an algorithm of this repository (a search or a series); no source was read and the section has no full derivation yet.
pub fn bond_duration<T: Float>(bond: &Bond<T>, yield_rate: T) -> Result<BondDuration<T>, Error> {
    check_bond(bond)?;
    let i = check_yield(bond, yield_rate)?;
    let x = i.ln_1p();
    let (p, q1, p2) = moments(bond, x);
    let f = T::from_u32(bond.frequency);
    value(p)?;
    if p == T::ZERO {
        return Err(Error::NoValue {
            reason: "price is 0",
        });
    }
    let macaulay = q1 / (f * p);
    let q = T::ONE / (T::ONE + i);
    let modified = macaulay * q;
    let convexity = q * q * (p2 + q1) / (f * f * p);
    let change = -modified * p * T::from_f64(1e-4);
    Ok(BondDuration {
        macaulay: value(macaulay)?,
        modified: value(modified)?,
        convexity: value(convexity)?,
        price_change_1bp: value(change)?,
    })
}

/// Tells you what a bond without coupons is worth: `F (1 + y/f)^(-f t)`.
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening. The steps round in `T`, and the result is rounded once more by the last operation; the measured error is in `docs/expansion/bonds-and-day-counts.md`.
///
/// # Usage
/// `face` in currency units, greater than 0. `yield_rate` is yearly, compounded `frequency`
/// times a year, greater than `-frequency`. `years` is the time to payment in years, at least 0.
///
/// # Errors
/// [`Error::InvalidInput`] for an argument outside its range; [`Error::NoValue`] if the result
/// is not finite.
///
/// # Examples
/// ```
/// use ricemath_finite_math::bonds::zero_coupon_price;
/// let p = zero_coupon_price(100.0_f64, 0.05, 1, 2.0).unwrap();
/// assert!((p - 100.0 / 1.1025).abs() < 1e-12);
/// ```
///
/// # See also
/// [`zero_coupon_yield`] is the inverse; [`bond_price`] handles coupons.
///
/// # References
///
/// Method: `docs/methods/bonds.md#zero_coupon_price`.
pub fn zero_coupon_price<T: Float>(
    face: T,
    yield_rate: T,
    frequency: u32,
    years: T,
) -> Result<T, Error> {
    check_positive("face", face)?;
    check_non_negative("years", years)?;
    if frequency == 0 {
        return Err(invalid("frequency", "must be at least 1"));
    }
    let f = T::from_u32(frequency);
    if !yield_rate.is_finite() || yield_rate / f <= -T::ONE {
        return Err(invalid(
            "yield_rate",
            "must be finite and greater than -frequency",
        ));
    }
    value(face * (-f * years * (yield_rate / f).ln_1p()).exp())
}

/// Tells you the yield of a bond without coupons: `f ((F/P)^(1/(f t)) - 1)`.
///
/// # Precision
/// D45 rule: caller-type computation. Every step runs in `T`, with no `f64` widening. The steps round in `T`, and the result is rounded once more by the last operation; the measured error is in `docs/expansion/bonds-and-day-counts.md`.
///
/// # Usage
/// `price` and `face` in the same currency, greater than 0. `years` is the time to payment in
/// years, greater than 0. The result is a yearly yield, compounded `frequency` times a year.
///
/// # Errors
/// [`Error::InvalidInput`] for an argument outside its range; [`Error::NoValue`] if the
/// result is not finite.
///
/// # Examples
/// ```
/// use ricemath_finite_math::bonds::zero_coupon_yield;
/// let y = zero_coupon_yield(100.0 / 1.1025_f64, 100.0, 1, 2.0).unwrap();
/// assert!((y - 0.05).abs() < 1e-12);
/// ```
///
/// # See also
/// [`zero_coupon_price`] is the inverse; [`bond_yield`] handles coupons.
///
/// # References
///
/// Method: `docs/methods/bonds.md#zero_coupon_yield`.
pub fn zero_coupon_yield<T: Float>(
    price: T,
    face: T,
    frequency: u32,
    years: T,
) -> Result<T, Error> {
    check_positive("price", price)?;
    check_positive("face", face)?;
    check_positive("years", years)?;
    if frequency == 0 {
        return Err(invalid("frequency", "must be at least 1"));
    }
    let f = T::from_u32(frequency);
    value(f * ((face / price).ln() / (f * years)).exp_m1())
}

pub use crate::rest_u::{
    BondDurationU, BondPriceU, BondU, bond_duration_u, bond_price_u, bond_yield_u,
    zero_coupon_price_u, zero_coupon_yield_u,
};

#[rustfmt::skip]
#[path = "generated/bonds.rs"]
mod forms;
pub use forms::*;
