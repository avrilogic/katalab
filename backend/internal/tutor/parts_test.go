package tutor

import (
	"encoding/json"
	"strings"
	"testing"
)

const code = "fn main() {\n    let a = vec![1];\n    let b = a;\n    println!(\"{a:?}\");\n}"

var all = Function{MayChange: true, MayDraw: true}

func block(head, body string) string { return "```" + head + "\n" + body + "\n```\n" }

func TestChange(t *testing.T) {
	answer := "Lend it.\n\n" + block("change 3", "    let b = &a;") + "And then\n" + block("insert 4", "    println!(\"{b:?}\");") + "done"
	words, p := parseAll(answer, code, all)
	if words != "Lend it.\n\nAnd then\ndone" || p.Change == nil || p.ChangeLost {
		t.Fatalf("%q %+v", words, p)
	}
	e := p.Change.Edits
	if e[0].First != 3 || e[0].Old[0] != "    let b = a;" || e[0].Before != "    let a = vec![1];" || e[1].First != 5 || len(e[1].Old) != 0 || e[1].After != "}" {
		t.Errorf("%+v", e)
	}
	want := strings.Replace(code, "let b = a", "let b = &a", 1)
	want = strings.Replace(want, "\n}", "\n    println!(\"{b:?}\");\n}", 1)
	if got := p.Change.apply(strings.Split(code, "\n")); got != want {
		t.Error(got)
	}
	// What the function may not do is gone, and nobody hears of it.
	if words, p := parseAll(answer, code, Function{MayDraw: true}); words != "Lend it.\n\nAnd then\ndone" || p.Change != nil || p.ChangeLost {
		t.Errorf("%q %+v", words, p)
	}
}

func TestChangePlaces(t *testing.T) {
	for name, c := range map[string]struct {
		answer, want string // "lost": it does not fit
	}{
		"at the beginning":          {block("insert 0", "// new"), "// new\n" + code},
		"at the end":                {block("insert 5", "// new"), code + "\n// new"},
		"away with it":              {"```change 3-4\n```", "fn main() {\n    let a = vec![1];\n}"},
		"in any order":              {block("change 5", "} // 5") + block("insert 0", "// 0"), "// 0\n" + code + " // 5"},
		"in front of a changed one": {block("change 5", "} // 5") + block("insert 4", "// 4"), strings.TrimSuffix(code, "}") + "// 4\n} // 5"},
		"numbers copied along":      {block("change 5", "5| }//"), code + "//"},
		"the word lines":            {block("change lines 5-5", "}//"), code + "//"},
		"outside":                   {block("change 5-6", "x"), "lost"},
		"line zero":                 {block("change 0", "x"), "lost"},
		"backwards":                 {block("change 4-3", "x"), "lost"},
		"no number":                 {block("change", "x"), "lost"},
		"overlapping":               {block("change 2-4", "x") + block("change 4", "y"), "lost"},
		"twice at one place":        {block("insert 2", "x") + block("insert 2", "y"), "lost"},
		"nothing new":               {block("change 5", "}"), "lost"},
		"cut off":                   {"```change 3\n    let b", "lost"},
		"one good, one bad":         {block("change 3", "x") + block("change 99", "y"), "lost"},
		"everything gone":           {"```change 1-5\n```", "lost"},
		"too long":                  {block("change 3", strings.Repeat("x", MaxSource)), "lost"},
		"many":                      {strings.Repeat(block("insert 1", "x"), 13), "lost"},
	} {
		_, p := parseAll(c.answer, code, all)
		switch {
		case c.want == "lost":
			if p.Change != nil || !p.ChangeLost {
				t.Errorf("%s: %+v", name, p)
			}
		case p.Change == nil:
			t.Errorf("%s: lost", name)
		default:
			if got := p.Change.apply(strings.Split(code, "\n")); got != c.want {
				t.Errorf("%s: %q", name, got)
			}
		}
	}
	if _, p := parseAll("only words, and ```rust\nlet x;\n```", code, all); p.Change != nil || p.ChangeLost || len(p.Pictures) != 0 {
		t.Errorf("%+v", p)
	}
}

