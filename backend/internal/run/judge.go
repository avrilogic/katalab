package run

import (
	"encoding/json"
	"strings"
)

// WrongAnswer is the verdict of a problem whose function returned something
// else than expected (spec 009). The runner never says it; the backend does.
const WrongAnswer = "wrong_answer"

// TooSlow is the verdict of a problem whose function took longer on a large
// case than the limit of its language, or did not finish it in time.
const TooSlow = "too_slow"

// CaseResult is how one case of a problem went.
type CaseResult struct {
	Index   int
	Example bool
	Passed  bool
	// Shown: input, expected and actual may be shown. They are for examples,
	// and for a showable case that failed; empty otherwise (FR-008).
	Shown                   bool
	Input, Expected, Actual string
	// Size of a large case, and how long the call took in milliseconds.
	Size string
	Ms   int
	// Slow: it took longer than its language may; Correct says whether the
	// answer was right nonetheless.
	Slow, Correct bool
}

// judge turns what the runner said about a harnessed program into the
// verdict of a problem. submit: every case ran, and what the program printed
// is not shown, so that hidden inputs cannot be printed out.
func judge(p Problem, language string, cases []int, res Result, marker string, submit bool) Result {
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
	firstWrong, slow := -1, false
	limit := p.LimitsMs[language]
	for _, n := range cases {
		c := p.Cases[n]
		actual, ran := got.results[n]
		r := CaseResult{Index: n, Example: c.Example, Size: c.Size, Ms: got.ms[n]}
		r.Correct = ran && same(actual, c.Expected, p.Result.Type, p.AnyOrder)
		r.Slow = ran && c.Size != "" && limit > 0 && r.Ms > limit
		r.Passed = r.Correct && !r.Slow
		if r.Passed {
			res.Passed++
		} else if firstWrong < 0 && ran {
			firstWrong, slow = n, r.Slow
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
	res.Complexity = p.Complexity
	switch {
	case res.Verdict != Solved:
		// It crashed, or a limit ended it; the first case without a result is
		// where. A large case that the time ran out on was too slow.
		for _, r := range res.Cases {
			if _, ran := got.results[r.Index]; !ran {
				res.Failed = r.Index
				if res.Verdict == "time_limit" && r.Size != "" {
					res.Verdict, res.Limit = TooSlow, ""
				}
				break
			}
		}
	case res.Passed < res.Total && slow:
		res.Verdict, res.Failed = TooSlow, firstWrong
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
