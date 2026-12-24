package main

import (
	"errors"
	"fmt"

	finitemath "ricemath.com/finite-math"
)

func main() {
	_, err := finitemath.Fv(-2.0, 120.0, -100.0, 0.0, finitemath.WhenEnd)
	var invalid *finitemath.InvalidInputError
	if errors.As(err, &invalid) {
		fmt.Println("bad input:", invalid.Name)
	}
	fmt.Println(errors.Is(err, finitemath.ErrInvalidInput))
	fmt.Println(err)
}
