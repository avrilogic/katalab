package check

import (
	"context"
	"errors"
	"slices"
	"strings"
	"testing"
	"time"

	"katalab/internal/kernel"
)

// script is a sandbox that answers as written down. The real one is tested
// in rpc/, with real programs.
type script struct {
	answers  []Outcome
	commands []Command
	oom      bool
	hang     bool
	removed  int
}

func (s *script) Start(context.Context) (Sandbox, error)          { return s, nil }
func (s *script) Count(context.Context) (int, error)              { return 0, nil }
func (s *script) OutOfMemory(context.Context, bool) (bool, error) { return s.oom, nil }
func (s *script) Remove() error                                   { s.removed++; return nil }
func (s *script) Run(ctx context.Context, c Command) (Outcome, error) {
	s.commands = append(s.commands, c)
	if s.hang {
		<-ctx.Done()
		return Outcome{ExitCode: -1}, ctx.Err()
	}
	if len(s.answers) == 0 {
		return Outcome{}, nil
	}
	a := s.answers[0]
	s.answers = s.answers[1:]
	return a, nil
}

func service(s *script) *Service {
	return &Service{
		Sandboxes: s, Places: make(chan struct{}, 1),
		Limits: Limits{BuildTime: 50 * time.Millisecond, RunTime: time.Second, Output: 1 << 10, Memory: 512 << 20},
	}
}

func TestVerdict(t *testing.T) {
	bad := Outcome{ExitCode: 1, Output: []byte("why")}
	tested := Job{Language: Rust, Source: "x", HasTests: true}
	for name, c := range map[string]struct {
		job  Job
		box  script
		want Verdict
		last Kind
	}{
		"all good":           {tested, script{}, Solved, Run},
		"build":              {tested, script{answers: []Outcome{bad}}, DoesNotCompile, Build},
		"tests do not build": {tested, script{answers: []Outcome{{}, bad}}, DoesNotCompile, Build},
		"tests":              {tested, script{answers: []Outcome{{}, {}, bad}}, TestsFailed, Test},
		"lint":               {tested, script{answers: []Outcome{{}, {}, {}, bad}}, LintFailed, Lint},
		"run":                {tested, script{answers: []Outcome{{}, {}, {}, {}, bad}}, ProgramFailed, Run},
		"sandbox gone":       {Job{Language: C, Source: "x"}, script{answers: []Outcome{{}, {ExitCode: -1}}}, ProgramFailed, Run},
		"memory":             {Job{Language: C, Source: "x"}, script{answers: []Outcome{{}, {ExitCode: 137}}, oom: true}, MemoryLimit, Run},
		"137 of its own":     {Job{Language: C, Source: "x"}, script{answers: []Outcome{{}, {ExitCode: 137}}}, ProgramFailed, Run},
		"output":             {Job{Language: C, Source: "x"}, script{answers: []Outcome{{}, {Overflow: true}}}, OutputLimit, Run},
		"time":               {Job{Language: C, Source: "x"}, script{hang: true}, TimeLimit, Build},
	} {
		t.Run(name, func(t *testing.T) {
			res, err := service(&c.box).Check(t.Context(), c.job)
			if err != nil {
				t.Fatal(err)
			}
			if res.Verdict != c.want || res.Steps[len(res.Steps)-1].Kind != c.last {
				t.Errorf("got %s after %+v", res.Verdict, res.Steps)
			}
			if limit := slices.Contains([]Verdict{MemoryLimit, OutputLimit, TimeLimit}, c.want); limit != (res.Limit != "") {
				t.Errorf("limit is named %q", res.Limit)
			}
			if c.box.removed != 1 {
				t.Errorf("sandbox removed %d times", c.box.removed)
			}
		})
	}
}

func TestSourceGoesInOnce(t *testing.T) {
	box := &script{}
	if _, err := service(box).Check(t.Context(), Job{Language: C, Source: "int main;"}); err != nil {
		t.Fatal(err)
	}
	if len(box.commands) != 2 || !strings.Contains(string(box.commands[0].Stdin), "int main;") || box.commands[1].Stdin != nil {
		t.Errorf("commands: %+v", box.commands)
	}
}

func TestStrictLints(t *testing.T) {
	for _, strict := range []bool{false, true} {
		list := steps(Job{Language: Rust, StrictLints: strict})
		if slices.Contains(list[1].args, "-Dwarnings") != strict {
			t.Errorf("strict %v: %v", strict, list[1].args)
		}
	}
}

func TestOutputBudgetIsShared(t *testing.T) {
	box := &script{answers: []Outcome{{}, {}, {Output: make([]byte, 1000)}}}
	if _, err := service(box).Check(t.Context(), Job{Language: Rust, Source: "x", HasTests: true}); err != nil {
		t.Fatal(err)
	}
	if got := box.commands[4].MaxOutput; got != 24 {
		t.Errorf("%d bytes left for the last step", got)
	}
}

func TestCancelled(t *testing.T) {
	box := &script{hang: true}
	ctx, cancel := context.WithCancel(t.Context())
	cancel()
	s := service(box)
	s.Places <- struct{}{}
	if _, err := s.Check(ctx, Job{Language: C, Source: "x"}); !kernel.Is(err, kernel.Exhausted) {
		t.Errorf("without a place: %v", err)
	}
	<-s.Places
	ctx, cancel = context.WithTimeout(t.Context(), 10*time.Millisecond)
	defer cancel()
	if _, err := s.Check(ctx, Job{Language: C, Source: "x"}); !errors.Is(err, context.DeadlineExceeded) {
		t.Errorf("caller gone: %v", err)
	}
	if box.removed != 1 {
		t.Error("the sandbox stayed")
	}
}

