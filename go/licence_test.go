package finitemath

import (
	"bytes"
	"os"
	"path/filepath"
	"testing"
)

var licenceNames = []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"}

// TestLicenceFilesPresent checks that each licence file is in the module folder and is not empty.
func TestLicenceFilesPresent(t *testing.T) {
	for _, name := range licenceNames {
		b, err := os.ReadFile(filepath.Clean(name))
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if len(b) == 0 {
			t.Errorf("%s: file is empty", name)
		}
	}
}

// TestLicenceFilesEqualRoot checks that each copy is equal to the root file.
func TestLicenceFilesEqualRoot(t *testing.T) {
	for _, name := range licenceNames {
		t.Run(name, func(t *testing.T) {
			root := repoFile(t, name)
			got, err := os.ReadFile(filepath.Clean(name))
			if err != nil {
				t.Fatalf("%s: %v", name, err)
			}
			if !bytes.Equal(got, root) {
				t.Errorf("%s: differs from the root file", name)
			}
		})
	}
}
