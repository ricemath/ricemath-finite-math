package finitemath

import "math/bits"

// dimLen returns rows*cols, or an InvalidInput error named name when it overflows int.
func dimLen(name string, rows, cols int) (int, error) {
	hi, lo := bits.Mul64(uint64(rows), uint64(cols)) //nolint:gosec // both dimensions are at least 1
	if hi != 0 || lo > uint64(^uint(0)>>1) {
		return 0, &InvalidInputError{Name: name, Reason: "dimension product exceeds int"}
	}
	return int(lo), nil
}

type namedLen[T Float] struct {
	name string
	s    []T
	n    int
}

func checkLens[T Float](list ...namedLen[T]) error {
	for _, c := range list {
		if err := checkLen(c.name, c.s, c.n); err != nil {
			return err
		}
	}
	return nil
}

func checkBoth[T Float](an string, a []T, bn string, b []T, al, bl int) error {
	if err := checkValues(an, a, al); err != nil {
		return err
	}
	return checkValues(bn, b, bl)
}

func checkDims(names string, dims ...int) error {
	for i, d := range dims {
		if err := checkDim(names[i:i+1], d); err != nil {
			return err
		}
	}
	return nil
}

// Add sets out = a + b for two rows by cols matrices in row-major order.
// The checks run in this order: dimensions, lengths, finite values of a and b.
func Add[T Float](rows, cols int, a, b, out []T) error {
	if err := checkDim("rows", rows); err != nil {
		return err
	}
	if err := checkDim("cols", cols); err != nil {
		return err
	}
	n, err := dimLen("rows", rows, cols)
	if err != nil {
		return err
	}
	if err := checkLens(namedLen[T]{"a", a, n}, namedLen[T]{"b", b, n}, namedLen[T]{"out", out, n}); err != nil {
		return err
	}
	if err := checkBoth("a", a, "b", b, n, n); err != nil {
		return err
	}
	for i := range out {
		v, err := value(a[i] + b[i])
		if err != nil {
			return err
		}
		out[i] = v
	}
	return nil
}

// Multiply sets out = a * b for an m by k matrix a and a k by p matrix b.
func Multiply[T Float](m, k, p int, a, b, out []T) error {
	if err := checkDims("mkp", m, k, p); err != nil {
		return err
	}
	al, err := dimLen("m", m, k)
	if err != nil {
		return err
	}
	bl, err := dimLen("k", k, p)
	if err != nil {
		return err
	}
	ol, err := dimLen("m", m, p)
	if err != nil {
		return err
	}
	if err := checkLens(namedLen[T]{"a", a, al}, namedLen[T]{"b", b, bl}, namedLen[T]{"out", out, ol}); err != nil {
		return err
	}
	if err := checkBoth("a", a, "b", b, al, bl); err != nil {
		return err
	}
	return product(m, k, p, a, b, out)
}

// product multiplies without checks; the callers have checked dimensions and lengths.
func product[T Float](m, k, p int, a, b, out []T) error {
	for i := range m {
		for j := range p {
			var sum T
			for h := range k {
				sum += T(a[i*k+h] * b[h*p+j])
			}
			v, err := value(sum)
			if err != nil {
				return err
			}
			out[i*p+j] = v
		}
	}
	return nil
}

// Power sets out = a^e by repeated squaring; a^0 is the identity.
// work holds two n*n buffers, so it has length 2*n*n.
func Power[T Float](n int, a []T, e uint32, out, work []T) error {
	if err := checkDim("n", n); err != nil {
		return err
	}
	size, err := dimLen("n", n, n)
	if err != nil {
		return err
	}
	wl, err := dimLen("n", 2, size)
	if err != nil {
		return err
	}
	if err := checkLens(namedLen[T]{"a", a, size}, namedLen[T]{"out", out, size}, namedLen[T]{"work", work, wl}); err != nil {
		return err
	}
	if err := checkValues("a", a, size); err != nil {
		return err
	}
	clear(out)
	for i := range n {
		out[i*n+i] = 1
	}
	base, buffer := work[:size], work[size:]
	copy(base, a)
	for e != 0 {
		if e&1 != 0 {
			if err := product(n, n, n, out, base, buffer); err != nil {
				return err
			}
			copy(out, buffer)
		}
		e >>= 1
		if e != 0 {
			if err := product(n, n, n, base, base, buffer); err != nil {
				return err
			}
			copy(base, buffer)
		}
	}
	return nil
}
