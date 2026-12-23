//! Probe.
use ricemath_finite_math::{When, periods_rate};
fn main() {
    let fv = 506.23140284390627_f64;
    println!(
        "{:?}",
        periods_rate::rate(10.0_f64, -100.0, 500.0, fv, When::Begin)
    );
    println!(
        "{:?}",
        periods_rate::rate(10.0_f64, -100.0, 500.0, fv, When::End)
    );
}
