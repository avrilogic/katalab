package server

import (
	"context"

	"katalab/internal/account"
	"katalab/internal/mail"
	"katalab/internal/platform/paper"
)

// letters sends what somebody waits for, or what opens something: at once, and without
// writing it down. Here are the words. Everything else is news.
type letters struct {
	mails *mail.Service
	house paper.House
}

// Send implements account.Mailer.
func (s letters) Send(ctx context.Context, l account.Letter) error {
	return s.mails.SendNow(ctx, mail.Mail{To: l.To, Letter: mail.Letter(letter(l).Letter(s.house))})
}

const (
	notYou  = "Was it not you?"
	nothing = "Then ignore this mail; nothing happens."
)

func letter(l account.Letter) paper.Paper {
	switch l.Says {
	case account.ConfirmAddress:
		return paper.Paper{
			Subject: "Your KataLab account", Title: "Welcome to KataLab", Foot: "Somebody registered with this address.",
			Blocks: []paper.Block{
				paper.Text("Confirm your address, and your account is ready."),
				paper.Link{Label: "Confirm my address", To: l.Link},
				paper.Quiet("The link works once and for 24 hours."),
				paper.Warn{Lead: notYou, Text: nothing},
			},
		}
	case account.AccountExists:
		password := "If you have forgotten your password, get a new one there."
		if l.Idp != "" {
			password = "Its password is that of " + l.Idp + "."
		}
		return paper.Paper{
			Subject: "Your KataLab account", Title: "You have an account already", Foot: "Somebody wanted to register with this address.",
			Blocks: []paper.Block{
				paper.Text("There is already an account with this address. " + password),
				paper.Link{Label: "Sign in", To: l.Link},
				paper.Warn{Lead: notYou, Text: nothing},
			},
		}
	case account.ChoosePassword:
		return paper.Paper{
			Subject: "Your KataLab password", Title: "Choose a new password", Foot: "Somebody asked for a new password.",
			Blocks: []paper.Block{
				paper.Text("With this link you choose a new password for KataLab."),
				paper.Link{Label: "Choose a password", To: l.Link},
				paper.Quiet("It works once and for one hour."),
				paper.Warn{Lead: notYou, Text: "Then ignore this mail; your password stays as it is."},
			},
		}
	case account.PasswordElsewhere:
		return paper.Paper{
			Subject: "Your KataLab password", Title: "Your password is elsewhere", Foot: "Somebody asked for a new password.",
			Blocks: []paper.Block{
				paper.Text("Your account and its password are kept by " + l.Idp + ". Get a new one there."),
				paper.Link{Label: "Go to " + l.Idp, To: l.Link},
				paper.Warn{Lead: notYou, Text: nothing},
			},
		}
	case account.NoAccount:
		return paper.Paper{
			Subject: "Your KataLab password", Title: "There is no account", Foot: "Somebody asked for a new password.",
			Blocks: []paper.Block{
				paper.Text("There is no account with this address. Perhaps you used another one?"),
				paper.Link{Label: "Open KataLab", To: l.Link},
				paper.Warn{Lead: notYou, Text: nothing},
			},
		}
	case account.CodeForGoogle:
		return code(l, "Somebody is signing in to KataLab with a Google account that has this address. Type the code on the page where that began.",
			"Then ignore this mail and give the code to nobody; nothing happens.")
	case account.CodeForIdp:
		return code(l, "Somebody wants to sign in to your KataLab account with "+l.Idp+" from now on. Type the code on the page where that began.",
			"Then give the code to nobody and choose a new password: somebody is signed in to your account.")
	default: // GoogleConnected
		return paper.Paper{
			Subject: "Google is connected with your KataLab account", Title: "Google opens your account",
			Foot: "This mail always comes, because it guards your account.",
			Blocks: []paper.Block{
				paper.Text("Somebody signed in with the Google account that has this address. It is connected with your account now: you can sign in with Google or with your password."),
				paper.Warn{Lead: notYou, Text: "Undo it: that disconnects Google and signs out every browser. Your password and your work stay as they are."},
				paper.Link{Label: "Disconnect Google", To: l.Link},
				paper.Quiet("The link works once and for 30 days."),
			},
		}
	}
}

func code(l account.Letter, text, warning string) paper.Paper {
	return paper.Paper{
		Subject: "Your code for KataLab", Code: l.Code, Foot: "Somebody needs a code to go on.",
		Blocks: []paper.Block{
			paper.Text(text),
			paper.Quiet("It works once and for one hour."),
			paper.Warn{Lead: notYou, Text: warning},
		},
	}
}
