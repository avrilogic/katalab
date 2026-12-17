package practice

import (
	"slices"
	"time"

	"katalab/internal/kernel"
)

// DayData is what a store keeps of a day's list.
type DayData struct {
	// Day is YYYY-MM-DD in the member's time zone.
	Day     string
	Entries []Entry
	// ProfileVersion is the Key of the profile the list was chosen for.
	ProfileVersion int64
	// Note says why the list has changed; empty if it has not.
	Note    string
	Version int64
	// MadeAt is when the list was made; a review after it ticks its entry.
	MadeAt time.Time
}

// Day is a member's list of one day (story 4). It is the aggregate of the
// list; a change goes through its methods.
type Day struct {
	d       DayData
	written bool
}

// NewDay returns the list as it is first chosen.
func NewDay(day string, entries []Entry, profileVersion int64, now time.Time) *Day {
	return &Day{d: DayData{Day: day, Entries: entries, ProfileVersion: profileVersion, MadeAt: now}, written: true}
}

// RestoreDay is for stores.
func RestoreDay(d DayData) *Day { return &Day{d: d} }

// Data returns a copy.
func (d *Day) Data() DayData {
	c := d.d
	c.Entries = slices.Clone(d.d.Entries)
	return c
}

// Changed tells whether there is something to save.
func (d *Day) Changed() bool { return d.written }

// Saved is for stores: the same list as it is after writing it.
func (d *Day) Saved() *Day {
	s := &Day{d: d.Data()}
	s.d.Version++
	return s
}

// Tick marks the exercises that are solved now as done, and the reviews
// that were made since the list.
func (d *Day) Tick(solved map[string]bool, actions []Action) {
	reviewed := map[string]bool{}
	for _, a := range actions {
		if (a.Kind == ReviewPassed || a.Kind == ReviewFailed) && a.At.After(d.d.MadeAt) {
			reviewed[a.Exercise] = true
		}
	}
	for i, e := range d.d.Entries {
		if e.Kind != ExerciseEntry || e.State != Open {
			continue
		}
		if e.Why == Again && reviewed[e.Target] || e.Why != Again && solved[e.Target] {
			d.d.Entries[i].State, d.written = Done, true
		}
	}
}

// Stale tells whether the list was chosen for another profile.
func (d *Day) Stale(profileVersion int64) bool { return d.d.ProfileVersion != profileVersion }

// Kept are the entries that stay when the list is chosen again: all but the
// open ones.
func (d *Day) Kept() []Entry {
	return slices.DeleteFunc(slices.Clone(d.d.Entries), func(e Entry) bool { return e.State == Open })
}

// Refresh replaces the open entries by those chosen for a new profile, and
// says so (story 3, scenario 4).
func (d *Day) Refresh(entries []Entry, profileVersion int64) {
	d.d.Entries = append(d.Kept(), entries...)
	d.d.ProfileVersion, d.d.Note, d.written = profileVersion, "Your list has changed to follow what matters to you.", true
}

// Change takes an open entry off the list, or ticks an explainer as done.
// version is the one the caller has read.
func (d *Day) Change(i int, to State, version int64) error {
	if version != d.d.Version {
		return kernel.Fail(kernel.Conflict, "the list has changed in the meantime; please look at it again")
	}
	if i < 0 || i >= len(d.d.Entries) {
		return kernel.Fail(kernel.NotFound, "there is no entry %d on this list", i)
	}
	e := &d.d.Entries[i]
	if e.State != Open {
		return kernel.Fail(kernel.Precondition, "this entry is no longer open")
	}
	switch {
	case to == NotNow:
	case to == Easy && e.Kind == ExerciseEntry:
	case to == Done && e.Kind == ExplainerEntry:
	case to == Done:
		return kernel.Fail(kernel.Precondition, "an exercise is done when it is solved")
	case to == Easy:
		return kernel.Fail(kernel.Precondition, "only an exercise can be too easy")
	default:
		return kernel.Fail(kernel.Invalid, "an entry cannot become %q", to)
	}
	e.State, d.d.Note, d.written = to, "", true
	return nil
}

// Add puts one more entry at the end. version is the one the caller has read.
func (d *Day) Add(e Entry, version int64) error {
	if version != d.d.Version {
		return kernel.Fail(kernel.Conflict, "the list has changed in the meantime; please look at it again")
	}
	if len(d.d.Entries) >= 3*most {
		return kernel.Fail(kernel.Exhausted, "that is enough for one day; there are at most %d entries", 3*most)
	}
	e.Why, e.Reason = More, "One more: "+lower(e.Reason)
	d.d.Entries, d.d.Note, d.written = append(d.d.Entries, e), "", true
	return nil
}

// Finished tells whether nothing is open and something was done.
func (d *Day) Finished() bool {
	return !slices.ContainsFunc(d.d.Entries, func(e Entry) bool { return e.State == Open }) &&
		slices.ContainsFunc(d.d.Entries, func(e Entry) bool { return e.State == Done })
}

func lower(s string) string {
	if s == "" {
		return s
	}
	return string(s[0]|0x20) + s[1:]
}

// CheckDay refuses a date that is not today somewhere: more than a day away
// from the server's.
func CheckDay(day string, now time.Time) error {
	t, err := time.Parse(time.DateOnly, day)
	if err != nil {
		return kernel.Fail(kernel.Invalid, "the day is written YYYY-MM-DD, not %q", day)
	}
	today := now.UTC().Truncate(24 * time.Hour)
	if d := t.Sub(today); d < -24*time.Hour || d > 24*time.Hour {
		return kernel.Fail(kernel.Invalid, "%s is not today; please check the clock of your device", day)
	}
	return nil
}
