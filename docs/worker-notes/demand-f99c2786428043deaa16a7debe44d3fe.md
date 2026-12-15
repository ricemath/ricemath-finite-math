Plan: port src/matrix.rs and src/payment_parts.rs to Ada packages Matrix and Payment_Parts (generic over Real).
Then add AUnit-run replay checks (matrix_checks, payment_checks) for add/multiply/power/ipmt/ppmt rows, f64 and f32.
Ppmt follows the Rust exact-integer-power branch (the Go port lacks it).
