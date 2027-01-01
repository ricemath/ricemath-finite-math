# Go package

The package `finitemath` in `go/` is a pure Go port of the public API of the Rust crate. It has no cgo and no
call into Rust. It is published: `go get ricemath.com/finite-math@v0.1.2` installs it.

## Status

The Go library is planned in nine parts. Parts 1 to 7 (the functions and types) and part 8 (this document and
its checked examples) are done. Part 9, the optional cgo package, is done.

## Use

The module path is `ricemath.com/finite-math` and the package name is `finitemath`. It
needs Go 1.24 or newer and the standard library only. Install it from the module proxy:

```text
go get ricemath.com/finite-math@latest
```

See [go/README.md](../go/README.md) for an example and the list of functions.

## API

Every function is generic over `Float`, which is `float32` or `float64` (or a type whose underlying type is one
of them). Arguments follow the order of the Rust function. A Rust `Result` becomes a last `error` result. The
length of the work slice of a function that has one follows its Go name.

| Rust module | Rust function: Go function |
|---|---|
| `tvm` | `fv`: `Fv`; `pv`: `Pv`; `pmt`: `Pmt` |
| `periods_rate` | `nper`: `Nper`; `rate`: `Rate` |
| `payment_parts` | `ipmt`: `Ipmt`; `ppmt`: `Ppmt` |
| `cash_flows` | `npv`: `Npv`; `irr`: `Irr`; `mirr`: `Mirr` |
| `interest` | `simple_interest`: `SimpleInterest`; `compound_amount`: `CompoundAmount`; `continuous_amount`: `ContinuousAmount`; `effective_rate`: `EffectiveRate`; `nominal_rate`: `NominalRate`; `time_to_multiple`: `TimeToMultiple` |
| `annuity` | `annuity_pv`: `AnnuityPv`; `annuity_fv`: `AnnuityFv`; `growing_annuity_pv`: `GrowingAnnuityPv`; `perpetuity`: `Perpetuity`; `growing_perpetuity`: `GrowingPerpetuity`; `sinking_fund_payment`: `SinkingFundPayment` |
| `amortization` | `schedule`: `NewSchedule`; `balance_after`: `BalanceAfter`; `total_interest`: `TotalInterest`; `total_paid`: `TotalPaid` |
| `depreciation` | `straight_line`: `StraightLine`; `declining_balance`: `DecliningBalance`; `double_declining_balance`: `DoubleDecliningBalance`; `sum_of_years_digits`: `SumOfYearsDigits` |
| `matrix` | `add`: `Add`; `multiply`: `Multiply`; `power`: `Power` (`2*n*n`) |
| `linsys` | `determinant`: `Determinant` (`n*n`); `solve`: `Solve` (`n*n`); `inverse`: `Inverse` (`n*n`) |
| `markov` | `is_row_stochastic`: `IsRowStochastic`; `distribution_after`: `DistributionAfter` (`n`); `stationary_distribution`: `StationaryDistribution` (`2*n*n+n`) |
| `whole_task` | `loan_summary`: `LoanSummary`; `loan_compare`: `LoanCompare`; `extra_payment_effect`: `ExtraPaymentEffect`; `savings_goal`: `SavingsGoal` |
| C error codes | `rm_finite_error_kind`: `ErrorKind`; `rm_finite_error_kind_name`: `ErrorKindName` |
| `absorbing` | `fundamental_matrix`: `FundamentalMatrix` (`2*t*t`); `expected_steps`: `ExpectedSteps` (`2*t*t+t`); `absorption_probabilities`: `AbsorptionProbabilities` (`3*t*t`) |
| `daycount` | `is_leap_year`: `IsLeapYear`; `days_between`: `DaysBetween`; `day_count_factor`: `DayCountFactorOf` |
| `bonds` | `bond_price`: `BondPriceAt`; `bond_yield`: `BondYield`; `bond_duration`: `BondDurationAt`; `zero_coupon_price`: `ZeroCouponPrice`; `zero_coupon_yield`: `ZeroCouponYield` |

The Rust types `Float`, `Period` and `Schedule` keep their names. `When::End` and `When::Begin` are `WhenEnd`
and `WhenBegin` of the type `When`. `Error` is the Go `error` (see Errors), and `VERSION` is `Version`.

`When` says when a payment is made in its period. Its `String` method gives `end` or `begin`.

`NewSchedule` returns a `*Schedule`. `Next` returns the next `Period` and `true`, or `false` after the last one.
`All` returns an iterator for a `range` loop. `Len` gives the number of payments left. Both `Next` and `All`
consume the schedule; after an early `break`, the later periods are still available.

