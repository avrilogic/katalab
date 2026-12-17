package tutor

import (
	"reflect"
	"strings"
	"testing"
	"uuid"
)

func TestPrepared(t *testing.T) {
	seen := map[string]bool{}
	for _, p := range prepared {
		if p.ID == "" || p.About == "" || seen[p.ID] || p.Language != "rust" && p.Language != "c" && p.Language != "" {
			t.Errorf("%+v", p)
		}
		seen[p.ID] = true
		if len(p.Picture.Title) > 60 {
			t.Errorf("%s: the title is long", p.ID)
		}
		// Every address of a prepared picture leads somewhere.
		if m := p.Picture.Memory; m != nil {
			for _, s := range m.Steps {
				for _, f := range s.Stack {
					for _, v := range f.Variables {
						if v.Value == "address" {
							t.Errorf("%s: %s leads to nothing", p.ID, v.Name)
						}
					}
				}
			}
		}
	}
	if len(prepared) < 10 {
		t.Errorf("only %d", len(prepared))
	}
}

// What an admin gets to edit is taken back as it was, for every kind.
func TestDataComesBack(t *testing.T) {
	list := []Picture{}
	for _, p := range prepared {
		list = append(list, p.Picture)
	}
	_, parts := parseAll(block("picture", `{"kind":"lives","title":"b","values":[{"name":"a","first":2,"last":3},{"name":"b","first":3,"last":4,"borrows":"a"}],"troubleLine":4,"trouble":"<gone>"}`), code, all)
	list = append(list, parts.Pictures...)
	for _, p := range list {
		back, ok := readData([]byte(p.Data()))
		if !ok || !reflect.DeepEqual(back, p) {
			t.Errorf("%s: %v\n%+v\n%+v", p.Title, ok, p, back)
		}
	}
}

func TestOffered(t *testing.T) {
	e := Exercise{ID: "rustlings/if1", Language: "rust"}
	here := SavedPicture{ID: uuid.NewV7(), ExerciseID: e.ID, Language: "rust", About: "here", Picture: Picture{Title: "Here"}}
	there := SavedPicture{ID: uuid.NewV7(), ExerciseID: "rustlings/if2", Language: "rust", About: "there"}
	c := SavedPicture{ID: uuid.NewV7(), ExerciseID: "clings/x", Language: "c", About: "in C"}
	list := offered([]SavedPicture{c, there, here}, e)
	var mine []Offered
	for _, o := range list {
		if o.Language == "c" {
			t.Errorf("%s is for C", o.ID)
		}
		if o.Saved != uuid.Nil() {
			mine = append(mine, o)
		}
	}
	if len(mine) != 2 || mine[0].About != "here" || mine[0].ID == mine[1].ID {
		t.Fatalf("%+v", mine)
	}
	many := make([]SavedPicture, 100)
	for i := range many {
		many[i].ID = uuid.NewV7()
	}
	if n := len(offered(many, e)); n != maxOffered {
		t.Errorf("%d are too many", n)
	}

	answer := block("picture", `{"kind":"saved","picture":"`+mine[0].ID+`"}`)
	_, p, used := parse(answer, code, all, list, nil)
	if len(p.Pictures) != 1 || !p.Pictures[0].Saved || p.Pictures[0].Title != "Here" || len(used) != 1 || used[0].Saved != here.ID {
		t.Errorf("%+v %+v", p, used)
	}
	if _, p, used := parse(answer, code, all, nil, nil); len(p.Pictures) != 0 || len(used) != 0 {
		t.Error("only what was offered can be chosen")
	}
	if text := system(all, e, list); !strings.Contains(text, "- "+mine[0].ID+": here\n") {
		t.Error("it is not in the rules")
	}
	if text := system(Function{}, e, list); strings.Contains(text, "Finished pictures") {
		t.Error("this function may not draw")
	}
}

func TestAlone(t *testing.T) {
	p := Picture{Title: "t", Memory: &Memory{Steps: []MemoryStep{{Line: 5, Text: "x"}}}}
	if got := p.alone(); got.Memory.Steps[0].Line != 0 || p.Memory.Steps[0].Line != 5 {
		t.Errorf("%+v %+v", got, p)
	}
}

func TestNewKinds(t *testing.T) {
	for name, c := range map[string]struct {
		data string
		ok   bool
	}{
		"bytes":                 {`{"kind":"bytes","title":"t","rows":[{"label":"s","cells":[{"text":"a","of":"a"},{"text":""}]}]}`, true},
		"no rows":               {`{"kind":"bytes","title":"t","rows":[]}`, false},
		"a row of nothing":      {`{"kind":"bytes","title":"t","rows":[{"label":"s","cells":[]}]}`, false},
		"too many bytes":        {`{"kind":"bytes","title":"t","rows":[{"label":"s","cells":[` + strings.Repeat(`{"text":"a"},`, 32) + `{"text":"a"}]}]}`, false},
		"sequence":              {`{"kind":"sequence","title":"t","parties":["a","b"],"messages":[{"from":"a","text":"alone"},{"from":"a","to":"b","text":"x","bad":true}]}`, true},
		"one party":             {`{"kind":"sequence","title":"t","parties":["a"],"messages":[{"from":"a","to":"a","text":"x"}]}`, false},
		"the same party twice":  {`{"kind":"sequence","title":"t","parties":["a","a"],"messages":[{"from":"a","to":"a","text":"x"}]}`, false},
		"a message to nobody":   {`{"kind":"sequence","title":"t","parties":["a","b"],"messages":[{"from":"a","to":"c","text":"x"}]}`, false},
		"a message of nothing":  {`{"kind":"sequence","title":"t","parties":["a","b"],"messages":[{"from":"a","to":"b"}]}`, false},
		"flow":                  {`{"kind":"flow","title":"t","nodes":[{"id":"a","text":"A"},{"id":"b","text":"B"}],"edges":[{"from":"a","to":"b"},{"from":"b","to":"a"}]}`, true},
		"one node":              {`{"kind":"flow","title":"t","nodes":[{"id":"a","text":"A"}],"edges":[{"from":"a","to":"a"}]}`, false},
		"a node without a text": {`{"kind":"flow","title":"t","nodes":[{"id":"a"},{"id":"b","text":"B"}],"edges":[{"from":"a","to":"b"}]}`, false},
		"an edge to nowhere":    {`{"kind":"flow","title":"t","nodes":[{"id":"a","text":"A"},{"id":"b","text":"B"}],"edges":[{"from":"a","to":"c"}]}`, false},
		"no edge":               {`{"kind":"flow","title":"t","nodes":[{"id":"a","text":"A"},{"id":"b","text":"B"}],"edges":[]}`, false},
	} {
		if _, p := parseAll(block("picture", c.data), code, all); (len(p.Pictures) == 1) != c.ok {
			t.Errorf("%s: %+v", name, p)
		}
	}
}
