package finitemath

func absorbingDimensions(t, factor, extra int) (size, workspace int, err error) {
	if err := checkDim("t", t); err != nil {
		return 0, 0, err
	}
	size, err = dimLen("t", t, t)
	if err != nil {
		return 0, 0, err
	}
	w, err := chainWorkspace("t", size, factor, extra)
	return size, w, err
}

func identityMinus[T Float](t int, q, matrix []T) error {
	for i := range t {
		for j := range t {
			identity := T(0)
			if i == j {
				identity = 1
			}
			v, err := value(identity - q[i*t+j])
			if err != nil {
				return err
			}
			matrix[i*t+j] = v
		}
	}
	return nil
}

// FundamentalMatrix sets out = (I-Q)^-1. q and out have length t*t;
// work has length 2*t*t. t >= 1 and q must be finite.
// Slices must not overlap; initial buffers are ignored. A small pivot returns
// ErrSingular; arithmetic errors may partially write buffers.
func FundamentalMatrix[T Float](t int, q, out, work []T) error {
	size, w, err := absorbingDimensions(t, 2, 0)
	if err != nil {
		return err
	}
	if err := checkLens(namedLen[T]{"q", q, size, true}, namedLen[T]{"out", out, size, false}, namedLen[T]{"work", work, w, false}); err != nil {
		return err
	}
	matrix, scratch := work[:size], work[size:]
	if err := identityMinus(t, q, matrix); err != nil {
		return err
	}
	return Inverse(t, matrix, out, scratch)
}

// ExpectedSteps solves (I-Q)*out=1. q has length t*t, out t,
// work 2*t*t+t. t >= 1 and q must be finite.
// Slices must not overlap; initial buffers are ignored. A small pivot returns
// ErrSingular; arithmetic errors may partially write buffers.
func ExpectedSteps[T Float](t int, q, out, work []T) error {
	size, w, err := absorbingDimensions(t, 2, t)
	if err != nil {
		return err
	}
	if err := checkLens(namedLen[T]{"q", q, size, true}, namedLen[T]{"out", out, t, false}, namedLen[T]{"work", work, w, false}); err != nil {
		return err
	}
	matrix, scratch, ones := work[:size], work[size:2*size], work[2*size:]
	if err := identityMinus(t, q, matrix); err != nil {
		return err
	}
	for i := range ones {
		ones[i] = 1
	}
	return Solve(t, matrix, ones, out, scratch)
}

// AbsorptionProbabilities sets out = (I-Q)^-1*R. q has length t*t,
// r and out t*a, work 3*t*t. t,a >= 1; q and r must be finite.
// Slices must not overlap; initial buffers are ignored. A small pivot returns
// ErrSingular; arithmetic errors may partially write buffers.
func AbsorptionProbabilities[T Float](t, a int, q, r, out, work []T) error {
	if err := checkDims([]string{"t", "a"}, t, a); err != nil {
		return err
	}
	size, w, err := absorbingDimensions(t, 3, 0)
	if err != nil {
		return err
	}
	output, err := dimLen("a", t, a)
	if err != nil {
		return err
	}
	if err := checkLens(namedLen[T]{"q", q, size, true}, namedLen[T]{"r", r, output, true}, namedLen[T]{"out", out, output, false}, namedLen[T]{"work", work, w, false}); err != nil {
		return err
	}
	inverse, scratch := work[:size], work[size:]
	if err := FundamentalMatrix(t, q, inverse, scratch); err != nil {
		return err
	}
	return product(t, t, a, inverse, r, out)
}
