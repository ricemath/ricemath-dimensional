package dimensional

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

// exampleBlock is a go block of README.md and the text block that follows it.
type exampleBlock struct {
	code, want string
	line       int
}

func readmeExamples(t *testing.T) []exampleBlock {
	t.Helper()
	lines := strings.Split(readGoFile(t, "README.md"), "\n")
	type fence struct {
		language, text string
		line           int
	}
	var fences []fence
	for i := 0; i < len(lines); i++ {
		if !strings.HasPrefix(lines[i], "```") {
			continue
		}
		start := i + 1
		i++
		for i < len(lines) && lines[i] != "```" {
			i++
		}
		fences = append(fences, fence{strings.TrimPrefix(lines[start-1], "```"), strings.Join(lines[start:i], "\n") + "\n", start + 1})
	}
	var result []exampleBlock
	for i := 0; i+1 < len(fences); i++ {
		if fences[i].language == "go" && fences[i+1].language == "text" {
			result = append(result, exampleBlock{fences[i].text, fences[i+1].text, fences[i].line})
		}
	}
	return result
}

func runGoSource(t *testing.T, dir, source string) string {
	t.Helper()
	if err := os.WriteFile(filepath.Join(dir, "main.go"), []byte(source), 0o600); err != nil {
		t.Fatal(err)
	}
	command := exec.Command("go", "run", ".")
	command.Dir = dir
	command.Env = append(os.Environ(), "GOPROXY=off", "GOWORK="+filepath.Join(dir, "go.work"))
	output, err := command.CombinedOutput()
	if err != nil {
		t.Fatalf("go run failed: %v\n%s\n%s", err, source, output)
	}
	return string(output)
}

// Given the README examples, when each runs, then its printed output equals the text block after it.
func TestReadmeExamplesRun(t *testing.T) {
	absolute, err := filepath.Abs(".")
	if err != nil {
		t.Fatal(err)
	}
	dir := t.TempDir()
	module := "module ex\n\ngo 1.24\n\nrequire ricemath.com/dimensional v0.0.0\n"
	work := "go 1.24\n\nuse (\n\t.\n\t" + absolute + "\n)\n"
	if err := os.WriteFile(filepath.Join(dir, "go.work"), []byte(work), 0o600); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(dir, "go.mod"), []byte(module), 0o600); err != nil {
		t.Fatal(err)
	}
	examples := readmeExamples(t)
	if len(examples) < 50 {
		t.Fatalf("README.md: got %d examples, want one for each function", len(examples))
	}
	var snippets []exampleBlock
	for _, example := range examples {
		if strings.Contains(example.code, "package main") {
			if got := runGoSource(t, dir, example.code); got != example.want {
				t.Errorf("README.md line %d: got %q, want %q", example.line, got, example.want)
			}
			continue
		}
		snippets = append(snippets, example)
	}
	var program strings.Builder
	program.WriteString("package main\n\nimport (\n\t\"errors\"\n\t\"fmt\"\n\n\tdimensional \"ricemath.com/dimensional\"\n)\n\n")
	program.WriteString("var _ = errors.New\nvar _ = fmt.Sprint\nvar _ = dimensional.Version\n\n")
	for i, snippet := range snippets {
		fmt.Fprintf(&program, "func ex%d() {\n\t%s\n}\n\n", i, strings.ReplaceAll(strings.TrimSpace(snippet.code), "\n", "\n\t"))
	}
	program.WriteString("func main() {\n")
	for i := range snippets {
		fmt.Fprintf(&program, "\tfmt.Println(\"@@%d\")\n\tex%d()\n", i, i)
	}
	program.WriteString("}\n")
	parts := regexp.MustCompile(`(?m)^@@(\d+)\n`).Split(runGoSource(t, dir, program.String()), -1)
	if len(parts) != len(snippets)+1 {
		t.Fatalf("got %d outputs, want %d", len(parts)-1, len(snippets))
	}
	for i, snippet := range snippets {
		if parts[i+1] != snippet.want {
			t.Errorf("README.md line %d: got %q, want %q", snippet.line, parts[i+1], snippet.want)
		}
	}
}

// Given the README, when read, then each function has its own section with the fixed fields.
func TestReadmeFunctionSections(t *testing.T) {
	text := readGoFile(t, "README.md")
	body := strings.SplitN(text, "\n## Technical notes\n", 2)[0]
	count := 0
	for _, block := range strings.Split(body, "\n### `")[1:] {
		count++
		name, _, _ := strings.Cut(block, "`")
		for _, field := range []string{"**In plain words:**", "**Call:**", "**Inputs:**", "**Result:**", "**Errors:**", "**Example:**", "**Method:**"} {
			if !strings.Contains(block, field) {
				t.Errorf("README.md: section %s lacks %s", name, field)
			}
		}
	}
	if count < 50 {
		t.Fatalf("README.md: got %d function sections", count)
	}
}
