# finitemath

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/finite-math.svg)](https://pkg.go.dev/ricemath.com/finite-math)

This package calculates time value of money, interest, annuities, loan schedules, depreciation, matrices, linear systems and Markov chains. It is a port of the Rust crate of the repository ricemath-finite-math.

## Install

```text
go get ricemath.com/finite-math@latest
```

Use Go 1.24 or later. The package needs no cgo and no other module.

## Example

```go
package main

import (
	"fmt"

	finitemath "ricemath.com/finite-math"
)

func main() {
	// Save 100 now and 100 a month for 10 years at 5 % a year.
	v, err := finitemath.Fv(0.05/12, 120.0, -100.0, -100.0, finitemath.WhenEnd)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("future value: %.2f\n", v)
	// A loan of that amount (received: positive) is paid back with negative payments.
	p, err := finitemath.Pmt(0.05/12, 120.0, v, 0.0, finitemath.WhenEnd)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("payment: %.2f\n", p)
}
```

```text
future value: 15692.93
payment: -166.45
```

## Functions

Every function is generic over `Float` (`float32` or `float64`). A Rust `Result` becomes a last `error` result.

| Function or type | Use |
|---|---|
| `Fv`, `Pv`, `Pmt` | Future value, present value and payment. |
| `Nper`, `Rate` | Number of periods and rate. |
| `Ipmt`, `Ppmt` | Interest part and principal part of a payment. |
| `Npv`, `Irr`, `Mirr` | Net present value and internal rates of return. |
| `SimpleInterest`, `CompoundAmount`, `ContinuousAmount` | Interest and amounts. |
| `EffectiveRate`, `NominalRate`, `TimeToMultiple` | Rate conversion and time to a multiple. |
| `AnnuityPv`, `AnnuityFv`, `GrowingAnnuityPv` | Annuity values. |
| `Perpetuity`, `GrowingPerpetuity`, `SinkingFundPayment` | Perpetuities and sinking fund. |
| `NewSchedule`, `BalanceAfter`, `TotalInterest`, `TotalPaid` | Loan schedule and totals. |
| `StraightLine`, `DecliningBalance`, `DoubleDecliningBalance`, `SumOfYearsDigits` | Depreciation. |
| `Add`, `Multiply`, `Power` | Matrix operations. |
| `Determinant`, `Solve`, `Inverse` | Linear systems. |
| `IsRowStochastic`, `DistributionAfter`, `StationaryDistribution` | Markov chains. |
| `FundamentalMatrix`, `ExpectedSteps`, `AbsorptionProbabilities` | Absorbing Markov chains. |
| `Float`, `When`, `Period`, `Schedule` | Types. |

## Errors

Each kind of error has a sentinel: `ErrInvalidInput`, `ErrLengthMismatch`, `ErrSingular`, `ErrNoValue` and `ErrNoSolution`. Use `errors.Is` to test the kind. Use `errors.As` with `*InvalidInputError`, `*LengthMismatchError`, `*NoValueError` or `*NoSolutionError` to read the details.

## Accuracy

The functions take the same steps as the Rust code. The Rust crate uses `libm` for `log`, `log1p`, `exp` and `expm1`. This package uses the Go `math` package. The last bit of some results can differ. The tests replay the fixtures of the repository in both precisions with the check `|y - o| <= k * eps * scale`. For `float32`, these four functions are computed through `float64` and rounded to `float32`.

## Versions

Each release is a git tag of the form `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/finite-math
- https://github.com/ricemath/ricemath-finite-math/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
