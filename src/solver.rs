//! The private bracketing root solver of the crate (design point M6 of `PLAN.md`).
//!
//! `rate` (row `NPER-AND-RATE`) and `irr` (row `NPV-IRR-AND-MIRR`) use it. The crate has no
//! dependency on another ricemath crate, so this small solver lives here. Until those rows
//! exist it is unused in the library, so this module allows dead code (the report row
//! removes that line).

use crate::float::Float;
use crate::input::Error;

/// The grid of the root search, in `u = ln(1 + r)`: `0` and `+-U0 * GROWTH^j` up to `U_MAX`.
const U0: f64 = 1e-3;
const GROWTH: f64 = 1.25;
const U_MAX_POS: f64 = 14.0;
const U_MAX_NEG: f64 = 40.0;

/// Refines a root of `f` in `[lo, hi]`, where `f(lo)` and `f(hi)` have opposite signs.
///
/// Illinois steps (regula falsi with a halved end value); every third step is a bisection
/// step when the last three steps did not halve the bracket. It stops when `f` is exactly 0, when the bracket ends are
/// neighbours (the midpoint equals an end) or when `hi - lo <= 4 * EPSILON * max(|lo|, |hi|)`.
/// It returns the end with the smaller `|f|`.
pub(crate) fn refine<T: Float, F: FnMut(T) -> T>(f: &mut F, lo: T, hi: T, f_lo: T, f_hi: T) -> T {
    let half = T::from_f64(0.5);
    let (mut a, mut b, mut fa, mut fb) = (lo, hi, f_lo, f_hi);
    let mut side = 0i8;
    let mut last = b - a;
    for step in 1..=4000u32 {
        let big = if a.abs() > b.abs() { a.abs() } else { b.abs() };
        if (b - a) <= T::from_f64(4.0) * T::EPSILON * big {
            break;
        }
        let mid = a + (b - a) * half;
        if mid <= a || mid >= b {
            break;
        }
        let secant = (a * fb - b * fa) / (fb - fa);
        let mut x = if secant > a && secant < b {
            secant
        } else {
            mid
        };
        if step % 3 == 0 {
            if (b - a) > last * half {
                x = mid;
            }
            last = b - a;
        }
        let fx = f(x);
        if fx == T::ZERO || fx.is_nan() {
            return x;
        }
        if (fx < T::ZERO) == (fa < T::ZERO) {
            a = x;
            fa = fx;
            if side == -1 {
                fb = fb * half;
            }
            side = -1;
        } else {
            b = x;
            fb = fx;
            if side == 1 {
                fa = fa * half;
            }
            side = 1;
        }
    }
    if fa.abs() <= fb.abs() { a } else { b }
}

/// The root of `f(r)` with the smallest `|r|` among the sign changes that the grid finds,
/// for `r` in `(-1, e^14 - 1]`.
///
/// The grid is in `u = ln(1 + r)`: the points `0` and `+-1e-3 * 1.25^j` up to `u = 14`
/// (`r` about 1.2e6) and down to `u = -40` (`r` about `-1 + 4e-18`). The search goes out from
/// `u = 0` on both sides, refines the first sign change on each side with [`refine`], and
/// returns the root with the smaller `|r|`. A value `f(r) = 0` at a grid point is a root. Two
/// roots inside one grid cell give no sign change and are not found.
///
/// # Errors
///
/// [`Error::NoSolution`] when the grid has no sign change and no zero.
pub(crate) fn nearest_root<T: Float, F: FnMut(T) -> T>(mut f: F) -> Result<T, Error> {
    let f0 = f(T::ZERO);
    if f0 == T::ZERO {
        return Ok(T::ZERO);
    }
    let mut best: Option<T> = None;
    for sign in [1.0_f64, -1.0] {
        let limit = if sign > 0.0 { U_MAX_POS } else { U_MAX_NEG };
        let (mut r_prev, mut f_prev) = (T::ZERO, f0);
        let mut u = U0;
        while u <= limit * GROWTH {
            let r = T::from_f64(sign * u.min(limit)).exp_m1();
            if r <= -T::ONE {
                break;
            }
            let fr = f(r);
            if fr == T::ZERO {
                best = Some(pick(best, r));
                break;
            }
            if fr.is_finite() && f_prev.is_finite() && (fr < T::ZERO) != (f_prev < T::ZERO) {
                let (lo, hi, flo, fhi) = if r_prev < r {
                    (r_prev, r, f_prev, fr)
                } else {
                    (r, r_prev, fr, f_prev)
                };
                best = Some(pick(best, refine(&mut f, lo, hi, flo, fhi)));
                break;
            }
            if u >= limit {
                break;
            }
            r_prev = r;
            f_prev = fr;
            u *= GROWTH;
        }
    }
    best.ok_or(Error::NoSolution {
        reason: "the equation has no sign change on the search grid",
    })
}

