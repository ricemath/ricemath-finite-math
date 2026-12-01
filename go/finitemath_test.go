package finitemath

import (
	"errors"
	"fmt"
	"math"
	"os"
	"regexp"
	"testing"

	"github.com/ricemath/ricemath-finite-math-rust/go/internal/fixture"
)

func TestVersionMatchesCargo(t *testing.T) {
	b, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	m := regexp.MustCompile(`(?m)^version = "([^"]+)"`).FindSubmatch(b)
	if m == nil || string(m[1]) != Version {
		t.Fatalf("Version %q, Cargo.toml %q", Version, m)
	}
}

func wantInvalid(t *testing.T, err error, name, reason string) {
	t.Helper()
	var e *InvalidInputError
	if !errors.As(err, &e) || e.Name != name || e.Reason != reason {
		t.Fatalf("got %v, want %s: %s", err, name, reason)
	}
}

func TestChecks(t *testing.T) {
	inf, nan := math.Inf(1), math.NaN()
	for _, err := range []error{
		checkFinite("x", 1.0), checkRate("x", 0.0), checkNonNegative("x", 0.0),
		checkPositive("x", 1.0), checkCount("x", 2, 1, 3), checkDim("x", 1),
		checkLen("x", []int{1}, 1), checkValues("x", []float64{1}, 1),
	} {
		if err != nil {
			t.Fatal(err)
		}
	}
	wantInvalid(t, checkFinite("x", inf), "x", "must be finite")
	wantInvalid(t, checkRate("r", -1.0), "r", "must be finite and greater than -1")
	wantInvalid(t, checkRate("r", nan), "r", "must be finite and greater than -1")
	wantInvalid(t, checkNonNegative("n", -1.0), "n", "must be finite and at least 0")
	wantInvalid(t, checkPositive("p", 0.0), "p", "must be finite and greater than 0")
	wantInvalid(t, checkCount("c", 4, 1, 3), "c", "is outside its range")
	wantInvalid(t, checkDim("d", 0), "d", "must be at least 1")
	wantInvalid(t, checkValues("v", []float32{}, 1), "v", "has too few values")
	wantInvalid(t, checkValues("v", []float64{1, inf}, 1), "v", "must hold only finite values")
	var lm *LengthMismatchError
	err := checkLen("out", []int{1, 2}, 3)
	if !errors.As(err, &lm) || lm.Name != "out" || lm.Expected != 3 || lm.Found != 2 {
		t.Fatalf("got %v", err)
	}
}

func TestValue(t *testing.T) {
	if _, err := value(math.Inf(1)); !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
	if v, err := value(float32(2)); err != nil || v != 2 {
		t.Fatal(v, err)
	}
}

func TestEpsilon(t *testing.T) {
	if epsilon[float64]() != 0x1p-52 || epsilon[float32]() != 0x1p-23 {
		t.Fatal("epsilon")
	}
}

func TestErrorsIsOnlyOwnSentinel(t *testing.T) {
	sentinels := []error{ErrInvalidInput, ErrLengthMismatch, ErrSingular, ErrNoValue, ErrNoSolution}
	errs := []error{
		&InvalidInputError{"a", "b"}, &LengthMismatchError{"a", 1, 2},
		ErrSingular, &NoValueError{"r"}, &NoSolutionError{"r"},
	}
	for i, e := range errs {
		for j, s := range sentinels {
			if errors.Is(e, s) != (i == j) {
				t.Fatalf("error %d sentinel %d", i, j)
			}
		}
	}
	w := fmt.Errorf("wrap: %w", &LengthMismatchError{"a", 3, 2})
	var lm *LengthMismatchError
	if !errors.Is(w, ErrLengthMismatch) || errors.Is(w, ErrSingular) || !errors.As(w, &lm) || lm.Expected != 3 || lm.Found != 2 {
		t.Fatal("wrapped")
	}
}

func TestErrorTexts(t *testing.T) {
	cases := map[string]error{
		"invalid input rate: must be finite":          &InvalidInputError{"rate", "must be finite"},
		"slice a has length 2, the dimensions need 3": &LengthMismatchError{"a", 3, 2},
		"the matrix is singular":                      ErrSingular,
		"no value: why":                               &NoValueError{"why"},
		"no solution: why":                            &NoSolutionError{"why"},
	}
	for want, e := range cases {
		if e.Error() != want {
			t.Fatalf("got %q want %q", e.Error(), want)
		}
	}
}

func TestWhen(t *testing.T) {
	if WhenBegin.String() != "begin" || WhenEnd.String() != "end" || WhenBegin != 1 || WhenEnd != 0 {
		t.Fatal("when")
	}
}

func TestFixtureReader(t *testing.T) {
	for file, n := range map[string]int{"finite.tsv": 3118, "finite_f32.tsv": 3094} {
		tab, err := fixture.Read("../tests/fixtures/" + file)
		if err != nil {
			t.Fatal(err)
		}
		if len(tab.Rows) != n || len(tab.Columns) != 9 {
			t.Fatalf("%s: %d rows, %d columns", file, len(tab.Rows), len(tab.Columns))
		}
		r := tab.Rows[0]
		if r[tab.Col("function")] != "fv" || r[tab.Col("case")] != "1" || r[tab.Col("when")] != "end" {
			t.Fatalf("%s row 1: %v", file, r)
		}
	}
	if v, ok, err := fixture.Float("-"); v != 0 || ok || err != nil {
		t.Fatal("dash")
	}
	if fs, err := fixture.Floats("1,2.5"); err != nil || len(fs) != 2 || fs[1] != 2.5 {
		t.Fatal(fs, err)
	}
}

func TestTranscendental(t *testing.T) {
	if lnT(float32(1)) != 0 || ln1pT(0.0) != 0 || expT(0.0) != 1 || expm1T(float32(0)) != 0 {
		t.Fatal("transcendental")
	}
}
