// Package check is the core of the runner: which commands check a source
// text, in which order, and what their outcome means. It decides nothing
// about accounts or waiting; that is the backend's work.
package check

import (
	"archive/tar"
	"bytes"
	"context"
	"errors"
	"fmt"
	"maps"
	"regexp"
	"slices"
	"strings"
	"time"
	"unicode/utf8"

	"katalab/internal/kernel"
)

// MaxSource is the largest source text in bytes.
const MaxSource = 64 << 10

// Language of a source text.
type Language string

// The languages the sandbox has a compiler for.
const (
	Rust   Language = "rust"
	C      Language = "c"
	Go     Language = "go"
	Python Language = "python"
	Cpp    Language = "cpp"
	// Asm is x86-64 assembly in Intel syntax (spec 011).
	Asm Language = "asm"
)

// Job is one source text and how strictly to check it.
type Job struct {
	Language Language
	Source   string
	// HasTests runs the tests in the source too.
	HasTests bool
	// StrictLints makes every warning count.
	StrictLints bool
	// Files the program reads, by plain name.
	Files map[string]string
	// Relax names warnings of the C compiler that do not count.
	Relax []string
	// Assembly, if set, is the level of optimization ("0", "1" or "2"):
	// then the source is only compiled, to assembly, and never run
	// (spec 011, story 3). Only for C and Rust.
	Assembly string
}

// Verdict is the outcome of a job.
type Verdict string

// Every verdict there is.
const (
	Solved         Verdict = "solved"
	DoesNotCompile Verdict = "does_not_compile"
	TestsFailed    Verdict = "tests_failed"
	LintFailed     Verdict = "lint_failed"
	ProgramFailed  Verdict = "program_failed"
	TimeLimit      Verdict = "time_limit"
	MemoryLimit    Verdict = "memory_limit"
	OutputLimit    Verdict = "output_limit"
)

// Kind of a step.
type Kind string

// The steps, in the order they run.
const (
	Build Kind = "build"
	Test  Kind = "test"
	Lint  Kind = "lint"
	Run   Kind = "run"
)

// Step is one command that ran.
type Step struct {
	Kind      Kind
	ExitCode  int
	Output    string
	Truncated bool
	Duration  time.Duration
}

// Result of a job.
type Result struct {
	Verdict Verdict
	// Limit says in words which limit was hit; empty otherwise.
	Limit string
	Steps []Step
	// Assembly is the compiler's listing of a job with Assembly set,
	// without debug sections; Cut says it was longer than MaxAssembly.
	Assembly string
	Cut      bool
	// Trace is what asmrun recorded of a program in assembly for the
	// stepper (spec 011, story 2): JSON lines, up to MaxTrace.
	Trace string
}

// MaxTrace is the budget of a trace, apart from the output. asmrun stops at
// 2 MiB itself; the rest is room for its last line.
const MaxTrace = 2<<20 + 4<<10

// MaxAssembly is the budget of a listing, apart from the output.
const MaxAssembly = 512 << 10

// listing is the file the compiler writes assembly into.
const listing = "listing.s"

// noDebug drops the debug sections of a listing; what stays is code, data
// and the .loc lines that tie instructions to lines of the source.
const noDebug = `/^[ \t]*\.section[ \t]/ { keep = ($2 !~ /^\.debug/) } /^[ \t]*\.(text|data|bss)/ { keep = 1 } keep`

// Limits the core watches itself. The others belong to the sandbox.
type Limits struct {
	// BuildTime is for compiling, tests and lints together, RunTime for
	// running the program.
	BuildTime, RunTime time.Duration
	// Output in bytes, of all steps together.
	Output int
	// Memory in bytes; only named in the verdict, the sandbox enforces it.
	Memory int64
}

// Command to run in a sandbox.
type Command struct {
	Args  []string
	Stdin []byte
	// MaxOutput in bytes. One more, and the command is given up.
	MaxOutput int
}

// Outcome of a command.
type Outcome struct {
	// ExitCode is -1 if the sandbox ended together with the command.
	ExitCode int
	Output   []byte
	// Overflow: there was more output than allowed.
	Overflow bool
	Duration time.Duration
}

// Sandbox is the isolated place of one job.
type Sandbox interface {
	// Run returns when the command has ended, has written too much, or ctx
	// is done; then the error is the context's.
	Run(ctx context.Context, c Command) (Outcome, error)
	// OutOfMemory reports whether the memory limit was hit. killed says that
	// the last command died of SIGKILL, as it does when the kernel takes the
	// memory back; the sandbox may then wait a moment for its own word.
	OutOfMemory(ctx context.Context, killed bool) (bool, error)
	// Remove ends everything in the sandbox and leaves nothing. It works
	// after ctx of Run is done.
	Remove() error
}

