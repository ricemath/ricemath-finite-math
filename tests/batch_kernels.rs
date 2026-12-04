//! Dispatch regression coverage for batches, vector tails, and matrix products.
use ricemath_finite_math::batch::{batch_kernel, simple_interest_batch, straight_line_batch};
use ricemath_finite_math::{Float, multiply, simple_interest, straight_line};
fn lanes<T: Float>(a: &[T], b: &[T], c: &[T], life: &[u32]) {
    let bits = |v: T| v.to_f64().to_bits();
    let mut out = vec![Ok(T::ZERO); a.len()];
    simple_interest_batch(a, b, c, &mut out).unwrap();
    for (((got, &a), &b), &c) in out.iter().zip(a).zip(b).zip(c) {
        assert_eq!(got.map(bits), simple_interest(a, b, c).map(bits));
    }
    straight_line_batch(a, b, life, &mut out).unwrap();
    for (((got, &a), &b), &n) in out.iter().zip(a).zip(b).zip(life) {
        assert_eq!(got.map(bits), straight_line(a, b, n).map(bits));
    }
}
fn fixtures<T: Float>(text: &str) {
    for name in ["simple_interest", "straight_line"] {
        let rows: Vec<Vec<f64>> = text
            .lines()
            .filter_map(|line| {
                let fields: Vec<_> = line.split('\t').collect();
                (fields.first() == Some(&name))
                    .then(|| fields[3].split(',').map(|v| v.parse().unwrap()).collect())
            })
            .collect();
        assert_ne!(rows.len(), 0);
        let a: Vec<_> = rows.iter().map(|r| T::from_f64(r[0])).collect();
        let b: Vec<_> = rows.iter().map(|r| T::from_f64(r[1])).collect();
        let c: Vec<_> = rows.iter().map(|r| T::from_f64(r[2])).collect();
        let life: Vec<_> = rows
            .iter()
            .map(|r| match name {
                "straight_line" => r[2].to_string().parse().unwrap(),
                _ => 1,
            })
            .collect();
        lanes(&a, &b, &c, &life);
    }
}
fn matrices<T: Float>() {
    let mut seed = 0x1234_5678_u32;
    for p in 1..=17 {
        let mut random = || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            T::from_f64(f64::from(seed) / f64::from(u32::MAX) - 0.5)
        };
        let a: Vec<_> = (0..21).map(|_| random()).collect();
        let b: Vec<_> = (0..7 * p).map(|_| random()).collect();
        let mut out = vec![T::ZERO; 3 * p];
        multiply(3, 7, p, &a, &b, &mut out).unwrap();
        for i in 0..3 {
            for j in 0..p {
                let mut sum = T::ZERO;
                for k in 0..7 {
                    sum = sum + a[i * 7 + k] * b[k * p + j];
                }
                assert_eq!(out[i * p + j].to_f64().to_bits(), sum.to_f64().to_bits());
            }
        }
    }
}
#[test]
fn dispatch_matches_scalar() {
    println!("{}", batch_kernel());
    fixtures::<f64>(include_str!("fixtures/finite.tsv"));
    fixtures::<f32>(include_str!("fixtures/finite_f32.tsv"));
    matrices::<f64>();
    matrices::<f32>();
}
fn tails<T: Float>() {
    for n in 1..=17 {
        lanes(
            &vec![T::from_f64(10.25); n],
            &vec![T::from_f64(0.125); n],
            &vec![T::from_f64(3.5); n],
            &vec![7; n],
        );
    }
    matrices::<T>();
}
#[test]
fn odd_lane_counts() {
    tails::<f64>();
    tails::<f32>();
}
fn edges<T: Float>() {
    let a = [
        -T::ZERO,
        T::from_f64(f64::from_bits(1)),
        T::from_f64(f64::from(f32::from_bits(1))),
        T::MAX,
        T::MAX,
        T::from_f64(f64::from(f32::MIN_POSITIVE)),
        T::ONE,
        T::ONE,
    ];
    let mut b = [T::from_f64(2.0); 8];
    b[..3].fill(T::from_f64(0.5));
    for life in [1, u32::MAX] {
        lanes(&a, &b, &b, &[life; 8]);
    }
}
#[test]
fn special_values() {
    edges::<f64>();
    edges::<f32>();
}

#[cfg(not(feature = "simd"))]
#[test]
fn default_kernel_ignores_override() {
    assert_eq!(batch_kernel(), "scalar");
}

#[cfg(all(feature = "simd", feature = "std"))]
#[test]
fn selected_and_forced_scalar_bits_match() {
    const CHILD: &str = "RICEMATH_SIMD_BITS_CHILD";
    if std::env::var_os(CHILD).is_some() {
        if std::env::var("RICEMATH_FINITE_MATH_BATCH_KERNEL").as_deref() == Ok("scalar") {
            assert_eq!(batch_kernel(), "scalar");
        }
        emit_bits::<f64>();
        emit_bits::<f32>();
        return;
    }
    let run = |scalar| {
        // QEMU children need the same runner as the cross-target parent test.
        let runner = if cfg!(target_arch = "aarch64") {
            std::env::var("CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER").unwrap_or_default()
        } else {
            String::new()
        };
        let mut words = runner.split_whitespace();
        let executable = std::env::current_exe().unwrap();
        let mut command = if let Some(program) = words.next() {
            let mut command = std::process::Command::new(program);
            command.args(words).arg(&executable);
            command
        } else {
            std::process::Command::new(&executable)
        };
        command.args([
            "--exact",
            "selected_and_forced_scalar_bits_match",
            "--nocapture",
        ]);
        command.env(CHILD, "1");
        if scalar {
            command.env("RICEMATH_FINITE_MATH_BATCH_KERNEL", "scalar");
        } else {
            command.env_remove("RICEMATH_FINITE_MATH_BATCH_KERNEL");
        }
        let output = command.output().unwrap();
        assert!(output.status.success(), "{output:?}");
        String::from_utf8(output.stdout)
            .unwrap()
            .lines()
            .filter(|line| line.starts_with("BITS "))
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    let selected = run(false);
    assert_eq!(selected.len(), 58);
    assert_eq!(selected, run(true));
}

#[cfg(all(feature = "simd", feature = "std"))]
fn emit_bits<T: Float>() {
    for n in [0, 1, 3, 4, 7, 8, 17, 63, 64, 65] {
        let mut a = vec![T::from_f64(10.25); n];
        let b = vec![T::from_f64(0.125); n];
        let c = vec![T::from_f64(3.5); n];
        let life = vec![7; n];
        if let Some(first) = a.first_mut() {
            *first = -T::ZERO;
        }
        if let Some(last) = a.last_mut() {
            *last = T::MAX;
        }
        let mut out = vec![Ok(T::ZERO); n];
        simple_interest_batch(&a, &b, &c, &mut out).unwrap();
        println!(
            "BITS {:?}",
            out.iter()
                .map(|v| v.map(|x| x.to_f64().to_bits()))
                .collect::<Vec<_>>()
        );
        straight_line_batch(&a, &b, &life, &mut out).unwrap();
        println!(
            "BITS {:?}",
            out.iter()
                .map(|v| v.map(|x| x.to_f64().to_bits()))
                .collect::<Vec<_>>()
        );
        if n == 0 {
            continue;
        }
        let mut product = vec![T::ZERO; n];
        multiply(1, n, n, &b, &vec![T::from_f64(0.25); n * n], &mut product).unwrap();
        println!(
            "BITS {:?}",
            product
                .iter()
                .map(|x| x.to_f64().to_bits())
                .collect::<Vec<_>>()
        );
    }
}
