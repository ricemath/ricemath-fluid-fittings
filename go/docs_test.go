package fluidfittings

import (
	"go/doc"
	"go/parser"
	"go/token"
	"os"
	"reflect"
	"runtime"
	"strings"
	"testing"
)

func readGoDoc(t *testing.T) string {
	t.Helper()
	data, err := os.ReadFile("../docs/go.md")
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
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
