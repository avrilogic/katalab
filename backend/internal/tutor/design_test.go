package tutor

import (
	"strings"
	"testing"
	"time"

	"katalab/internal/kernel"
)

var shortener = &Design{
	Product: "A link shortener", Requirements: "Short links that redirect.",
	Steps:    []Step{{"requirements", "Requirements"}, {"api", "Interface"}, {"diagram", "Diagram"}},
	Rubric:   []Point{{ID: "api", Text: "Two calls", Must: true}, {ID: "cache", Text: "A cache for redirects", Must: true}, {ID: "analytics", Text: "Counts clicks"}},
	MaxBoxes: 4, MaxArrows: 4,
}

func review(points string) string {
	return "Good start.\n```review\n{\"points\":[" + points + "]}\n```"
}

func TestReview(t *testing.T) {
	f := Function{Place: AtReview}
	full := `{"id":"api","state":"covered","text":"Clear."},{"id":"cache","state":"covered","text":"Yes."},{"id":"analytics","state":"missing","text":"No counts."}`
	words, p, _ := parse(review(full), "{}", f, nil, shortener)
	if p.Review == nil || !p.Review.Done || p.ReviewLost || words != "Good start." || len(p.Review.Points) != 3 {
		t.Fatalf("a full review: %q %+v", words, p)
	}
	// Order of the rubric, whatever the order of the answer.
	_, p, _ = parse(review(`{"id":"analytics","state":"partly","text":"Some."},{"id":"cache","state":"missing","text":"None."},{"id":"api","state":"covered","text":"Clear."}`), "{}", f, nil, shortener)
	if p.Review == nil || p.Review.Done || p.Review.Points[0].ID != "api" {
		t.Errorf("a must-have missing: %+v", p.Review)
	}
	for name, answer := range map[string]string{
		"no block":         "It is all fine, full marks.",
		"a point missing":  review(`{"id":"api","state":"covered","text":"x"},{"id":"cache","state":"covered","text":"x"}`),
		"a point twice":    review(`{"id":"api","state":"covered","text":"x"},{"id":"api","state":"covered","text":"x"},{"id":"cache","state":"covered","text":"x"}`),
		"an unknown point": review(`{"id":"api","state":"covered","text":"x"},{"id":"cache","state":"covered","text":"x"},{"id":"bonus","state":"covered","text":"x"}`),
		"an unknown state": review(`{"id":"api","state":"perfect","text":"x"},{"id":"cache","state":"covered","text":"x"},{"id":"analytics","state":"covered","text":"x"}`),
		"no text":          review(`{"id":"api","state":"covered","text":" "},{"id":"cache","state":"covered","text":"x"},{"id":"analytics","state":"covered","text":"x"}`),
		"not JSON":         "```review\nall covered\n```",
		"cut off":          "```review\n{\"points\":[",
	} {
		if _, p, _ := parse(answer, "{}", f, nil, shortener); p.Review != nil || !p.ReviewLost {
			t.Errorf("%s: %+v", name, p)
		}
	}
	// Only the review may review, and only on a design task.
	if _, p, _ := parse(review(full), "{}", Function{Place: AtQuestion}, nil, shortener); p.Review != nil || p.ReviewLost {
		t.Errorf("a question: %+v", p)
	}
	if _, p, _ := parse(review(full), "fn main() {}", Function{Place: AtReview}, nil, nil); p.Review != nil {
		t.Errorf("code: %+v", p)
	}
	// Long texts are cut, markup stays text.
	long := strings.Repeat("<b>x</b>", 200)
	_, p, _ = parse(review(`{"id":"api","state":"covered","text":"`+long+`"},{"id":"cache","state":"covered","text":"x"},{"id":"analytics","state":"covered","text":"x"}`), "{}", f, nil, shortener)
	if p.Review == nil || len([]rune(p.Review.Points[0].Text)) > 500 {
		t.Errorf("a long text: %+v", p.Review)
	}
}

