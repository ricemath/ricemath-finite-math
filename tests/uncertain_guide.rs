//! Examples of the uncertainty guide page, run as tests.
use ricemath_finite_math::{When, pmt, tvm::pmt_u, uncertain::Measured};
#[test]
fn probe() {
    let plain = pmt(0.01, 12.0, 1000.0, 0.0, When::End).unwrap();
    let rate = Measured::new(0.01_f64, 0.002).unwrap();
    let u = pmt_u(
        rate,
        Measured::exact(12.0),
        Measured::exact(1000.0),
        Measured::exact(0.0),
        When::End,
    )
    .unwrap();
    println!("{plain} | {u}");
    let rate = Measured::new(0.01_f64, 0.6).unwrap();
    let w = pmt_u(
        rate,
        Measured::exact(12.0),
        Measured::exact(1000.0),
        Measured::exact(0.0),
        When::End,
    );
    println!("{w:?}");
}
