package fluidfittings

import (
	"fmt"
	"go/doc"
	"go/parser"
	"go/token"
	"os"
	"path/filepath"
	"reflect"
	"regexp"
	"runtime"
	"strings"
	"testing"
)

func readGoDoc(t *testing.T) string {
	t.Helper()
	return string(repoFile(t, "docs/go.md"))
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	text := readGoDoc(t)
	source, err := os.ReadFile("example_test.go")
	if err != nil {
		t.Fatal(err)
	}
	fset := token.NewFileSet()
	file, err := parser.ParseFile(fset, "example_test.go", source, parser.ParseComments)
	if err != nil {
		t.Fatal(err)
	}
	outputs := make([]string, 0, 2)
	for _, example := range doc.Examples(file) {
		body := string(source[fset.Position(example.Code.Pos()).Offset:fset.Position(example.Code.End()).Offset])
		_, marked, ok := strings.Cut(body, "// docs:start\n")
		if !ok {
			continue
		}
		code, _, ended := strings.Cut(marked, "\t// docs:end")
		if !ended {
			t.Fatalf("Example%s: missing docs:end", example.Name)
		}
		lines := strings.Split(strings.TrimSuffix(code, "\n"), "\n")
		for i, line := range lines {
			lines[i] = strings.TrimPrefix(line, "\t")
		}
		if !strings.Contains(text, "```go\n"+strings.Join(lines, "\n")+"\n```") {
			t.Errorf("docs/go.md: missing code block for Example%s", example.Name)
		}
		outputs = append(outputs, strings.TrimSuffix(example.Output, "\n"))
	}
	if len(outputs) != 2 {
		t.Fatalf("got %d marked examples, want 2", len(outputs))
	}
	marker := "<!-- expected output of go/example_test.go -->\n```text\n"
	before, after, ok := strings.Cut(text, marker)
	if !ok {
		t.Fatal("docs/go.md: missing expected output block")
	}
	got, _, closed := strings.Cut(after, "\n```")
	if !closed {
		t.Fatal("docs/go.md: unclosed expected output block")
	}
	checkDocOutput(t, got, strings.Join(outputs, "\n"), strings.Count(before+marker, "\n")+1)
}

func checkDocOutput(t *testing.T, got, want string, firstLine int) {
	t.Helper()
	actual, expected := strings.Split(got, "\n"), strings.Split(want, "\n")
	if len(actual) != len(expected) {
		t.Errorf("docs/go.md:%d: output has %d lines, want %d", firstLine, len(actual), len(expected))
	}
	for i := 0; i < min(len(actual), len(expected)); i++ {
		if actual[i] != expected[i] {
			t.Errorf("docs/go.md:%d: got %q, want %q", firstLine+i, actual[i], expected[i])
		}
	}
}

