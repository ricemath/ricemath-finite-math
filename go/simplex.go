package finitemath

import (
	"math"
	"math/big"
)

// MaxLPDim is the largest number of rows or variables of a linear program.
const MaxLPDim = 64

const lpPivotLimit = 200_000

// i128 limits: a fraction part that does not fit in 127 bits is an overflow, as in the Rust crate.
const i128Bits = 127

func lpOverflow() error { return &NoValueError{Reason: "exact fraction overflow"} }

// Frac is an exact fraction in lowest terms with a positive denominator. The zero value is 0.
// A Frac is never changed after it is made.
type Frac struct{ r *big.Rat }

var (
	// FracZero is the fraction 0.
	FracZero = Frac{new(big.Rat)}
	// FracOne is the fraction 1.
	FracOne = Frac{big.NewRat(1, 1)}
)

func (f Frac) rat() *big.Rat {
	if f.r == nil {
		return new(big.Rat)
	}
	return f.r
}

func fitFrac(r *big.Rat) (Frac, error) {
	if r.Num().BitLen() > i128Bits || r.Denom().BitLen() > i128Bits {
		return Frac{}, lpOverflow()
	}
	return Frac{r}, nil
}

// NewFrac returns num/den in lowest terms. A zero den is an invalid input.
func NewFrac(num, den int64) (Frac, error) {
	if den == 0 {
		return Frac{}, &InvalidInputError{Name: "den", Reason: "must not be 0"}
	}
	return Frac{big.NewRat(num, den)}, nil
}

// FracFromInt returns the whole number n as a fraction.
func FracFromInt(n int64) Frac { return Frac{new(big.Rat).SetInt64(n)} }

// FracFromFloat64 returns the exact value of x. NaN and infinity are invalid; a value that
// needs more than 127 bits is a NoValueError.
func FracFromFloat64(x float64) (Frac, error) {
	if math.IsNaN(x) || math.IsInf(x, 0) {
		return Frac{}, &InvalidInputError{Name: "x", Reason: "must be finite"}
	}
	r := new(big.Rat)
	r.SetFloat64(x)
	return fitFrac(r)
}

// Num returns the numerator (a new value).
func (f Frac) Num() *big.Int { return new(big.Int).Set(f.rat().Num()) }

// Den returns the denominator (a new value).
func (f Frac) Den() *big.Int { return new(big.Int).Set(f.rat().Denom()) }

// Float64 returns the nearest float64.
func (f Frac) Float64() float64 {
	v, _ := f.rat().Float64()
	return v
}

// String returns "p/q", or "p" when the denominator is 1.
func (f Frac) String() string {
	r := f.rat()
	if r.IsInt() {
		return r.Num().String()
	}
	return r.Num().String() + "/" + r.Denom().String()
}

// Cmp compares f and o and returns -1, 0 or 1.
func (f Frac) Cmp(o Frac) int { return f.rat().Cmp(o.rat()) }

func (f Frac) sign() int    { return f.rat().Sign() }
func (f Frac) isZero() bool { return f.sign() == 0 }
func (f Frac) neg() Frac    { return Frac{new(big.Rat).Neg(f.rat())} }

func (f Frac) add(o Frac) (Frac, error) { return fitFrac(new(big.Rat).Add(f.rat(), o.rat())) }
func (f Frac) sub(o Frac) (Frac, error) { return fitFrac(new(big.Rat).Sub(f.rat(), o.rat())) }
func (f Frac) mul(o Frac) (Frac, error) { return fitFrac(new(big.Rat).Mul(f.rat(), o.rat())) }
func (f Frac) div(o Frac) (Frac, error) { return fitFrac(new(big.Rat).Quo(f.rat(), o.rat())) }

// Sense is maximize or minimize.
type Sense int

// The two senses.
const (
	Maximize Sense = iota
	Minimize
)

// Relation is the relation of one constraint row.
type Relation int

// The three relations: a_i'x <= b_i, a_i'x >= b_i and a_i'x = b_i.
const (
	RelLe Relation = iota
	RelGe
	RelEq
)

// LpStatus is the outcome of a solve.
type LpStatus int

// The three outcomes.
const (
	LpOptimal LpStatus = iota
	LpInfeasible
	LpUnbounded
)

// LpResult is the exact result. X and ReducedCost have N entries; Slack, Dual and Basis have M.
// For LpInfeasible and LpUnbounded only Status and Pivots are meaningful.
type LpResult struct {
	Status            LpStatus
	N, M              int
	X                 []Frac
	Objective         Frac
	Slack             []Frac
	Dual              []Frac
	ReducedCost       []Frac
	Basis             []int
	Pivots            int
	AlternativeOptima bool
}

// LpTableau is a read-only view of the tableau for a teaching tool.
type LpTableau struct {
	core  *lpCore
	phase int
}