// Sandboxes makes them.
type Sandboxes interface {
	Start(ctx context.Context) (Sandbox, error)
	// Count is how many exist at the moment.
	Count(ctx context.Context) (int, error)
}

// Service checks jobs.
type Service struct {
	Sandboxes Sandboxes
	Limits    Limits
	// Places bounds the jobs at the same time; its capacity is the number.
	Places chan struct{}
}

// step is a command and what its failure means.
type step struct {
	kind    Kind
	args    []string
	failure Verdict
}

// File is the name compilers show in their messages.
// Languages are those the sandbox has, as the runner names them.
var Languages = []Language{Rust, C, Go, Python, Cpp, Asm}

var file = map[Language]string{Rust: "exercise.rs", C: "exercise.c", Go: "exercise.go", Python: "exercise.py", Cpp: "exercise.cpp", Asm: "exercise.s"}

// Assembly: GNU as in Intel syntax without % before registers, and either a
// program of its own (_start, no C library) or a function that harness.c
// calls. No PIE, so that absolute addresses work as in the books. asmrun runs
// the program under ptrace and names the line of a crash
// (docker/sandbox-host/asmrun.c).
var (
	asmFlags     = []string{"--64", "-msyntax=intel", "-mnaked-reg", "-g", "--noexecstack"}
	harnessFlags = strings.Fields(`-std=c2x -O0 -g -Wall -Wextra -Werror -no-pie -fdiagnostics-color=always`)
	asmRun       = "/opt/katalab/asmrun"
)

// Flags of g++, like those of gcc: the current standard, warnings as errors,
// the sanitizers.
var cppFlags = strings.Fields(`-std=c++23 -Wall -Wextra -Werror -Wpedantic -Wshadow -Wformat=2 -Wundef -Wconversion -g
	-fsanitize=address,undefined -fdiagnostics-color=always`)

// goEnv is the environment of the go command: the read-only build cache of
// the image, made with the same flags, no network and no other toolchain.
var goEnv = []string{"env", "HOME=/tmp", "GOCACHE=/opt/gocache", "GOTOOLCHAIN=local", "GOPROXY=off", "GOFLAGS=-trimpath", "CGO_ENABLED=0"}

// Rustlings' own lint settings (dev/Cargo.toml of version 6.5).
var (
	rustLints   = []string{"-Funsafe_code", "-Funstable_features", "-Adead_code"}
	clippyLints = []string{"-Fclippy::todo", "-Fclippy::empty_loop", "-Dclippy::infinite_loop", "-Dclippy::mem_forget"}
)

// Flags of the Makefile of a-hariti/clings for gcc.
var cFlags = strings.Fields(`-Wall -Wextra -Werror -Wpedantic -Wshadow -Wformat=2 -Wundef -std=c2x -g
	-fsanitize=address,undefined -I /opt/clings/include
	-Wconversion -Wlogical-op -Wduplicated-cond -Wduplicated-branches -fdiagnostics-color=always`)

// relaxable are the warnings an exercise of Clings may switch off.
var relaxable = []string{"unused-parameter", "unused-variable", "sign-conversion"}

var plainName = regexp.MustCompile(`^[a-z0-9_]+\.[a-z]+$`)

// steps are the fixed commands of a language. Nothing of them comes from the
// caller.
func steps(j Job) []step {
	src := file[j.Language]
	switch j.Language {
	case Go:
		// Files of Go are built along: the harness of a problem is one.
		srcs := []string{src}
		for _, name := range slices.Sorted(maps.Keys(j.Files)) {
			if strings.HasSuffix(name, ".go") {
				srcs = append(srcs, name)
			}
		}
		return []step{
			{Build, slices.Concat(goEnv, []string{"go", "build", "-o", "program"}, srcs), DoesNotCompile},
			{Lint, slices.Concat(goEnv, []string{"go", "vet"}, srcs), LintFailed},
			{Run, []string{"./program"}, ProgramFailed},
		}
	case Cpp:
		return []step{
			{Build, slices.Concat([]string{"g++"}, cppFlags, []string{src, "-o", "program"}), DoesNotCompile},
			{Run, []string{"./program"}, ProgramFailed},
		}
	case Asm:
		link := []string{"ld", "exercise.o", "-o", "program"}
		if _, ok := j.Files["harness.c"]; ok {
			link = slices.Concat([]string{"gcc"}, harnessFlags, []string{"harness.c", "exercise.o", "-o", "program"})
		}
		return []step{
			{Build, slices.Concat([]string{"as"}, asmFlags, []string{src, "-o", "exercise.o"}), DoesNotCompile},
			{Build, link, DoesNotCompile},
			{Run, []string{asmRun, "./program"}, ProgramFailed},
		}
	case Python:
		// Isolated: no environment, no user site, no bytecode files.
		return []step{
			{Build, []string{"python3", "-I", "-B", "-c", "import sys; compile(open(sys.argv[1]).read(), sys.argv[1], 'exec')", src}, DoesNotCompile},
			{Run, []string{"python3", "-I", "-B", src}, ProgramFailed},
		}
	}
	if j.Language == C {
		gcc := append([]string{"gcc"}, cFlags...)
		for _, w := range j.Relax {
			gcc = append(gcc, "-Wno-"+w)
		}
		return []step{
			{Build, append(gcc, src, "-o", "program"), DoesNotCompile},
			{Run, []string{"./program"}, ProgramFailed},
		}
	}
	common := append([]string{"--edition=2024", "--color=always", "--extern=tokio=/opt/crates/libtokio.rlib", "-L/opt/crates"}, rustLints...)
	rustc := append([]string{"rustc"}, common...)
	clippy := append([]string{"clippy-driver", "--test", "--emit=metadata"}, common...)
	clippy = append(clippy, clippyLints...)
	if j.StrictLints {
		clippy = append(clippy, "-Dwarnings")
	}
	list := []step{{Build, append(rustc[:len(rustc):len(rustc)], "-Cpanic=abort", src, "-o", "program"), DoesNotCompile}}
	if j.HasTests {
		list = append(list,
			step{Build, append(rustc[:len(rustc):len(rustc)], "--test", src, "-o", "tests"), DoesNotCompile},
			step{Test, []string{"./tests", "--color=always", "--format=pretty"}, TestsFailed})
	}
	return append(list,
		step{Lint, append(clippy, src, "-o", "lint.rmeta"), LintFailed},
		step{Run, []string{"./program"}, ProgramFailed})
}

