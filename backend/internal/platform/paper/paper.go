// Package paper writes mails. One description is written twice, as text and as
// HTML, so both say the same. How it looks is in paper.html and colours.json
// (docu/mail.md, "How a mail looks"); here is only what stands where.
package paper

import (
	"cmp"
	_ "embed"
	"encoding/json"
	stdhtml "html"
	"regexp"
	"strings"
	"unicode"
	"unicode/utf8"
)

// House is who writes, and where its pages are.
type House struct {
	Name string
	// Origin is e.g. "https://katalab.example.org"; empty: a mail has no links.
	Origin string
}

// Paper is one mail.
type Paper struct {
	Subject string
	// Title stands on the coloured band; empty: the subject does.
	Title string
	// Below is a smaller line under it, or empty.
	Below string
	// Code to type, as large as it gets, instead of a title.
	Code   string
	Blocks []Block
	// Foot says why it came.
	Foot string
	// Choose: the foot leads to the page where people choose what comes.
	Choose bool
}

// Letter is a Paper that is written.
type Letter struct{ Subject, Text, HTML string }

// Block is one part of a mail, below the band.
type Block interface {
	// text and html are empty if there is nothing to say, such as a button of a
	// house without an address.
	text(h House) string
	html(h House) html
}

type (
	// Text is a paragraph.
	Text string
	// Quiet is one in a softer colour.
	Quiet string
	// Quote is what somebody wrote, with its lines.
	Quote string
	// Facts are names with their values.
	Facts []Fact
	// Fact is one of them.
	Fact struct{ Name, Value string }
	// Things are several things in one mail.
	Things []Thing
	// Thing is one of them. To is its page, or empty.
	Thing struct{ Title, Text, At, To string }
	// Button leads to a page of the house ("/account") or to an address of its own.
	Button struct{ Label, To string }
	// Link is the same, and the address can be read and copied.
	Link struct{ Label, To string }
	// Warn says what to do if something is wrong.
	Warn struct{ Lead, Text string }
)

// choose is the page where people choose what comes, and how.
const choose = "/account/notifications"

// Letter writes it both ways.
func (p Paper) Letter(h House) Letter {
	return Letter{Subject: p.Subject, Text: p.text(h), HTML: p.html(h)}
}

func (p Paper) text(h House) string {
	var parts []string
	if p.Code != "" { // a title is the subject already
		parts = append(parts, "Your code for "+h.Name+":\n\n    "+p.Code)
	}
	for _, b := range p.Blocks {
		if t := b.text(h); t != "" {
			parts = append(parts, t)
		}
	}
	var foot []string
	if p.Foot != "" {
		foot = append(foot, p.Foot)
	}
	if to := h.address(choose); p.Choose && to != "" {
		foot = append(foot, "Choose what comes, and how: "+to)
	}
	if h.host() != "" {
		foot = append(foot, h.host())
	}
	if len(foot) > 0 {
		// Mail programs know this line and set apart what follows.
		parts = append(parts, "-- \n"+strings.Join(foot, "\n"))
	}
	return strings.Join(parts, "\n\n") + "\n"
}

func (p Paper) html(h House) string {
	head := part("title", values{"title": cmp.Or(p.Title, p.Subject)})
	if p.Code != "" {
		head = part("code", values{"code": p.Code})
	}
	if p.Below != "" {
		head += part("below", values{"text": p.Below})
	}
	var body html
	preview := "" // what a mailbox shows beside the subject
	for _, b := range p.Blocks {
		body += b.html(h)
		if preview == "" {
			switch b := b.(type) {
			case Text:
				preview = string(b)
			case Things:
				preview = b.titles()
			}
		}
	}
	var foot []string
	if p.Foot != "" {
		foot = append(foot, stdhtml.EscapeString(p.Foot))
	}
	if to := h.address(choose); p.Choose && to != "" {
		foot = append(foot, string(part("to", values{"address": to, "label": "Choose what comes, and how"})))
	}
	if h.host() != "" {
		foot = append(foot, stdhtml.EscapeString(h.host()))
	}
	first, _ := utf8.DecodeRuneInString(strings.TrimSpace(h.Name))
	return string(part("page", values{
		"subject":      p.Subject,
		"dark":         part("dark", values{"before": ""}),
		"dark_outlook": part("dark", values{"before": html("[data-ogsc] ")}), // on the web and on phones
		"preview":      preview,
		"sign":         string(unicode.ToUpper(first)),
		"house":        h.Name,
		"head":         head,
		"body":         body,
		"foot":         html(strings.Join(foot, "<br>")),
	}))
}