// Rows returns the number of constraint rows (the cost row is row Rows()).
func (t LpTableau) Rows() int { return t.core.m }

// Cols returns the number of columns without the right-hand column.
func (t LpTableau) Cols() int { return t.core.cols }

// Phase returns 1 or 2.
func (t LpTableau) Phase() int { return t.phase }

// At returns the cell (i, j), 0 <= i <= Rows() and 0 <= j <= Cols().
func (t LpTableau) At(i, j int) Frac { return t.core.cells[i][j] }

// Basis returns the column of the basic variable of row i.
func (t LpTableau) Basis(i int) int { return t.core.basis[i] }

// LpWorkLen is the number of cells the Rust work slice needs; kept for parity. Go allocates itself.
func LpWorkLen(m, n int) int { return (m+1)*(n+2*m+1) + m }

type lpCore struct {
	cells [][]Frac
	basis []int
	m     int
	cols  int
}

func (c *lpCore) pivot(r, col int) error {
	p := c.cells[r][col]
	for j := 0; j <= c.cols; j++ {
		if v := c.cells[r][j]; !v.isZero() {
			q, err := v.div(p)
			if err != nil {
				return err
			}
			c.cells[r][j] = q
		}
	}
	for i := 0; i <= c.m; i++ {
		f := c.cells[i][col]
		if i == r || f.isZero() {
			continue
		}
		for j := 0; j <= c.cols; j++ {
			pv := c.cells[r][j]
			if pv.isZero() {
				continue
			}
			prod, err := f.mul(pv)
			if err != nil {
				return err
			}
			v, err := c.cells[i][j].sub(prod)
			if err != nil {
				return err
			}
			c.cells[i][j] = v
		}
	}
	c.basis[r] = col
	return nil
}

func (c *lpCore) setCosts(cost func(int) Frac) error {
	for j := 0; j < c.cols; j++ {
		c.cells[c.m][j] = cost(j)
	}
	c.cells[c.m][c.cols] = FracZero
	for i := 0; i < c.m; i++ {
		cb := cost(c.basis[i])
		if cb.isZero() {
			continue
		}
		for j := 0; j <= c.cols; j++ {
			prod, err := cb.mul(c.cells[i][j])
			if err != nil {
				return err
			}
			v, err := c.cells[c.m][j].sub(prod)
			if err != nil {
				return err
			}
			c.cells[c.m][j] = v
		}
	}
	return nil
}

// entering returns the first column below allowed with a negative cost (Bland's rule), or -1.
func (c *lpCore) entering(allowed int) int {
	for j := 0; j < allowed; j++ {
		if c.cells[c.m][j].sign() < 0 {
			return j
		}
	}
	return -1
}

// leaving returns the row of the minimum ratio, ties by the lowest basis column, or -1.
func (c *lpCore) leaving(col int) (int, error) {
	leave := -1
	var best Frac
	for i := 0; i < c.m; i++ {
		a := c.cells[i][col]
		if a.sign() <= 0 {
			continue
		}
		ratio, err := c.cells[i][c.cols].div(a)
		if err != nil {
			return -1, err
		}
		better := leave < 0
		if !better {
			switch ratio.Cmp(best) {
			case -1:
				better = true
			case 0:
				better = c.basis[i] < c.basis[leave]
			}
		}
		if better {
			leave, best = i, ratio
		}
	}
	return leave, nil
}

type lpCallback func(t LpTableau, entering, leaving int)

func (c *lpCore) iterate(allowed, phase int, pivots *int, on lpCallback) (bool, error) {
	for {
		col := c.entering(allowed)
		if col < 0 {
			on(LpTableau{c, phase}, -1, -1)
			return true, nil
		}
		r, err := c.leaving(col)
		if err != nil {
			return false, err
		}
		if r < 0 {
			on(LpTableau{c, phase}, col, -1)
			return false, nil
		}
		on(LpTableau{c, phase}, col, r)
		if *pivots >= lpPivotLimit {
			return false, &NoValueError{Reason: "pivot limit reached"}
		}
		*pivots++
		if err := c.pivot(r, col); err != nil {
			return false, err
		}
	}
}

func lpDot(a, x []Frac) (Frac, error) {
	s := FracZero
	for k := range a {
		if a[k].isZero() || x[k].isZero() {
			continue
		}
		p, err := a[k].mul(x[k])
		if err != nil {
			return Frac{}, err
		}
		if s, err = s.add(p); err != nil {
			return Frac{}, err
		}
	}
	return s, nil
}

