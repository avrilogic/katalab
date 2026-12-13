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
