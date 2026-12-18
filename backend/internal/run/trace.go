package run

import (
	"encoding/json"
	"slices"
	"strconv"
	"strings"
)

// Trace is what the stepper shows of a run in assembly (spec 011, story 2):
// each step is the state before one instruction, as changes against the
// step before.
type Trace struct {
	Steps []TraceStep
	// End: "exit", "steps" or "bytes" when the trace was full, or the name of
	// the signal of a crash, such as "SIGSEGV". Empty if it broke off.
	End string
}

// TraceStep is one instruction.
type TraceStep struct {
	Line int
	// Registers that changed, by name.
	Registers map[string]uint64
	// Flags is set when the flags changed.
	Flags *uint64
	// Stack words that changed, by address.
	Stack map[uint64]uint64
}

// Registers are the names a trace may use, in the order the stepper shows
// them.
var Registers = []string{"rax", "rbx", "rcx", "rdx", "rsi", "rdi", "rbp", "rsp", "r8", "r9", "r10", "r11", "r12", "r13", "r14", "r15", "rip"}

// Limits of a trace.
const (
	MaxTraceSteps = 5000
	maxStackWords = 16
)

// ParseTrace checks a trace as the runner wrote it (FR-006) and returns
// it, or nil if it is not one: it came from the sandbox, where the
// learner's program could have written it. lines is the number of lines of
// the source; a step on another line is refused.
func ParseTrace(text string, lines int) *Trace {
	rows := strings.Split(strings.TrimRight(text, "\n"), "\n")
	if len(rows) < 1 || rows[0] != `{"v":1}` {
		return nil
	}
	t := &Trace{}
	for i, row := range rows[1:] {
		var end struct {
			End   *string `json:"end"`
			Steps int     `json:"steps"`
		}
		if strings.HasPrefix(row, `{"end"`) {
			if i != len(rows)-2 || json.Unmarshal([]byte(row), &end) != nil || end.End == nil || end.Steps != len(t.Steps) || !validEnd(*end.End) {
				return nil
			}
			t.End = *end.End
			break
		}
		var raw struct {
			L int               `json:"l"`
			R map[string]string `json:"r"`
			F *string           `json:"f"`
			M map[string]string `json:"m"`
		}
		if len(t.Steps) == MaxTraceSteps || json.Unmarshal([]byte(row), &raw) != nil || raw.L < 1 || raw.L > lines || len(raw.M) > maxStackWords {
			return nil
		}
		s := TraceStep{Line: raw.L, Registers: map[string]uint64{}, Stack: map[uint64]uint64{}}
		for name, v := range raw.R {
			n, ok := hex(v)
			if !ok || !slices.Contains(Registers, name) {
				return nil
			}
			s.Registers[name] = n
		}
		if raw.F != nil {
			f, ok := hex(*raw.F)
			if !ok {
				return nil
			}
			s.Flags = &f
		}
		for a, v := range raw.M {
			at, ok1 := hex(a)
			n, ok2 := hex(v)
			if !ok1 || !ok2 {
				return nil
			}
			s.Stack[at] = n
		}
		// The first step has every register.
		if len(t.Steps) == 0 && (len(s.Registers) != len(Registers) || s.Flags == nil) {
			return nil
		}
		t.Steps = append(t.Steps, s)
	}
	if len(t.Steps) == 0 {
		return nil
	}
	return t
}

func hex(s string) (uint64, bool) {
	if s == "" || len(s) > 16 {
		return 0, false
	}
	n, err := strconv.ParseUint(s, 16, 64)
	return n, err == nil
}

func validEnd(e string) bool {
	if e == "exit" || e == "steps" || e == "bytes" {
		return true
	}
	if !strings.HasPrefix(e, "SIG") || len(e) > 12 {
		return false
	}
	for _, r := range e[3:] {
		if r < 'A' || r > 'Z' {
			return false
		}
	}
	return len(e) > 3
}