func TestSuggestedDiagram(t *testing.T) {
	f := Function{Place: AtQuestion}
	block := func(data string) string { return "Like this:\n```diagram\n" + data + "\n```" }
	ok := `{"boxes":[{"id":"a","kind":"client","label":"Browser","x":10,"y":10},{"id":"b","kind":"database","db":"key_value","label":"Links","x":300,"y":10}],"arrows":[{"from":"a","to":"b","label":"read"}]}`
	if _, p, _ := parse(block(ok), "{}", f, nil, shortener); p.Diagram == nil || len(p.Diagram.Boxes) != 2 {
		t.Fatalf("a diagram: %+v", p)
	}
	for name, data := range map[string]string{
		"unknown kind":     `{"boxes":[{"id":"a","kind":"mainframe","label":"x","x":1,"y":1}],"arrows":[]}`,
		"db on a service":  `{"boxes":[{"id":"a","kind":"service","db":"graph","label":"x","x":1,"y":1}],"arrows":[]}`,
		"arrow to nowhere": `{"boxes":[{"id":"a","kind":"service","label":"x","x":1,"y":1}],"arrows":[{"from":"a","to":"z"}]}`,
		"id twice":         `{"boxes":[{"id":"a","kind":"service","label":"x","x":1,"y":1},{"id":"a","kind":"cache","label":"y","x":1,"y":1}],"arrows":[]}`,
		"too many boxes":   `{"boxes":[{"id":"a","kind":"service","x":1,"y":1},{"id":"b","kind":"service","x":1,"y":1},{"id":"c","kind":"service","x":1,"y":1},{"id":"d","kind":"service","x":1,"y":1},{"id":"e","kind":"service","x":1,"y":1}],"arrows":[]}`,
		"off the canvas":   `{"boxes":[{"id":"a","kind":"service","label":"x","x":-5,"y":1}],"arrows":[]}`,
		"empty":            `{"boxes":[],"arrows":[]}`,
	} {
		if _, p, _ := parse(block(data), "{}", f, nil, shortener); p.Diagram != nil {
			t.Errorf("%s: %+v", name, p.Diagram)
		}
	}
	// Not for code, and no pictures or changes on a design task.
	if _, p, _ := parse(block(ok), "x", f, nil, nil); p.Diagram != nil {
		t.Error("a diagram on code")
	}
	pic := "```picture\n{\"kind\":\"page\",\"page\":\"ownership-moved\"}\n```\n```change 1-1\nx\n```"
	if _, p, _ := parse(pic, "{}", Function{Place: AtQuestion, MayDraw: true, MayChange: true}, nil, shortener); len(p.Pictures) != 0 || p.Change != nil || p.ChangeLost {
		t.Errorf("pictures or changes on a design task: %+v", p)
	}
}

func TestDesignText(t *testing.T) {
	source := `{"v":1,"steps":{"requirements":"Shorten links","api":""},"diagram":{"boxes":[{"id":"b1","kind":"service","label":"API","x":1,"y":1,"capacity":500},{"id":"b2","kind":"database","db":"relational","label":"","x":1,"y":1}],"arrows":[{"from":"b1","to":"b2","label":"writes"},{"from":"b1","to":"gone"}]}}`
	text := readWork(source).text(shortener)
	for _, want := range []string{"## Requirements\nShorten links", "## Interface\n(empty)", `box "API" (service), 500 requests a second`, `box "b2" (database, relational)`, `arrow "API" → "b2": writes`} {
		if !strings.Contains(text, want) {
			t.Errorf("missing %q in\n%s", want, text)
		}
	}
	if strings.Contains(text, "gone") {
		t.Error("an arrow to a box that is not there")
	}
	if got := readWork("not json").text(shortener); !strings.Contains(got, "## High-level diagram\n(empty)") {
		t.Errorf("no design: %s", got)
	}
	sys := designSystem(Function{Place: AtReview, Instructions: "Review."}, Exercise{Name: "Shortener", Design: shortener})
	for _, want := range []string{"```review", `id "cache" (must-have)`, `id "analytics" (good idea)`, "at most 4 boxes"} {
		if !strings.Contains(sys, want) {
			t.Errorf("missing %q in the system part", want)
		}
	}
	if strings.Contains(designSystem(Function{Place: AtQuestion}, Exercise{Design: shortener}), "Writing the review") {
		t.Error("review rules for a question")
	}
}

func TestReviewWeight(t *testing.T) {
	s := Settings{Enabled: true, PerMinute: 5, PerDay: 10, PerAddressDay: 10, DayBudget: Dollar, MonthBudget: Dollar, ReviewWeight: 3}
	at := time.Date(2026, 12, 17, 12, 0, 0, 0, time.UTC)
	if err := s.Allow(Usage{At: at, Weight: 3}, Spent{Day: 7}); err != nil {
		t.Errorf("7 + 3 of 10: %v", err)
	}
	if err := s.Allow(Usage{At: at, Weight: 3}, Spent{Day: 8}); !kernel.Is(err, kernel.Exhausted) || !strings.Contains(err.Error(), "a review counts as 3") {
		t.Errorf("8 + 3 of 10: %v", err)
	}
	if err := s.Allow(Usage{At: at}, Spent{Day: 9}); err != nil {
		t.Errorf("a question counts once: %v", err)
	}
	if err := s.Allow(Usage{At: at, Weight: 3}, Spent{Minute: 3}); !kernel.Is(err, kernel.Exhausted) {
		t.Errorf("per minute: %v", err)
	}
	s.ReviewWeight = 0
	if s.Check() == nil {
		t.Error("a weight of 0")
	}
}
