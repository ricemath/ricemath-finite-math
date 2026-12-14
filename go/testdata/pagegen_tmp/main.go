package main

import (
	"errors"
	"fmt"

	finitemath "ricemath.com/finite-math"
)

var _ = errors.Is

func ex0() {
	v, err := finitemath.Fv(0.05/12, 120, -100, -100, finitemath.WhenEnd)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.2f\n", v)
}

func ex1() {
	v, err := finitemath.Pv(0.05/12, 120, -100, 0, finitemath.WhenEnd)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.2f\n", v)
}

func ex2() {
	v, err := finitemath.Pmt(0.05/12, 360, 200000, 0, finitemath.WhenEnd)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.2f\n", v)
}

func ex3() {
	v, err := finitemath.Nper(0.05/12, -100, 5000, 0, finitemath.WhenEnd)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.2f\n", v)
}

func ex4() {
	v, err := finitemath.Rate(120, -100, 9500, 0, finitemath.WhenEnd)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.6f\n", v)
}

func ex5() {
	v, err := finitemath.Ipmt(0.05/12, 1, 360, 200000, 0, finitemath.WhenEnd)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.2f\n", v)
}

func ex6() {
	v, err := finitemath.Ppmt(0.05/12, 1, 360, 200000, 0, finitemath.WhenEnd)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.2f\n", v)
}

func ex7() {
	v, err := finitemath.Npv(0.1, []float64{-1000, 300, 400, 500})
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.2f\n", v)
}

func ex8() {
	v, err := finitemath.Irr([]float64{-1000, 300, 400, 500})
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.6f\n", v)
}

func ex9() {
	v, err := finitemath.Mirr([]float64{-1000, 300, 400, 500}, 0.1, 0.12)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.6f\n", v)
}

func ex10() {
	v, err := finitemath.SimpleInterest(1000, 0.05, 3)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.2f\n", v)
}

func ex11() {
	v, err := finitemath.CompoundAmount(1000, 0.05, 12, 3)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.2f\n", v)
}

func ex12() {
	v, err := finitemath.ContinuousAmount(1000, 0.05, 3)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.2f\n", v)
}

func ex13() {
	v, err := finitemath.EffectiveRate(0.12, 12)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.6f\n", v)
}

func ex14() {
	v, err := finitemath.NominalRate(0.126825, 12)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.6f\n", v)
}

func ex15() {
	v, err := finitemath.TimeToMultiple(0.07, 2)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.4f\n", v)
}

func ex16() {
	v, err := finitemath.AnnuityPv(0.01, 12, 100, finitemath.WhenEnd)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.2f\n", v)
}

func ex17() {
	v, err := finitemath.AnnuityFv(0.01, 12, 100, finitemath.WhenEnd)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.2f\n", v)
}

func ex18() {
	v, err := finitemath.GrowingAnnuityPv(0.08, 0.03, 10, 100)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.2f\n", v)
}

func ex19() {
	v, err := finitemath.Perpetuity(0.05, 100, finitemath.WhenEnd)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.2f\n", v)
}

func ex20() {
	v, err := finitemath.GrowingPerpetuity(0.08, 0.03, 100)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.2f\n", v)
}

func ex21() {
	v, err := finitemath.SinkingFundPayment(0.01, 12, 10000, finitemath.WhenEnd)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.2f\n", v)
}

func ex22() {
	s, err := finitemath.NewSchedule(0.01, 3, 1000.0)
	if err != nil {
		fmt.Println(err)
		return
	}
	for p := range s.All() {
		fmt.Printf("%d %.2f %.2f %.2f %.2f\n", p.Number, p.Payment, p.Interest, p.Principal, p.Balance)
	}
}

func ex23() {
	v, err := finitemath.BalanceAfter(0.01, 12, 1000, 6)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.2f\n", v)
}

func ex24() {
	v, err := finitemath.TotalInterest(0.01, 12, 1000)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.2f\n", v)
}

func ex25() {
	v, err := finitemath.TotalPaid(0.01, 12, 1000)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.2f\n", v)
}

func ex26() {
	v, err := finitemath.StraightLine(10000, 1000, 9)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.2f\n", v)
}

func ex27() {
	v, err := finitemath.DecliningBalance(10000, 1000, 5, 1)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.2f\n", v)
}

func ex28() {
	v, err := finitemath.DoubleDecliningBalance(10000, 1000, 5, 1)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.2f\n", v)
}

func ex29() {
	v, err := finitemath.SumOfYearsDigits(10000, 1000, 5, 1)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.2f\n", v)
}

func ex30() {
	a := []float64{1, 2, 3, 4}
	b := []float64{5, 6, 7, 8}
	out := make([]float64, 4)
	err := finitemath.Add(2, 2, a, b, out)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.4f\n", out)
}

