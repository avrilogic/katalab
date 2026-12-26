package rpcx

import "testing"

func TestAddress(t *testing.T) {
	for _, c := range []struct {
		peer, forwarded string
		trust           bool
		want            string
	}{
		{"192.0.2.1:1234", "", true, "192.0.2.1"},
		{"192.0.2.1:1234", "198.51.100.7", false, "192.0.2.1"},
		{"10.0.4.1:1234", "203.0.113.9, 198.51.100.7", true, "198.51.100.7"},
		{"[2001:db8:1:2:3:4:5:6]:1234", "", false, "2001:db8:1:2::/64"},
		{"[::ffff:192.0.2.1]:1234", "", false, "192.0.2.1"},
		{"somewhere", "", false, "somewhere"},
	} {
		var f []string
		if c.forwarded != "" {
			f = []string{c.forwarded}
		}
		if got := household(address(c.peer, f, c.trust)); got != c.want {
			t.Errorf("%+v: %s", c, got)
		}
	}
	// idp counts for itself, and wants the whole one.
	if got := address("[2001:db8:1:2:3:4:5:6]:1234", nil, false); got != "2001:db8:1:2:3:4:5:6" {
		t.Error(got)
	}
}
