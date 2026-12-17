package tutor

import (
	"cmp"
	_ "embed"
	"encoding/json"
	"fmt"
	"regexp"
	"slices"
	"strconv"
	"strings"
	"unicode"
	"unicode/utf8"
)

// Parts is what an answer holds besides its words. A model writes it as
// fenced blocks; parse takes them out, checks them and keeps only what is of
// a known kind and size. Nothing here is ever code of the page.
type Parts struct {
	Change   *Change   `json:"change,omitempty"`
	Pictures []Picture `json:"pictures,omitempty"`
	// ChangeLost: there was a change that did not fit the code.
	ChangeLost bool `json:"changeLost,omitempty"`
	// Review of a design (spec 010); ReviewLost: a review was asked for, but
	// the answer had none in a usable form.
	Review     *Review `json:"review,omitempty"`
	ReviewLost bool    `json:"reviewLost,omitempty"`
	// Diagram is a changed diagram the model suggests for a design task.
	Diagram *Diagram `json:"diagram,omitempty"`
}

// Check says how the run of a change went.
type Check string

// The results; empty: it could not be run.
const (
	Passed Check = "passed"
	Failed Check = "failed"
)

// Change of the learner's code, from top to bottom.
type Change struct {
	Edits []Edit `json:"edits"`
	Check Check  `json:"check,omitempty"`
}

// Edit replaces the lines from First on that are Old by New. Without Old the
// new lines stand in front of First. Before and After are the lines around.
type Edit struct {
	First  int      `json:"first"`
	Old    []string `json:"old,omitempty"`
	New    []string `json:"new,omitempty"`
	Before string   `json:"before,omitempty"`
	After  string   `json:"after,omitempty"`
}

// Picture is one of its kinds.
type Picture struct {
	Title    string    `json:"title"`
	Memory   *Memory   `json:"memory,omitempty"`
	Lives    *Lives    `json:"lives,omitempty"`
	Page     *Page     `json:"page,omitempty"`
	Bytes    *Bytes    `json:"bytes,omitempty"`
	Sequence *Sequence `json:"sequence,omitempty"`
	Flow     *Flow     `json:"flow,omitempty"`
	// Saved: it comes from the catalogue.
	Saved bool `json:"saved,omitempty"`
}

// Memory is stack and heap, step by step.
type Memory struct {
	Steps []MemoryStep `json:"steps"`
}

// MemoryStep is the memory after a line has run.
type MemoryStep struct {
	Line  int     `json:"line"`
	Text  string  `json:"text"`
	Stack []Frame `json:"stack"`
	Heap  []Block `json:"heap"`
}

// Frame is the part of the stack a function has.
type Frame struct {
	Name      string     `json:"name"`
	Variables []Variable `json:"variables"`
}

// Variable has a value, or an address: To is the id of a block on the heap,
// the name of another variable ("n", or "main.n" if there are several), or
// "gone".
type Variable struct {
	Name  string `json:"name"`
	Value string `json:"value"`
	To    string `json:"to"`
	Moved bool   `json:"moved"`
	// Frame and Row of the variable that To names, from 1; 0 if it names none.
	Frame int `json:"frame,omitempty"`
	Row   int `json:"row,omitempty"`
}

// Gone is where an address leads whose target is no longer there.
const Gone = "gone"

// Block on the heap; State is "live", "freed" or "lost".
type Block struct {
	ID    string   `json:"id"`
	Cells []string `json:"cells"`
	State string   `json:"state"`
}

// Lives shows from which line to which line values live.
type Lives struct {
	// FirstLine is the number of Code[0]. The code is taken from the
	// learner's, never from the model.
	FirstLine   int      `json:"firstLine"`
	Code        []string `json:"code"`
	Values      []Life   `json:"values"`
	TroubleLine int      `json:"troubleLine"`
	Trouble     string   `json:"trouble"`
}