func readLocal(t *testing.T, name string) string {
	t.Helper()
	data, err := os.ReadFile(filepath.Clean(name))
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

func TestReadmeSectionsInOrder(t *testing.T) {
	text := readLocal(t, "README.md")
	pos := 0
	for _, heading := range []string{
		"# fluidfittings, for Go\n", "## Install\n", "## Quick start\n", "## Functions\n", "## Errors\n",
		"## Number types\n", "## Accuracy\n", "## Release notes\n", "## Help\n", "## Technical notes\n",
	} {
		i := strings.Index(text[pos:], heading)
		if i < 0 {
			t.Fatalf("README.md: missing or misplaced section %q", strings.TrimSpace(heading))
		}
		pos += i + len(heading)
	}
	badge := "[![Go Reference](https://pkg.go.dev/badge/ricemath.com/fluid-fittings.svg)](https://pkg.go.dev/ricemath.com/fluid-fittings)"
	if !strings.Contains(text, badge) {
		t.Error("README.md: missing badge")
	}
}

func fenced(text, lang string) (body string, line int) {
	marker := "```" + lang + "\n"
	before, after, ok := strings.Cut(text, marker)
	if !ok {
		return "", 0
	}
	body, _, _ = strings.Cut(after, "```")
	return body, strings.Count(before+marker, "\n") + 1
}

func TestReadmeHoldsTheExample(t *testing.T) {
	text := readLocal(t, "example_test.go")
	fset := token.NewFileSet()
	file, err := parser.ParseFile(fset, "example_test.go", text, parser.ParseComments)
	if err != nil {
		t.Fatal(err)
	}
	var code, output string
	for _, example := range doc.Examples(file) {
		body := text[fset.Position(example.Code.Pos()).Offset:fset.Position(example.Code.End()).Offset]
		_, marked, ok := strings.Cut(body, "// docs:start\n")
		if !ok {
			continue
		}
		code, _, _ = strings.Cut(marked, "\t// docs:end")
		output = strings.TrimSuffix(example.Output, "\n")
		break
	}
	if code == "" {
		t.Fatal("example_test.go: no marked example")
	}
	readme := readLocal(t, "README.md")
	block, _ := fenced(readme, "go")
	_, inMain, ok := strings.Cut(block, "func main() {\n")
	if !ok {
		t.Fatal("README.md: go block has no func main")
	}
	inMain = strings.TrimSuffix(strings.TrimSuffix(inMain, "\n"), "}")
	if inMain != code {
		t.Errorf("README.md: go block differs from the first marked example:\n got %q\nwant %q", inMain, code)
	}
	goEnd := strings.Index(readme, "```go\n") + len("```go\n") + len(block)
	got, line := fenced(readme[goEnd:], "text")
	line += strings.Count(readme[:goEnd], "\n")
	checkReadmeOutput(t, strings.TrimSuffix(got, "\n"), output, line)
}

func readmeOutputDiffs(got, want string, firstLine int) []string {
	var diffs []string
	actual, expected := strings.Split(got, "\n"), strings.Split(want, "\n")
	if len(actual) != len(expected) {
		diffs = append(diffs, fmt.Sprintf("README.md:%d: output has %d lines, want %d", firstLine, len(actual), len(expected)))
	}
	for i := 0; i < min(len(actual), len(expected)); i++ {
		if actual[i] != expected[i] {
			diffs = append(diffs, fmt.Sprintf("README.md:%d: got %q, want %q", firstLine+i, actual[i], expected[i]))
		}
	}
	return diffs
}

func checkReadmeOutput(t *testing.T, got, want string, firstLine int) {
	t.Helper()
	for _, d := range readmeOutputDiffs(got, want, firstLine) {
		t.Error(d)
	}
}

func TestReadmeOutputCheckNamesTheLine(t *testing.T) {
	diffs := readmeOutputDiffs("a\nx", "a\nb", 10)
	if len(diffs) != 1 || !strings.HasPrefix(diffs[0], "README.md:11:") {
		t.Errorf("got %v, want one difference at line 11", diffs)
	}
}

var linkPattern = regexp.MustCompile(`\]\(([^)]+)\)`)

func TestDocLinks(t *testing.T) {
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, m := range linkPattern.FindAllStringSubmatch(readLocal(t, name), -1) {
			target := m[1]
			if strings.HasPrefix(target, "https://") || strings.HasPrefix(target, "#") || strings.Contains(target, " ") || target == "..." {
				continue
			}
			if strings.Contains(target, "://") {
				t.Errorf("%s: link %q must start with https://", name, target)
				continue
			}
			path, _, _ := strings.Cut(target, "#")
			if _, err := os.Stat(path); err != nil {
				t.Errorf("%s: link %q: %v", name, target, err)
			}
		}
	}
}

func TestChangelogTopVersion(t *testing.T) {
	text := readLocal(t, "CHANGELOG.md")
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(text)
	if m == nil {
		t.Fatal("CHANGELOG.md: no version heading")
	}
	if m[1] != Version {
		t.Errorf("CHANGELOG.md: top version %q, want %q", m[1], Version)
	}
	if !strings.Contains(text, "go/v<version>") {
		t.Error("CHANGELOG.md: missing the tag form go/v<version>")
	}
}

func TestNoReplaceLine(t *testing.T) {
	entries, err := os.ReadDir(".")
	if err != nil {
		t.Fatal(err)
	}
	for _, entry := range entries {
		name := entry.Name()
		isText := strings.HasSuffix(name, ".md") || strings.HasSuffix(name, ".go") || name == "go.mod"
		if entry.IsDir() || name == "docs_test.go" || !isText {
			continue
		}
		text := readLocal(t, name)
		if strings.Contains(text, "replace ricemath.com/fluid-fittings") {
			t.Errorf("%s: names replace with the module path", name)
		}
		if strings.Contains(text, "github.com/ricemath/ricemath-fluid-fittings-rust/go") {
			t.Errorf("%s: names the old module path", name)
		}
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	text := readGoDoc(t)
	for rust, function := range rustNames {
		name := runtime.FuncForPC(reflect.ValueOf(function).Pointer()).Name()
		name, _, _ = strings.Cut(name, "[")
		name = name[strings.LastIndex(name, ".")+1:]
		if !strings.Contains(text, "`"+name+"`") {
			t.Errorf("docs/go.md: missing Go function %s (%s)", name, rust)
		}
	}
}