// trace fetches what asmrun recorded, whatever the program did. A sandbox
// that is gone or a file that is missing mean no trace, not a failed run.
func (s *Service) trace(ctx context.Context, box Sandbox) string {
	ctx, cancel := context.WithTimeout(ctx, 5*time.Second)
	defer cancel()
	out, err := box.Run(ctx, Command{Args: []string{"cat", "trace.jsonl"}, MaxOutput: MaxTrace})
	if err != nil || out.ExitCode != 0 || out.Overflow || !utf8.Valid(out.Output) {
		return ""
	}
	return string(out.Output)
}

// assemblySteps compile without running: the build command of the
// language, told to write assembly in Intel syntax at the level asked for.
// C leaves out the sanitizers, whose calls would drown the learner's code,
// and -Werror: some warnings come only with optimization, and a listing is
// no verdict on the code.
func assemblySteps(j Job) []step {
	src := file[j.Language]
	if j.Language == C {
		gcc := []string{"gcc"}
		for _, f := range cFlags {
			if !strings.HasPrefix(f, "-fsanitize") && f != "-Werror" {
				gcc = append(gcc, f)
			}
		}
		for _, w := range j.Relax {
			gcc = append(gcc, "-Wno-"+w)
		}
		gcc = append(gcc, "-g1", "-O"+j.Assembly, "-S", "-masm=intel", "-fno-asynchronous-unwind-tables", src, "-o", listing)
		return []step{{Build, gcc, DoesNotCompile}}
	}
	rustc := append([]string{"rustc", "--edition=2024", "--color=always", "--extern=tokio=/opt/crates/libtokio.rlib", "-L/opt/crates"}, rustLints...)
	rustc = append(rustc, "-Cpanic=abort", "--emit=asm", "-Copt-level="+j.Assembly, "-Cdebuginfo=1",
		"-Cllvm-args=-x86-asm-syntax=intel", src, "-o", listing)
	return []step{{Build, rustc, DoesNotCompile}}
}

func (j Job) validate() error {
	switch {
	case j.Assembly != "" && j.Assembly != "0" && j.Assembly != "1" && j.Assembly != "2":
		return kernel.Fail(kernel.Invalid, "the level of optimization is 0, 1 or 2, not %q", j.Assembly)
	case j.Assembly != "" && j.Language != C && j.Language != Rust:
		return kernel.Fail(kernel.Invalid, "the assembly can be shown for C and Rust only")
	case file[j.Language] == "":
		return kernel.Fail(kernel.Invalid, "there is no compiler for %q", j.Language)
	case strings.TrimSpace(j.Source) == "":
		return kernel.Fail(kernel.Invalid, "the source text is empty")
	case len(j.Source) > MaxSource:
		return kernel.Fail(kernel.Invalid, "the source text is larger than %d KiB", MaxSource>>10)
	case !utf8.ValidString(j.Source) || strings.ContainsRune(j.Source, 0):
		return kernel.Fail(kernel.Invalid, "the source is not a text in UTF-8")
	}
	size := 0
	for name, text := range j.Files {
		if size += len(text); size > MaxSource || !plainName.MatchString(name) || strings.HasPrefix(name, "exercise.") {
			return kernel.Fail(kernel.Invalid, "the file %q is not possible", name)
		}
	}
	for _, w := range j.Relax {
		if !slices.Contains(relaxable, w) {
			return kernel.Fail(kernel.Invalid, "the warning %q always counts", w)
		}
	}
	return nil
}