// Life of one value.
type Life struct {
	Name    string `json:"name"`
	First   int    `json:"first"`
	Last    int    `json:"last"`
	Borrows string `json:"borrows"`
}

// Page of KataLab that explains something already.
type Page struct {
	ID    string `json:"id"`
	Href  string `json:"href"`
	Title string `json:"title,omitempty"`
	About string `json:"about,omitempty"`
}

//go:embed pages.json
var pagesFile []byte

// pages are the explainers, in states worth showing. A test of the web app
// compares them with what is there.
var pages = func() (list []Page) {
	if err := json.Unmarshal(pagesFile, &list); err != nil {
		panic(err) // part of the program
	}
	return list
}()

const (
	maxPictures = 2
	maxEdits    = 12
)

var (
	opens  = regexp.MustCompile("^\\s*```\\s*(change|insert|picture|review|diagram)\\b\\s*(.*)$")
	closes = regexp.MustCompile("^\\s*```\\s*$")
	span   = regexp.MustCompile(`^(?:lines?\s+)?(\d{1,5})(?:\s*-\s*(\d{1,5}))?$`)
	number = regexp.MustCompile(`^\s*\d+\| ?`)
)

// parse takes the blocks out of an answer to a question about source. What
// the function may not do is dropped. saved are the finished pictures the
// model could choose from; used are those it took. d is set for a design task.
func parse(answer, source string, f Function, saved []Offered, d *Design) (said string, parts Parts, used []Offered) {
	var words []string
	var edits []Edit
	lines := strings.Split(source, "\n")
	broken := false
	rest := strings.Split(strings.ReplaceAll(answer, "\r\n", "\n"), "\n")
	for len(rest) > 0 {
		line := rest[0]
		rest = rest[1:]
		m := opens.FindStringSubmatch(line)
		if m == nil {
			words = append(words, line)
			continue
		}
		end := slices.IndexFunc(rest, closes.MatchString)
		if end < 0 { // cut off in the middle
			broken = broken || m[1] != "picture"
			break
		}
		body := rest[:end]
		rest = rest[end+1:]
		switch m[1] {
		case "review":
			if d != nil && f.Place == AtReview && parts.Review == nil {
				parts.Review, _ = readReview(strings.Join(body, "\n"), d)
			}
			continue
		case "diagram":
			if d != nil && (f.Place == AtReview || f.Place == AtQuestion) && parts.Diagram == nil {
				parts.Diagram, _ = readDiagram(strings.Join(body, "\n"), d)
			}
			continue
		}
		if d != nil {
			continue // code and pictures belong to exercises with code
		}
		if m[1] == "picture" {
			if !f.MayDraw || len(parts.Pictures) == maxPictures {
				continue
			}
			p, took, ok := readPicture(strings.Join(body, "\n"), lines, saved)
			if ok {
				parts.Pictures = append(parts.Pictures, p)
			}
			if took != nil {
				used = append(used, *took)
			}
			continue
		}
		e, ok := readEdit(m[1], strings.TrimSpace(m[2]), body, lines)
		if !ok {
			broken = true
			continue
		}
		edits = append(edits, e)
	}
	if d != nil && f.Place == AtReview && parts.Review == nil {
		parts.ReviewLost = true
	}
	if f.MayChange && (broken || len(edits) > 0) {
		if c, ok := newChange(edits, lines); ok && !broken {
			parts.Change = c
		} else {
			parts.ChangeLost = true
		}
	}
	return strings.TrimSpace(strings.Join(words, "\n")), parts, used
}

