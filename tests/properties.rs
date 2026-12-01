#![doc = "Fixed-seed algebraic laws for money, matrices and Markov chains, in both float types."]
use ricemath_finite_math::*;

struct XorShift64(u64);
impl XorShift64 {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / 9007199254740992.0
    }
    fn range<T: Float>(&mut self, lo: f64, hi: f64) -> T {
        T::from_f64(lo + (hi - lo) * self.unit())
    }
    fn count(&mut self, hi: u32) -> u32 {
        1 + (self.next_u64() % u64::from(hi)) as u32
    }
}
#[track_caller]
fn near<T: Float>(a: f64, b: f64, scale: f64) {
    let bound = 64.0 * T::EPSILON.to_f64() * scale;
    assert!(
        a.is_finite() && b.is_finite() && scale.is_finite() && (a - b).abs() <= bound,
        "{}: {a:e} != {b:e}, scale {scale:e}, bound {bound:e}",
        core::any::type_name::<T>()
    );
}
fn equal<T: Float>(a: T, b: T) {
    near::<T>(a.to_f64(), b.to_f64(), a.abs().to_f64() + b.abs().to_f64());
}
fn sum<T: Float>(a: &[T]) -> f64 {
    a.iter().map(|x| x.to_f64()).sum()
}
fn magnitude<T: Float>(a: &[T]) -> f64 {
    a.iter().map(|x| x.abs().to_f64()).sum()
}
fn loan<T: Float>(rng: &mut XorShift64, case: u32) -> (T, u32, T) {
    let n = rng.count(360);
    // Bound |n*r| to keep inverses observable in f32; include zero and both signs.
    let r = if case % 20 == 0 {
        T::ZERO
    } else {
        rng.range(-4.0 / f64::from(n).max(8.0), 4.0 / f64::from(n).max(8.0))
    };
    (r, n, rng.range(-1e6, 1e6))
}
macro_rules! property {
    ($name:ident, $seed:expr, |$t:ident, $rng:ident, $case:ident| $body:block) => {
        #[test]
        fn $name() {
            fn run<$t: Float>() {
                let mut $rng = XorShift64($seed);
                for $case in 0..2000_u32 {
                    $body
                }
            }
            run::<f64>();
            run::<f32>();
        }
    };
}