Matrices are slices in row-major order: element `(i, j)` of a matrix with `cols` columns is at index
`i*cols+j`. The caller makes the `out` slice (`x` for `Solve`) and the `work` slice.

The package works on floats only. It has no money type. Rounding an amount to cents is the work of the caller.

## Linear programming

`LpSolve` (sense, c, a, relations, b) finds the best value of a linear goal in exact fractions, with the shadow price of each row. `c` has n coefficients, `a` has m*n entries row by row, `relations` is `RelLe`, `RelGe` or `RelEq` for each row, `b` has m limits; n and m are 1 to 64. The result `LpResult` has `Status`, `Objective`, `X`, `Slack`, `Dual`, `ReducedCost`, `Basis`, `Pivots` and `AlternativeOptima`. `LpSolveSteps` also calls a function for each tableau. `LpSolveFloat64` takes floats. `NewFrac`, `FracFromInt` and `FracFromFloat64` build `Frac` values. A bad size gives `ErrInvalidInput` or `ErrLengthMismatch`; a fraction above 127 bits gives `ErrNoValue`. Fractions are `Frac` values; `String()` gives `3/2`. Tests: `go test -run Lp` replays `tests/data/simplex_cases.tsv`.

## Errors

Each variant of the Rust `Error` has a sentinel. All but the singular matrix also have an error type with the
details.

| Rust variant | Sentinel | Error type and fields | Text |
|---|---|---|---|
| `InvalidInput` | `ErrInvalidInput` | `*InvalidInputError`: `Name`, `Reason` | `invalid input {name}: {reason}` |
| `LengthMismatch` | `ErrLengthMismatch` | `*LengthMismatchError`: `Name`, `Expected`, `Found` | `slice {name} has length {found}, the dimensions need {expected}` |
| `Singular` | `ErrSingular` | none | `the matrix is singular` |
| `NoValue` | `ErrNoValue` | `*NoValueError`: `Reason` | `no value: {reason}` |
| `NoSolution` | `ErrNoSolution` | `*NoSolutionError`: `Reason` | `no solution: {reason}` |

Use `errors.Is` with a sentinel to test the kind of an error, and `errors.As` with a pointer type to read its
fields. The texts are those of the Rust `Display`.

## Results and bits

The arithmetic and the matrix functions take the same steps as the Rust code.

Some results can differ from the Rust bits. The Rust crate computes `log`, `log1p`, `exp` and `expm1` with
`libm`; the Go package uses the Go `math` package. The two can differ in the last bit, so a function that uses
one of these can give a result that differs from the Rust result. Such results are checked with the fixture rule
`|y - o| <= k * eps * scale`, where `o` is the reference value, `eps` is the machine epsilon of the type, and
`k` and `scale` come from the fixture row.

For `float32`, these four functions are computed through `float64` and the result is rounded to `float32`.

Go may fuse a product and a sum into one operation with a single rounding (FMA), which changes bits on some
processors. Where a product feeds a sum, the package writes `T(x*y) + z`: the conversion rounds the product
first.

## Tests

The tests of `go/` replay the fixtures of `tests/fixtures/` in both precisions. Run them from `go/` with
`go test ./...`.

The Go steps of `tools/gate.sh` are: gofumpt, goimports, `go vet`, staticcheck, golangci-lint, `go test -race`,
and cross builds for linux/arm64, darwin/arm64, windows/amd64, js/wasm and big-endian linux/s390x. The gate
skips a step when its tool is not installed and says so.

## Example

The two parts below are the marked code of `ExampleFv` and `Example_errors` in `go/example_test.go`: a savings
plan with the payment of a loan of its amount, and the name of a bad input. A Go test keeps them and their
output equal to this document.

```go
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
```

```go
_, err := finitemath.Fv(-2.0, 120.0, -100.0, 0.0, finitemath.WhenEnd)
var invalid *finitemath.InvalidInputError
if errors.As(err, &invalid) {
	fmt.Println("bad input:", invalid.Name)
}
fmt.Println(errors.Is(err, finitemath.ErrInvalidInput))
fmt.Println(err)
```

<!-- expected output of go/example_test.go -->

```text
future value: 15692.93
payment: -166.45
bad input: rate
true
invalid input rate: must be finite and greater than -1
```

## Bonds and day counts

The Go package has all eight functions of [the note](expansion/bonds-and-day-counts.md). It is a native port of the Rust code. This is mathematics, not advice: a contract can have other rules.

