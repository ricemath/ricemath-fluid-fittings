package fluidfittings

import (
	"bytes"
	"os"
	"testing"
)

var licenceFiles = []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"}

// TestLicenceFilesPresent checks that each licence file is in the module
// folder and is not empty.
func TestLicenceFilesPresent(t *testing.T) {
	for _, name := range licenceFiles {
		data, err := os.ReadFile(name)
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if len(data) == 0 {
			t.Errorf("%s: empty", name)
		}
	}
}

// TestLicenceFilesEqualRoot checks that each copy equals the root file. It
// skips outside a clone of the repository.
func TestLicenceFilesEqualRoot(t *testing.T) {
	for _, name := range licenceFiles {
		root := repoFile(t, name)
		got, err := os.ReadFile(name)
		if err != nil {
			t.Fatalf("%s: %v", name, err)
		}
		if !bytes.Equal(got, root) {
			t.Errorf("%s: differs from the root file", name)
		}
	}
}
