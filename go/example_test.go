package finitemath_test

import (
	"errors"
	"fmt"

	finitemath "github.com/ricemath/ricemath-finite-math-rust/go"
)

func ExampleFv() {
	// docs:start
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
	// docs:end

	// Output:
	// future value: 0
	// payment: 0
}

func ExamplePmt() {
	// The payment of a loan of the amount that ExampleFv saves.
	v, err := finitemath.Fv(0.05/12, 120.0, -100.0, -100.0, finitemath.WhenEnd)
	if err != nil {
		fmt.Println(err)
		return
	}
	for _, when := range []finitemath.When{finitemath.WhenEnd, finitemath.WhenBegin} {
		p, err := finitemath.Pmt(0.05/12, 120.0, v, 0.0, when)
		if err != nil {
			fmt.Println(err)
			return
		}
		fmt.Printf("paid at the %v: %.2f\n", when, p)
	}
	// Output:
	// x
}

func ExampleIrr() {
	r, err := finitemath.Irr([]float64{-100, 39, 59, 55, 20})
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("rate of return: %.6g\n", r)
	// Output:
	// x
}

func ExampleNewSchedule() {
	s, err := finitemath.NewSchedule(0.01, 3, 1000.0)
	if err != nil {
		fmt.Println(err)
		return
	}
	for p := range s.All() {
		fmt.Printf("%d: payment %.2f, interest %.2f, principal %.2f, balance %.2f\n",
			p.Number, p.Payment, p.Interest, p.Principal, p.Balance)
	}
	// Output:
	// x
}

func ExampleSolve() {
	a := []float64{2, 1, 1, 3} // row-major
	b := []float64{5, 10}
	x := make([]float64, 2)
	work := make([]float64, 4)
	if err := finitemath.Solve(2, a, b, x, work); err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("x = %.6g, y = %.6g\n", x[0], x[1])
	// Output:
	// x
}

func ExampleStationaryDistribution() {
	p := []float64{0.9, 0.1, 0.5, 0.5} // row-major
	out := make([]float64, 2)
	work := make([]float64, 2*2*2+2)
	if err := finitemath.StationaryDistribution(2, p, out, work); err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.6g %.6g\n", out[0], out[1])
	// Output:
	// x
}

func Example_errors() {
	// docs:start
	_, err := finitemath.Fv(-2.0, 120.0, -100.0, 0.0, finitemath.WhenEnd)
	var invalid *finitemath.InvalidInputError
	if errors.As(err, &invalid) {
		fmt.Println("bad input:", invalid.Name)
	}
	fmt.Println(errors.Is(err, finitemath.ErrInvalidInput))
	fmt.Println(err)
	// docs:end

	// Output:
	// x
}
