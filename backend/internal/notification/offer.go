package notification

// Offer is what somebody sees who chooses, on the page of KataLab and at idp. The
// wiring has the words.
type Offer struct {
	// Kinds are all that leave a choice (Free).
	Kinds map[Kind]Label
	// Always is what comes in any case.
	Always []string
	// WithoutMail: no mail server is set, and people see it.
	WithoutMail bool
}

// Label is what a kind is called, and whom it is for.
type Label struct {
	Name, Text string
	// Admins: only they hear of it.
	Admins bool
}
