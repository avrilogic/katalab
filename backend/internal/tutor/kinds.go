package tutor

import "slices"

// Bytes shows what lies next to each other in memory.
type Bytes struct {
	Rows []ByteRow `json:"rows"`
	Note string    `json:"note,omitempty"`
}

// ByteRow is a piece of memory with a name.
type ByteRow struct {
	Label string     `json:"label"`
	Cells []ByteCell `json:"cells"`
}

// ByteCell belongs to the field Of; without one it is empty.
type ByteCell struct {
	Text string `json:"text"`
	Of   string `json:"of,omitempty"`
}

func (b *Bytes) check() bool {
	b.Note = label(b.Note, 200)
	if len(b.Rows) < 1 || len(b.Rows) > 4 {
		return false
	}
	for i := range b.Rows {
		r := &b.Rows[i]
		if r.Label = label(r.Label, 40); len(r.Cells) < 1 || len(r.Cells) > 32 {
			return false
		}
		for j := range r.Cells {
			c := &r.Cells[j]
			c.Text, c.Of = label(c.Text, 6), label(c.Of, 16)
		}
	}
	return true
}

// Sequence shows who tells whom what, from top to bottom.
type Sequence struct {
	Parties  []string `json:"parties"`
	Messages []Signal `json:"messages"`
}

// Signal goes from one party to another, or is something one does alone. Bad
// is where it goes wrong.
type Signal struct {
	From string `json:"from"`
	To   string `json:"to"`
	Text string `json:"text"`
	Bad  bool   `json:"bad,omitempty"`
}

func (s *Sequence) check() bool {
	if len(s.Parties) < 2 || len(s.Parties) > 4 || len(s.Messages) < 1 || len(s.Messages) > 12 {
		return false
	}
	for i := range s.Parties {
		s.Parties[i] = label(s.Parties[i], 18)
		if s.Parties[i] == "" || slices.Contains(s.Parties[:i], s.Parties[i]) {
			return false
		}
	}
	for i := range s.Messages {
		m := &s.Messages[i]
		m.From, m.To, m.Text = label(m.From, 18), label(m.To, 18), label(m.Text, 80)
		if m.To == "" {
			m.To = m.From
		}
		if m.Text == "" || !slices.Contains(s.Parties, m.From) || !slices.Contains(s.Parties, m.To) {
			return false
		}
	}
	return true
}

// Flow shows steps and where they lead. It begins with the first node.
type Flow struct {
	Nodes []Node `json:"nodes"`
	Edges []Edge `json:"edges"`
}

// Node is a step, or a question if it is a Choice.
type Node struct {
	ID     string `json:"id"`
	Text   string `json:"text"`
	Choice bool   `json:"choice,omitempty"`
}

// Edge leads from one node to another.
type Edge struct {
	From string `json:"from"`
	To   string `json:"to"`
	Text string `json:"text,omitempty"`
}

func (f *Flow) check() bool {
	if len(f.Nodes) < 2 || len(f.Nodes) > 9 || len(f.Edges) < 1 || len(f.Edges) > 14 {
		return false
	}
	var ids []string
	for i := range f.Nodes {
		n := &f.Nodes[i]
		n.ID, n.Text = label(n.ID, 20), label(n.Text, 60)
		if n.ID == "" || n.Text == "" || slices.Contains(ids, n.ID) {
			return false
		}
		ids = append(ids, n.ID)
	}
	for i := range f.Edges {
		e := &f.Edges[i]
		e.From, e.To, e.Text = label(e.From, 20), label(e.To, 20), label(e.Text, 24)
		if !slices.Contains(ids, e.From) || !slices.Contains(ids, e.To) {
			return false
		}
	}
	return true
}
