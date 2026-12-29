// Package smtp sends mails over SMTP with STARTTLS.
package smtp

import (
	"bytes"
	"context"
	"crypto/tls"
	"errors"
	"fmt"
	"mime"
	"mime/multipart"
	"mime/quotedprintable"
	"net"
	netmail "net/mail"
	"net/smtp"
	"net/textproto"
	"strings"
	"time"
	"uuid"

	"katalab/internal/mail"
)

// Settings of the mail server.
type Settings struct {
	// Host with port, e.g. "mx.example.org:587".
	Host, User, Password string
	// From is the sender, e.g. "KataLab <no-reply@example.org>".
	From string
	// Plain allows a server without encryption; only for tests.
	Plain bool
}

// Sender implements mail.Mailer.
type Sender struct {
	set  Settings
	from *netmail.Address
	name string
}

var _ mail.Mailer = Sender{}

// New checks the settings.
func New(s Settings) (Sender, error) {
	from, err := netmail.ParseAddress(s.From)
	if err != nil {
		return Sender{}, fmt.Errorf("sender of mails: %w", err)
	}
	name, _, err := net.SplitHostPort(s.Host)
	if err != nil {
		return Sender{}, fmt.Errorf("mail server: %w", err)
	}
	return Sender{s, from, name}, nil
}

// Send hands a mail over to the server, within 20 seconds.
func (s Sender) Send(ctx context.Context, id uuid.UUID, m mail.Mail) error {
	to, err := netmail.ParseAddress(m.To)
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
	if _, err := w.Write(s.message(to, id, m, time.Now())); err != nil {
		return err
	}
	if err := w.Close(); err != nil {
		return err
	}
	// The server has it. Whatever goes wrong now is no reason to send it again.
	_ = c.Quit()
	return nil
}

// message says the same twice; a mail program shows the last part that it can.
func (s Sender) message(to *netmail.Address, id uuid.UUID, m mail.Mail, now time.Time) []byte {
	_, domain, _ := strings.Cut(s.from.Address, "@")
	var b bytes.Buffer
	parts := multipart.NewWriter(&b)
	for _, h := range [][2]string{
		{"From", s.from.String()},
		{"To", to.String()},
		{"Subject", mime.QEncoding.Encode("utf-8", m.Subject)},
		{"Date", now.Format(time.RFC1123Z)},
		// Sent once more after a crash, it is still the same mail.
		{"Message-ID", "<" + id.String() + "@" + domain + ">"},
		{"Auto-Submitted", "auto-generated"},
		{"MIME-Version", "1.0"},
		{"Content-Type", "multipart/alternative; boundary=" + parts.Boundary()},
	} {
		fmt.Fprintf(&b, "%s: %s\r\n", h[0], h[1])
	}
	b.WriteString("\r\n")
	for _, p := range [][2]string{{"plain", m.Text}, {"html", m.HTML}} {
		// Nothing can fail here, it all goes into memory.
		w, _ := parts.CreatePart(textproto.MIMEHeader{
			"Content-Type":              {"text/" + p[0] + "; charset=utf-8"},
			"Content-Transfer-Encoding": {"quoted-printable"},
		})
		q := quotedprintable.NewWriter(w)
		_, _ = q.Write([]byte(p[1]))
		_ = q.Close()
	}
	_ = parts.Close()
	return b.Bytes()
}