- `Bond[T]` holds `Face`, `CouponRate`, `Frequency`, `Periods`, `Redemption` and `NextCouponFraction`. `BondPriceAt(bond, yield)` returns a `BondPrice` with `Dirty`, `Accrued` and `Clean`. `BondYield(dirtyPrice, bond)` returns the yearly yield. `BondDurationAt(bond, yield)` returns a `BondDuration` with `Macaulay`, `Modified`, `Convexity` and `PriceChange1bp`.
- `ZeroCouponPrice(face, yield, frequency, years)` and `ZeroCouponYield(price, face, frequency, years)` handle a bond without coupons.
- A `Date` has `Year` (1 to 9999), `Month` and `Day`. `DaysBetween(start, end)` gives whole days. `DayCountFactorOf(start, end, convention, icma)` gives a `DayCountFactor` with the exact `Numerator` and `Denominator` and the `Factor`. The conventions are `Thirty360BondBasis`, `Thirty360European`, `Actual360`, `Actual365Fixed`, `Actual364`, `ActualActualIsda` and `ActualActualIcma`. Only `ActualActualIcma` reads `icma` (an `*IcmaPeriod` with `NextCoupon` and `Frequency`); give `nil` for the others.
- Rates are decimals. Prices are in the currency of `Face`. Durations are in years and convexity in years squared.
- An input out of range gives an `InvalidInputError`. A price that no yield gives is a `NoSolutionError`. A result that is not finite is a `NoValueError`.
- The uncertainty forms of these functions do not exist yet; `docs/uncertainty-scope.md` gives the reason.

```go
bond := finitemath.Bond[float64]{Face: 100, CouponRate: 0.05, Frequency: 2, Periods: 10,
	Redemption: 100, NextCouponFraction: 1}
p, err := finitemath.BondPriceAt(bond, 0.05)
fmt.Printf("%.6f %.6f %v\n", p.Dirty, p.Accrued, err)
```

```text
100.000000 0.000000 <nil>
```

The Go tests replay the reference files `bonds.tsv` and `daycount.tsv` of `tests/` in place, with the tolerances of the Rust tests.

## Dated cash flows

Present value and rate of return for cash flows on dates. This is mathematics, not advice. The plain call is `Xnpv(rate, amounts, dayNumbers)`. A day number is a whole day (`int64`) in any one scale. Only the days after the first day count, in a year of 365 days. The result is a number in the unit of the amounts.

- `Xnpv`, `XnpvWith` (your own days in a year), `XnpvDates` (`time.Time` values; a time of day is cut to its day) and `NpvDated` (times in years): present value at the first date.
- `Xirr` (`Xirr(amounts, dayNumbers, guess)`), `IrrDated` and `XirrAll(amounts, dayNumbers, low, high, maxRoots)`: the rate where the present value is 0. `XirrAll` gives a slice; a short `maxRoots` gives a `LengthMismatchError` for `out`.
- `XnpvU` and `XirrU`: the value and its standard deviation as a `DatedUncertain` (`Value`, `StdDev`) for independent inputs.

Errors: a day before the first day is an `InvalidInputError` for `day_numbers`; amounts of one sign, or no rate found, is an `InvalidInputError` for `amounts` or a `NoSolutionError`. Go uses `Xnpv` for `xnpv_dates` of Rust with `XnpvDates`. Every function of the note `docs/expansion/dated-cash-flows-rs.md` is in Go.

```go
amounts := []float64{-10000, 2750, 4250, 3250, 2750}
days := []int64{0, 60, 303, 411, 456}
v, _ := finitemath.Xnpv(0.09, amounts, days)
r, _ := finitemath.Xirr(amounts, days, 0.1)
fmt.Printf("dated xnpv %.6f\ndated xirr %.6f\n", v, r)
```

<!-- expected output of the dated example -->

```text
dated xnpv 2086.647602
dated xirr 0.373363
```

## Uncertainty

A second set of functions takes inputs with a standard deviation and returns the value with its propagated
standard deviation. The plain calls above do not change: same signatures, same results, same bits.

| Plain call | Uncertain call |
|---|---|
| `SimpleInterest(p, r, t)` | `SimpleInterestU(Measured{p, sp}, Measured{r, sr}, Measured{t, st})` |
| `Fv(r, n, pmt, pv, w)` | `FvU(Measured{r, sr}, Measured{n, sn}, Measured{pmt, sp}, Measured{pv, sv}, w)` |
| `SumOfYearsDigits(c, s, life, period)` | `SumOfYearsDigitsU(Measured{c, sc}, Measured{s, ss}, life, period)` |

