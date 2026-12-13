// Package mail sends mails over SMTP.
package mail

import (
	"bytes"
	"context"
	"crypto/rand"
	"crypto/tls"
	"errors"
	"fmt"
	"mime"
	"mime/quotedprintable"
	"net"
	"net/mail"
	"net/smtp"
	"strings"
	"time"

	"katalab/internal/account"
)

// Settings of the mail server.
type Settings struct {
	// Host with port, e.g. "mx.example.org:587".
	Host, User, Password string
	// From is the sender, e.g. "KataLab <katalab@example.org>".
	From string
	// Plain allows a server without encryption; only for tests.
	Plain bool
}

// Sender implements account.Mailer.
type Sender struct {
	set  Settings
	from *mail.Address
	name string
}

var _ account.Mailer = Sender{}

// New checks the settings.
func New(s Settings) (Sender, error) {
	from, err := mail.ParseAddress(s.From)
	if err != nil {
		return Sender{}, fmt.Errorf("sender of mails: %w", err)
	}
	name, _, err := net.SplitHostPort(s.Host)
	if err != nil {
		return Sender{}, fmt.Errorf("mail server: %w", err)
	}
	return Sender{s, from, name}, nil
}

// Send hands a mail over to the server.
func (s Sender) Send(ctx context.Context, m account.Mail) error {
	to, err := mail.ParseAddress(m.To)
	if err != nil {
		return err
	}
	ctx, cancel := context.WithTimeout(ctx, 20*time.Second)
	defer cancel()
	conn, err := new(net.Dialer).DialContext(ctx, "tcp", s.set.Host)
	if err != nil {
		return err
	}
	defer conn.Close()
	if at, ok := ctx.Deadline(); ok {
		_ = conn.SetDeadline(at)
	}
	c, err := smtp.NewClient(conn, s.name)
	if err != nil {
		return err
	}
	defer c.Close()
	if ok, _ := c.Extension("STARTTLS"); ok {
		if err := c.StartTLS(&tls.Config{ServerName: s.name}); err != nil {
			return err
		}
	} else if !s.set.Plain {
		return errors.New("the mail server offers no encryption")
	}
	if s.set.User != "" {
		if err := c.Auth(smtp.PlainAuth("", s.set.User, s.set.Password, s.name)); err != nil {
			return err
		}
	}
	if err := c.Mail(s.from.Address); err != nil {
		return err
	}
	if err := c.Rcpt(to.Address); err != nil {
		return err
	}
	w, err := c.Data()
	if err != nil {
		return err
	}
	if _, err := w.Write(s.message(to, m, time.Now())); err != nil {
		return err
	}
	if err := w.Close(); err != nil {
		return err
	}
	return c.Quit()
}

func (s Sender) message(to *mail.Address, m account.Mail, now time.Time) []byte {
	_, domain, _ := strings.Cut(s.from.Address, "@")
	var b bytes.Buffer
	for _, h := range [][2]string{
		{"From", s.from.String()},
		{"To", to.String()},
		{"Subject", mime.QEncoding.Encode("utf-8", m.Subject)},
		{"Date", now.Format(time.RFC1123Z)},
		{"Message-ID", "<" + strings.ToLower(rand.Text()) + "@" + domain + ">"},
		{"Auto-Submitted", "auto-generated"},
		{"MIME-Version", "1.0"},
		{"Content-Type", "text/plain; charset=utf-8"},
		{"Content-Transfer-Encoding", "quoted-printable"},
	} {
		fmt.Fprintf(&b, "%s: %s\r\n", h[0], h[1])
	}
	b.WriteString("\r\n")
	q := quotedprintable.NewWriter(&b)
	_, _ = q.Write([]byte(m.Text)) // into memory
	_ = q.Close()
	return b.Bytes()
}