// readEdit understands "change 5-7" and "insert 5", which stands behind line
// 5.
func readEdit(verb, where string, body, lines []string) (e Edit, ok bool) {
	m := span.FindStringSubmatch(where)
	if m == nil {
		return e, false
	}
	first, _ := strconv.Atoi(m[1])
	last := first
	if m[2] != "" {
		last, _ = strconv.Atoi(m[2])
	}
	if verb == "insert" {
		if m[2] != "" || first > len(lines) {
			return e, false
		}
		first, last = first+1, first
	} else if first < 1 || last < first || last > len(lines) {
		return e, false
	}
	// Some models copy the numbers along.
	if len(body) > 0 && !slices.ContainsFunc(body, func(l string) bool { return !number.MatchString(l) }) {
		body = slices.Clone(body)
		for i, l := range body {
			body[i] = number.ReplaceAllString(l, "")
		}
	}
	e = Edit{First: first, Old: slices.Clone(lines[first-1 : last]), New: slices.Clone(body)}
	if first > 1 {
		e.Before = lines[first-2]
	}
	if last < len(lines) {
		e.After = lines[last]
	}
	return e, true
}

func (e Edit) last() int { return e.First + len(e.Old) - 1 }

// newChange puts edits in order. They must not overlap, and must do something.
func newChange(edits []Edit, lines []string) (*Change, bool) {
	edits = slices.DeleteFunc(edits, func(e Edit) bool { return slices.Equal(e.Old, e.New) })
	if len(edits) == 0 || len(edits) > maxEdits {
		return nil, false
	}
	// New lines in front of a line come before the change of that line.
	slices.SortStableFunc(edits, func(a, b Edit) int {
		return cmp.Or(a.First-b.First, min(len(a.Old), 1)-min(len(b.Old), 1))
	})
	for i := 1; i < len(edits); i++ {
		a, b := edits[i-1], edits[i]
		if b.First <= a.last() || len(b.Old) == 0 && b.First == a.First {
			return nil, false
		}
	}
	c := &Change{Edits: edits}
	after := c.apply(lines)
	return c, len(after) <= MaxSource && valid(after) && strings.TrimSpace(after) != ""
}

// apply returns the code with the change.
func (c *Change) apply(lines []string) string {
	var out []string
	at := 1
	for _, e := range c.Edits {
		out = append(out, lines[at-1:e.First-1]...)
		out = append(out, e.New...)
		at = e.last() + 1
	}
	return strings.Join(append(out, lines[at-1:]...), "\n")
}

// pictureData is a picture as a model writes it, and as an admin edits it.
type pictureData struct {
	Kind  string `json:"kind"`
	Title string `json:"title,omitempty"`
	// Page and Picture name one that is there already.
	Page    string `json:"page,omitempty"`
	Picture string `json:"picture,omitempty"`

	Steps []MemoryStep `json:"steps,omitempty"`

	Values      []Life `json:"values,omitempty"`
	TroubleLine int    `json:"troubleLine,omitempty"`
	Trouble     string `json:"trouble,omitempty"`
	// Code beside the lives. A model's is ignored, the learner's counts.
	FirstLine int      `json:"firstLine,omitempty"`
	Code      []string `json:"code,omitempty"`

	Rows []ByteRow `json:"rows,omitempty"`
	Note string    `json:"note,omitempty"`

	Parties  []string `json:"parties,omitempty"`
	Messages []Signal `json:"messages,omitempty"`

	Nodes []Node `json:"nodes,omitempty"`
	Edges []Edge `json:"edges,omitempty"`
}

const maxData = 16 << 10

// readPicture reads the data of a model about the learner's code.
func readPicture(data string, lines []string, saved []Offered) (p Picture, took *Offered, ok bool) {
	var in pictureData
	if len(data) > maxData || !valid(data) || json.Unmarshal([]byte(data), &in) != nil {
		return p, nil, false
	}
	if in.Kind == "saved" {
		i := slices.IndexFunc(saved, func(o Offered) bool { return o.ID == in.Picture })
		if i < 0 {
			return p, nil, false
		}
		p = saved[i].Picture
		p.Saved = true
		return p, &saved[i], true
	}
	p, ok = in.picture(lines)
	return p, nil, ok
}