// address of a page. Only what leads to one gets into a link.
func (h House) address(to string) string {
	switch {
	case strings.HasPrefix(to, "https://"), strings.HasPrefix(to, "http://"):
		return to
	case h.Origin != "" && strings.HasPrefix(to, "/"):
		return h.Origin + to
	}
	return ""
}

func (h House) host() string {
	_, host, _ := strings.Cut(h.Origin, "://")
	return host
}

func (t Text) text(House) string  { return strings.TrimSpace(string(t)) }
func (t Quiet) text(House) string { return strings.TrimSpace(string(t)) }
func (t Quote) text(House) string { return strings.TrimSpace(string(t)) }
func (t Text) html(House) html    { return part("text", values{"text": lines(string(t))}) }
func (t Quiet) html(House) html   { return part("quiet", values{"text": lines(string(t))}) }
func (t Quote) html(House) html   { return part("quote", values{"text": lines(string(t))}) }

func (all Facts) text(House) string {
	rows := make([]string, len(all))
	for i, f := range all {
		rows[i] = "    " + f.Name + ": " + f.Value
	}
	return strings.Join(rows, "\n")
}

func (all Facts) html(House) html {
	var rows html
	for _, f := range all {
		rows += part("fact", values{"name": f.Name, "value": f.Value})
	}
	return part("facts", values{"rows": rows})
}

func (all Things) text(h House) string {
	rows := make([]string, len(all))
	for i, t := range all {
		rows[i] = "- " + t.Title
		for _, more := range []string{t.Text, t.At, h.address(t.To)} {
			if more != "" {
				rows[i] += "\n  " + strings.ReplaceAll(more, "\n", "\n  ")
			}
		}
	}
	return strings.Join(rows, "\n\n")
}

func (all Things) titles() string {
	titles := make([]string, len(all))
	for i, t := range all {
		titles[i] = t.Title
	}
	return strings.Join(titles, ", ")
}

func (all Things) html(h House) html {
	var rows html
	for _, t := range all {
		title := lines(t.Title)
		if to := h.address(t.To); to != "" {
			title = part("to", values{"address": to, "label": t.Title})
		}
		rows += part("thing", values{"title": title, "text": lines(t.Text + "\n" + t.At)})
	}
	return part("things", values{"rows": rows})
}

func (b Button) text(h House) string {
	if to := h.address(b.To); to != "" {
		return b.Label + ":\n" + to
	}
	return ""
}

func (b Button) html(h House) html {
	if to := h.address(b.To); to != "" {
		return part("button", values{"label": b.Label, "address": to})
	}
	return ""
}

func (l Link) text(h House) string { return Button(l).text(h) }

func (l Link) html(h House) html {
	if to := h.address(l.To); to != "" {
		return Button(l).html(h) + part("address", values{"address": to})
	}
	return ""
}

func (w Warn) text(House) string { return w.Lead + " " + w.Text }
func (w Warn) html(House) html {
	return part("warn", values{"lead": w.Lead, "text": lines(w.Text)})
}

// html is finished. A string is not: it is escaped on its way in, and there is no
// other way.
type html string

func lines(text string) html {
	return html(strings.ReplaceAll(stdhtml.EscapeString(strings.TrimSpace(text)), "\n", "<br>\n"))
}

// values are strings or html.
type values map[string]any

//go:embed paper.html
var source string

//go:embed colours.json
var colours []byte

var (
	parts = split(strings.ReplaceAll(source, "\r\n", "\n"))
	ink   = paint(colours)
	// gap is a place for a value in a part.
	gap = regexp.MustCompile(`\{\{([\w.]+)\}\}`)
)

func split(source string) map[string]string {
	all := map[string]string{}
	for _, p := range strings.Split(source, "<!-- part: ")[1:] {
		name, body, _ := strings.Cut(p, " -->\n")
		all[name] = strings.TrimSuffix(body, "\n")
	}
	return all
}

// paint names the colours "light.card" and so on.
func paint(file []byte) map[string]string {
	var sides map[string]map[string]string
	if err := json.Unmarshal(file, &sides); err != nil {
		panic(err) // it is built in, and a test reads it
	}
	all := map[string]string{}
	for side, colours := range sides {
		for name, colour := range colours {
			all[side+"."+name] = colour
		}
	}
	return all
}

// part fills a part of paper.html. What is filled in is not looked through again.
func part(name string, v values) html {
	return html(gap.ReplaceAllStringFunc(parts[name], func(place string) string {
		key := strings.Trim(place, "{}")
		switch v := v[key].(type) {
		case html:
			return string(v)
		case string:
			return stdhtml.EscapeString(v)
		}
		return cmp.Or(ink[key], place) // a test looks for places that nobody fills
	}) + "\n")
}