func TestRefused(t *testing.T) {
	for name, j := range map[string]Job{
		"empty":    {Language: C, Source: " \n"},
		"large":    {Language: C, Source: strings.Repeat("x", MaxSource+1)},
		"binary":   {Language: C, Source: "\xff"},
		"nul":      {Language: C, Source: "a\x00b"},
		"language": {Language: "cobol", Source: "x"},
		"path":     {Language: C, Source: "x", Files: map[string]string{"../x.txt": ""}},
		"clash":    {Language: C, Source: "x", Files: map[string]string{"exercise.c": ""}},
		"files":    {Language: C, Source: "x", Files: map[string]string{"a.txt": strings.Repeat("x", MaxSource+1)}},
		"flag":     {Language: C, Source: "x", Relax: []string{"error"}},
	} {
		box := &script{}
		if _, err := service(box).Check(t.Context(), j); !kernel.Is(err, kernel.Invalid) || box.removed != 0 {
			t.Errorf("%s: %v", name, err)
		}
	}
}

// Assembly: assembled in Intel syntax, linked alone or with the harness, run
// under asmrun (spec 011).
func TestAssembly(t *testing.T) {
	alone := steps(Job{Language: Asm})
	if len(alone) != 3 || alone[0].args[0] != "as" || !slices.Contains(alone[0].args, "-msyntax=intel") ||
		alone[1].args[0] != "ld" || alone[2].kind != Run || !slices.Equal(alone[2].args, []string{asmRun, "./program"}) {
		t.Errorf("alone: %+v", alone)
	}
	with := steps(Job{Language: Asm, Files: map[string]string{"harness.c": "int main(void) { return 0; }"}})
	if with[1].args[0] != "gcc" || !slices.Contains(with[1].args, "harness.c") || !slices.Contains(with[1].args, "-no-pie") {
		t.Errorf("with a harness: %+v", with[1])
	}
	// The trace is fetched also after a crash, by a command of its own.
	box := &script{answers: []Outcome{{}, {}, {ExitCode: 139, Output: []byte("The program crashed: SIGSEGV")}, {Output: []byte("{\"v\":1}\n")}}}
	res, err := service(box).Check(t.Context(), Job{Language: Asm, Source: "_start: mov rax, [0]"})
	if err != nil || res.Verdict != ProgramFailed || !strings.Contains(string(box.commands[0].Stdin), "exercise.s") ||
		res.Trace != "{\"v\":1}\n" || !slices.Equal(box.commands[3].Args, []string{"cat", "trace.jsonl"}) || box.commands[3].MaxOutput != MaxTrace {
		t.Errorf("%+v %v", res, err)
	}
	// A trace that cannot be read is no trace, and no failure.
	box = &script{answers: []Outcome{{}, {}, {}, {ExitCode: 1}}}
	if res, err := service(box).Check(t.Context(), Job{Language: Asm, Source: "x"}); err != nil || res.Verdict != Solved || res.Trace != "" {
		t.Errorf("%+v %v", res, err)
	}
	// Other languages have none.
	box = &script{}
	if _, err := service(box).Check(t.Context(), Job{Language: C, Source: "x"}); err != nil || len(box.commands) != 2 {
		t.Errorf("C: %d commands", len(box.commands))
	}
}

// Story 3 of spec 011: "Show the assembly" compiles to Intel syntax at the
// level asked for, never runs, and hands the listing back apart.
func TestShowAssembly(t *testing.T) {
	c := assemblySteps(Job{Language: C, Assembly: "2", Relax: []string{"unused-parameter"}})
	if len(c) != 1 || c[0].args[0] != "gcc" || !slices.Contains(c[0].args, "-O2") || !slices.Contains(c[0].args, "-masm=intel") ||
		!slices.Contains(c[0].args, "-Wno-unused-parameter") || slices.ContainsFunc(c[0].args, func(a string) bool { return strings.HasPrefix(a, "-fsanitize") }) {
		t.Errorf("C: %v", c[0].args)
	}
	r := assemblySteps(Job{Language: Rust, Assembly: "0"})
	if r[0].args[0] != "rustc" || !slices.Contains(r[0].args, "--emit=asm") || !slices.Contains(r[0].args, "-Copt-level=0") {
		t.Errorf("Rust: %v", r[0].args)
	}
	box := &script{answers: []Outcome{{}, {Output: []byte("main:\n\tret\n")}}}
	res, err := service(box).Check(t.Context(), Job{Language: C, Source: "int main(void) { return 0; }", Assembly: "1"})
	if err != nil || res.Verdict != Solved || res.Assembly != "main:\n\tret\n" || len(res.Steps) != 1 || box.commands[1].Args[0] != "awk" {
		t.Errorf("%+v %v %+v", res, err, box.commands)
	}
	for _, j := range []Job{{Language: C, Source: "x", Assembly: "3"}, {Language: Go, Source: "x", Assembly: "1"}} {
		if _, err := service(&script{}).Check(t.Context(), j); !kernel.Is(err, kernel.Invalid) {
			t.Errorf("%+v: %v", j, err)
		}
	}
}