// readData reads a picture of the catalogue, which brings its code along.
func readData(data []byte) (Picture, bool) {
	var in pictureData
	if len(data) > maxData || !valid(string(data)) || json.Unmarshal(data, &in) != nil || in.FirstLine < 0 || in.FirstLine > 99999 {
		return Picture{}, false
	}
	// The code at its place, with nothing in front of it.
	lines := append(make([]string, max(in.FirstLine-1, 0)), in.Code...)
	return in.picture(lines)
}

// Data is the picture in the form that readData takes.
func (p Picture) Data() string {
	d := pictureData{Title: p.Title}
	switch {
	case p.Memory != nil:
		d.Kind, d.Steps = "memory", p.Memory.Steps
	case p.Lives != nil:
		d.Kind, d.Values, d.TroubleLine, d.Trouble = "lives", p.Lives.Values, p.Lives.TroubleLine, p.Lives.Trouble
		d.FirstLine, d.Code = p.Lives.FirstLine, p.Lives.Code
	case p.Bytes != nil:
		d.Kind, d.Rows, d.Note = "bytes", p.Bytes.Rows, p.Bytes.Note
	case p.Sequence != nil:
		d.Kind, d.Parties, d.Messages = "sequence", p.Sequence.Parties, p.Sequence.Messages
	case p.Flow != nil:
		d.Kind, d.Nodes, d.Edges = "flow", p.Flow.Nodes, p.Flow.Edges
	case p.Page != nil:
		d.Kind, d.Page = "page", p.Page.ID
	}
	var b strings.Builder
	e := json.NewEncoder(&b)
	e.SetEscapeHTML(false)
	e.SetIndent("", "  ")
	_ = e.Encode(d) // into memory, and all of it can be written
	return strings.TrimSpace(b.String())
}

// picture checks the data and makes a picture of it.
func (in pictureData) picture(lines []string) (p Picture, ok bool) {
	p.Title = label(in.Title, 80)
	switch in.Kind {
	case "page":
		i := slices.IndexFunc(pages, func(g Page) bool { return g.ID == in.Page })
		if i < 0 {
			return p, false
		}
		p.Title, p.Page = pages[i].Title, &Page{ID: pages[i].ID, Href: pages[i].Href}
		return p, true
	case "memory":
		p.Memory = &Memory{Steps: in.Steps}
		return p, p.Title != "" && p.Memory.check(len(lines))
	case "lives":
		p.Lives = &Lives{Values: in.Values, TroubleLine: in.TroubleLine, Trouble: label(in.Trouble, 160)}
		return p, p.Title != "" && p.Lives.check(lines)
	case "bytes":
		p.Bytes = &Bytes{Rows: in.Rows, Note: in.Note}
		return p, p.Title != "" && p.Bytes.check()
	case "sequence":
		p.Sequence = &Sequence{Parties: in.Parties, Messages: in.Messages}
		return p, p.Title != "" && p.Sequence.check()
	case "flow":
		p.Flow = &Flow{Nodes: in.Nodes, Edges: in.Edges}
		return p, p.Title != "" && p.Flow.check()
	}
	return p, false
}

// label makes one line of text of at most so many characters.
func label(s string, most int) string {
	s = strings.Join(strings.FieldsFunc(s, func(r rune) bool { return unicode.IsSpace(r) || unicode.IsControl(r) }), " ")
	if utf8.RuneCountInString(s) > most {
		s = string([]rune(s)[:most-1]) + "…"
	}
	return s
}

