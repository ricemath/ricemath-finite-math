package finitemath_test

import (
	"fmt"

	finitemath "ricemath.com/finite-math"
)

// BondPriceAt prices a bond at a yield; a bond whose coupon rate equals the yield has the face as its price.
func ExampleBondPriceAt() {
	bond := finitemath.Bond[float64]{
		Face: 100, CouponRate: 0.05, Frequency: 2, Periods: 10,
		Redemption: 100, NextCouponFraction: 1,
	}
	p, err := finitemath.BondPriceAt(bond, 0.05)
	fmt.Printf("%.6f %.6f %v\n", p.Dirty, p.Accrued, err)
	y, err := finitemath.BondYield(p.Dirty, bond)
	fmt.Printf("%.6f %v\n", y, err)
	f, err := finitemath.DayCountFactorOf[float64](finitemath.Date{Year: 2024, Month: 1, Day: 31},
		finitemath.Date{Year: 2024, Month: 3, Day: 31}, finitemath.Thirty360BondBasis, nil)
	fmt.Println(f.Numerator, f.Denominator, err)
	// Output:
	// 100.000000 0.000000 <nil>
	// 0.050000 <nil>
	// 60 360 <nil>
}
