package practice

import "time"

// Streak counts the days in a row whose list was done, back from today
// (story 7). One missed day a week, Monday to Sunday, does not break it;
// today does not break it either, while it is still going. done holds the
// days as YYYY-MM-DD.
func Streak(done map[string]bool, today string) int {
	t, err := time.Parse(time.DateOnly, today)
	if err != nil || len(done) == 0 {
		return 0
	}
	first := today
	for d := range done {
		first = min(first, d)
	}
	n := 0
	freeWeek := ""
	for d := t; d.Format(time.DateOnly) >= first; d = d.Add(-day) {
		key := d.Format(time.DateOnly)
		switch {
		case done[key]:
			n++
		case key == today:
		case freeWeek != week(d):
			freeWeek = week(d)
		default:
			return n
		}
	}
	return n
}

// week names the week a day belongs to, by its Monday.
func week(d time.Time) string {
	back := (int(d.Weekday()) + 6) % 7
	return d.Add(-time.Duration(back) * day).Format(time.DateOnly)
}
