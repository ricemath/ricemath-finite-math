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
