package rpc_test

import (
	"slices"
	"strconv"
	"strings"
	"sync"
	"testing"
	"time"

	"katalab/asm"
	"katalab/exercises"
	pb "katalab/gen/katalab/runner/v1"
)

// Spec 011, FR-003: every exercise of the assembly course passes with its
// model solution and fails with its starter, in the real sandbox.
func TestAssemblyExercises(t *testing.T) {
	c := runner(t)
	course, all := asm.Load()
	var wg sync.WaitGroup
	places := make(chan struct{}, 4)
	for _, l := range course.Lessons {
		for _, id := range l.Exercises {
			e := all[id]
			for _, which := range []string{"solution", "starter"} {
				source := e.Solution
				if which == "starter" {
					source = e.Starter
				}
				wg.Go(func() {
					places <- struct{}{}
					defer func() { <-places }()
					res, err := c.Check(t.Context(), &pb.CheckRequest{Language: "asm", Source: source, Files: e.Files()})
					if err != nil {
						t.Errorf("%s %s: %v", id, which, err)
						return
					}
					out := ""
					for _, s := range res.Steps {
						out += s.Output
					}
					if (res.Verdict == "solved") != (which == "solution") {
						t.Errorf("%s %s: %s\n%s", id, which, res.Verdict, out)
					}
				})
			}
		}
	}
	wg.Wait()
}

// Story 1, scenarios 2 and 4: an assembler error names its line, and a crash
// names the signal, the address and the line.
func TestAssemblyErrors(t *testing.T) {
	c := runner(t)
	res, out := run(t, c, &pb.CheckRequest{Language: "asm", Source: ".globl _start\n_start:\n    mov rax, rbx, rcx\n"})
	if res.Verdict != "does_not_compile" || !strings.Contains(out, "exercise.s:3") {
		t.Errorf("%s\n%s", res.Verdict, out)
	}
	res, out = run(t, c, &pb.CheckRequest{Language: "asm", Source: ".globl _start\n_start:\n    xor eax, eax\n    mov rax, [rax]\n"})
	if res.Verdict != "program_failed" || !strings.Contains(out, "SIGSEGV") || !strings.Contains(out, "line 4") ||
		!strings.Contains(out, "mov rax, [rax]") || !strings.Contains(out, "address 0x0") {
		t.Errorf("%s\n%s", res.Verdict, out)
	}
}

// Spec 011, story 3 and SC-003: the assembly of every exercise of Clings and
// Rustlings, from its solution, at every level, within 2 seconds, never run.
func TestShowAssembly(t *testing.T) {
	c := runner(t)
	type took struct {
		id string
		d  time.Duration
	}
	var mu sync.Mutex
	var all []took
	var wg sync.WaitGroup
	places := make(chan struct{}, 2)
	for _, e := range exercises.All() {
		for _, level := range []string{"0", "2"} {
			wg.Go(func() {
				places <- struct{}{}
				defer func() { <-places }()
				start := time.Now()
				res, err := c.Check(t.Context(), &pb.CheckRequest{Language: e.Language, Source: e.Solution, Files: e.Files, Relax: e.Relax, Assembly: level})
				d := time.Since(start)
				if err != nil {
					t.Errorf("%s -O%s: %v", e.ID, level, err)
					return
				}
				if res.Verdict != "solved" || !strings.Contains(res.Assembly, ".loc") || len(res.Steps) != 1 || res.Steps[0].Kind != "build" {
					t.Errorf("%s -O%s: %s, %d bytes, cut %v\n%.1000s", e.ID, level, res.Verdict, len(res.Assembly), res.Cut, res.Steps[0].Output)
				}
				mu.Lock()
				all = append(all, took{e.ID + " -O" + level, d})
				mu.Unlock()
			})
		}
	}
	wg.Wait()
	slices.SortFunc(all, func(a, b took) int { return int(b.d - a.d) })
	for _, x := range all[:min(5, len(all))] {
		t.Logf("slowest: %s %s", x.id, x.d.Round(time.Millisecond))
		if x.d > 2*time.Second {
			t.Errorf("%s took %s (SC-003: 2 s)", x.id, x.d.Round(time.Millisecond))
		}
	}
	// A program that would print is not run.
	res, _ := run(t, c, &pb.CheckRequest{Language: "c", Source: "#include <stdio.h>\nint main(void) { puts(\"RAN\"); return 0; }\n", Assembly: "1"})
	if strings.Contains(res.Steps[0].Output, "RAN") || !strings.Contains(res.Assembly, "puts") {
		t.Errorf("%+v", res)
	}
}

// Spec 011, story 2 and SC-002: a run in assembly brings the trace of its
// steps: to the end, to a crash, or cut at 5,000 steps without changing
// the verdict, all within 3 seconds.
func TestAssemblyTrace(t *testing.T) {
	c := runner(t)
	loop := func(n int) string {
		return ".globl _start\n_start:\n    mov ecx, " + strconv.Itoa(n) + "\n1:\n    dec ecx\n    jnz 1b\n    mov eax, 60\n    xor edi, edi\n    syscall\n"
	}
	for _, x := range []struct {
		name, source, verdict, end string
		steps                      int
	}{
		{"short", loop(3), "solved", `{"end":"exit","steps":10}`, 10},
		{"crash", ".globl _start\n_start:\n    xor eax, eax\n    mov rax, [rax]\n", "program_failed", `{"end":"SIGSEGV","steps":2}`, 2},
		{"long", loop(100000), "solved", `{"end":"steps","steps":5000}`, 5000},
	} {
		start := time.Now()
		res, err := c.Check(t.Context(), &pb.CheckRequest{Language: "asm", Source: x.source})
		took := time.Since(start)
		if err != nil {
			t.Fatal(err)
		}
		lines := strings.Split(strings.TrimSpace(res.Trace), "\n")
		if res.Verdict != x.verdict || lines[0] != `{"v":1}` || lines[len(lines)-1] != x.end || len(lines) != x.steps+2 {
			t.Errorf("%s: %s, %d lines, last %q", x.name, res.Verdict, len(lines), lines[len(lines)-1])
		}
		t.Logf("%s: %d bytes of trace in %s", x.name, len(res.Trace), took.Round(time.Millisecond))
		if took > 3*time.Second {
			t.Errorf("%s took %s (SC-002: 3 s)", x.name, took.Round(time.Millisecond))
		}
	}
	// Through a harness: only the lines of exercise.s.
	e := asm.Load
	_, all := e()
	res, err := c.Check(t.Context(), &pb.CheckRequest{Language: "asm", Source: all["sum-array"].Solution, Files: all["sum-array"].Files()})
	if err != nil || res.Verdict != "solved" || !strings.Contains(res.Trace, `"l":`) || strings.Contains(res.Trace, `"l":0`) {
		t.Errorf("%v %s\n%.500s", err, res.GetVerdict(), res.GetTrace())
	}
}