fn pick<T: Float>(best: Option<T>, r: T) -> T {
    match best {
        Some(b) if b.abs() <= r.abs() => b,
        _ => r,
    }
}

#[cfg(test)]
mod tests {
    use super::{nearest_root, pick, refine};
    use crate::input::Error;

    #[test]
    fn refine_finds_a_simple_root() {
        let mut f = |x: f64| x * x - 2.0;
        let r = refine(&mut f, 1.0, 2.0, -1.0, 2.0);
        assert!((r - core::f64::consts::SQRT_2).abs() <= 4.0 * f64::EPSILON);
    }

    #[test]
    fn nearest_root_picks_the_smallest_magnitude() {
        // Roots at r = 0.1 and r = 0.2 (cash flows -100, 230, -132).
        let f = |r: f64| -100.0 + 230.0 / (1.0 + r) - 132.0 / ((1.0 + r) * (1.0 + r));
        let r = nearest_root(f).unwrap();
        assert!((r - 0.1).abs() <= 1e-14, "{r}");
        let g = |r: f32| -100.0 + 50.0 / (1.0 + r);
        let r = nearest_root(g).unwrap();
        assert!((r + 0.5).abs() <= 1e-6, "{r}");
    }

    #[test]
    fn nearest_root_reports_no_solution() {
        let f = |r: f64| 1.0 + r * r;
        assert!(matches!(nearest_root(f), Err(Error::NoSolution { .. })));
        assert_eq!(nearest_root(|r: f64| r * 3.0), Ok(0.0));
    }

    #[test]
    fn refine_illinois_and_third_step_trace() {
        // A flat negative residual followed by a zero plateau; the upper end is positive.
        // The first two intersections are 2 and 11/4; slow progress forces 31/8 next, followed by 253/56.
        let mut seen = [0.0_f64; 4];
        let mut calls = 0;
        let mut f = |x: f64| {
            assert!(calls < seen.len());
            seen[calls] = x;
            calls += 1;
            if x < 4.0 { -1.0 } else { 0.0 }
        };
        let r = refine(&mut f, 1.0, 5.0, -1.0, 3.0);
        assert_eq!(r.to_bits(), (253.0_f64 / 56.0).to_bits());
        assert_eq!(calls, 4);
        assert_eq!(seen, [2.0, 11.0 / 4.0, 31.0 / 8.0, 253.0 / 56.0]);
    }

    #[test]
    fn refine_nan_and_exact_zero_stop_at_the_intersection() {
        for residual in [f64::NAN, 0.0] {
            let mut calls = 0;
            let r = refine(
                &mut |x: f64| {
                    calls += 1;
                    assert_eq!(x.to_bits(), 2.0_f64.to_bits());
                    residual
                },
                1.0,
                5.0,
                -1.0,
                3.0,
            );
            assert_eq!(r.to_bits(), 2.0_f64.to_bits());
            assert_eq!(calls, 1);
        }
    }

    #[test]
    fn refine_tolerance_and_endpoint_ties() {
        // Exactly four epsilons at the end with greatest magnitude: no evaluation.
        for (a, b) in [
            (1.0 - 4.0 * f64::EPSILON, 1.0),
            (-1.0, -1.0 + 4.0 * f64::EPSILON),
        ] {
            for (fa, fb, expected) in [
                (-1.0, 1.0, a),
                (-2.0, 1.0, b),
                (0.0, 1.0, a),
                (-1.0, 0.0, b),
            ] {
                let r = refine(&mut |_| panic!("tolerance already reached"), a, b, fa, fb);
                assert_eq!(r.to_bits(), expected.to_bits());
            }
        }
    }

