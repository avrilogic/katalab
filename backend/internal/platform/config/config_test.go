package config

import (
	"reflect"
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
	env["KATALAB_WEBHOOK_HOSTS"] = " A.test, ,b.test"
	env["KATALAB_COOKIE_SECURE"] = "false"
	if c, err := Load(get); err != nil || c.CookieSecure || !reflect.DeepEqual(c.WebhookHosts, []string{"a.test", "b.test"}) {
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
	if r, err := LoadRunner(get); err != nil || r.Capacity != 2 || r.MemoryMB != 512 || r.BuildTime.Seconds() != 10 {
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
