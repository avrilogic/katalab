package practice

import "testing"

func TestStreak(t *testing.T) {
	days := func(list ...string) map[string]bool {
		m := map[string]bool{}
		for _, d := range list {
			m[d] = true
		}
		return m
	}
	// 2026-12-17 is a Thursday.
	for _, c := range []struct {
		done  map[string]bool
		today string
		want  int
	}{
		{days(), "2026-12-17", 0},
		{days("2026-12-17"), "2026-12-17", 1},
		{days("2026-12-15", "2026-12-16"), "2026-12-17", 2},                                           // today is still going
		{days("2026-12-14", "2026-12-16", "2026-12-17"), "2026-12-17", 3},                             // Tuesday free
		{days("2026-12-14", "2026-12-17"), "2026-12-17", 1},                                           // two missed in one week
		{days("2026-12-10", "2026-12-11", "2026-12-12", "2026-12-14", "2026-12-17"), "2026-12-17", 1}, // the 15th and 16th
		{days("2026-12-12", "2026-12-14", "2026-12-15", "2026-12-16"), "2026-12-17", 4},               // Sunday 13th free, a week of its own
		{days("2026-12-11", "2026-12-14"), "2026-12-15", 1},                                           // 13th free, 12th in the same week breaks
	} {
		if got := Streak(c.done, c.today); got != c.want {
			t.Errorf("%v on %s: %d, want %d", c.done, c.today, got, c.want)
		}
	}
}