func (m *Memory) check(lines int) bool {
	if len(m.Steps) < 1 || len(m.Steps) > 8 {
		return false
	}
	for i := range m.Steps {
		s := &m.Steps[i]
		if s.Text = label(s.Text, 240); s.Text == "" || s.Line < 0 || s.Line > lines || len(s.Stack) > 4 || len(s.Heap) > 4 {
			return false
		}
		var blocks []string
		for j := range s.Heap {
			b := &s.Heap[j]
			b.ID = label(b.ID, 20)
			if b.ID == "" || b.ID == Gone || slices.Contains(blocks, b.ID) || len(b.Cells) < 1 || len(b.Cells) > 8 ||
				!slices.Contains([]string{"live", "freed", "lost"}, b.State) {
				return false
			}
			blocks = append(blocks, b.ID)
			for k := range b.Cells {
				b.Cells[k] = label(b.Cells[k], 12)
			}
		}
		for j := range s.Stack {
			f := &s.Stack[j]
			f.Name = label(f.Name, 30)
			if f.Name == "" || len(f.Variables) > 6 {
				return false
			}
			for k := range f.Variables {
				v := &f.Variables[k]
				v.Name, v.Value = label(v.Name, 20), label(v.Value, 30)
				if v.Name == "" {
					return false
				}
			}
		}
		s.lead(blocks)
	}
	return true
}

// lead finds where every address of a step leads to. Two variables may have
// one name: in Rust the second hides the first. An address to something that
// the step does not show stays an address without a ribbon.
func (s *MemoryStep) lead(blocks []string) {
	for i := range s.Stack {
		for j := range s.Stack[i].Variables {
			v := &s.Stack[i].Variables[j]
			v.Frame, v.Row = 0, 0
			if v.To == "" || v.To == Gone || slices.Contains(blocks, v.To) {
				continue
			}
			for k, f := range s.Stack {
				for l, other := range f.Variables {
					if v.Frame == 0 && (k != i || l != j) && (v.To == other.Name || v.To == f.Name+"."+other.Name) {
						v.Frame, v.Row = k+1, l+1
					}
				}
			}
			if v.Frame == 0 {
				v.To, v.Value = "", cmp.Or(v.Value, "address")
			}
		}
	}
}

func (l *Lives) check(lines []string) bool {
	if len(l.Values) < 1 || len(l.Values) > 5 {
		return false
	}
	first, last := len(lines), 1
	var names []string
	for i := range l.Values {
		v := &l.Values[i]
		v.Name, v.Borrows = label(v.Name, 14), label(v.Borrows, 14)
		if v.Name == "" || slices.Contains(names, v.Name) || v.First < 1 || v.Last < v.First || v.Last > len(lines) {
			return false
		}
		names = append(names, v.Name)
		first, last = min(first, v.First), max(last, v.Last)
	}
	for _, v := range l.Values {
		if v.Borrows != "" && (v.Borrows == v.Name || !slices.Contains(names, v.Borrows)) {
			return false
		}
	}
	if l.TroubleLine != 0 {
		if l.TroubleLine < 1 || l.TroubleLine > len(lines) || l.Trouble == "" {
			return false
		}
		first, last = min(first, l.TroubleLine), max(last, l.TroubleLine)
	}
	if last-first >= 40 {
		return false
	}
	l.FirstLine, l.Code = first, slices.Clone(lines[first-1:last])
	return true
}

// How a model adds a change; only for functions that may.
const changeRules = `

Changing the code
The learner has asked to see the change. This is the one exception to the rule about the repaired code. Make the smallest change that repairs the first problem; if the exercise then still fails for the same reason, repair that too. Keep the learner's names and style and do what the comments of the exercise ask for.
First say in one to three sentences what you change and why. Then write each changed place as a block. To replace lines 5 to 7:
` + "```change 5-7\nthe new lines, with their indentation\n```" + `
To add lines behind line 5 (0 for the very beginning):
` + "```insert 5\nthe new lines\n```" + `
The numbers are those of code_now as it is now, also if there are several blocks. Write no line numbers into a block, and leave everything else as it is. The learner sees a comparison and decides whether to take it over.`

