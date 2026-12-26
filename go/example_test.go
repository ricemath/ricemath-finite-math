package finitemath_test

import (
	"errors"
	"fmt"

	finitemath "ricemath.com/finite-math"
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
	// future value: 15692.93
	// payment: -166.45
}

func ExamplePmt() {
	// The payment of a loan of the amount that ExampleFv saves.
	v, err := finitemath.Fv(0.05/12, 120.0, -100.0, -100.0, finitemath.WhenEnd)
	if err != nil {
		fmt.Println(err)
		return
	}
	p, err := finitemath.Pmt(0.05/12, 120.0, v, 0.0, finitemath.WhenEnd)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("payment: %.2f\n", p)
	// Output:
	// payment: -166.45
}

func ExampleIrr() {
	r, err := finitemath.Irr([]float64{-100, 39, 59, 55, 20})
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("rate of return: %.6g\n", r)
	// Output:
	// rate of return: 0.280948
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
	// 1: payment 340.02, interest 10.00, principal 330.02, balance 669.98
	// 2: payment 340.02, interest 6.70, principal 333.32, balance 336.66
	// 3: payment 340.02, interest 3.37, principal 336.66, balance 0.00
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
	// x = 1, y = 3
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
	// 0.833333 0.166667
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
	// bad input: rate
	// true
	// invalid input rate: must be finite and greater than -1
}

func ExampleXnpv() {
	// docs:start-dated
	amounts := []float64{-10000, 2750, 4250, 3250, 2750}
	days := []int64{0, 60, 303, 411, 456}
	v, err := finitemath.Xnpv(0.09, amounts, days)
	if err != nil {
		fmt.Println(err)
		return
	}
	r, err := finitemath.Xirr(amounts, days, 0.1)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("dated xnpv %.6f\ndated xirr %.6f\n", v, r)
	// docs:end-dated

	// Output:
	// dated xnpv 2086.647602
	// dated xirr 0.373363
}
