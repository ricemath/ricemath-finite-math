package finitemath

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

// pageExample is a go block of go/README.md and the text block that follows it.
type pageExample struct{ code, want string }

var pageExamplePattern = regexp.MustCompile("(?s)```go\n(.*?)```\n\n```text\n(.*?)```")

// runPageProgram runs one program in a folder of testdata and returns its output.
func runPageProgram(t *testing.T, source string) string {
	t.Helper()
	dir, err := os.MkdirTemp("testdata", "pageexample")
	if err != nil {
		t.Fatal(err)
	}
	defer func() {
		if cleanupErr := os.RemoveAll(dir); cleanupErr != nil {
			t.Errorf("remove page example directory: %v", cleanupErr)
		}
	}()
	if err = os.WriteFile(filepath.Join(dir, "main.go"), []byte(source), 0o600); err != nil {
		t.Fatal(err)
	}
	out, err := exec.Command("go", "run", "./"+filepath.ToSlash(dir)).CombinedOutput() //nolint:gosec // the arguments are constants and a temporary folder
	if err != nil {
		t.Fatalf("go run: %v\n%s", err, out)
	}
	return string(out)
}

func TestReadmeExamplesPrintTheTextBlocks(t *testing.T) {
	var full, bodies []pageExample
	for _, m := range pageExamplePattern.FindAllStringSubmatch(readText(t, "go/README.md"), -1) {
		if strings.HasPrefix(m[1], "package main") {
			full = append(full, pageExample{m[1], m[2]})
		} else {
			bodies = append(bodies, pageExample{m[1], m[2]})
		}
	}
	if len(full) != 2 || len(bodies) != 42 {
		t.Fatalf("README.md has %d programs and %d function examples, want 2 and 42", len(full), len(bodies))
	}
	for i, p := range full {
		if got := runPageProgram(t, p.code); got != p.want {
			t.Errorf("program %d prints:\n%s\nthe page shows:\n%s", i+1, got, p.want)
		}
	}
	// Each function example is the body of one function of a single program, so that one build runs them all.
	var src strings.Builder
	src.WriteString("package main\n\nimport (\n\t\"errors\"\n\t\"fmt\"\n\n\tfinitemath \"ricemath.com/finite-math\"\n)\n\nvar _ = errors.Is\n\n")
	for i, b := range bodies {
		fmt.Fprintf(&src, "func ex%d() {\n%s}\n\n", i, b.code)
	}
	src.WriteString("func main() {\n")
	for i := range bodies {
		fmt.Fprintf(&src, "\tfmt.Println(\"=== %d\")\n\tex%d()\n", i, i)
	}
	src.WriteString("}\n")
	parts := regexp.MustCompile(`(?m)^=== \d+\n`).Split(runPageProgram(t, src.String()), -1)[1:]
	if len(parts) != len(bodies) {
		t.Fatalf("the program printed %d parts, want %d", len(parts), len(bodies))
	}
	for i, b := range bodies {
		if parts[i] != b.want {
			t.Errorf("function example %d prints:\n%s\nthe page shows:\n%s", i+1, parts[i], b.want)
		}
	}
}