// How a model adds a picture; only for functions that may.
var drawRules = func() string {
	var b strings.Builder
	b.WriteString(`

Pictures
One picture may stand at the end of an answer. Add one if the question is about who owns what, where an address leads, how long something lives, what is in memory, who does what when, or which way a program takes: there it explains better than words. Everything else needs none, above all mistakes of writing. It is a fenced block with JSON, nothing else. Text in it is plain text in the language of your answer. The kinds:

1. A page of KataLab that shows exactly this. Take it if one fits:
` + "```picture\n{\"kind\":\"page\",\"page\":\"ownership-moved\"}\n```" + `
The pages:
`)
	for _, p := range pages {
		fmt.Fprintf(&b, "- %s: %s\n", p.ID, p.About)
	}
	b.WriteString(`
2. Stack and heap step by step, with the names and values of the learner's code. 2 to 6 steps; each shows the memory after the line has run:
` + "```picture\n" + `{"kind":"memory","title":"Who owns the list?","steps":[{"line":2,"text":"a owns the list on the heap.","stack":[{"name":"main","variables":[{"name":"a","to":"list"},{"name":"n","value":"3"}]}],"heap":[{"id":"list","cells":["1","2","3"],"state":"live"}]},{"line":3,"text":"b is the owner now. The memory stays where it is.","stack":[{"name":"main","variables":[{"name":"a","value":"moved","moved":true},{"name":"b","to":"list"},{"name":"n","value":"3"}]}],"heap":[{"id":"list","cells":["1","2","3"],"state":"live"}]}]}` + "\n```" + `
A variable has a value, or "to" with the id of a block on the heap, or "to" with the name of another variable if it holds the address of that one ("to":"n", or "to":"main.n" if several have this name), or "to":"gone" if its address leads nowhere any more. A pointer that is NULL has the value "NULL". The state of a block is "live", "freed" or "lost" (nobody knows its address). At most 4 functions, 6 variables each, 4 blocks, 8 cells each.

3. The lives of values beside the learner's code, from the line where each begins to the line of its end or last use:
` + "```picture\n" + `{"kind":"lives","title":"r outlives x","values":[{"name":"x","first":4,"last":6},{"name":"r","first":2,"last":8,"borrows":"x"}],"troubleLine":8,"trouble":"x is gone here"}` + "\n```" + `
"borrows" names another value of the picture. At most 5 values within 40 lines. "troubleLine" and "trouble" only if something goes wrong.

4. Bytes next to each other, for strings, arrays, structs, unions and numbers. "of" is the field or element a byte belongs to; without it nobody uses the byte:
` + "```picture\n" + `{"kind":"bytes","title":"Where is the room in this struct?","rows":[{"label":"struct s","cells":[{"text":"a","of":"a"},{"text":""},{"text":""},{"text":""},{"text":"b","of":"b"},{"text":"","of":"b"},{"text":"","of":"b"},{"text":"","of":"b"}]}],"note":"b has to begin at a multiple of 4."}` + "\n```" + `
At most 4 rows with 32 cells each, 6 characters in a cell.

5. Who does what when, for threads, calls and messages. From and to the same: somebody does this alone. "bad" is where it goes wrong:
` + "```picture\n" + `{"kind":"sequence","title":"Who waits for whom?","parties":["main","worker"],"messages":[{"from":"main","to":"worker","text":"spawn"},{"from":"worker","to":"worker","text":"counts"},{"from":"worker","to":"main","text":"join returns"}]}` + "\n```" + `
2 to 4 parties, at most 12 messages.

6. Which way a program takes. The first node is the beginning, "choice" is a question:
` + "```picture\n" + `{"kind":"flow","title":"When does the loop end?","nodes":[{"id":"test","text":"i < 3?","choice":true},{"id":"body","text":"print i, then i + 1"},{"id":"end","text":"go on behind the loop"}],"edges":[{"from":"test","to":"body","text":"yes"},{"from":"body","to":"test"},{"from":"test","to":"end","text":"no"}]}` + "\n```" + `
At most 9 nodes and 14 edges; keep the texts short.`)
	return b.String()
}()
