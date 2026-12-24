package fluidfittings

import (
	"fmt"
	"io/fs"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

// pageExample is a Go code block of go/README.md and the text block after it.
type pageExample struct {
	label string
	code  string
	want  string
}

func pageExamples(t *testing.T, text string) []pageExample {
	t.Helper()
	pair := regexp.MustCompile("(?s)```go\n(.*?)\n```\n\n```text\n(.*?)\n```")
	head := regexp.MustCompile("(?m)^### `([A-Za-z0-9]+)`$")
	found := pair.FindAllStringSubmatchIndex(text, -1)
	out := make([]pageExample, 0, len(found))
	for n, loc := range found {
		label := fmt.Sprintf("quick start program %d", n+1)
		for _, h := range head.FindAllStringSubmatchIndex(text[:loc[0]], -1) {
			label = text[h[2]:h[3]]
		}
		out = append(out, pageExample{label, text[loc[2]:loc[3]], text[loc[4]:loc[5]]})
	}
	return out
}

func runPageProgram(t *testing.T, dir, source string) string {
	t.Helper()
	root, err := os.Getwd()
	if err != nil {
		t.Fatal(err)
	}
	mod := "module example\n\ngo 1.24\n\nrequire ricemath.com/fluid-fittings v0.0.0\n\n" +
		"repla" + "ce ricemath.com/fluid-fittings => " + root + "\n"
	if writeErr := os.WriteFile(filepath.Join(dir, "go.mod"), []byte(mod), 0o600); writeErr != nil {
		t.Fatal(writeErr)
	}
	if writeErr := os.WriteFile(filepath.Join(dir, "main.go"), []byte(source), 0o600); writeErr != nil {
		t.Fatal(writeErr)
	}
	cmd := exec.Command("go", "run", ".")
	cmd.Dir = dir
	cmd.Env = append(os.Environ(), "CGO_ENABLED=0", "GOWORK=off", "GOFLAGS=-mod=mod")
	got, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("go run failed: %v\n%s", err, got)
	}
	return strings.TrimSuffix(string(got), "\n")
}

// Given the examples of go/README.md, when each one runs, then its output equals the block after it.
func TestPagesExamplesRunAndMatch(t *testing.T) {
	text, err := os.ReadFile("README.md")
	if err != nil {
		t.Fatal(err)
	}
	examples := pageExamples(t, string(text))
	if len(examples) < 40 {
		t.Fatalf("got %d examples, want at least 40", len(examples))
	}
	var body, calls strings.Builder
	var snippets []pageExample
	for _, ex := range examples {
		if strings.HasPrefix(ex.code, "package main") {
			if got := runPageProgram(t, t.TempDir(), ex.code+"\n"); got != ex.want {
				t.Errorf("%s: got %q, want %q", ex.label, got, ex.want)
			}
			continue
		}
		fmt.Fprintf(&body, "func ex%d() {\n%s\n}\n\n", len(snippets), ex.code)
		fmt.Fprintf(&calls, "\tfmt.Println(\"== %d\")\n\tex%d()\n", len(snippets), len(snippets))
		snippets = append(snippets, ex)
	}
	source := "package main\n\nimport (\n\t\"fmt\"\n\n\tfluidfittings \"ricemath.com/fluid-fittings\"\n)\n\n" +
		body.String() + "func main() {\n" + calls.String() + "}\n"
	got := runPageProgram(t, t.TempDir(), source)
	for i, part := range strings.Split(got, "== ")[1:] {
		_, output, _ := strings.Cut(part, "\n")
		if want := snippets[i].want; strings.TrimSuffix(output, "\n") != want {
			t.Errorf("%s: got %q, want %q", snippets[i].label, output, want)
		}
	}
}

// Given the page, when its headers are read, then every public function has its own section.
func TestPagesHaveASectionForEachFunction(t *testing.T) {
	text, err := os.ReadFile("README.md")
	if err != nil {
		t.Fatal(err)
	}
	for _, ex := range pageExamples(t, string(text)) {
		if ex.label == "" {
			t.Error("an example has no label")
		}
	}
	for name := range goDocsExports(t) {
		if !strings.Contains(string(text), "### `"+name+"`\n") {
			t.Errorf("go/README.md: no section for %s", name)
		}
	}
}

// uncertaintyHelpers are the generic helpers of the uncertain types. They are not calculation
// functions and have no section of their own.
var uncertaintyHelpers = map[string]bool{
	"NewMeasured": true, "Exact": true, "Outputs": true, "Propagate": true, "PropagateSeams": true,
}

// goDocsExports returns the exported generic calculation functions of the package. The U and
// Propagate forms of each function are described on the uncertainty page, not in a section each.
func goDocsExports(t *testing.T) map[string]bool {
	t.Helper()
	files, err := filepath.Glob("*.go")
	if err != nil {
		t.Fatal(err)
	}
	pattern := regexp.MustCompile(`(?m)^func ([A-Z][A-Za-z0-9]*)\[T Float\]`)
	out := map[string]bool{}
	for _, file := range files {
		if strings.HasSuffix(file, "_test.go") {
			continue
		}
		data, err := fs.ReadFile(os.DirFS("."), file)
		if err != nil {
			t.Fatal(err)
		}
		for _, m := range pattern.FindAllStringSubmatch(string(data), -1) {
			if !uncertaintyHelpers[m[1]] && !strings.HasSuffix(m[1], "Propagate") && !strings.HasSuffix(m[1], "U") {
				out[m[1]] = true
			}
		}
	}
	if len(out) != 38 {
		t.Fatalf("got %d exported functions, want 38", len(out))
	}
	return out
}