// Every example in the rules must be one that is taken.
func TestExamplesOfTheRules(t *testing.T) {
	long := strings.Repeat("x\n", 20)
	n := 0
	for rest := drawRules; ; n++ {
		_, after, ok := strings.Cut(rest, "```picture\n")
		if !ok {
			break
		}
		data, _, _ := strings.Cut(after, "\n```")
		if _, p := parseAll(block("picture", data), long, all); len(p.Pictures) != 1 {
			t.Errorf("not taken: %s", data)
		}
		rest = after
	}
	if n != 6 {
		t.Errorf("%d examples", n)
	}
}

func TestPictures(t *testing.T) {
	_, p := parseAll(block("picture", `{"kind":"lives","title":"b outlives","values":[{"name":"a","first":2,"last":3},{"name":"b","first":3,"last":4,"borrows":"a"}],"code":["<script>"],"firstLine":99}`), code, all)
	if len(p.Pictures) != 1 || p.Pictures[0].Lives.FirstLine != 2 || len(p.Pictures[0].Lives.Code) != 3 || p.Pictures[0].Lives.Code[0] != "    let a = vec![1];" {
		t.Errorf("the code comes from the learner: %+v", p.Pictures)
	}
	page := block("picture", `{"kind":"page","page":"ownership-moved","title":"<b>x</b>","href":"https://evil.example"}`)
	_, p = parseAll(strings.Repeat(page, 3), code, all)
	if len(p.Pictures) != maxPictures || p.Pictures[0].Title != "Who cleans up this memory?" || !strings.HasPrefix(p.Pictures[0].Page.Href, "/explained/") {
		t.Errorf("%+v", p.Pictures)
	}
	if _, p := parseAll(page, code, Function{}); len(p.Pictures) != 0 {
		t.Error("this function may not draw")
	}

	step := func(stack, heap string) string {
		return `{"kind":"memory","title":"t","steps":[{"line":1,"text":"x","stack":` + stack + `,"heap":` + heap + `}]}`
	}
	if _, p := parseAll(block("picture", step(`[{"name":"main","variables":[{"name":"a","to":"gone"}]}]`, `[]`)), code, all); len(p.Pictures) != 1 {
		t.Error("an address may lead nowhere")
	}
	_, p = parseAll(block("picture", step(`[{"name":"main","variables":[{"name":"n","value":"1"},{"name":"p","to":"n"}]},{"name":"f","variables":[{"name":"n","to":"main.n"}]}]`, `[]`)), code, all)
	if len(p.Pictures) != 1 {
		t.Fatal("an address may lead to a variable")
	}
	s := p.Pictures[0].Memory.Steps[0].Stack
	if v := s[0].Variables[1]; v.Frame != 1 || v.Row != 1 {
		t.Errorf("%+v", v)
	}
	if v := s[1].Variables[0]; v.Frame != 1 || v.Row != 1 {
		t.Errorf("%+v", v)
	}
	_, p = parseAll(block("picture", step(`[{"name":"f","variables":[{"name":"v","moved":true},{"name":"v","to":"list"},{"name":"r","to":"nowhere"}]},{"name":"f","variables":[]}]`, `[{"id":"list","cells":["1"],"state":"live"}]`)), code, all)
	if len(p.Pictures) != 1 {
		t.Fatal("a name may be there twice, an address may lead to what is not shown")
	}
	if v := p.Pictures[0].Memory.Steps[0].Stack[0].Variables[2]; v.To != "" || v.Value != "address" {
		t.Errorf("%+v", v)
	}
	many := func(n int, s string) string { return "[" + strings.TrimSuffix(strings.Repeat(s+",", n), ",") + "]" }
	for name, bad := range map[string]string{
		"no JSON":                "<svg onload=alert(1)>",
		"empty":                  "{}",
		"unknown kind":           `{"kind":"html","title":"t"}`,
		"unknown page":           `{"kind":"page","page":"../account"}`,
		"no steps":               `{"kind":"memory","title":"t","steps":[]}`,
		"too many steps":         `{"kind":"memory","title":"t","steps":` + many(9, `{"line":1,"text":"x"}`) + `}`,
		"no title":               `{"kind":"memory","steps":[{"line":1,"text":"x"}]}`,
		"a line that is not":     `{"kind":"memory","title":"t","steps":[{"line":6,"text":"x"}]}`,
		"unknown state":          step(`[]`, `[{"id":"a","cells":["1"],"state":"x"}]`),
		"two of one name":        step(`[]`, `[{"id":"a","cells":["1"],"state":"live"},{"id":"a","cells":["1"],"state":"live"}]`),
		"too many cells":         step(`[]`, `[{"id":"a","cells":`+many(9, `"1"`)+`,"state":"live"}]`),
		"too many variables":     step(`[{"name":"main","variables":`+many(7, `{"name":"a"}`)+`}]`, `[]`),
		"nobody lives":           `{"kind":"lives","title":"t","values":[]}`,
		"lives backwards":        `{"kind":"lives","title":"t","values":[{"name":"a","first":3,"last":2}]}`,
		"lives too long":         `{"kind":"lives","title":"t","values":[{"name":"a","first":1,"last":6}]}`,
		"borrows from a ghost":   `{"kind":"lives","title":"t","values":[{"name":"a","first":1,"last":2,"borrows":"b"}]}`,
		"borrows from itself":    `{"kind":"lives","title":"t","values":[{"name":"a","first":1,"last":2,"borrows":"a"}]}`,
		"trouble without a word": `{"kind":"lives","title":"t","values":[{"name":"a","first":1,"last":2}],"troubleLine":2}`,
		"a number as a text":     `{"kind":"lives","title":7,"values":[]}`,
		"too large":              `{"kind":"memory","title":"` + strings.Repeat("x", 17<<10) + `","steps":[{"line":1,"text":"x"}]}`,
	} {
		words, p := parseAll("before\n"+block("picture", bad)+"after", code, all)
		if len(p.Pictures) != 0 || words != "before\nafter" {
			t.Errorf("%s was taken, or the words were lost: %q %+v", name, words, p)
		}
	}

	// Long texts are cut, and lines in them become spaces.
	_, p = parseAll(block("picture", step(`[{"name":"`+strings.Repeat("ä", 99)+`","variables":[]}]`, `[]`)), code, all)
	if got := p.Pictures[0].Memory.Steps[0].Stack[0].Name; len([]rune(got)) != 30 {
		t.Errorf("%q", got)
	}
	if got := label("a\n\x00b\u0085 c", 80); got != "a b c" {
		t.Errorf("%q", got)
	}
}

