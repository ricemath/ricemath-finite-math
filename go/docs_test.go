package finitemath

import (
	"go/ast"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

const outputMarker = "<!-- expected output of go/example_test.go -->"

// readText reads a file named from the repository root, one level above go/.
func readText(t *testing.T, name string) string {
	t.Helper()
	data, err := fs.ReadFile(os.DirFS(".."), name)
	if err != nil {
		t.Fatal(err)
	}
	return strings.ReplaceAll(string(data), "\r\n", "\n")
}

// fenced returns the bodies of the code blocks of doc that open with ```lang.
func fenced(doc, lang string) []string {
	var blocks []string
	parts := strings.Split(doc, "\n```"+lang+"\n")
	for _, part := range parts[1:] {
		body, _, found := strings.Cut(part, "\n```")
		if found {
			blocks = append(blocks, body+"\n")
		}
	}
	return blocks
}

// exampleParts returns the marked code, without its indentation, and the output
// lines of each example that has a marked part.
func exampleParts(source string) (code, output []string) {
	var part strings.Builder
	marked, inOutput, hasPart := false, false, false
	for _, line := range strings.Split(source, "\n") {
		text := strings.TrimSpace(line)
		switch {
		case text == "// docs:start":
			marked, hasPart = true, true
			part.Reset()
		case text == "// docs:end":
			marked = false
			code = append(code, part.String())
		case marked:
			part.WriteString(strings.TrimPrefix(line, "\t") + "\n")
		case text == "// Output:":
			inOutput = hasPart
		case line == "}":
			inOutput, hasPart = false, false
		case inOutput:
			output = append(output, strings.TrimPrefix(strings.TrimPrefix(text, "//"), " "))
		}
	}
	return code, output
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := readText(t, "docs/go.md")
	code, output := exampleParts(readText(t, "go/example_test.go"))
	if len(code) != 2 || len(output) == 0 {
		t.Fatalf("example_test.go: %d marked parts and %d output lines", len(code), len(output))
	}
	blocks := fenced(doc, "go")
	for _, part := range code {
		found := false
		for _, block := range blocks {
			found = found || strings.Contains(block, part)
		}
		if !found {
			t.Errorf("no go block of docs/go.md holds:\n%s", part)
		}
	}
	_, after, found := strings.Cut(doc, outputMarker)
	texts := fenced(after, "text")
	if !found || len(texts) == 0 {
		t.Fatalf("docs/go.md has no text block after %s", outputMarker)
	}
	got := strings.Split(strings.TrimSuffix(texts[0], "\n"), "\n")
	for i := range max(len(got), len(output)) {
		var inDoc, inExample string
		if i < len(got) {
			inDoc = got[i]
		}
		if i < len(output) {
			inExample = output[i]
		}
		if inDoc != inExample {
			t.Fatalf("output line %d: docs/go.md has %q, example_test.go has %q", i+1, inDoc, inExample)
		}
	}
}

// exportedFunctions returns the names of the exported functions, not methods.
func exportedFunctions(t *testing.T) []string {
	t.Helper()
	files, err := filepath.Glob("*.go")
	if err != nil {
		t.Fatal(err)
	}
	var names []string
	for _, file := range files {
		if strings.HasSuffix(file, "_test.go") {
			continue
		}
		parsed, err := parser.ParseFile(token.NewFileSet(), file, nil, 0)
		if err != nil {
			t.Fatal(err)
		}
		for _, decl := range parsed.Decls {
			if f, ok := decl.(*ast.FuncDecl); ok && f.Recv == nil && f.Name.IsExported() {
				names = append(names, f.Name.Name)
			}
		}
	}
	return names
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := readText(t, "docs/go.md")
	names := exportedFunctions(t)
	if len(names) != 42 {
		t.Fatalf("the package has %d exported functions, want 42: %v", len(names), names)
	}
	for _, name := range names {
		if !strings.Contains(doc, "`"+name+"`") {
			t.Errorf("docs/go.md does not name `%s`", name)
		}
	}
}
