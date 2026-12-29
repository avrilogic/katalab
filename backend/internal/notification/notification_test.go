package notification

import (
	"slices"
	"testing"
	"time"

	"katalab/internal/kernel"
)

func TestWhatGuardsTheAccountHasNoChoice(t *testing.T) {
	for _, k := range kinds {
		if !slices.Contains(k.mails, k.quiet) {
			t.Errorf("%s: %s is not allowed", k.Kind, k.quiet)
		}
		for _, p := range []Preset{Quiet, All, Own} {
			for _, m := range []Mail{AtOnce, Daily, Never} {
				before, err := Ways{}.WithPreset(p)
				if err != nil {
					t.Fatal(err)
				}
				want := Way{Listed: false, Mail: m}
				after, err := before.With(k.Kind, want)
				if allowed := allows(k.Kind, m); allowed != (err == nil) || allowed && after.Way(k.Kind) != want {
					t.Errorf("%s %s %s: %+v %v", p, k.Kind, m, after, err)
				} else if !allowed && !kernel.Is(err, kernel.Precondition) {
					t.Errorf("%s %s: %v", k.Kind, m, err)
				}
			}
		}
	}
	// Not even in the database.
	off := RestoreWays(Own, map[Kind]Way{Account: {Mail: Never}, "gone": {Mail: Never}})
	if got := off.Way(Account); got != (Way{Listed: true, Mail: AtOnce}) || len(off.Own()) != 0 {
		t.Errorf("switched off there: %+v", off)
	}
}

func TestOneChangeGoesOnFromThePreset(t *testing.T) {
	var w Ways
	if w.Preset() != Quiet || w.Way(Answers) != (Way{Listed: true, Mail: AtOnce}) || w.Way(People).Mail != Never {
		t.Errorf("whoever chose nothing: %+v", w)
	}
	all, _ := w.WithPreset(All)
	one, err := all.With(Answers, Way{Listed: true, Mail: Never})
	if err != nil || one.Preset() != Own || one.Way(Answers).Mail != Never || one.Way(People).Mail != AtOnce {
		t.Errorf("the others stay as they were: %+v %v", one, err)
	}
	if all.Way(Answers).Mail != AtOnce {
		t.Error("ways are a value")
	}
	if _, err := w.WithPreset("loud"); !kernel.Is(err, kernel.Invalid) {
		t.Errorf("no such preset: %v", err)
	}
}

func TestTheHourStrikesOnceADay(t *testing.T) {
	at := func(d, h, s int) time.Time { return time.Date(2026, 1, d, h, 0, s, 0, time.UTC) }
	for now, struck := range map[time.Time]time.Time{
		at(3, 6, 0): at(3, 6, 0), at(3, 5, 3599): at(2, 6, 0), at(3, 23, 1): at(3, 6, 0), at(4, 0, 0): at(3, 6, 0),
	} {
		if got := lastHour(now); !got.Equal(struck) {
			t.Errorf("at %v it struck %v, want %v", now, got, struck)
		}
	}
}
