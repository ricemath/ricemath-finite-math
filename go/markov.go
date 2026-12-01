package finitemath

// IsRowStochastic checks nonnegative entries and row sums within tol of one.
// p has length n*n, n >= 1, and tol is finite and nonnegative.
func IsRowStochastic[T Float](n int, p []T, tol T) (bool, error) {
	size, err := linDim(n)
	if err != nil {
		return false, err
	}
	if err := checkLens(namedLen[T]{"p", p, size, true}); err != nil {
		return false, err
	}
	if err := checkNonNegative("tol", tol); err != nil {
		return false, err
	}
	for i := range n {
		var sum T
		for _, v := range p[i*n : (i+1)*n] {
			if v < 0 {
				return false, nil
			}
			sum += v
		}
		if !isFinite(sum) || absT(sum-1) > tol {
			return false, nil
		}
	}
	return true, nil
}

// DistributionAfter sets out = start*p^steps by repeated vector products.
// p has length n*n; start, out and work have length n. Zero steps copies start.
// Inputs must be finite; output and scratch initial contents are ignored.
// Slices must not overlap. Arithmetic errors may partially write buffers.
func DistributionAfter[T Float](n int, p, start []T, steps uint32, out, work []T) error {
	size, err := linDim(n)
	if err != nil {
		return err
	}
	if err := checkLens(namedLen[T]{"p", p, size, true}, namedLen[T]{"start", start, n, true}, namedLen[T]{"out", out, n, false}, namedLen[T]{"work", work, n, false}); err != nil {
		return err
	}
	copy(out, start)
	for range steps {
		if err := product(1, n, n, out, p, work); err != nil {
			return err
		}
		copy(out, work)
	}
	return nil
}

// chainWorkspace checks size*factor+extra for overflow before slicing work.
func chainWorkspace(name string, size, factor, extra int) (int, error) {
	w, err := dimLen(name, size, factor)
	if err != nil {
		return 0, err
	}
	if extra > int(^uint(0)>>1)-w {
		return 0, &InvalidInputError{Name: name, Reason: "scratch size exceeds int"}
	}
	return w + extra, nil
}

// StationaryDistribution solves (p^T-I)*out=0 with the last row replaced by
// sum(out)=1. p has length n*n, out n, work 2*n*n+n. Regularity is not checked.
// Inputs must be finite; slices must not overlap. Initial buffers are ignored.
// A small pivot returns ErrSingular; arithmetic errors may partially write buffers.
func StationaryDistribution[T Float](n int, p, out, work []T) error {
	size, err := linDim(n)
	if err != nil {
		return err
	}
	w, err := chainWorkspace("n", size, 2, n)
	if err != nil {
		return err
	}
	if err := checkLens(namedLen[T]{"p", p, size, true}, namedLen[T]{"out", out, n, false}, namedLen[T]{"work", work, w, false}); err != nil {
		return err
	}
	a, rhs, scratch := work[:size], work[size:size+n], work[size+n:]
	for i := range n {
		for j := range n {
			if i == n-1 {
				a[i*n+j] = 1
				continue
			}
			identity := T(0)
			if i == j {
				identity = 1
			}
			v, err := value(p[j*n+i] - identity)
			if err != nil {
				return err
			}
			a[i*n+j] = v
		}
	}
	clear(rhs)
	rhs[n-1] = 1
	return Solve(n, a, rhs, out, scratch)
}
