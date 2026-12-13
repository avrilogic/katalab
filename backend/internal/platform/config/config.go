// Package config reads the settings from the environment.
package config

import (
	"errors"
	"fmt"
	"net/url"
	"os"
	"strconv"
	"strings"
)

// Config holds every setting; docu/configuration.md describes them.
type Config struct {
	DatabaseURL  string
	Addr         string
	CookieSecure bool
	TrustProxy   bool
	WebhookHosts []string
	// Runners are the addresses of the runners; none means that no code runs.
	Runners     []string
	RunnerToken string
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
	for h := range strings.SplitSeq(get("KATALAB_WEBHOOK_HOSTS"), ",") {
		if h = strings.ToLower(strings.TrimSpace(h)); h != "" {
			c.WebhookHosts = append(c.WebhookHosts, h)
		}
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
	c.RunnerToken = get("KATALAB_RUNNER_TOKEN")
	if len(c.Runners) > 0 {
		return c, checkToken(c.RunnerToken)
	}
	return c, nil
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