    #[test]
    fn refine_cubic_and_line_have_exact_roots() {
        for (lo, hi, root) in [(-4.0_f64, 2.0, -2.0), (1.0, 4.0, 2.0)] {
            let mut calls = 0;
            let mut f = |x: f64| {
                calls += 1;
                x - root
            };
            let r = refine(&mut f, lo, hi, lo - root, hi - root);
            assert_eq!(r.to_bits(), root.to_bits());
            assert_eq!(calls, 1);
        }
        let mut f = |x: f64| (x - 2.0) * (x - 2.0) * (x - 2.0);
        assert_eq!(
            refine(&mut f, 1.0, 3.0, -1.0, 1.0).to_bits(),
            2.0_f64.to_bits()
        );
    }

    #[test]
    fn pick_compares_both_signs_and_keeps_the_first_tie() {
        for (best, candidate, expected) in [
            (None, -2.0_f64, -2.0_f64),
            (Some(2.0), -1.0, -1.0),
            (Some(-1.0), 2.0, -1.0),
            (Some(1.0), -1.0, 1.0),
        ] {
            assert_eq!(pick(best, candidate).to_bits(), expected.to_bits());
        }
    }

    #[test]
    fn nearest_root_grid_endpoints_and_nonfinite_values() {
        // The positive endpoint must be visited, and larger rates must never be tried.
        let end = libm::expm1(14.0);
        let mut calls = 0;
        let r = nearest_root(|x: f64| {
            calls += 1;
            assert!(calls <= 100, "grid must make progress");
            assert!(x <= end && x > -1.0);
            if x.to_bits() == end.to_bits() {
                0.0
            } else {
                1.0
            }
        })
        .unwrap();
        assert_eq!(r.to_bits(), end.to_bits());
        for residual in [1.0, f64::NAN, f64::INFINITY] {
            let mut calls = 0;
            assert_eq!(
                nearest_root(|_: f64| {
                    calls += 1;
                    assert!(calls <= 100, "grid must make progress");
                    residual
                }),
                Err(Error::NoSolution {
                    reason: "the equation has no sign change on the search grid",
                })
            );
        }
    }

    #[test]
    fn refine_rounded_midpoints_and_secant_endpoints() {
        let tiny = f64::from_bits(1);
        for (a, b) in [(tiny, tiny * 2.0), (tiny * 2.0, tiny * 3.0)] {
            let r = refine(&mut |_| panic!("midpoint is an endpoint"), a, b, -1.0, 2.0);
            assert_eq!(r.to_bits(), a.to_bits());
        }
        // An endpoint intersection is rejected in favor of an interior evaluation.
        for (fa, fb) in [(0.0, 1.0), (-1.0, 0.0)] {
            let mut calls = 0;
            let r = refine(
                &mut |x: f64| {
                    calls += 1;
                    assert_eq!(x.to_bits(), 0.5_f64.to_bits());
                    f64::NAN
                },
                0.0,
                1.0,
                fa,
                fb,
            );
            assert_eq!(r.to_bits(), 0.5_f64.to_bits());
            assert_eq!(calls, 1);
        }
    }

    #[test]
    fn refine_halves_the_lower_residual_after_repeated_upper_updates() {
        // Reflected flat residual: intersections 4, 13/4, midpoint 17/8, then 83/56.
        let mut seen = [0.0_f64; 4];
        let mut calls = 0;
        let r = refine(
            &mut |x: f64| {
                assert!(calls < seen.len());
                seen[calls] = x;
                calls += 1;
                if x > 2.0 { 1.0 } else { 0.0 }
            },
            1.0,
            5.0,
            -3.0,
            1.0,
        );
        assert_eq!(r.to_bits(), (83.0_f64 / 56.0).to_bits());
        assert_eq!(calls, 4);
        assert_eq!(seen, [4.0, 13.0 / 4.0, 17.0 / 8.0, 83.0 / 56.0]);
    }

