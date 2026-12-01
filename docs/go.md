# Go package

The package `finitemath` in `go/` is a pure Go port of the public API of the Rust
crate. It has no cgo and no call into Rust. It is not published.

## Status

The Go library is planned in nine parts.

| Part | State |
|---|---|
| 1 to 7: the functions and types | done |
| 8: this document and its checked examples | done |
| 9: a cgo package | planned |

## Use

- Module path: `github.com/ricemath/ricemath-finite-math-rust/go`
- Package name: `finitemath`
- Go 1.24 or newer, standard library only

The module is not published. Use it from a clone of the repository: require the
module in your `go.mod` and point it at the `go/` folder with a `replace` line.

```text
require github.com/ricemath/ricemath-finite-math-rust/go v0.0.0

replace github.com/ricemath/ricemath-finite-math-rust/go => ../ricemath-finite-math-rust/go
```

Import it with its package name:

```text
import finitemath "github.com/ricemath/ricemath-finite-math-rust/go"
```

## API

Every function is generic over `Float`, which is `float32` or `float64` (or a type
whose underlying type is one of them). Arguments follow the order of the Rust
function. A Rust `Result` becomes a last `error` result.

| Rust module | Rust function | Go function | Work slice length |
|---|---|---|---|
| `tvm` | `fv` | `Fv` | none |
| `tvm` | `pv` | `Pv` | none |
| `tvm` | `pmt` | `Pmt` | none |
| `periods_rate` | `nper` | `Nper` | none |
| `periods_rate` | `rate` | `Rate` | none |
| `payment_parts` | `ipmt` | `Ipmt` | none |
| `payment_parts` | `ppmt` | `Ppmt` | none |
| `cash_flows` | `npv` | `Npv` | none |
| `cash_flows` | `irr` | `Irr` | none |
| `cash_flows` | `mirr` | `Mirr` | none |
| `interest` | `simple_interest` | `SimpleInterest` | none |
| `interest` | `compound_amount` | `CompoundAmount` | none |
| `interest` | `continuous_amount` | `ContinuousAmount` | none |
| `interest` | `effective_rate` | `EffectiveRate` | none |
| `interest` | `nominal_rate` | `NominalRate` | none |
| `interest` | `time_to_multiple` | `TimeToMultiple` | none |
| `annuity` | `annuity_pv` | `AnnuityPv` | none |
| `annuity` | `annuity_fv` | `AnnuityFv` | none |
| `annuity` | `growing_annuity_pv` | `GrowingAnnuityPv` | none |
| `annuity` | `perpetuity` | `Perpetuity` | none |
| `annuity` | `growing_perpetuity` | `GrowingPerpetuity` | none |
| `annuity` | `sinking_fund_payment` | `SinkingFundPayment` | none |
| `amortization` | `schedule` | `NewSchedule` | none |
| `amortization` | `balance_after` | `BalanceAfter` | none |
| `amortization` | `total_interest` | `TotalInterest` | none |
| `amortization` | `total_paid` | `TotalPaid` | none |
| `depreciation` | `straight_line` | `StraightLine` | none |
| `depreciation` | `declining_balance` | `DecliningBalance` | none |
| `depreciation` | `double_declining_balance` | `DoubleDecliningBalance` | none |
| `depreciation` | `sum_of_years_digits` | `SumOfYearsDigits` | none |
| `matrix` | `add` | `Add` | none |
| `matrix` | `multiply` | `Multiply` | none |
| `matrix` | `power` | `Power` | `2*n*n` |
| `linsys` | `determinant` | `Determinant` | `n*n` |
| `linsys` | `solve` | `Solve` | `n*n` |
| `linsys` | `inverse` | `Inverse` | `n*n` |
| `markov` | `is_row_stochastic` | `IsRowStochastic` | none |
| `markov` | `distribution_after` | `DistributionAfter` | `n` |
| `markov` | `stationary_distribution` | `StationaryDistribution` | `2*n*n+n` |
| `absorbing` | `fundamental_matrix` | `FundamentalMatrix` | `2*t*t` |
| `absorbing` | `expected_steps` | `ExpectedSteps` | `2*t*t+t` |
| `absorbing` | `absorption_probabilities` | `AbsorptionProbabilities` | `3*t*t` |

