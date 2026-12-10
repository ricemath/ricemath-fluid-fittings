package fluidfittings

import (
	"io/fs"
	"os"
	"path/filepath"
	"testing"
)

// repoRoot is the parent folder of the module folder go/. The tests run in go/.
const repoRoot = ".."

// repoPath returns the path of a file or folder of the repository, relative to
// the repository root. A missing path is a fault when RICEMATH_REPO_TESTS is 1
// and a skip otherwise (a copy of go/ has no repository around it).
func repoPath(t testing.TB, rel string) string {
	t.Helper()
	path := filepath.Join(repoRoot, filepath.FromSlash(rel))
	if _, err := os.Stat(path); err != nil {
		if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
			t.Fatalf("%s: missing: %v", rel, err)
		}
		t.Skipf("%s: not in a clone of the repository", rel)
	}
	return path
}

// repoFile reads a file of the repository, relative to the repository root.
func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	data, err := os.ReadFile(repoPath(t, rel))
	if err != nil {
		t.Fatalf("%s: %v", rel, err)
	}
	return data
}

// repoDir opens a folder of the repository, relative to the repository root.
func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	return os.DirFS(repoPath(t, rel))
}