property!(tvm_inverse_pairs, 0x725ee441, |T, rng, case| {
    // TVM inverses solve the same equation. Same-sign deposits give a unique rate.
    let (r, count, _) = loan::<T>(&mut rng, case);
    let n = T::from_u32(count);
    let p = -rng.range::<T>(1.0, 1e6);
    let v = -rng.range::<T>(1.0, 1e6);
    let rf = r.to_f64();
    let nf = n.to_f64();
    let g = libm::exp(nf * libm::log1p(rf));
    let a = if rf == 0.0 {
        nf
    } else {
        libm::expm1(nf * libm::log1p(rf)) / rf
    };
    for w in [When::End, When::Begin] {
        let f = fv(r, n, p, v, w).unwrap();
        let wf = w.factor::<T>().to_f64();
        let terms = v.abs().to_f64() * g + p.abs().to_f64() * (1.0 + rf * wf) * a;
        // Propagated input error through inverse derivatives, as in fixture p_tol.
        near::<T>(
            pv(r, n, p, f, w).unwrap().to_f64(),
            v.to_f64(),
            v.abs().to_f64() + (terms + f.abs().to_f64()) / g,
        );
        let target = rng.range::<T>(-1e6, 1e6);
        let pay = pmt(r, n, v, target, w).unwrap();
        near::<T>(
            fv(r, n, pay, v, w).unwrap().to_f64(),
            target.to_f64(),
            target.abs().to_f64() + v.abs().to_f64() * g + pay.abs().to_f64() * (1.0 + rf * wf) * a,
        );
        let dn = if rf == 0.0 {
            p.to_f64()
        } else {
            g * libm::log1p(rf) * (v.to_f64() + p.to_f64() * (1.0 + rf * wf) / rf)
        };
        near::<T>(
            nper(r, p, v, f, w).unwrap().to_f64(),
            nf,
            nf + (terms + f.abs().to_f64()) / dn.abs(),
        );
        let da = if rf == 0.0 {
            nf * (nf - 1.0) / 2.0
        } else {
            (nf * g * rf / (1.0 + rf) - libm::expm1(nf * libm::log1p(rf))) / (rf * rf)
        };
        let dr = v.to_f64() * nf * g / (1.0 + rf) + p.to_f64() * (wf * a + (1.0 + rf * wf) * da);
        near::<T>(
            rate(n, p, v, f, w).unwrap().to_f64(),
            rf,
            rf.abs() + (terms + f.abs().to_f64()) / dr.abs(),
        );
    }
});
property!(tvm_balance, 0xb21a3f19, |T, rng, case| {
    // The three signed cash-flow terms sum to zero, including the rate-zero limit.
    let (r, count, v) = loan::<T>(&mut rng, case);
    let n = T::from_u32(count);
    let p = rng.range::<T>(-1e6, 1e6);
    let x = n.to_f64() * libm::log1p(r.to_f64());
    for w in [When::End, When::Begin] {
        let terms = [
            fv(r, n, p, v, w).unwrap().to_f64(),
            v.to_f64() * libm::exp(x),
            p.to_f64()
                * (1.0 + r.to_f64() * w.factor::<T>().to_f64())
                * if r == T::ZERO {
                    n.to_f64()
                } else {
                    libm::expm1(x) / r.to_f64()
                },
        ];
        near::<T>(terms.iter().sum(), 0.0, terms.iter().map(|x| x.abs()).sum());
        let zero = fv(T::ZERO, n, p, v, w).unwrap();
        near::<T>(
            zero.to_f64() + v.to_f64() + p.to_f64() * n.to_f64(),
            0.0,
            zero.abs().to_f64() + v.abs().to_f64() + (p * n).abs().to_f64(),
        );
    }
});
property!(payment_split, 0x394ab761, |T, rng, case| {
    // Every payment is its interest plus principal, by the payment decomposition.
    let (r, count, v) = loan::<T>(&mut rng, case);
    let n = T::from_u32(count);
    let f = rng.range::<T>(-1e6, 1e6);
    for w in [When::End, When::Begin] {
        let p = pmt(r, n, v, f, w).unwrap();
        for per in 1..=count {
            let i = ipmt(r, per, n, v, f, w).unwrap();
            let q = ppmt(r, per, n, v, f, w).unwrap();
            near::<T>(
                i.to_f64() + q.to_f64(),
                p.to_f64(),
                i.abs().to_f64() + q.abs().to_f64() + p.abs().to_f64(),
            );
        }
    }
});
property!(schedule_conservation, 0xad9317f3, |T, rng, case| {
    // Principal telescopes through balances; payments are principal plus interest.
    let (r, n, v) = loan::<T>(&mut rng, case);
    let rows: Vec<_> = schedule(r, n, v).unwrap().collect();
    assert_eq!(rows.len(), n as usize);
    let mut principal = Vec::new();
    let mut interest = Vec::new();
    let mut paid = Vec::new();
    for row in &rows {
        equal(row.balance, balance_after(r, n, v, row.number).unwrap());
        principal.push(row.principal);
        interest.push(row.interest);
        paid.push(row.payment);
    }
    near::<T>(
        sum(&principal),
        v.to_f64(),
        magnitude(&principal) + v.abs().to_f64(),
    );
    equal(rows.last().unwrap().balance, T::ZERO);
    let ti = total_interest(r, n, v).unwrap();
    near::<T>(
        sum(&interest),
        ti.to_f64(),
        magnitude(&paid) + v.abs().to_f64() + ti.abs().to_f64(),
    );
    let tp = total_paid(r, n, v).unwrap();
    near::<T>(
        sum(&paid),
        tp.to_f64(),
        magnitude(&paid) + tp.abs().to_f64(),
    );
});
property!(rate_conversions, 0x19f327ad, |T, rng, case| {
    // Equivalent accumulation factors agree; log(1+r) tends to r as periods grow.
    let r = if case % 20 == 0 {
        T::ZERO
    } else {
        rng.range::<T>(-0.5, 0.5)
    };
    let m = rng.count(365);
    let years = rng.range::<T>(0.0, 20.0);
    let v = rng.range::<T>(-1e6, 1e6);
    let e = effective_rate(r, m).unwrap();
    equal(nominal_rate(e, m).unwrap(), r);
    equal(
        compound_amount(v, r, m, years).unwrap(),
        v * ((T::ONE + e).ln() * years).exp(),
    );
    let continuous = continuous_amount(v, r, years).unwrap().to_f64();
    let discrete = compound_amount(v, r, 1_000_000, years).unwrap().to_f64();
    // |m*log(1+r/m)-r| <= r^2/(2*m*(1-|r|/m)); expm1 bounds truncation.
    let rf = r.to_f64();
    let delta = years.to_f64() * rf * rf / (2e6 * (1.0 - rf.abs() / 1e6));
    let truncation = continuous.abs() * libm::expm1(delta);
    near::<T>(
        (continuous - discrete).abs().max(truncation) - truncation,
        0.0,
        continuous.abs() + discrete.abs(),
    );
    let positive = rng.range::<T>(0.001, 0.5);
    let multiple = rng.range::<T>(1.0, 10.0);
    // time_to_multiple uses periods at rate r/m; divide by m to obtain years.
    let periods = time_to_multiple(positive / T::from_u32(m), multiple).unwrap();
    equal(
        compound_amount(v, positive, m, periods / T::from_u32(m)).unwrap(),
        v * multiple,
    );
});
property!(annuity_relations, 0xd3412a97, |T, rng, case| {
    // Discounting relates PV and FV; geometric tails vanish; IRR zeros NPV.
    let (r, count, p) = loan::<T>(&mut rng, case);
    let n = T::from_u32(count);
    for w in [When::End, When::Begin] {
        let f = annuity_fv(r, n, p, w).unwrap();
        equal(f, annuity_pv(r, n, p, w).unwrap() * (n * r.ln_1p()).exp());
        equal(
            annuity_fv(r, n, sinking_fund_payment(r, n, f, w).unwrap(), w).unwrap(),
            f,
        );
        // n=360 and r>=0.25 make the omitted tail smaller than f64 epsilon.
        let positive = rng.range::<T>(0.25, 0.5);
        equal(
            perpetuity(positive, p, w).unwrap(),
            annuity_pv(positive, T::from_u32(360), p, w).unwrap(),
        );
        let growth = rng.range::<T>(-0.2, 0.05);
        equal(
            growing_perpetuity(positive, growth, p).unwrap(),
            growing_annuity_pv(positive, growth, T::from_u32(360), p).unwrap(),
        );
    }
    let mut flows = vec![T::ZERO; rng.count(12) as usize + 1];
    flows[0] = -rng.range::<T>(1.0, 1e6);
    for f in &mut flows[1..] {
        *f = rng.range::<T>(1.0, 1e6);
    }
    let root = irr(&flows).unwrap();
    let scale: f64 = flows
        .iter()
        .enumerate()
        .map(|(i, f)| f.abs().to_f64() * libm::exp(-(i as f64) * libm::log1p(root.to_f64())))
        .sum();
    near::<T>(npv(root, &flows).unwrap().to_f64(), 0.0, scale);
});
property!(depreciation_totals, 0x68ae3421, |T, rng, case| {
    // Depreciation cannot consume salvage; straight line and digit weights sum to one.
    let cost = rng.range::<T>(1.0, 1e6);
    let salvage = match case % 20 {
        0 => T::ZERO,
        1 => cost,
        _ => cost * rng.range::<T>(0.0, 1.0),
    };
    let life = rng.count(80);
    let cap = (cost - salvage).to_f64();
    let mut totals = [0.0; 4];
    for per in 1..=life {
        let charges = [
            straight_line(cost, salvage, life).unwrap(),
            sum_of_years_digits(cost, salvage, life, per).unwrap(),
            declining_balance(cost, salvage, life, per).unwrap(),
            double_declining_balance(cost, salvage, life, per).unwrap(),
        ];
        for (total, charge) in totals.iter_mut().zip(charges) {
            assert!(charge >= T::ZERO);
            *total += charge.to_f64();
            near::<T>((*total - cap).max(0.0), 0.0, total.abs() + cap);
        }
    }
    for total in &totals[..2] {
        near::<T>(*total, cap, total.abs() + cap);
    }
});
fn product<T: Float>(n: usize, a: &[T], b: &[T]) -> Vec<T> {
    let mut out = vec![T::ZERO; n * n];
    multiply(n, n, n, a, b, &mut out).unwrap();
    out
}
fn matrix_near<T: Float>(n: usize, got: &[T], want: &[T], a: &[T], b: &[T]) {
    for i in 0..n {
        for j in 0..n {
            let scale: f64 = (0..n)
                .map(|k| a[i * n + k].abs().to_f64() * b[k * n + j].abs().to_f64())
                .sum();
            near::<T>(
                got[i * n + j].to_f64(),
                want[i * n + j].to_f64(),
                scale + want[i * n + j].abs().to_f64(),
            );
        }
    }
}
property!(matrix_identities, 0x71a4e369, |T, rng, _case| {
    // Ring laws, inverse cancellation, and determinant multiplicativity hold in exact arithmetic.
    let n = rng.count(8) as usize;
    let mut matrices = vec![vec![T::ZERO; n * n]; 3];
    for a in &mut matrices {
        for i in 0..n {
            for j in 0..n {
                a[i * n + j] = if i == j {
                    rng.range(2.0, 3.0)
                } else {
                    rng.range(-0.5 / n as f64, 0.5 / n as f64)
                };
            }
        }
    }
    let (a, b, c) = (&matrices[0], &matrices[1], &matrices[2]);
    let mut id = vec![T::ZERO; n * n];
    for i in 0..n {
        id[i * n + i] = T::ONE;
    }
    let mut out = id.clone();
    let mut other = id.clone();
    let mut work = vec![T::ZERO; 2 * n * n];
    add(n, n, a, b, &mut out).unwrap();
    add(n, n, b, a, &mut other).unwrap();
    assert_eq!(out, other);
    matrix_near(n, &product(n, a, &id), a, a, &id);
    let ab = product(n, a, b);
    let bc = product(n, b, c);
    matrix_near(n, &product(n, &ab, c), &product(n, a, &bc), &ab, c);
    power(n, a, 0, &mut out, &mut work).unwrap();
    assert_eq!(out, id);
    let e = rng.count(4) - 1;
    power(n, a, e, &mut out, &mut work).unwrap();
    power(n, a, e + 1, &mut other, &mut work).unwrap();
    matrix_near(n, &other, &product(n, &out, a), &out, a);
    inverse(n, a, &mut out, &mut work[..n * n]).unwrap();
    matrix_near(n, &product(n, &out, a), &id, &out, a);
    let rhs: Vec<T> = (0..n).map(|_| rng.range(-1e6, 1e6)).collect();
    let mut x = vec![T::ZERO; n];
    solve(n, a, &rhs, &mut x, &mut work[..n * n]).unwrap();
    for i in 0..n {
        let terms: Vec<_> = (0..n).map(|j| a[i * n + j] * x[j]).collect();
        near::<T>(
            sum(&terms),
            rhs[i].to_f64(),
            magnitude(&terms) + rhs[i].abs().to_f64(),
        );
    }
    let da = determinant(n, a, &mut work[..n * n]).unwrap();
    let db = determinant(n, b, &mut work[..n * n]).unwrap();
    equal(determinant(n, &ab, &mut work[..n * n]).unwrap(), da * db);
});
property!(markov_invariants, 0xa2936e51, |T, rng, _case| {
    // Stochastic mass is conserved, stationarity is a fixed point, and N*1 gives steps.
    let n = rng.count(8) as usize;
    let mut p: Vec<T> = (0..n * n).map(|_| rng.range(0.1, 1.0)).collect();
    for row in p.chunks_mut(n) {
        let total = T::from_f64(sum(row));
        for x in row {
            *x = *x / total;
        }
    }
    assert!(is_row_stochastic(n, &p, T::from_f64(64.0 * T::EPSILON.to_f64())).unwrap());
    let mut start: Vec<T> = (0..n).map(|_| rng.range(0.1, 1.0)).collect();
    let total = T::from_f64(sum(&start));
    for x in &mut start {
        *x = *x / total;
    }
    let mut out = vec![T::ZERO; n];
    let mut scratch = vec![T::ZERO; n];
    distribution_after(n, &p, &start, rng.count(20) - 1, &mut out, &mut scratch).unwrap();
    near::<T>(sum(&out), 1.0, magnitude(&out) + 1.0);
    assert!(out.iter().all(|x| *x >= T::ZERO));
    stationary_distribution(n, &p, &mut start, &mut vec![T::ZERO; 2 * n * n + n]).unwrap();
    distribution_after(n, &p, &start, 1, &mut out, &mut scratch).unwrap();
    near::<T>(sum(&start), 1.0, magnitude(&start) + 1.0);
    for i in 0..n {
        equal(out[i], start[i]);
    }
    let absorbing = rng.count(4) as usize;
    let mut q = p.clone();
    let mut r = vec![T::ZERO; n * absorbing];
    for i in 0..n {
        let stay = rng.range::<T>(0.1, 0.8);
        for x in &mut q[i * n..(i + 1) * n] {
            *x = *x * stay;
        }
        let row = &mut r[i * absorbing..(i + 1) * absorbing];
        for x in row.iter_mut() {
            *x = rng.range(0.1, 1.0);
        }
        let total = T::from_f64(sum(row));
        for x in row {
            *x = *x / total * (T::ONE - stay);
        }
    }
    let mut fundamental = vec![T::ZERO; n * n];
    fundamental_matrix(n, &q, &mut fundamental, &mut vec![T::ZERO; 2 * n * n]).unwrap();
    expected_steps(n, &q, &mut out, &mut vec![T::ZERO; 2 * n * n + n]).unwrap();
    let mut probabilities = r.clone();
    absorption_probabilities(
        n,
        absorbing,
        &q,
        &r,
        &mut probabilities,
        &mut vec![T::ZERO; 3 * n * n],
    )
    .unwrap();
    for i in 0..n {
        let row = &fundamental[i * n..(i + 1) * n];
        near::<T>(
            out[i].to_f64(),
            sum(row),
            out[i].abs().to_f64() + magnitude(row),
        );
        let row = &probabilities[i * absorbing..(i + 1) * absorbing];
        near::<T>(sum(row), 1.0, magnitude(row) + 1.0);
        assert!(row.iter().all(|x| *x >= T::ZERO));
    }
});
