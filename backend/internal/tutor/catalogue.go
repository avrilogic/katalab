package tutor

import (
	"context"
	_ "embed"
	"encoding/json"
	"fmt"
	"slices"
	"strings"
	"time"
	"uuid"

	"katalab/internal/kernel"
)

// SavedPicture is one of the catalogue: made by the tutor and found helpful
// by a learner, or by an admin. Learners get it once it is published.
type SavedPicture struct {
	ID uuid.UUID
	// ExerciseID is where it was made; empty for one by an admin.
	ExerciseID string
	// Language is "rust", "c", or empty for both.
	Language string
	// About says in a line when it fits; the model chooses by it.
	About     string
	Picture   Picture
	Published bool
	// Shown counts the answers it was in.
	Shown     int
	CreatedAt time.Time
}

// Offered is a finished picture the model can choose.
type Offered struct {
	ID, About, Language string
	Picture             Picture
	// Saved is the id in the store; zero for those that come with KataLab.
	Saved uuid.UUID
}

//go:embed catalogue.json
var catalogueFile []byte

// prepared are the pictures that come with KataLab.
var prepared = func() (list []Offered) {
	var in []struct {
		ID, About, Language string
		Picture             json.RawMessage
	}
	if err := json.Unmarshal(catalogueFile, &in); err != nil {
		panic(err) // part of the program
	}
	for _, p := range in {
		pic, ok := readData(p.Picture)
		if !ok {
			panic("catalogue.json: " + p.ID)
		}
		list = append(list, Offered{ID: p.ID, About: p.About, Language: p.Language, Picture: pic})
	}
	return list
}()

// maxOffered bounds what the list adds to every question.
const maxOffered = 60

// offered are the finished pictures for an exercise: those that come with
// KataLab, then the published ones, those of the same exercise first.
func offered(published []SavedPicture, e Exercise) []Offered {
	var list []Offered
	for _, p := range prepared {
		if p.Language == "" || p.Language == e.Language {
			list = append(list, p)
		}
	}
	published = slices.DeleteFunc(slices.Clone(published), func(p SavedPicture) bool {
		return p.Language != "" && p.Language != e.Language
	})
	slices.SortStableFunc(published, func(a, b SavedPicture) int {
		return rank(a, e) - rank(b, e)
	})
	for _, p := range published {
		if len(list) == maxOffered {
			break
		}
		id := p.ID.String()
		list = append(list, Offered{ID: "p-" + id[len(id)-10:], About: p.About, Language: p.Language, Picture: p.Picture, Saved: p.ID})
	}
	return list
}

func rank(p SavedPicture, e Exercise) int {
	if p.ExerciseID == e.ID {
		return 0
	}
	return 1
}

func listOf(saved []Offered) string {
	if len(saved) == 0 {
		return ""
	}
	var b strings.Builder
	b.WriteString(`

Finished pictures
These are checked. If one fits the question, take it instead of making your own, and say in your words how it applies to the learner's code:
` + "```picture\n{\"kind\":\"saved\",\"picture\":\"" + saved[0].ID + "\"}\n```\n")
	for _, p := range saved {
		fmt.Fprintf(&b, "- %s: %s\n", p.ID, p.About)
	}
	return b.String()
}

// Keep puts a picture of one of the actor's answers on the list of those an
// admin looks at. Nobody is named there. Pressing twice changes nothing.
func (s *Service) Keep(ctx context.Context, actor kernel.Actor, message uuid.UUID, index int) error {
	m, err := s.Store.Message(ctx, actor, message)
	if err != nil {
		return err
	}
	if index < 0 || index >= len(m.Parts.Pictures) {
		return kernel.Fail(kernel.NotFound, "there is no such picture")
	}
	p := m.Parts.Pictures[index]
	if p.Page != nil || p.Saved {
		return nil // it is in the catalogue already
	}
	e, _ := s.Catalogue.Exercise(m.ExerciseID)
	return s.Store.AddPicture(ctx, SavedPicture{
		ID: s.NewID(), ExerciseID: m.ExerciseID, Language: e.Language, About: p.Title, Picture: p.alone(), CreatedAt: s.Now(),
	}, message, index)
}

// alone makes a picture fit for other code than the one it was made for: its
// line numbers would lead to the wrong places there.
func (p Picture) alone() Picture {
	if p.Memory != nil {
		steps := slices.Clone(p.Memory.Steps)
		for i := range steps {
			steps[i].Line = 0
		}
		p.Memory = &Memory{Steps: steps}
	}
	return p
}

// SavePicture changes a picture of the catalogue, or adds one if the id is
// zero. data is in the form the model writes.
func (s *Service) SavePicture(ctx context.Context, actor kernel.Actor, id uuid.UUID, about, language, data string, published bool) (uuid.UUID, error) {
	if err := s.admin(actor); err != nil {
		return id, err
	}
	about, err := text("the line that says when it fits", about, 160)
	if err != nil {
		return id, err
	}
	if !slices.Contains([]string{"", "rust", "c"}, language) {
		return id, kernel.Fail(kernel.Invalid, "there is no language %q", language)
	}
	p, ok := readData([]byte(data))
	if !ok || p.Page != nil || p.Saved {
		return id, kernel.Fail(kernel.Invalid, "this is not the data of a picture; docu/tutor.md shows its form")
	}
	v := SavedPicture{ID: id, About: label(about, 160), Language: language, Picture: p.alone(), Published: published, CreatedAt: s.Now()}
	if id == uuid.Nil() {
		v.ID = s.NewID()
		return v.ID, s.Store.AddPicture(ctx, v, v.ID, 0)
	}
	return id, s.Store.SavePicture(ctx, v)
}

// DeletePicture takes a picture out of the catalogue. Answers that hold it
// keep it.
func (s *Service) DeletePicture(ctx context.Context, actor kernel.Actor, id uuid.UUID) error {
	if err := s.admin(actor); err != nil {
		return err
	}
	return s.Store.DeletePicture(ctx, id)
}
