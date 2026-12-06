package dimensional

import (
	"go/ast"
	"go/doc"
	"go/parser"
	"go/token"
	"os"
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
	guide := string(must(os.ReadFile("../docs/go.md")))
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

func TestDocsGoNamesEveryFunction(t *testing.T) {
	guide := string(must(os.ReadFile("../docs/go.md")))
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