    #[test]
    fn refine_half_width_equality_does_not_force_bisection() {
        let mut calls = 0;
        let r = refine(
            &mut |x: f64| {
                calls += 1;
                match calls {
                    1 => {
                        assert_eq!(x, 2.0);
                        -1.5
                    }
                    2 => {
                        assert_eq!(x, 3.0);
                        -3.0
                    }
                    3 => {
                        assert_eq!(x.to_bits(), (13.0_f64 / 3.0).to_bits());
                        0.0
                    }
                    _ => panic!("root already found"),
                }
            },
            1.0,
            5.0,
            -1.0,
            3.0,
        );
        assert_eq!(r.to_bits(), (13.0_f64 / 3.0).to_bits());
        assert_eq!(calls, 3);
    }

    #[test]
    fn refine_checks_progress_after_later_third_steps() {
        // A shallow negative plateau forces repeated progress checks;
        // a non-finite ninth evaluation makes its location observable.
        let mut calls = 0;
        let mut previous = 0.0;
        let r = refine(
            &mut |x: f64| {
                calls += 1;
                assert!(calls <= 9);
                if calls == 9 {
                    assert_eq!(x.to_bits(), f64::midpoint(previous, 5.0_f64).to_bits());
                    return f64::NAN;
                }
                previous = x;
                if x < 3.0 { -1.0 } else { -1.0 / 1024.0 }
            },
            1.0,
            5.0,
            -1.0,
            3.0,
        );
        assert!(r > 4.0 && r < 5.0);
        assert_eq!(calls, 9);
    }

    #[test]
    fn refine_preserves_the_sign_comparison_after_halving_underflows() {
        let mut calls = 0;
        let r = refine(
            &mut |x: f64| {
                calls += 1;
                match calls {
                    1 => {
                        assert_eq!(x, 3.0);
                        1.0
                    }
                    2 => {
                        assert_eq!(x, 2.0);
                        1.0
                    }
                    3 => {
                        assert_eq!(x, 1.5);
                        1.0
                    }
                    4 => {
                        assert_eq!(x, 1.75);
                        f64::NAN
                    }
                    _ => panic!("non-finite residual already reached"),
                }
            },
            1.0,
            5.0,
            -f64::from_bits(1),
            1.0,
        );
        assert_eq!(r.to_bits(), 1.75_f64.to_bits());
        assert_eq!(calls, 4);
    }
}

#[cfg(test)]
mod mutants_3_tests {
    use super::{nearest_root, refine};
    use crate::Error;

    #[test]
    fn grid_visits_the_positive_limit_and_stops_before_minus_one() {
        // Given a constant residual, when the entire grid is searched, then
        // both precisions have bounded evaluations and reach the positive limit.
        let end = libm::expm1(14.0);
        let mut calls = 0;
        let mut positive_end_calls = 0;
        let result = nearest_root(|r: f64| {
            calls += 1;
            assert!(calls <= 100, "grid must make progress");
            assert!(r > -1.0 && r <= end);
            if r.to_bits() == end.to_bits() {
                positive_end_calls += 1;
            }
            1.0
        });
        assert!(matches!(result, Err(Error::NoSolution { .. })));
        assert_eq!(positive_end_calls, 1);
        // Origin + 44 positive points + 48 negative points (j = 0..47).
        assert_eq!(calls, 1 + 44 + 48);

        let mut calls = 0;
        let result = nearest_root(|r: f32| {
            calls += 1;
            assert!(calls <= 100, "grid must make progress");
            assert!(r > -1.0);
            1.0
        });
        assert!(matches!(result, Err(Error::NoSolution { .. })));
        // In f32, exp_m1 rounds to -1 before negative grid index 44.
        assert_eq!(calls, 1 + 44 + 44);
    }

    #[test]
    fn equal_endpoint_magnitudes_refine_to_the_exact_midpoint() {
        // Given opposite unit residuals on symmetric endpoints, when refined,
        // then the exact zero is found in one evaluation for either orientation.
        for (fa, fb) in [(-1.0, 1.0), (1.0, -1.0)] {
            let mut calls = 0;
            let root = refine(
                &mut |x: f64| {
                    calls += 1;
                    assert_eq!(x, 0.0);
                    0.0
                },
                -1.0,
                1.0,
                fa,
                fb,
            );
            assert_eq!(root, 0.0);
            assert_eq!(calls, 1);
        }
    }
}
