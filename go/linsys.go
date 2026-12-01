package finitemath

func linDim(n int) (int, error) {
	if err := checkDim("n", n); err != nil {
		return 0, err
	}
	return dimLen("n", n, n)
}

func absT[T Float](v T) T {
	if v < 0 {
		return -v
	}
	return v
}

// eliminate runs partial-pivot elimination on a and applies each row operation to the
// cols right-hand sides in rhs. With singular set it returns ErrSingular for a small
// pivot; without it, it returns the determinant.
func eliminate[T Float](n int, a, rhs []T, cols int, singular bool) (T, error) {
	var largest T
	for _, v := range a {
		if absT(v) > largest {
			largest = absT(v)
		}
	}
	threshold := T(T(float64(n))*epsilon[T]()) * largest
	det := T(1)
	for k := range n {
		pivot := k
		for i := k + 1; i < n; i++ {
			if absT(a[i*n+k]) > absT(a[pivot*n+k]) {
				pivot = i
			}
		}
		p := a[pivot*n+k]
		if singular && absT(p) <= threshold {
			return 0, ErrSingular
		}
		if p == 0 {
			return 0, nil
		}
		if pivot != k {
			for j := range n {
				a[k*n+j], a[pivot*n+j] = a[pivot*n+j], a[k*n+j]
			}
			for j := range cols {
				rhs[k*cols+j], rhs[pivot*cols+j] = rhs[pivot*cols+j], rhs[k*cols+j]
			}
			det = -det
		}
		if !singular {
			det = T(det * p)
		}
		for i := k + 1; i < n; i++ {
			factor := a[i*n+k] / p
			a[i*n+k] = 0
			for j := k + 1; j < n; j++ {
				v, err := value(a[i*n+j] - T(factor*a[k*n+j]))
				if err != nil {
					return 0, err
				}
				a[i*n+j] = v
			}
			for j := range cols {
				v, err := value(rhs[i*cols+j] - T(factor*rhs[k*cols+j]))
				if err != nil {
					return 0, err
				}
				rhs[i*cols+j] = v
			}
		}
	}
	return det, nil
}

func backSubstitute[T Float](n int, a, rhs []T, cols int) error {
	for i := n - 1; i >= 0; i-- {
		for j := range cols {
			v := rhs[i*cols+j]
			for k := i + 1; k < n; k++ {
				v = v - T(a[i*n+k]*rhs[k*cols+j])
			}
			r, err := value(v / a[i*n+i])
			if err != nil {
				return err
			}
			rhs[i*cols+j] = r
		}
	}
	return nil
}

// Determinant returns det(a) for an n by n matrix; work has length n*n.
// An exact zero pivot gives zero; the singularity threshold is not applied.
func Determinant[T Float](n int, a, work []T) (T, error) {
	size, err := linDim(n)
	if err != nil {
		return 0, err
	}
	if err := checkLens(namedLen[T]{"a", a, size}, namedLen[T]{"work", work, size}); err != nil {
		return 0, err
	}
	if err := checkValues("a", a, size); err != nil {
		return 0, err
	}
	copy(work, a)
	d, err := eliminate(n, work, nil, 0, false)
	if err != nil {
		return 0, err
	}
	return value(d)
}

// Solve sets x so that a*x = b; a and work have length n*n, b and x length n.
func Solve[T Float](n int, a, b, x, work []T) error {
	size, err := linDim(n)
	if err != nil {
		return err
	}
	if err := checkLens(namedLen[T]{"a", a, size}, namedLen[T]{"work", work, size}, namedLen[T]{"b", b, n}, namedLen[T]{"x", x, n}); err != nil {
		return err
	}
	if err := checkValues("a", a, size); err != nil {
		return err
	}
	if err := checkValues("b", b, n); err != nil {
		return err
	}
	copy(work, a)
	copy(x, b)
	if _, err := eliminate(n, work, x, 1, true); err != nil {
		return err
	}
	return backSubstitute(n, work, x, 1)
}

// Inverse sets out = a^-1; all slices have length n*n.
func Inverse[T Float](n int, a, out, work []T) error {
	size, err := linDim(n)
	if err != nil {
		return err
	}
	if err := checkLens(namedLen[T]{"a", a, size}, namedLen[T]{"out", out, size}, namedLen[T]{"work", work, size}); err != nil {
		return err
	}
	if err := checkValues("a", a, size); err != nil {
		return err
	}
	copy(work, a)
	clear(out)
	for i := range n {
		out[i*n+i] = 1
	}
	if _, err := eliminate(n, work, out, n, true); err != nil {
		return err
	}
	return backSubstitute(n, work, out, n)
}
