package config

import (
	"reflect"
	"strings"
	"testing"
)

func TestLoad(t *testing.T) {
	env := map[string]string{}
	get := func(k string) string { return env[k] }
	if _, err := Load(get); err == nil {
		t.Error("the database address is required")
	}
	env["KATALAB_DATABASE_URL"] = "postgres://x"
	want := Config{DatabaseURL: "postgres://x", Addr: ":8820", CookieSecure: true}
	if c, err := Load(get); err != nil || !reflect.DeepEqual(c, want) {
		t.Errorf("defaults: %+v %v", c, err)
	}
	env["KATALAB_COOKIE_SECURE"] = "false"
	if c, err := Load(get); err != nil || c.CookieSecure {
		t.Errorf("settings: %+v %v", c, err)
	}
	env["KATALAB_COOKIE_SECURE"] = "maybe"
	if _, err := Load(get); err == nil {
		t.Error("a wrong value must be refused, not ignored")
	}
}

func TestLoadRunners(t *testing.T) {
	env := map[string]string{"KATALAB_DATABASE_URL": "postgres://x", "KATALAB_RUNNERS": "http://a:8821/, http://b:8821"}
	get := func(k string) string { return env[k] }
	if _, err := Load(get); err == nil {
		t.Error("runners without a token")
	}
	env["KATALAB_RUNNER_TOKEN"] = "0123456789abcdef0123456789abcdef"
	if c, err := Load(get); err != nil || !reflect.DeepEqual(c.Runners, []string{"http://a:8821", "http://b:8821"}) {
		t.Errorf("%v %v", c.Runners, err)
	}
	env["KATALAB_RUNNERS"] = "runner:8821"
	if _, err := Load(get); err == nil {
		t.Error("an address without http")
	}
}

func TestLoadRunner(t *testing.T) {
	env := map[string]string{"KATALAB_RUNNER_TOKEN": "0123456789abcdef0123456789abcdef", "KATALAB_RUNNER_CAPACITY": "2"}
	get := func(k string) string { return env[k] }
	if r, err := LoadRunner(get); err != nil || r.Capacity != 2 || r.MemoryMB != 512 || r.BuildTime.Seconds() != 20 {
		t.Errorf("%+v %v", r, err)
	}
	for k, v := range map[string]string{"TOKEN": "short", "CAPACITY": "0", "MEMORY_MB": "lots", "RUN_SECONDS": "1e9"} {
		bad := func(name string) string {
			if name == "KATALAB_RUNNER_"+k {
				return v
			}
			return get(name)
		}
		if _, err := LoadRunner(bad); err == nil {
			t.Errorf("%s=%s was accepted", k, v)
		}
	}
}

func TestLoadPeople(t *testing.T) {
	base := map[string]string{
		"KATALAB_DATABASE_URL": "postgres://x", "KATALAB_PUBLIC_URL": "https://kata.test/", "KATALAB_REGISTRATION": "true", "KATALAB_GUESTS": "true",
		"KATALAB_SMTP_HOST": "mx.test:587", "KATALAB_MAIL_FROM": "KataLab <k@kata.test>",
	}
	load := func(change map[string]string) (Config, error) {
		return Load(func(k string) string {
			if v, ok := change[k]; ok {
				return v
			}
			return base[k]
		})
	}
	if c, err := load(nil); err != nil || !c.Guests || !c.Registration || c.PublicURL != "https://kata.test" {
		t.Errorf("%+v %v", c, err)
	}
	for _, bad := range []map[string]string{
		{"KATALAB_PUBLIC_URL": ""}, {"KATALAB_PUBLIC_URL": "kata.test"}, {"KATALAB_PUBLIC_URL": "https://kata.test/sub"},
		{"KATALAB_MAIL_FROM": ""}, {"KATALAB_SMTP_HOST": ""}, {"KATALAB_GOOGLE_CLIENT_ID": "x"}, {"KATALAB_GUESTS": "maybe"},
	} {
		if _, err := load(bad); err == nil {
			t.Errorf("%v was accepted", bad)
		}
	}
}

func TestLoadTutor(t *testing.T) {
	env := map[string]string{"KATALAB_DATABASE_URL": "postgres://x", "KATALAB_SECRET_KEY": "0123456789abcdef0123456789abcdef"}
	get := func(k string) string { return env[k] }
	if c, err := Load(get); err != nil || len(c.TutorURLs) != 2 {
		t.Errorf("%v %v", c.TutorURLs, err)
	}
	env["KATALAB_TUTOR_URLS"] = "http://ollama:11434/v1/ , https://api.anthropic.com"
	if c, err := Load(get); err != nil || !reflect.DeepEqual(c.TutorURLs, []string{"http://ollama:11434/v1", "https://api.anthropic.com"}) {
		t.Errorf("%v %v", c.TutorURLs, err)
	}
	for _, bad := range []string{"ollama:11434", "file:///etc", "https://user:pw@a", "https://a?x=1", "https://a,"} {
		env["KATALAB_TUTOR_URLS"] = bad
		if _, err := Load(get); err == nil {
			t.Errorf("%q was accepted", bad)
		}
	}
	env["KATALAB_SECRET_KEY"] = "short"
	if _, err := Load(get); err == nil {
		t.Error("a short secret was accepted")
	}
}

