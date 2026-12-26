// Package config reads the settings from the environment.
package config

import (
	"errors"
	"fmt"
	"net/netip"
	"net/url"
	"os"
	"strconv"
	"strings"
	"unicode/utf8"
)

// Config holds every setting; docu/configuration.md describes them.
type Config struct {
	DatabaseURL  string
	Addr         string
	CookieSecure bool
	TrustProxy   bool
	// Runners are the addresses of the runners; none means that no code runs.
	Runners     []string
	RunnerToken string

	// PublicURL is the address people use, for links in mails and for coming
	// back from Google or the identity provider.
	PublicURL string
	// Guests may practise without an account; Registration lets people make
	// one by themselves.
	Guests, Registration bool
	// SMTPHost with port; empty means that no mails are sent.
	SMTPHost, SMTPUser, SMTPPassword string
	// SMTPPlain allows a mail server without encryption, for tests.
	SMTPPlain              bool
	MailFrom               string
	GoogleID, GoogleSecret string
	// GoogleIssuer is another provider than Google, for tests.
	GoogleIssuer string
	// IdpIssuer is the operator's own identity provider whose client is configured
	// by hand, IdpLabel its name on the button; empty means that there is none.
	IdpIssuer, IdpID, IdpSecret, IdpLabel string
	// IdpLine connects with idp instead: one line that it makes. IdpLabel may be
	// empty then.
	IdpLine string
	// LegalDir holds imprint.md and privacy.md.
	LegalDir string

	// SecretKey seals the keys of the tutor's providers; empty means that
	// there is no tutor.
	SecretKey string
	// TutorURLs are the addresses a provider may have.
	TutorURLs []string

	// PostgateURL and PostgateKey are the operator's inbox for bug reports;
	// empty means that there is none.
	PostgateURL, PostgateKey string

	// Version of this build, for reports. It is no setting: main sets it.
	Version string
}

// Load reads KATALAB_* variables through get, usually os.Getenv.
func Load(get func(string) string) (Config, error) {
	c := Config{DatabaseURL: get("KATALAB_DATABASE_URL"), Addr: get("KATALAB_ADDR")}
	if c.DatabaseURL == "" {
		return c, errors.New("KATALAB_DATABASE_URL is missing")
	}
	if c.Addr == "" {
		c.Addr = ":8820"
	}
	var err error
	if c.CookieSecure, err = boolean(get, "KATALAB_COOKIE_SECURE", true); err != nil {
		return c, err
	}
	if c.TrustProxy, err = boolean(get, "KATALAB_TRUST_PROXY", false); err != nil {
		return c, err
	}
	for r := range strings.SplitSeq(get("KATALAB_RUNNERS"), ",") {
		if r = strings.TrimRight(strings.TrimSpace(r), "/"); r == "" {
			continue
		}
		if u, err := url.Parse(r); err != nil || u.Host == "" || (u.Scheme != "http" && u.Scheme != "https") {
			return c, fmt.Errorf("KATALAB_RUNNERS: %q is no address like http://runner:8821", r)
		}
		c.Runners = append(c.Runners, r)
	}
	if err := c.loadPeople(get); err != nil {
		return c, err
	}
	if err := c.loadTutor(get); err != nil {
		return c, err
	}
	if c.IdpLine != "" && (c.SecretKey == "" || c.PublicURL == "") {
		return c, errors.New("KATALAB_IDP needs KATALAB_PUBLIC_URL, where idp sends people back to, and KATALAB_SECRET_KEY, which seals the connection")
	}
	if err := c.loadReports(get); err != nil {
		return c, err
	}
	c.RunnerToken = get("KATALAB_RUNNER_TOKEN")
	if len(c.Runners) > 0 {
		return c, checkToken(c.RunnerToken)
	}
	return c, nil
}

// loadPeople reads what is about guests, registration and signing in.
func (c *Config) loadPeople(get func(string) string) (err error) {
	c.PublicURL = strings.TrimRight(get("KATALAB_PUBLIC_URL"), "/")
	c.SMTPHost, c.SMTPUser, c.SMTPPassword = get("KATALAB_SMTP_HOST"), get("KATALAB_SMTP_USER"), get("KATALAB_SMTP_PASSWORD")
	c.MailFrom = get("KATALAB_MAIL_FROM")
	c.GoogleID, c.GoogleSecret = get("KATALAB_GOOGLE_CLIENT_ID"), get("KATALAB_GOOGLE_CLIENT_SECRET")
	c.GoogleIssuer = get("KATALAB_GOOGLE_ISSUER")
	c.LegalDir = get("KATALAB_LEGAL_DIR")
	for name, to := range map[string]*bool{
		"KATALAB_GUESTS": &c.Guests, "KATALAB_REGISTRATION": &c.Registration, "KATALAB_SMTP_PLAIN": &c.SMTPPlain,
	} {
		if *to, err = boolean(get, name, false); err != nil {
			return err
		}
	}
	if c.PublicURL != "" {
		u, err := url.Parse(c.PublicURL)
		if err != nil || u.Host == "" || u.Path != "" || (u.Scheme != "http" && u.Scheme != "https") {
			return fmt.Errorf("KATALAB_PUBLIC_URL: %q is no address like https://katalab.example.org", c.PublicURL)
		}
	}
	switch {
	case c.SMTPHost != "" && c.MailFrom == "":
		return errors.New("KATALAB_SMTP_HOST needs KATALAB_MAIL_FROM")
	case (c.GoogleID == "") != (c.GoogleSecret == ""):
		return errors.New("KATALAB_GOOGLE_CLIENT_ID and KATALAB_GOOGLE_CLIENT_SECRET belong together")
	case c.PublicURL == "" && (c.SMTPHost != "" || c.GoogleID != ""):
		return errors.New("mails and Google need KATALAB_PUBLIC_URL")
	}
	if err := c.loadIdp(get); err != nil {
		return err
	}
	if c.Registration && c.SMTPHost == "" && c.GoogleID == "" && c.IdpLine == "" {
		return errors.New("KATALAB_REGISTRATION needs a mail server, Google or KATALAB_IDP")
	}
	return nil
}

