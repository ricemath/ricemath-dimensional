package dimensional

import (
	"go/ast"
	"go/doc"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

type documentBlock struct {
	text string
	line int
}

func documentBlocks(text, language string) []documentBlock {
	var blocks []documentBlock
	lines := strings.Split(text, "\n")
	for i := 0; i < len(lines); i++ {
		if lines[i] != "```"+language {
			continue
		}
		start := i + 1
		i++
		for i < len(lines) && lines[i] != "```" {
			i++
		}
		blocks = append(blocks, documentBlock{strings.Join(lines[start:i], "\n") + "\n", start + 1})
	}
	return blocks
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	guide := string(repoFile(t, "docs/go.md"))
	data := must(os.ReadFile("example_test.go"))
	fset := token.NewFileSet()
	file := must(parser.ParseFile(fset, "example_test.go", data, parser.ParseComments))
	outputs := make(map[string]string)
	for _, example := range doc.Examples(file) {
		outputs["Example"+example.Name] = example.Output
	}
	var expected strings.Builder
	marked := 0
	for _, declaration := range file.Decls {
		function, ok := declaration.(*ast.FuncDecl)
		if !ok {
			continue
		}
		body := string(data[fset.Position(function.Pos()).Offset:fset.Position(function.End()).Offset])
		_, code, found := strings.Cut(body, "// docs:start\n")
		if !found {
			continue
		}
		code, _, found = strings.Cut(code, "// docs:end")
		if !found {
			t.Fatalf("%s: missing docs:end", function.Name.Name)
		}
		lines := strings.Split(strings.TrimSpace(code), "\n")
		for i := range lines {
			lines[i] = strings.TrimPrefix(lines[i], "\t")
		}
		want := strings.Join(lines, "\n") + "\n"
		matched := false
		for _, block := range documentBlocks(guide, "go") {
			matched = matched || block.text == want
		}
		if !matched {
			t.Errorf("docs/go.md: missing Go block for %s:\n%s", function.Name.Name, want)
		}
		expected.WriteString(outputs[function.Name.Name])
		marked++
	}
	if marked != 2 {
		t.Fatalf("marked examples: got %d, want 2", marked)
	}
	checkDocumentOutput(t, guide, expected.String())
}

func checkDocumentOutput(t *testing.T, guide, expected string) {
	t.Helper()
	const marker = "<!-- expected output of go/example_test.go -->\n"
	before, after, found := strings.Cut(guide, marker)
	if !found {
		t.Fatal("docs/go.md: missing expected output marker")
	}
	blocks := documentBlocks(after, "text")
	if len(blocks) != 1 || !strings.HasPrefix(after, "```text\n") {
		t.Fatal("docs/go.md: expected one text block immediately after output marker")
	}
	want, got := strings.Split(expected, "\n"), strings.Split(blocks[0].text, "\n")
	for i := 0; i < max(len(want), len(got)); i++ {
		if i >= len(want) || i >= len(got) || want[i] != got[i] {
			t.Fatalf("docs/go.md line %d: output differs; got %q, want %q", strings.Count(before, "\n")+blocks[0].line+i+1, blocks[0].text, expected)
		}
	}
}

func readGoFile(t *testing.T, name string) string {
	t.Helper()
	data, err := fs.ReadFile(os.DirFS("."), name)
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

func withoutMain(text string) string {
	var kept []string
	for _, line := range strings.Split(text, "\n") {
		if strings.HasPrefix(line, "func main") {
			continue
		}
		kept = append(kept, strings.TrimPrefix(line, "\t"))
	}
	return strings.Join(kept, "\n")
}

func TestReadmeHasSectionsInOrder(t *testing.T) {
	text := readGoFile(t, "README.md")
	position := 0
	for _, heading := range []string{
		"# dimensional, for Go\n", "## Install\n", "## Quick start\n", "## Functions\n", "## Errors\n",
		"## Number types\n", "## Accuracy\n", "## Release notes\n", "## Help\n", "## Technical notes\n",
	} {
		index := strings.Index(text[position:], heading)
		if index < 0 {
			t.Fatalf("README.md: heading %q missing or out of order", strings.TrimSpace(heading))
		}
		position += index + len(heading)
	}
	if !strings.Contains(text, "[![Go Reference](https://pkg.go.dev/badge/ricemath.com/dimensional.svg)](https://pkg.go.dev/ricemath.com/dimensional)") {
		t.Fatal("README.md: missing Go Reference badge")
	}
}

func TestReadmeHoldsTheFirstExample(t *testing.T) {
	want, output := firstMarkedExample(t)
	text := readGoFile(t, "README.md")
	blocks := documentBlocks(text, "go")
	if len(blocks) == 0 {
		t.Fatal("README.md: no go block")
	}
	program := blocks[0].text
	for _, block := range blocks {
		if strings.Contains(block.text, "package main") {
			program = block.text
			break
		}
	}
	if !strings.Contains(withoutMain(program), want) {
		t.Errorf("README.md: go block does not hold the first marked example:\n%s", want)
	}
	texts := documentBlocks(text, "text")
	if len(texts) == 0 {
		t.Fatal("README.md: no text block")
	}
	gotLines, wantLines := strings.Split(texts[0].text, "\n"), strings.Split(output, "\n")
	for i := 0; i < max(len(gotLines), len(wantLines)); i++ {
		if i >= len(gotLines) || i >= len(wantLines) || gotLines[i] != wantLines[i] {
			t.Fatalf("README.md line %d: output differs; got %q, want %q", texts[0].line+i, texts[0].text, output)
		}
	}
}

func firstMarkedExample(t *testing.T) (string, string) {
	data := must(os.ReadFile("example_test.go"))
	fset := token.NewFileSet()
	file := must(parser.ParseFile(fset, "example_test.go", data, parser.ParseComments))
	outputs := make(map[string]string)
	for _, example := range doc.Examples(file) {
		outputs["Example"+example.Name] = example.Output
	}
	var want, output string
	for _, declaration := range file.Decls {
		function, ok := declaration.(*ast.FuncDecl)
		if !ok || want != "" {
			continue
		}
		body := string(data[fset.Position(function.Pos()).Offset:fset.Position(function.End()).Offset])
		_, code, found := strings.Cut(body, "// docs:start\n")
		if !found {
			continue
		}
		code, _, _ = strings.Cut(code, "// docs:end")
		lines := strings.Split(strings.TrimSpace(code), "\n")
		for i := range lines {
			lines[i] = strings.TrimPrefix(lines[i], "\t")
		}
		want = strings.Join(lines, "\n") + "\n"
		output = outputs[function.Name.Name]
	}
	if want == "" {
		t.Fatal("example_test.go: no marked example")
	}
	return want, output
}

func TestMarkdownLinks(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)\s]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, match := range link.FindAllStringSubmatch(readGoFile(t, name), -1) {
			target := match[1]
			if strings.HasPrefix(target, "https://") || strings.HasPrefix(target, "#") {
				continue
			}
			if strings.Contains(target, "://") || strings.HasPrefix(target, "/") || strings.HasPrefix(target, "..") {
				t.Errorf("%s: link %q is not relative to go/ or https", name, target)
				continue
			}
			if _, err := os.Stat(target); err != nil {
				t.Errorf("%s: link %q: %v", name, target, err)
			}
		}
	}
}