The `Propagate` form of each function takes slices of values and standard deviations, a correlation matrix or
nil, and returns the output with the full gradient. The Go tests replay the mpmath table
`tests/data/uncertain_reference.tsv` through a copy in `go/testdata/`; a test fails if the copy differs.

The Go names:

| `uncertain` | `Measured::new`: `NewMeasured`; `Measured::exact`: `Exact`; the limit-free range: `Unlimited`; the shared calculation: `Propagate`; the output check: `Assemble` |
| `uncertain forms` | each scoped plain function `F` has `FU` (one `Measured` for each uncertain input, plain argument order) and `FPropagate` (slices, a correlation matrix or nil, the full gradient): `AnnuityPvU`, `AnnuityPvPropagate`; `AnnuityFvU`, `AnnuityFvPropagate`; `GrowingAnnuityPvU`, `GrowingAnnuityPvPropagate`; `PerpetuityU`, `PerpetuityPropagate`; `GrowingPerpetuityU`, `GrowingPerpetuityPropagate`; `SinkingFundPaymentU`, `SinkingFundPaymentPropagate`; `BalanceAfterU`, `BalanceAfterPropagate`; `TotalInterestU`, `TotalInterestPropagate`; `TotalPaidU`, `TotalPaidPropagate`; `StraightLineU`, `StraightLinePropagate`; `DecliningBalanceU`, `DecliningBalancePropagate`; `DoubleDecliningBalanceU`, `DoubleDecliningBalancePropagate`; `SumOfYearsDigitsU`, `SumOfYearsDigitsPropagate`; `SimpleInterestU`, `SimpleInterestPropagate`; `CompoundAmountU`, `CompoundAmountPropagate`; `ContinuousAmountU`, `ContinuousAmountPropagate`; `EffectiveRateU`, `EffectiveRatePropagate`; `NominalRateU`, `NominalRatePropagate`; `TimeToMultipleU`, `TimeToMultiplePropagate`; `NperU`, `NperPropagate`; `RateU`, `RatePropagate`; `FvU`, `FvPropagate`; `PvU`, `PvPropagate`; `PmtU`, `PmtPropagate`; `IpmtU`, `IpmtPropagate`; `PpmtU`, `PpmtPropagate` |

## cgo package

Import `ricemath.com/finite-math/cgo` as `finitemathcgo`.
It exposes all 42 functions for `float64`, with the same arguments and errors as
the pure Go package. It uses `finitemath.When` and `finitemath.Period[float64]`.
Its `Schedule(rate, nper, principal)` returns a slice of periods and an error.

Build the static library from the repository root before building with cgo:

```sh
cargo build --release -p ricemath-finite-math-capi
cd go
go test -race ./cgo/
go test -run '^$' -bench . -benchtime 1x ./cgo/
```

The package requires cgo and a C compiler. It links the release static library
with `dl`, `pthread` and `m`; these link settings target Unix hosts with those
libraries. With `CGO_ENABLED=0`, only the package documentation builds.
Use the pure Go package for `float32` and the gate's five cross targets.

The current C ABI returns a status and writes a caller-owned error detail for
each call. It has no thread-local error record. Each wrapper owns its detail,
so decoding needs no OS-thread lock. Slice dimensions and lengths are checked
in Go before C reads them; short or empty inputs never pass null pointers.
Output and work slices must not overlap any other slice in the call.

The agreement test replays every generated `finite.tsv` row against both
packages. It requires the same error tags or a difference at most
`2 * k * eps * scale`; the six matrix functions must have equal result bits.

One run of the command above on an Intel(R) Xeon(R) CPU @ 2.80GHz gave:

| Benchmark | ns/op |
|---|---:|
| BenchmarkIrrGo (24 cash flows) | 74656 |
| BenchmarkIrrCgo (24 cash flows) | 100801 |
| BenchmarkSolveGo (8 by 8) | 4323 |
| BenchmarkSolveCgo (8 by 8) | 53471 |
| BenchmarkFvGo | 3983 |
| BenchmarkFvCgo | 23693 |

These are single-iteration smoke measurements, including cold-call costs, rather
than steady-state performance estimates. The pure Go package was faster in this
run and is the default for easy builds and cross compilation. Choose cgo when
using the Rust implementation through its C ABI matters; benchmark your workload.
In the agreement run, 2720 of 2770 successful rows had equal bits; all 3118 rows
passed, including the error rows and bit equality for the six matrix functions.