func lpStatusOnly(status LpStatus, n, m, pivots int) LpResult {
	r := LpResult{Status: status, N: n, M: m, Pivots: pivots, Objective: FracZero,
		X: make([]Frac, n), Slack: make([]Frac, m), Dual: make([]Frac, m),
		ReducedCost: make([]Frac, n), Basis: make([]int, m)}
	for j := range r.X {
		r.X[j], r.ReducedCost[j] = FracZero, FracZero
	}
	for i := range r.Slack {
		r.Slack[i], r.Dual[i] = FracZero, FracZero
	}
	return r
}

func lpCheckArgs(c, a []Frac, relations []Relation, b []Frac) error {
	n, m := len(c), len(b)
	if n < 1 || n > MaxLPDim {
		return &InvalidInputError{Name: "c", Reason: "needs 1 to 64 variables"}
	}
	if m < 1 || m > MaxLPDim {
		return &InvalidInputError{Name: "b", Reason: "needs 1 to 64 rows"}
	}
	if len(a) != m*n {
		return &LengthMismatchError{Name: "a", Expected: m * n, Found: len(a)}
	}
	if len(relations) != m {
		return &LengthMismatchError{Name: "relations", Expected: m, Found: len(relations)}
	}
	return nil
}

type lpPlan struct {
	flip    []bool
	rel     []Relation
	initCol []int
	art0    int
	cols    int
}

func lpMakePlan(n int, relations []Relation, b []Frac) lpPlan {
	m := len(b)
	p := lpPlan{flip: make([]bool, m), rel: make([]Relation, m), initCol: make([]int, m)}
	ns, na := 0, 0
	for i, r := range relations {
		flip := b[i].sign() < 0
		nr := r
		if flip && r == RelLe {
			nr = RelGe
		} else if flip && r == RelGe {
			nr = RelLe
		}
		p.flip[i], p.rel[i] = flip, nr
		if nr != RelEq {
			ns++
		}
		if nr != RelLe {
			na++
		}
	}
	p.art0 = n + ns
	p.cols = p.art0 + na
	si, ai := n, p.art0
	for i := 0; i < m; i++ {
		switch p.rel[i] {
		case RelLe:
			p.initCol[i] = si
			si++
		case RelGe:
			p.initCol[i] = ai
			si++
			ai++
		default:
			p.initCol[i] = ai
			ai++
		}
	}
	return p
}

func lpFill(core *lpCore, a, b []Frac, p lpPlan, n int) {
	si := n
	for i := 0; i < core.m; i++ {
		for j := 0; j < n; j++ {
			v := a[i*n+j]
			if p.flip[i] {
				v = v.neg()
			}
			core.cells[i][j] = v
		}
		bi := b[i]
		if p.flip[i] {
			bi = bi.neg()
		}
		core.cells[i][p.cols] = bi
		col := p.initCol[i]
		if p.rel[i] == RelEq {
			core.cells[i][col] = FracOne
		} else {
			if col == si {
				core.cells[i][si] = FracOne
			} else {
				core.cells[i][si] = FracOne.neg()
			}
			si++
			if col != si-1 {
				core.cells[i][col] = FracOne
			}
		}
		core.basis[i] = col
	}
}

func lpFinish(core *lpCore, sense Sense, c, a, b []Frac, p lpPlan, pivots int) (LpResult, error) {
	n, m := len(c), len(b)
	maxi := sense == Maximize
	res := lpStatusOnly(LpOptimal, n, m, pivots)
	for i := 0; i < m; i++ {
		bc := core.basis[i]
		res.Basis[i] = bc
		if bc < n {
			res.X[bc] = core.cells[i][core.cols]
		}
	}
	var err error
	if res.Objective, err = lpDot(c, res.X); err != nil {
		return res, err
	}
	for i := 0; i < m; i++ {
		ax, err := lpDot(a[i*n:(i+1)*n], res.X)
		if err != nil {
			return res, err
		}
		if res.Slack[i], err = b[i].sub(ax); err != nil {
			return res, err
		}
		y := core.cells[m][p.initCol[i]].neg()
		if p.flip[i] == maxi {
			res.Dual[i] = y
		} else {
			res.Dual[i] = y.neg()
		}
	}
	for j := 0; j < n; j++ {
		s := FracZero
		for i := 0; i < m; i++ {
			aij, yi := a[i*n+j], res.Dual[i]
			if aij.isZero() || yi.isZero() {
				continue
			}
			prod, err := yi.mul(aij)
			if err != nil {
				return res, err
			}
			if s, err = s.add(prod); err != nil {
				return res, err
			}
		}
		if res.ReducedCost[j], err = c[j].sub(s); err != nil {
			return res, err
		}
	}
	basic := make([]bool, core.cols+1)
	for i := 0; i < m; i++ {
		basic[res.Basis[i]] = true
	}
	for j := 0; j < p.art0; j++ {
		if !basic[j] && core.cells[m][j].isZero() {
			res.AlternativeOptima = true
		}
	}
	return res, nil
}

