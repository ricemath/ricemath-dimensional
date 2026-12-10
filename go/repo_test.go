package dimensional

import (
	"io/fs"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"ricemath.com/dimensional/internal/fixture"
)

// repoRoot finds the parent folder of the folder that holds go.mod, going up from the test folder.
func repoRoot() (string, bool) {
	dir, err := os.Getwd()
	if err != nil {
		return "", false
	}
	for {
		if _, err := os.Stat(filepath.Join(dir, "go.mod")); err == nil {
			return filepath.Dir(dir), true
		}
		up := filepath.Dir(dir)
		if up == dir {
			return "", false
		}
		dir = up
	}
}

// repoMissing fails (RICEMATH_REPO_TESTS=1) or skips the test when rel is not in a clone of the repository.
func repoMissing(t *testing.T, rel string) {
	t.Helper()
	if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
		t.Fatalf("%s: missing", rel)
	}
	t.Skipf("%s: not in a clone of the repository", rel)
}

// repoFile reads a file named by a path from the repository root.
func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	root, ok := repoRoot()
	if !ok {
		repoMissing(t, rel)
		return nil
	}
	data, err := os.ReadFile(filepath.Join(root, filepath.FromSlash(rel)))
	if err != nil {
		repoMissing(t, rel)
		return nil
	}
	return data
}

// repoDir opens a folder named by a path from the repository root.
func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	root, ok := repoRoot()
	if !ok {
		repoMissing(t, rel)
		return nil
	}
	path := filepath.Join(root, filepath.FromSlash(rel))
	if info, err := os.Stat(path); err != nil || !info.IsDir() {
		repoMissing(t, rel)
		return nil
	}
	return os.DirFS(path)
}

// repoTable reads a fixture table from a path from the repository root.
func repoTable(t *testing.T, rel string) *fixture.Table {
	t.Helper()
	table, err := fixture.Parse(rel, repoFile(t, rel))
	if err != nil {
		t.Fatal(err)
	}
	return table
}

// repoRows reads the rows of a table of the repository after it checks the columns.
func repoRows(t *testing.T, rel, columns string) [][]string {
	t.Helper()
	table := repoTable(t, rel)
	require(strings.Join(table.Columns, "\t") == columns)
	return table.Rows
}

// TestRepoLayout checks that the source folder of the Rust crate is in the clone.
func TestRepoLayout(t *testing.T) {
	entries, err := fs.ReadDir(repoDir(t, "src"), ".")
	if err != nil {
		t.Fatal(err)
	}
	if len(entries) == 0 {
		t.Fatal("src: no entries")
	}
}
