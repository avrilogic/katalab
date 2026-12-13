package notice_test

import (
	"strings"
	"testing"
	"time"
	"uuid"

	"katalab/internal/kernel"
	"katalab/internal/notice"
)

var (
	start   = time.Date(2026, 1, 2, 3, 4, 5, 0, time.UTC)
	hosts   = notice.Hosts{"hooks.test"}
	content = notice.Content{Title: "Title", Text: "Text", WebhookURL: "https://hooks.test/x"}
)

// in returns a notice in the given state, reached the regular way.
func in(t *testing.T, state notice.State) *notice.Notice {
	t.Helper()
	n, err := notice.New(uuid.NewV7(), uuid.NewV7(), content, hosts, start)
	steps := map[notice.State][]func() error{
		notice.Draft:     {},
		notice.Approved:  {func() error { return n.Approve(start) }},
		notice.Sending:   {func() error { return n.Approve(start) }, func() error { return n.StartSending(hosts, start) }},
		notice.Delivered: {func() error { return n.Approve(start) }, func() error { return n.StartSending(hosts, start) }, func() error { return n.MarkDelivered(start) }},
		notice.Failed:    {func() error { return n.Approve(start) }, func() error { return n.StartSending(hosts, start) }, func() error { return n.MarkFailed("no", start) }},
	}
	for _, step := range steps[state] {
		if err == nil {
			err = step()
		}
	}
	if err != nil || n.Data().State != state {
		t.Fatalf("cannot reach %s: %v", state, err)
	}
	return n
}

// Every action in every state: what is allowed and where it leads.
func TestTransitions(t *testing.T) {
	later := start.Add(time.Minute)
	actions := map[string]func(*notice.Notice) error{
		"edit":      func(n *notice.Notice) error { return n.Edit(content, hosts, later) },
		"approve":   func(n *notice.Notice) error { return n.Approve(later) },
		"send":      func(n *notice.Notice) error { return n.StartSending(hosts, later) },
		"delivered": func(n *notice.Notice) error { return n.MarkDelivered(later) },
		"failed":    func(n *notice.Notice) error { return n.MarkFailed("no", later) },
	}
	allowed := map[notice.State]map[string]notice.State{
		notice.Draft:     {"edit": notice.Draft, "approve": notice.Approved},
		notice.Approved:  {"send": notice.Sending},
		notice.Sending:   {"delivered": notice.Delivered, "failed": notice.Failed},
		notice.Delivered: {},
		notice.Failed:    {"send": notice.Sending},
	}
	for state, next := range allowed {
		for name, act := range actions {
			n := in(t, state)
			before := n.Data()
			err := act(n)
			want, ok := next[name]
			switch {
			case ok && (err != nil || n.Data().State != want || n.Data().UpdatedAt != later):
				t.Errorf("%s in %s: %v, now %s, want %s", name, state, err, n.Data().State, want)
			case !ok && (!kernel.Is(err, kernel.Precondition) || n.Data() != before):
				t.Errorf("%s in %s must be refused and change nothing: %v", name, state, err)
			}
		}
	}
}

func TestStalledDelivery(t *testing.T) {
	n := in(t, notice.Sending)
	soon, late := start.Add(notice.StallAfter), start.Add(notice.StallAfter+time.Second)
	if n.Stalled(soon) || !kernel.Is(n.StartSending(hosts, soon), kernel.Precondition) || !kernel.Is(n.CheckDelete(soon), kernel.Precondition) {
		t.Error("a delivery that may still be running must be left alone")
	}
	if !n.Stalled(late) || n.CheckDelete(late) != nil || n.StartSending(hosts, late) != nil {
		t.Error("a stalled delivery can be sent again or deleted")
	}
	if d := n.Data(); d.Attempts != 2 || d.SendingSince != late {
		t.Errorf("after the second attempt: %+v", d)
	}
}

func TestContent(t *testing.T) {
	long := func(n int) string { return strings.Repeat("ä", n) }
	for name, c := range map[string]struct {
		change func(*notice.Content)
		ok     bool
	}{
		"as it is":          {func(*notice.Content) {}, true},
		"longest title":     {func(c *notice.Content) { c.Title = long(120) }, true},
		"no title":          {func(c *notice.Content) { c.Title = "  " }, false},
		"long title":        {func(c *notice.Content) { c.Title = long(121) }, false},
		"no text":           {func(c *notice.Content) { c.Text = "" }, true},
		"long text":         {func(c *notice.Content) { c.Text = long(4001) }, false},
		"port and case":     {func(c *notice.Content) { c.WebhookURL = "http://HOOKS.test:8080/x" }, true},
		"other host":        {func(c *notice.Content) { c.WebhookURL = "https://other.test/x" }, false},
		"host as user name": {func(c *notice.Content) { c.WebhookURL = "https://hooks.test@other.test/x" }, false},
		"no host":           {func(c *notice.Content) { c.WebhookURL = "https:///x" }, false},
		"file":              {func(c *notice.Content) { c.WebhookURL = "file://hooks.test/x" }, false},
	} {
		in := content
		c.change(&in)
		_, err := notice.New(uuid.NewV7(), uuid.NewV7(), in, hosts, start)
		if c.ok && err != nil || !c.ok && !kernel.Is(err, kernel.Invalid) {
			t.Errorf("%s: %v", name, err)
		}
	}
}

func TestSendingChecksTheHostAgain(t *testing.T) {
	n := in(t, notice.Approved)
	if err := n.StartSending(notice.Hosts{"other.test"}, start); !kernel.Is(err, kernel.Invalid) || n.Data().State != notice.Approved {
		t.Errorf("a host taken off the list: %v, %s", err, n.Data().State)
	}
}