func ex31() {
	a := []float64{1, 2, 3, 4}
	b := []float64{5, 6, 7, 8}
	out := make([]float64, 4)
	err := finitemath.Multiply(2, 2, 2, a, b, out)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.4f\n", out)
}

func ex32() {
	a := []float64{1, 1, 1, 0}
	out := make([]float64, 4)
	work := make([]float64, 8)
	err := finitemath.Power(2, a, 10, out, work)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.4f\n", out)
}

func ex33() {
	a := []float64{4, 3, 6, 3}
	work := make([]float64, 4)
	v, err := finitemath.Determinant(2, a, work)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.2f\n", v)
}

func ex34() {
	a := []float64{2, 1, 1, 3}
	b := []float64{3, 5}
	x := make([]float64, 2)
	work := make([]float64, 4)
	err := finitemath.Solve(2, a, b, x, work)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.4f\n", x)
}

func ex35() {
	a := []float64{4, 7, 2, 6}
	out := make([]float64, 4)
	work := make([]float64, 4)
	err := finitemath.Inverse(2, a, out, work)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.4f\n", out)
}

func ex36() {
	p := []float64{0.9, 0.1, 0.5, 0.5}
	ok, err := finitemath.IsRowStochastic(2, p, 1e-9)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println(ok)
}

func ex37() {
	p := []float64{0.9, 0.1, 0.5, 0.5}
	start := []float64{1, 0}
	out := make([]float64, 2)
	work := make([]float64, 2)
	err := finitemath.DistributionAfter(2, p, start, 3, out, work)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.4f\n", out)
}

func ex38() {
	p := []float64{0.9, 0.1, 0.5, 0.5}
	out := make([]float64, 2)
	work := make([]float64, 10)
	err := finitemath.StationaryDistribution(2, p, out, work)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.4f\n", out)
}

func ex39() {
	q := []float64{0.5, 0.25, 0.25, 0.5}
	out := make([]float64, 4)
	work := make([]float64, 8)
	err := finitemath.FundamentalMatrix(2, q, out, work)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.4f\n", out)
}

func ex40() {
	q := []float64{0.5, 0.25, 0.25, 0.5}
	out := make([]float64, 2)
	work := make([]float64, 10)
	err := finitemath.ExpectedSteps(2, q, out, work)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.4f\n", out)
}

func ex41() {
	q := []float64{0.5, 0.25, 0.25, 0.5}
	r := []float64{0.25, 0.25}
	out := make([]float64, 2)
	work := make([]float64, 12)
	err := finitemath.AbsorptionProbabilities(2, 1, q, r, out, work)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.4f\n", out)
}

func main() {
	fmt.Println("=== 0")
	ex0()
	fmt.Println("=== 1")
	ex1()
	fmt.Println("=== 2")
	ex2()
	fmt.Println("=== 3")
	ex3()
	fmt.Println("=== 4")
	ex4()
	fmt.Println("=== 5")
	ex5()
	fmt.Println("=== 6")
	ex6()
	fmt.Println("=== 7")
	ex7()
	fmt.Println("=== 8")
	ex8()
	fmt.Println("=== 9")
	ex9()
	fmt.Println("=== 10")
	ex10()
	fmt.Println("=== 11")
	ex11()
	fmt.Println("=== 12")
	ex12()
	fmt.Println("=== 13")
	ex13()
	fmt.Println("=== 14")
	ex14()
	fmt.Println("=== 15")
	ex15()
	fmt.Println("=== 16")
	ex16()
	fmt.Println("=== 17")
	ex17()
	fmt.Println("=== 18")
	ex18()
	fmt.Println("=== 19")
	ex19()
	fmt.Println("=== 20")
	ex20()
	fmt.Println("=== 21")
	ex21()
	fmt.Println("=== 22")
	ex22()
	fmt.Println("=== 23")
	ex23()
	fmt.Println("=== 24")
	ex24()
	fmt.Println("=== 25")
	ex25()
	fmt.Println("=== 26")
	ex26()
	fmt.Println("=== 27")
	ex27()
	fmt.Println("=== 28")
	ex28()
	fmt.Println("=== 29")
	ex29()
	fmt.Println("=== 30")
	ex30()
	fmt.Println("=== 31")
	ex31()
	fmt.Println("=== 32")
	ex32()
	fmt.Println("=== 33")
	ex33()
	fmt.Println("=== 34")
	ex34()
	fmt.Println("=== 35")
	ex35()
	fmt.Println("=== 36")
	ex36()
	fmt.Println("=== 37")
	ex37()
	fmt.Println("=== 38")
	ex38()
	fmt.Println("=== 39")
	ex39()
	fmt.Println("=== 40")
	ex40()
	fmt.Println("=== 41")
	ex41()
}