| Rust type or constant | Go name |
|---|---|
| `Float` | `Float` |
| `When::End`, `When::Begin` | `When`: `WhenEnd`, `WhenBegin` |
| `Period` | `Period` |
| `Schedule` | `Schedule` |
| `Error` | `error`; see Errors |
| `VERSION` | `Version` |

`When` says when a payment is made in its period. Its `String` method gives `end`
or `begin`.

`NewSchedule` returns a `*Schedule`. `Next` returns the next `Period` and `true`,
or `false` after the last one. `All` returns an iterator for a `range` loop.
`Len` gives the number of payments left. Both `Next` and `All` consume the
schedule; after an early `break`, the later periods are still available.

Matrices are slices in row-major order: element `(i, j)` of a matrix with `cols`
columns is at index `i*cols+j`. The caller makes the `out` slice (`x` for `Solve`)
and the `work` slice; the length of `work` is in the table above.

The package works on floats only. It has no money type. Rounding an amount to cents
is the work of the caller.

## Errors

Each variant of the Rust `Error` has a sentinel. All but the singular matrix also
have an error type with the details.

| Rust variant | Sentinel | Error type and fields | Text |
|---|---|---|---|
| `InvalidInput` | `ErrInvalidInput` | `*InvalidInputError`: `Name`, `Reason` | `invalid input {name}: {reason}` |
| `LengthMismatch` | `ErrLengthMismatch` | `*LengthMismatchError`: `Name`, `Expected`, `Found` | `slice {name} has length {found}, the dimensions need {expected}` |
| `Singular` | `ErrSingular` | none | `the matrix is singular` |
| `NoValue` | `ErrNoValue` | `*NoValueError`: `Reason` | `no value: {reason}` |
| `NoSolution` | `ErrNoSolution` | `*NoSolutionError`: `Reason` | `no solution: {reason}` |

Use `errors.Is` with a sentinel to test the kind of an error, and `errors.As` with
a pointer type to read its fields. The texts are those of the Rust `Display`.

## Results and bits

The arithmetic and the matrix functions take the same steps as the Rust code.

Some results can differ from the Rust bits. The Rust crate computes `log`, `log1p`,
`exp` and `expm1` with `libm`; the Go package uses the Go `math` package. The two
can differ in the last bit, so a function that uses one of these can give a result
that differs from the Rust result. Such results are checked with the fixture rule
`|y - o| <= k * eps * scale`, where `o` is the reference value, `eps` is the machine
epsilon of the type, and `k` and `scale` come from the fixture row.

For `float32`, these four functions are computed through `float64` and the result
is rounded to `float32`.

Go may fuse a product and a sum into one operation with a single rounding (FMA),
which changes bits on some processors. Where a product feeds a sum, the package
writes `T(x*y) + z`: the conversion rounds the product first.

## Tests

The tests of `go/` replay the fixtures of `tests/fixtures/` in both precisions.
Run them from `go/` with `go test ./...`.

The Go steps of `tools/gate.sh` are: gofumpt, goimports, `go vet`, staticcheck,
golangci-lint, `go test -race`, and cross builds for linux/arm64, darwin/arm64,
windows/amd64, js/wasm and big-endian linux/s390x. The gate skips a step when its
tool is not installed and says so.

## Example

The two parts below are the marked code of `ExampleFv` and `Example_errors` in
`go/example_test.go`. A Go test keeps them equal to this document.

Save 100 now and 100 a month for 10 years at 5 % a year, then find the payment of a
loan of that amount:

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

Read the name of a bad input:

```go
_, err := finitemath.Fv(-2.0, 120.0, -100.0, 0.0, finitemath.WhenEnd)
var invalid *finitemath.InvalidInputError
if errors.As(err, &invalid) {
	fmt.Println("bad input:", invalid.Name)
}
fmt.Println(errors.Is(err, finitemath.ErrInvalidInput))
fmt.Println(err)
```

Their output, in this order:

<!-- expected output of go/example_test.go -->

```text
future value: 15692.93
payment: -166.45
bad input: rate
true
invalid input rate: must be finite and greater than -1
```
