package paper

import (
	"os"
	"strings"
	"testing"
)

var house = House{Name: "Example <House>", Origin: "https://katalab.example.org"}

func with(text string) Paper {
	return Paper{
		Subject: "A key was made", Below: text, Foot: "Why it came.", Choose: true,
		Blocks: []Block{
			Text(text), Quiet(text), Facts{{"Browser", text}}, Quote(text), Things{{text, text, text, "/things"}},
			Button{"Look", "/account#keys"}, Link{"Open", "https://katalab.example.org/join#" + text},
			Warn{"Was it not you?", text},
		},
	}
}

func TestBothSayTheSame(t *testing.T) {
	l := with("Zebra").Letter(house)
	// In HTML also below the title, in the preview, and in the link to press and to read.
	for _, c := range []struct {
		part  string
		times int
	}{{l.Text, 9}, {l.HTML, 13}} {
		if n := strings.Count(c.part, "Zebra"); n != c.times {
			t.Errorf("%d times, want %d in\n%s", n, c.times, c.part)
		}
		for _, word := range []string{
			"https://katalab.example.org/account#keys", "https://katalab.example.org/account/notifications",
			"https://katalab.example.org/join#Zebra", "https://katalab.example.org/things", "Was it not you?", "Browser", "Why it came.",
		} {
			if !strings.Contains(c.part, word) {
				t.Errorf("%s is missing in\n%s", word, c.part)
			}
		}
		if strings.Contains(c.part, "{{") {
			t.Errorf("a place that nobody fills in\n%s", c.part)
		}
	}
	things := Paper{Subject: "Two things", Blocks: []Block{Things{{Title: "One"}, {Title: "Two"}}}}.Letter(house)
	if !strings.Contains(things.HTML, ">One, Two</div>") || things.Text != "- One\n\n- Two\n\n-- \nkatalab.example.org\n" {
		t.Errorf("only things: %+v", things)
	}
	code := Paper{Subject: "1234 is your code", Code: "4821 7390"}.Letter(house)
	if !strings.HasPrefix(code.Text, "Your code for Example <House>:\n\n    4821 7390\n") || !strings.Contains(code.HTML, ">4821 7390</p>") {
		t.Errorf("a code: %+v", code)
	}
	// To look at it, or to compare it with what the other backend makes.
	if to := os.Getenv("KATALAB_WRITE_MAIL"); to != "" {
		if err := os.WriteFile(to, []byte(l.Text+l.HTML), 0o600); err != nil {
			t.Error(err)
		}
	}
}

func TestNothingFromOutsideBecomesHTML(t *testing.T) {
	bad := `<img src=x onerror=alert(1)>"'&<!-- {{light.fg}} {{body}}`
	p, calm := with(bad), with("calm")
	p.Subject, p.Foot = bad, bad
	html := p.Letter(house).HTML
	if strings.Contains(html, "<img") || strings.Contains(html, "&<") || strings.Contains(html, "Example <House>") {
		t.Errorf("not escaped:\n%s", html)
	}
	for _, sign := range []string{"<", ">", `"`} {
		if got, want := strings.Count(html, sign), strings.Count(calm.Letter(house).HTML, sign); got != want {
			t.Errorf("%d times %s, want %d", got, sign, want)
		}
	}
	if !strings.Contains(html, "{{light.fg}} {{body}}") {
		t.Error("what is filled in was looked through again")
	}
	// And no link leads anywhere else.
	l := Paper{Subject: "s", Blocks: []Block{Button{"Look", "javascript:alert(1)"}}}.Letter(house)
	if strings.Contains(l.HTML+l.Text, "javascript") {
		t.Errorf("a script as a link: %+v", l)
	}
}

func TestNothingIsFetched(t *testing.T) {
	html := with("x").Letter(house).HTML
	for _, word := range []string{"src=", "url(", "@import", "<link", "<img", "<script", "@font-face"} {
		if strings.Contains(html, word) {
			t.Errorf("%s in\n%s", word, html)
		}
	}
	if links, own := strings.Count(html, `href="`), strings.Count(html, `href="https://katalab.example.org/`); links != 5 || own != 5 {
		t.Errorf("%d links, %d of them ours", links, own)
	}
}

func TestWithoutAnAddressItHasNoLinks(t *testing.T) {
	p := Paper{Subject: "s", Choose: true, Blocks: []Block{Text("Words"), Button{"Look", "/account"}}}
	l := p.Letter(House{Name: "Example"})
	if strings.Contains(l.HTML, "href=") || strings.Contains(l.Text, "Look") {
		t.Errorf("a link to nowhere: %+v", l)
	}
	if l.Text != "Words\n" || !strings.Contains(l.HTML, "Words") {
		t.Errorf("the words stay: %+v", l)
	}
}