func lpSolveCore(sense Sense, c, a []Frac, relations []Relation, b []Frac, on lpCallback) (LpResult, error) {
	if err := lpCheckArgs(c, a, relations, b); err != nil {
		return LpResult{}, err
	}
	n, m := len(c), len(b)
	p := lpMakePlan(n, relations, b)
	core := &lpCore{m: m, cols: p.cols, basis: make([]int, m), cells: make([][]Frac, m+1)}
	for i := range core.cells {
		core.cells[i] = make([]Frac, p.cols+1)
		for j := range core.cells[i] {
			core.cells[i][j] = FracZero
		}
	}
	lpFill(core, a, b, p, n)
	pivots := 0
	if p.cols > p.art0 {
		art0 := p.art0
		if err := core.setCosts(func(j int) Frac {
			if j >= art0 {
				return FracOne
			}
			return FracZero
		}); err != nil {
			return LpResult{}, err
		}
		if _, err := core.iterate(p.cols, 1, &pivots, on); err != nil {
			return LpResult{}, err
		}
		if core.cells[m][p.cols].sign() != 0 {
			return lpStatusOnly(LpInfeasible, n, m, pivots), nil
		}
		// Drive artificial variables out of the basis; a row with no real entry is redundant.
		for i := 0; i < m; i++ {
			if core.basis[i] < p.art0 {
				continue
			}
			for j := 0; j < p.art0; j++ {
				if !core.cells[i][j].isZero() {
					on(LpTableau{core, 1}, j, i)
					pivots++
					if err := core.pivot(i, j); err != nil {
						return LpResult{}, err
					}
					break
				}
			}
		}
	}
	maxi := sense == Maximize
	if err := core.setCosts(func(j int) Frac {
		if j >= n {
			return FracZero
		}
		if maxi {
			return c[j].neg()
		}
		return c[j]
	}); err != nil {
		return LpResult{}, err
	}
	ok, err := core.iterate(p.art0, 2, &pivots, on)
	if err != nil {
		return LpResult{}, err
	}
	if !ok {
		return lpStatusOnly(LpUnbounded, n, m, pivots), nil
	}
	return lpFinish(core, sense, c, a, b, p, pivots)
}

// LpSolve solves max or min c'x subject to the rows of a (row-major, m*n), relations and b,
// with x >= 0, in exact fractions. n = len(c) and m = len(b) are 1 to 64.
func LpSolve(sense Sense, c, a []Frac, relations []Relation, b []Frac) (LpResult, error) {
	return lpSolveCore(sense, c, a, relations, b, func(LpTableau, int, int) {})
}

// LpSolveSteps is LpSolve with a callback for each tableau. entering and leaving are column and
// row indexes, or -1 when absent. The call at the end has both at -1. A panic in the callback is
// not caught: it is the caller's code.
func LpSolveSteps(sense Sense, c, a []Frac, relations []Relation, b []Frac,
	onTableau func(t LpTableau, entering, leaving int)) (LpResult, error) {
	return lpSolveCore(sense, c, a, relations, b, onTableau)
}

// LpResultFloat64 is LpResult in float64.
type LpResultFloat64 struct {
	Status            LpStatus
	X                 []float64
	Objective         float64
	Slack             []float64
	Dual              []float64
	ReducedCost       []float64
	Basis             []int
	Pivots            int
	AlternativeOptima bool
}

// LpSolveFloat64 converts each float64 to its exact fraction, solves, and converts back.
// Inputs with few binary digits are safe; others can overflow (a NoValueError).
func LpSolveFloat64(sense Sense, c, a []float64, relations []Relation, b []float64) (LpResultFloat64, error) {
	conv := func(v []float64) ([]Frac, error) {
		out := make([]Frac, len(v))
		for i, x := range v {
			f, err := FracFromFloat64(x)
			if err != nil {
				return nil, err
			}
			out[i] = f
		}
		return out, nil
	}
	cf, err := conv(c)
	if err != nil {
		return LpResultFloat64{}, err
	}
	af, err := conv(a)
	if err != nil {
		return LpResultFloat64{}, err
	}
	bf, err := conv(b)
	if err != nil {
		return LpResultFloat64{}, err
	}
	r, err := LpSolve(sense, cf, af, relations, bf)
	if err != nil {
		return LpResultFloat64{}, err
	}
	fl := func(v []Frac) []float64 {
		out := make([]float64, len(v))
		for i := range v {
			out[i] = v[i].Float64()
		}
		return out
	}
	return LpResultFloat64{Status: r.Status, X: fl(r.X), Objective: r.Objective.Float64(), Slack: fl(r.Slack),
		Dual: fl(r.Dual), ReducedCost: fl(r.ReducedCost), Basis: r.Basis, Pivots: r.Pivots,
		AlternativeOptima: r.AlternativeOptima}, nil
}