func TestChangelogTopVersion(t *testing.T) {
	text := readGoFile(t, "CHANGELOG.md")
	found := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(text)
	if len(found) < 2 || found[1] != Version {
		t.Fatalf("CHANGELOG.md: top version %v, want %s", found, Version)
	}
	if !strings.Contains(text, "go/v<version>") {
		t.Error("CHANGELOG.md: missing tag form go/v<version>")
	}
}

func TestNoReplaceLineInGoFiles(t *testing.T) {
	bad := []string{"github.com/ricemath/ricemath-dimensional" + "-rust/go", "replace ricemath.com" + "/dimensional"}
	err := filepath.WalkDir(".", func(path string, entry fs.DirEntry, err error) error {
		if err != nil {
			return err
		}
		if entry.IsDir() {
			if entry.Name() == "testdata" {
				return filepath.SkipDir
			}
			return nil
		}
		data, err := fs.ReadFile(os.DirFS("."), path)
		if err != nil {
			return err
		}
		for _, text := range bad {
			if strings.Contains(string(data), text) {
				t.Errorf("%s: names %q", path, text)
			}
		}
		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	guide := string(repoFile(t, "docs/go.md"))
	file := must(parser.ParseFile(token.NewFileSet(), "pi_test.go", nil, 0))
	count := 0
	for _, declaration := range file.Decls {
		function, ok := declaration.(*ast.FuncDecl)
		if !ok || function.Name.Name != "TestEveryRustFunctionHasAGoFunction" {
			continue
		}
		ast.Inspect(function.Body, func(node ast.Node) bool {
			assignment, ok := node.(*ast.AssignStmt)
			if !ok || len(assignment.Lhs) != 1 {
				return true
			}
			name, ok := assignment.Lhs[0].(*ast.Ident)
			if !ok || name.Name != "functions" {
				return true
			}
			literal, ok := assignment.Rhs[0].(*ast.CompositeLit)
			if !ok {
				t.Fatal("functions must be a map literal")
			}
			for _, element := range literal.Elts {
				entry, ok := element.(*ast.KeyValueExpr)
				if !ok {
					t.Fatal("functions map entry must have a key")
				}
				value := entry.Value
				if indexed, isIndexed := value.(*ast.IndexExpr); isIndexed {
					value = indexed.X
				}
				name, ok := value.(*ast.Ident)
				if !ok {
					t.Fatal("functions map value must name a Go function")
				}
				if !strings.Contains(guide, "`"+name.Name+"`") {
					t.Errorf("docs/go.md: missing function %s", name.Name)
				}
				count++
			}
			return false
		})
	}
	if count != 55 {
		t.Fatalf("function count: got %d, want 55", count)
	}
}
