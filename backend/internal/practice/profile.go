package practice

import (
	"fmt"
	"hash/fnv"
	"maps"
	"slices"

	"katalab/internal/kernel"
)

// Language a member wants to practise.
type Language string

// The languages.
const (
	Rust Language = "rust"
	C    Language = "c"
	Both Language = "both"
)

// Minutes a day that a member can choose.
var Minutes = []int{10, 20, 40}

// Very is the highest importance, 0 the lowest ("not at all").
const Very = 4

// Profile is what matters to a member (story 3).
type Profile struct {
	// Importance per area id, from 0 to Very; a missing area is Middle.
	Importance map[string]int
	Minutes    int
	Language   Language
	// Streak is for story 7.
	Streak bool
	// Version grows with every save; 0 until the first.
	Version int64
}

// Fresh is the profile of a member who has not saved one.
func Fresh() Profile {
	return Profile{Importance: map[string]int{}, Minutes: 20, Language: Both, Streak: true}
}

// Saved tells whether the member has saved one.
func (p Profile) Saved() bool { return p.Version > 0 }

// Key stands for what today's list is chosen by: importance, minutes and
// language. The streak is not part of it, so switching it changes no list.
func (p Profile) Key() int64 {
	h := fnv.New64a()
	areas := slices.Sorted(maps.Keys(p.Importance))
	for _, a := range areas {
		fmt.Fprintf(h, "%s=%d;", a, p.Importance[a])
	}
	fmt.Fprintf(h, "%d;%s", p.Minutes, p.Language)
	return int64(h.Sum64() >> 1)
}

// Of returns the importance of an area.
func (p Profile) Of(area string) int {
	if i, ok := p.Importance[area]; ok {
		return i
	}
	return Middle
}

// Check refuses a profile that cannot be.
func (p Profile) Check(areas []string) error {
	for a, i := range p.Importance {
		if !slices.Contains(areas, a) {
			return kernel.Fail(kernel.Invalid, "there is no area %q", a)
		}
		if i < 0 || i > Very {
			return kernel.Fail(kernel.Invalid, "the importance of %q must be from 0 to %d", a, Very)
		}
	}
	if !slices.Contains(Minutes, p.Minutes) {
		return kernel.Fail(kernel.Invalid, "a day has 10, 20 or 40 minutes here, not %d", p.Minutes)
	}
	if p.Language != Rust && p.Language != C && p.Language != Both {
		return kernel.Fail(kernel.Invalid, "the language is rust, c or both, not %q", p.Language)
	}
	return nil
}