// loadIdp reads the operator's identity provider.
func (c *Config) loadIdp(get func(string) string) error {
	c.IdpIssuer, c.IdpLabel = strings.TrimSpace(get("KATALAB_IDP_ISSUER")), strings.TrimSpace(get("KATALAB_IDP_LABEL"))
	c.IdpID, c.IdpSecret = get("KATALAB_IDP_CLIENT_ID"), get("KATALAB_IDP_CLIENT_SECRET")
	c.IdpLine = strings.TrimSpace(get("KATALAB_IDP"))
	if utf8.RuneCountInString(c.IdpLabel) > maxLabel {
		return fmt.Errorf("KATALAB_IDP_LABEL has more than %d characters", maxLabel)
	}
	if c.IdpIssuer == "" && c.IdpID == "" && c.IdpSecret == "" {
		return nil // the label may also be for a line, or for one that somebody pastes
	}
	if c.IdpLine != "" {
		return errors.New("KATALAB_IDP connects with idp by itself; remove KATALAB_IDP_ISSUER, KATALAB_IDP_CLIENT_ID and KATALAB_IDP_CLIENT_SECRET")
	}
	if c.IdpIssuer == "" || c.IdpID == "" || c.IdpSecret == "" {
		return errors.New("KATALAB_IDP_ISSUER, KATALAB_IDP_CLIENT_ID and KATALAB_IDP_CLIENT_SECRET belong together")
	}
	if c.PublicURL == "" {
		return errors.New("the identity provider needs KATALAB_PUBLIC_URL")
	}
	u, err := url.Parse(c.IdpIssuer)
	if err != nil || u.Host == "" || u.User != nil || u.RawQuery != "" || u.Fragment != "" || u.Scheme != "https" && !(u.Scheme == "http" && local(u.Hostname())) {
		return errors.New("KATALAB_IDP_ISSUER is no address like https://id.example.org")
	}
	if c.IdpLabel == "" {
		c.IdpLabel = u.Hostname()
	}
	return nil
}

// maxLabel fits on a button.
const maxLabel = 40

// local reports whether a host is this machine.
func local(host string) bool {
	ip, err := netip.ParseAddr(host)
	return host == "localhost" || err == nil && ip.IsLoopback()
}

// loadTutor reads what is about the tutor.
func (c *Config) loadTutor(get func(string) string) error {
	if c.SecretKey = get("KATALAB_SECRET_KEY"); c.SecretKey == "" {
		return nil
	}
	if len(c.SecretKey) < 32 {
		return errors.New("KATALAB_SECRET_KEY needs at least 32 characters")
	}
	urls := get("KATALAB_TUTOR_URLS")
	if urls == "" {
		urls = "https://api.anthropic.com,https://api.openai.com/v1"
	}
	for s := range strings.SplitSeq(urls, ",") {
		s = strings.TrimRight(strings.TrimSpace(s), "/")
		u, err := url.Parse(s)
		if err != nil || u.Host == "" || u.User != nil || u.RawQuery != "" || u.Fragment != "" || (u.Scheme != "http" && u.Scheme != "https") {
			return fmt.Errorf("KATALAB_TUTOR_URLS: %q is no address like https://api.example.org/v1", s)
		}
		c.TutorURLs = append(c.TutorURLs, s)
	}
	return nil
}

// loadReports reads where bug reports go.
func (c *Config) loadReports(get func(string) string) error {
	c.PostgateURL, c.PostgateKey = strings.TrimRight(strings.TrimSpace(get("KATALAB_POSTGATE_URL")), "/"), strings.TrimSpace(get("KATALAB_POSTGATE_KEY"))
	if (c.PostgateURL == "") != (c.PostgateKey == "") {
		return errors.New("KATALAB_POSTGATE_URL and KATALAB_POSTGATE_KEY belong together")
	}
	if c.PostgateURL == "" {
		return nil
	}
	if u, err := url.Parse(c.PostgateURL); err != nil || u.Host == "" || u.User != nil || (u.Scheme != "http" && u.Scheme != "https") {
		return errors.New("KATALAB_POSTGATE_URL is no address like https://postgate.example.org")
	}
	return nil
}

// FromEnv reads the process environment.
func FromEnv() (Config, error) { return Load(os.Getenv) }

func boolean(get func(string) string, name string, def bool) (bool, error) {
	v := get(name)
	if v == "" {
		return def, nil
	}
	b, err := strconv.ParseBool(v)
	if err != nil {
		return false, fmt.Errorf("%s must be true or false, not %q", name, v)
	}
	return b, nil
}
