package finitemath

import (
	"go/ast"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

const outputMarker = "<!-- expected output of go/example_test.go -->"

// readText reads a file named from the repository root, one level above go/.
func readText(t *testing.T, name string) string {
	t.Helper()
	data := repoFile(t, name)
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
<<<<<<< HEAD
	if len(names) != 116 {
		t.Fatalf("the package has %d exported functions, want 116: %v", len(names), names)
=======
	if len(names) != 114 {
		t.Fatalf("the package has %d exported functions, want 114: %v", len(names), names)
>>>>>>> 7228704c23501ce79aef553549ce116c714cb0ea
	}
	for _, name := range names {
		if !strings.Contains(doc, "`"+name+"`") {
			t.Errorf("docs/go.md does not name `%s`", name)
		}
	}
}

// goFile reads a file of the module folder, with LF line ends.
func goFile(t *testing.T, name string) string {
	t.Helper()
	data, err := os.ReadFile(name) //nolint:gosec // the name is a constant file of the module folder
	if err != nil {
		t.Fatal(err)
	}
	return strings.ReplaceAll(string(data), "\r\n", "\n")
}

func TestReadmeHasTheSectionsInOrder(t *testing.T) {
	readme := goFile(t, "README.md")
	want := []string{
		"# finitemath, for Go", "**Languages:**",
		"## Install", "## Quick start", "## Functions", "## Errors", "## Number types", "## Accuracy",
		"## Release notes", "## Help", "## Technical notes", "<!-- user-page -->",
	}
	pos := 0
	for _, w := range want {
		i := strings.Index(readme[pos:], w)
		if i < 0 {
			t.Fatalf("README.md has no %q after byte %d", w, pos)
		}
		pos += i + len(w)
	}
}

func TestReadmeHoldsTheFirstExample(t *testing.T) {
	source := goFile(t, "example_test.go")
	first, _, _ := strings.Cut(source, "\n}\n") // the first example only
	code, output := exampleParts(first + "\n}\n")
	if len(code) == 0 || len(output) == 0 {
		t.Fatal("example_test.go has no marked part")
	}
	readme := goFile(t, "README.md")
	goBlocks := fenced(readme, "go")
	if len(goBlocks) == 0 {
		t.Fatal("README.md has no go block")
	}
	var body strings.Builder
	skipImport := false
	for _, line := range strings.Split(goBlocks[0], "\n") {
		switch {
		case line == "package main", line == "func main() {", line == "}":
			continue
		case line == "import (":
			skipImport = true
		case skipImport:
			skipImport = line != ")"
		case strings.HasPrefix(line, "import "):
		default:
			body.WriteString(strings.TrimPrefix(line, "\t") + "\n")
		}
	}
	if strings.TrimSpace(body.String()) != strings.TrimSpace(code[0]) {
		t.Errorf("README.md go block differs from the first example:\n%s\nwant:\n%s", body.String(), code[0])
	}
	_, after, _ := strings.Cut(readme, "\n## Quick start")
	texts := fenced(after, "text")
	if len(texts) == 0 {
		t.Fatal("README.md has no text block")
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
			t.Fatalf("output line %d: README.md has %q, example_test.go has %q", i+1, inDoc, inExample)
		}
	}
}

func TestDocumentLinksAreRelativeOrHTTPS(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)\s]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, m := range link.FindAllStringSubmatch(goFile(t, name), -1) {
			target := m[1]
			if strings.HasPrefix(target, "https://") {
				continue
			}
			target, _, _ = strings.Cut(target, "#")
			if target == "" {
				continue // a link inside the page
			}
			if strings.Contains(target, ":") || strings.HasPrefix(target, "/") || strings.HasPrefix(target, "..") {
				t.Errorf("%s: link %q is not relative to go/ or https", name, m[1])
				continue
			}
			if _, err := os.Stat(target); err != nil {
				t.Errorf("%s: link %q: %v", name, m[1], err)
			}
		}
	}
}

func TestChangelogTopVersionIsVersion(t *testing.T) {
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(goFile(t, "CHANGELOG.md"))
	if m == nil {
		t.Fatal("CHANGELOG.md has no version entry")
	}
	if m[1] != Version {
		t.Errorf("CHANGELOG.md top version is %q, Version is %q", m[1], Version)
	}
	if !strings.Contains(goFile(t, "CHANGELOG.md"), "go/v<version>") {
		t.Error("CHANGELOG.md does not name the tag form go/v<version>")
	}
}

func TestNoFileNamesAReplaceLine(t *testing.T) {
	bad := regexp.MustCompile(`replace\s+ricemath\.com/finite-math|github\.com/ricemath/ricemath-finite-math-rust/go`)
	err := filepath.WalkDir(".", func(path string, d fs.DirEntry, err error) error {
		if err != nil || d.IsDir() || path == "docs_test.go" {
			return err
		}
		data, err := os.ReadFile(path) //nolint:gosec // the path comes from walking the module folder
		if err == nil && bad.Match(data) {
			t.Errorf("%s names a replace line or the old module path", path)
		}
		return err
	})
	if err != nil {
		t.Fatal(err)
	}
}