func TestPages(t *testing.T) {
	seen := map[string]bool{}
	for _, p := range pages {
		if p.ID == "" || p.Title == "" || p.About == "" || !strings.HasPrefix(p.Href, "/explained/") || seen[p.ID] {
			t.Errorf("%+v", p)
		}
		seen[p.ID] = true
	}
}

// What is stored comes back as it was.
func TestPartsAsJSON(t *testing.T) {
	_, p := parseAll(block("change 3", "x")+block("picture", `{"kind":"page","page":"lifetimes"}`), code, all)
	data, err := json.Marshal(p)
	if err != nil {
		t.Fatal(err)
	}
	var back Parts
	if err := json.Unmarshal(data, &back); err != nil || back.Change.Edits[0].New[0] != "x" || back.Pictures[0].Page.ID != "lifetimes" {
		t.Errorf("%s %v", data, err)
	}
}

func FuzzParse(f *testing.F) {
	f.Add("```change 1-2\nx\n```\n```picture\n{}\n```")
	f.Add("```insert 5\n\n```")
	f.Fuzz(func(t *testing.T, answer string) {
		words, p := parseAll(clean(answer), code, all)
		if !valid(words) {
			t.Error("not valid")
		}
		if p.Change != nil {
			_ = p.Change.apply(strings.Split(code, "\n"))
		}
	})
}

// parseAll is parse without finished pictures.
func parseAll(answer, source string, f Function) (string, Parts) {
	words, p, _ := parse(answer, source, f, nil, nil)
	return words, p
}
