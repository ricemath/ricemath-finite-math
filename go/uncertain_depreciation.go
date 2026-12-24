package finitemath

import "math"

type deprKind int

const (
	deprStraight deprKind = iota
	deprDeclining
	deprDouble
	deprSum
)

var deprForm = uform{[]string{"cost", "salvage"}, []Range{lower(0, true), lower(0, false)}}

func quad(g, u []float64, r [][]float64) float64 {
	v := 0.0
	for i := range g {
		for j := range g {
			v += g[i] * g[j] * u[i] * u[j] * r[i][j]
		}
	}
	return v
}

func decliningGrad(c, s float64, life, period uint32) []float64 {
	l, pm := float64(life), float64(period-1)
	if s <= 0 {
		// Salvage 0 has an infinite slope in salvage unless life is 1.
		ds := math.Inf(-1)
		if life == 1 {
			ds = -1
		}
		dc := 0.0
		if period == 1 {
			dc = 1
		}
		return []float64{dc, ds}
	}
	q := math.Exp(math.Log(s/c) / l)
	qp := math.Pow(q, pm)
	return []float64{qp*(1-q) - (pm*qp*(1-q)-qp*q)/l, c * qp / (l * s) * (pm - (pm+1)*q)}
}

// doubleGrad returns the gradient of the side with the largest variance among
// the near sides, and whether a seam is near. Both seams have step 0.
func doubleGrad(cost, salvage float64, life, period uint32, u []float64, r [][]float64) ([]float64, bool) {
	rate := 2 / float64(life)
	om := 1 - rate
	if rate >= 1 {
		om = 0
	}
	pw := math.Pow(om, float64(period-1))
	b := []float64{pw, -1}
	a := b
	if rate < 1 {
		a = []float64{rate * pw, 0}
	}
	gp, gq := cost*pw*om-salvage, cost*pw-salvage
	sdP := math.Sqrt(math.Max(quad([]float64{pw * om, -1}, u, r), 0))
	sdQ := math.Sqrt(math.Max(quad([]float64{pw, -1}, u, r), 0))
	here := 0
	if gq <= 0 {
		here = 2
	} else if gp < 0 {
		here = 1
	}
	sides := [][]float64{a, b, {0, 0}}
	var near [3]bool
	near[here] = true
	corner := false
	if sdP > 0 && math.Abs(gp) <= 2*sdP {
		near[0], near[1], corner = true, true, true
	}
	if sdQ > 0 && math.Abs(gq) <= 2*sdQ {
		near[1], near[2], corner = true, true, true
	}
	best := sides[here]
	bestVar := quad(best, u, r)
	for i, side := range sides {
		if v := quad(side, u, r); near[i] && v > bestVar {
			best, bestVar = side, v
		}
	}
	return best, corner
}

func deprCore(kind deprKind, life, period uint32, x, sd []float64, corr [][]float64, promise bool) (Propagated, error) {
	return deprForm.run(x, sd, corr, promise, func(x []float64) (float64, error) {
		switch kind {
		case deprStraight:
			return StraightLine(x[0], x[1], life)
		case deprDeclining:
			return DecliningBalance(x[0], x[1], life, period)
		case deprDouble:
			return DoubleDecliningBalance(x[0], x[1], life, period)
		case deprSum:
			return SumOfYearsDigits(x[0], x[1], life, period)
		}
		return SumOfYearsDigits(x[0], x[1], life, period)
	}, func(v, u []float64, r [][]float64) Probe {
		cost, salvage := v[0], v[1]
		corner := ""
		if gap := sdDiff(u, 0, 1, r[0][1]); gap > 0 && cost-salvage <= 2*gap {
			corner = "salvage"
		}
		var grad []float64
		switch kind {
		case deprStraight:
			grad = []float64{1 / float64(life), -1 / float64(life)}
		case deprDeclining:
			grad = decliningGrad(cost, salvage, life, period)
		case deprSum:
			l, p := float64(life), float64(period)
			w := 2 * (l - p + 1) / (l * (l + 1))
			grad = []float64{w, -w}
		case deprDouble:
			g, seam := doubleGrad(cost, salvage, life, period, u, r)
			grad = g
			if seam {
				corner = "salvage"
			}
		default:
			g, seam := doubleGrad(cost, salvage, life, period, u, r)
			grad = g
			if seam {
				corner = "salvage"
			}
		}
		return Probe{Grad: grad, Corner: corner}
	})
}

// StraightLineU is StraightLine with an uncertainty on cost and salvage.
func StraightLineU(cost, salvage Measured, life uint32) (Uncertain, error) {
	x, sd := splitM(cost, salvage)
	return outOf(deprCore(deprStraight, life, 0, x, sd, nil, false))
}

// StraightLinePropagate is StraightLineU with slices (cost, salvage), a correlation matrix and the full gradient.
func StraightLinePropagate(values, stdDevs []float64, corr [][]float64, life uint32) (Propagated, error) {
	return deprCore(deprStraight, life, 0, values, stdDevs, corr, true)
}

// DecliningBalanceU is DecliningBalance with an uncertainty on cost and salvage.
// With salvage 0 and life above 1 the slope in salvage is infinite, so an
// uncertain salvage there is unavailable.
func DecliningBalanceU(cost, salvage Measured, life, period uint32) (Uncertain, error) {
	x, sd := splitM(cost, salvage)
	return outOf(deprCore(deprDeclining, life, period, x, sd, nil, false))
}

// DecliningBalancePropagate is DecliningBalanceU with slices, a correlation matrix and the full gradient.
func DecliningBalancePropagate(values, stdDevs []float64, corr [][]float64, life, period uint32) (Propagated, error) {
	return deprCore(deprDeclining, life, period, values, stdDevs, corr, true)
}

// DoubleDecliningBalanceU is DoubleDecliningBalance with an uncertainty on cost and salvage.
func DoubleDecliningBalanceU(cost, salvage Measured, life, period uint32) (Uncertain, error) {
	x, sd := splitM(cost, salvage)
	return outOf(deprCore(deprDouble, life, period, x, sd, nil, false))
}

// DoubleDecliningBalancePropagate is DoubleDecliningBalanceU with slices, a correlation matrix and the full gradient.
func DoubleDecliningBalancePropagate(values, stdDevs []float64, corr [][]float64, life, period uint32) (Propagated, error) {
	return deprCore(deprDouble, life, period, values, stdDevs, corr, true)
}

// SumOfYearsDigitsU is SumOfYearsDigits with an uncertainty on cost and salvage.
func SumOfYearsDigitsU(cost, salvage Measured, life, period uint32) (Uncertain, error) {
	x, sd := splitM(cost, salvage)
	return outOf(deprCore(deprSum, life, period, x, sd, nil, false))
}

// SumOfYearsDigitsPropagate is SumOfYearsDigitsU with slices, a correlation matrix and the full gradient.
func SumOfYearsDigitsPropagate(values, stdDevs []float64, corr [][]float64, life, period uint32) (Propagated, error) {
	return deprCore(deprSum, life, period, values, stdDevs, corr, true)
}
