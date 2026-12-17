package run

import (
	"encoding/json"
	"strings"
)

// WrongAnswer is the verdict of a problem whose function returned something
// else than expected (spec 009). The runner never says it; the backend does.
const WrongAnswer = "wrong_answer"

// CaseResult is how one case of a problem went.
type CaseResult struct {
	Index   int
	Example bool
	Passed  bool
	// Shown: input, expected and actual may be shown. They are for examples,
	// and for a showable case that failed; empty otherwise (FR-008).
	Shown                   bool
	Input, Expected, Actual string
}

// judge turns what the runner said about a harnessed program into the
// verdict of a problem. submit: every case ran, and what the program printed
// is not shown, so that hidden inputs cannot be printed out.
func judge(p Problem, cases []int, res Result, marker string, submit bool) Result {
	last := len(res.Steps) - 1
	if last < 0 || res.Steps[last].Kind != "run" {
		return res // it did not compile, or the linter complained
	}
	got := read(res.Steps[last].Output, marker)
	if submit {
		res.Steps[last].Output = ""
	} else {
		res.Steps[last].Output = got.printed
	}
	res.Total = len(cases)
	firstWrong := -1
	for _, n := range cases {
		c := p.Cases[n]
		actual, ran := got.results[n]
		r := CaseResult{Index: n, Example: c.Example, Passed: ran && same(actual, c.Expected, p.Result.Type, p.AnyOrder)}
		if r.Passed {
			res.Passed++
		} else if firstWrong < 0 && ran {
			firstWrong = n
		}
		if c.Example || (c.Showable && !r.Passed) {
			r.Shown = true
			var args []string
			for i, a := range c.Args {
				args = append(args, p.Params[i].Name+" = "+compact(a))
			}
			r.Input, r.Expected = strings.Join(args, "\n"), compact(c.Expected)
			if ran {
				r.Actual = compact(actual)
			}
		}
		res.Cases = append(res.Cases, r)
	}
	switch {
	case res.Verdict != Solved:
		// It crashed, or a limit ended it; the first case without a result is
		// where.
		for _, r := range res.Cases {
			if _, ran := got.results[r.Index]; !ran {
				res.Failed = r.Index
				break
			}
		}
	case res.Passed < res.Total:
		res.Verdict, res.Failed = WrongAnswer, firstWrong
	}
	return res
}

func compact(raw json.RawMessage) string {
	v, err := value(raw)
	if err != nil {
		return string(raw)
	}
	return canonical(v)
}