func TestLoadReports(t *testing.T) {
	for _, c := range []struct {
		url, key string
		ok       bool
	}{
		{"", "", true},
		{"https://postgate.example.org/", "pgk_x", true},
		{"https://postgate.example.org", "", false},
		{"", "pgk_x", false},
		{"postgate:8790", "pgk_x", false},
		{"https://user:pw@a", "pgk_x", false},
	} {
		env := map[string]string{"KATALAB_DATABASE_URL": "postgres://x", "KATALAB_POSTGATE_URL": c.url, "KATALAB_POSTGATE_KEY": c.key}
		got, err := Load(func(k string) string { return env[k] })
		if (err == nil) != c.ok || c.ok && got.PostgateURL != strings.TrimRight(c.url, "/") {
			t.Errorf("%q %q: %q %v", c.url, c.key, got.PostgateURL, err)
		}
	}
}

func TestLoadIdp(t *testing.T) {
	base := map[string]string{
		"KATALAB_DATABASE_URL": "postgres://x", "KATALAB_PUBLIC_URL": "https://kata.test",
		"KATALAB_IDP_ISSUER": "https://id.test", "KATALAB_IDP_CLIENT_ID": "katalab", "KATALAB_IDP_CLIENT_SECRET": "hush-hush",
	}
	load := func(change map[string]string) (Config, error) {
		return Load(func(k string) string {
			if v, ok := change[k]; ok {
				return v
			}
			return base[k]
		})
	}
	for want, change := range map[string]map[string]string{
		"id.test":   nil,
		"My ID":     {"KATALAB_IDP_LABEL": " My ID "},
		"127.0.0.1": {"KATALAB_IDP_ISSUER": "http://127.0.0.1:4000"},
		"":          {"KATALAB_IDP_ISSUER": "", "KATALAB_IDP_CLIENT_ID": "", "KATALAB_IDP_CLIENT_SECRET": ""},
	} {
		if c, err := load(change); err != nil || c.IdpLabel != want {
			t.Errorf("%v: %q, %v", change, c.IdpLabel, err)
		}
	}
	for _, bad := range []map[string]string{
		{"KATALAB_IDP_ISSUER": ""}, {"KATALAB_IDP_CLIENT_ID": ""}, {"KATALAB_IDP_CLIENT_SECRET": ""}, {"KATALAB_PUBLIC_URL": ""},
		{"KATALAB_IDP_ISSUER": "http://id.test"}, {"KATALAB_IDP_ISSUER": "id.test"}, {"KATALAB_IDP_ISSUER": "https://id.test?x=1"},
		{"KATALAB_IDP_LABEL": strings.Repeat("x", 41)},
		// By one line, or by hand.
		{"KATALAB_IDP": "idp1", "KATALAB_SECRET_KEY": strings.Repeat("k", 32)},
	} {
		if _, err := load(bad); err == nil || strings.Contains(err.Error(), "hush-hush") {
			t.Errorf("%v: %v", bad, err)
		}
	}
}

func TestLoadIdpByOneLine(t *testing.T) {
	line := "https://id.test/#key=hush-hush"
	for _, c := range []struct {
		env map[string]string
		ok  bool
	}{
		// idp opens accounts, so nobody needs mails for that.
		{map[string]string{"KATALAB_PUBLIC_URL": "https://kata.test", "KATALAB_SECRET_KEY": strings.Repeat("k", 32), "KATALAB_REGISTRATION": "true"}, true},
		{map[string]string{"KATALAB_PUBLIC_URL": "https://kata.test"}, false},
		{map[string]string{"KATALAB_SECRET_KEY": strings.Repeat("k", 32)}, false},
	} {
		got, err := Load(func(k string) string {
			switch k {
			case "KATALAB_DATABASE_URL":
				return "postgres://x"
			case "KATALAB_IDP":
				return " " + line + " "
			}
			return c.env[k]
		})
		if (err == nil) != c.ok || c.ok && got.IdpLine != line || err != nil && strings.Contains(err.Error(), "hush-hush") {
			t.Errorf("%v: %v", c.env, err)
		}
	}
}