// archive packs the source and the files as they go into the sandbox.
func (j Job) archive() []byte {
	var b bytes.Buffer
	w := tar.NewWriter(&b)
	put := func(name, text string) {
		// Writing into memory does not fail, and the names were checked.
		_ = w.WriteHeader(&tar.Header{Name: name, Mode: 0o644, Size: int64(len(text))})
		_, _ = w.Write([]byte(text))
	}
	put(file[j.Language], j.Source)
	for _, name := range slices.Sorted(maps.Keys(j.Files)) {
		put(name, j.Files[name])
	}
	_ = w.Close()
	return b.Bytes()
}

// Check runs a job in a fresh sandbox. It returns an error only if it could
// not find out the verdict.
func (s *Service) Check(ctx context.Context, j Job) (Result, error) {
	if err := j.validate(); err != nil {
		return Result{}, err
	}
	select {
	case s.Places <- struct{}{}:
		defer func() { <-s.Places }()
	case <-ctx.Done():
		return Result{}, kernel.Fail(kernel.Exhausted, "every place of this runner is taken")
	}
	box, err := s.Sandboxes.Start(ctx)
	if err != nil {
		return Result{}, err
	}
	res, err := s.run(ctx, box, j)
	if removed := box.Remove(); removed != nil {
		// A sandbox that stays is worse than a lost verdict.
		return Result{}, errors.Join(err, fmt.Errorf("remove sandbox: %w", removed))
	}
	return res, err
}

func (s *Service) run(ctx context.Context, box Sandbox, j Job) (Result, error) {
	res := Result{Verdict: Solved}
	// The first command also puts the files into the sandbox.
	write := []string{"sh", "-c", `tar -xf - --no-same-owner && exec "$@"`, "sh"}
	stdin := j.archive()
	left := s.Limits.Output

	building, cancelBuilding := context.WithTimeout(ctx, s.Limits.BuildTime)
	defer cancelBuilding()
	list := steps(j)
	if j.Assembly != "" {
		list = assemblySteps(j)
	}
	for _, st := range list {
		phase, limit, what := building, s.Limits.BuildTime, "compiling and testing"
		if st.kind == Run {
			running, cancel := context.WithTimeout(ctx, s.Limits.RunTime)
			defer cancel()
			phase, limit, what = running, s.Limits.RunTime, "running"
		}
		out, err := box.Run(phase, Command{Args: append(write, st.args...), Stdin: stdin, MaxOutput: left})
		write, stdin = nil, nil
		if ctx.Err() != nil {
			return Result{}, context.Cause(ctx)
		}
		timeout := errors.Is(phase.Err(), context.DeadlineExceeded)
		if err != nil && !timeout {
			return Result{}, err
		}
		done := Step{
			Kind: st.kind, ExitCode: out.ExitCode, Truncated: out.Overflow, Duration: out.Duration,
			Output: strings.ToValidUTF8(string(out.Output), "�"),
		}
		if st.kind == Run && j.Language == Asm {
			res.Trace = s.trace(ctx, box)
		}
		failed := timeout || out.Overflow || out.ExitCode != 0
		if st.kind == Build && !failed {
			done.Output = "" // the lints repeat the warnings
		}
		left -= len(done.Output)
		res.Steps = append(res.Steps, done)
		if !failed {
			continue
		}
		res.Verdict = st.failure
		// 128: under gVisor the sandbox itself may end with the program.
		oom, err := box.OutOfMemory(ctx, out.ExitCode == 137 || out.ExitCode == 128 || out.ExitCode == -1)
		if err != nil {
			return Result{}, err
		}
		switch {
		case oom:
			res.Verdict, res.Limit = MemoryLimit, fmt.Sprintf("%d MB of memory", s.Limits.Memory>>20)
		case out.Overflow:
			res.Verdict, res.Limit = OutputLimit, fmt.Sprintf("%d KiB of output", s.Limits.Output>>10)
		case timeout:
			res.Verdict, res.Limit = TimeLimit, fmt.Sprintf("%g seconds for %s", limit.Seconds(), what)
		}
		return res, nil
	}
	if j.Assembly != "" {
		out, err := box.Run(building, Command{Args: []string{"awk", noDebug, listing}, MaxOutput: MaxAssembly})
		if ctx.Err() != nil {
			return Result{}, context.Cause(ctx)
		}
		if err != nil && !errors.Is(building.Err(), context.DeadlineExceeded) {
			return Result{}, err
		}
		res.Assembly, res.Cut = strings.ToValidUTF8(string(out.Output), "�"), out.Overflow
	}
	return res, nil
}
