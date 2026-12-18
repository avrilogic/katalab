// asmrun runs a learner's program of the assembly course (spec 011) under
// ptrace, so that a crash can be named with the instruction and its line.
//
//   asmrun ./program
//
// The program's output passes through, and asmrun ends with its exit code.
// If it dies of a signal, asmrun says which, where, and on which line of
// exercise.s, and ends with 128 plus the signal. If the files
// expected_exit.txt or expected_output.txt are there, it compares them and ends with
// 1 when something differs. It runs inside the sandbox like the program
// itself and has no more rights than it.
//
// It also writes the trace of the stepper (spec 011, story 2) into
// trace.jsonl: the first 5,000 instructions of exercise.s, one line each
// with the line of the source, the registers and flags that changed and the
// changed words of the stack. Code outside exercise.s (the C library, the
// harness) runs between breakpoints without being recorded.
#define _GNU_SOURCE
#include <errno.h>
#include <stdarg.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/ptrace.h>
#include <sys/uio.h>
#include <sys/user.h>
#include <sys/wait.h>
#include <unistd.h>

#define MAX_COMPARED (64 << 10)

static const char *about(int sig) {
	switch (sig) {
	case SIGSEGV: return "invalid memory access";
	case SIGBUS: return "misaligned or missing memory";
	case SIGILL: return "an instruction the processor does not know";
	case SIGFPE: return "division by zero, or a quotient too large";
	case SIGTRAP: return "a breakpoint (int3)";
	case SIGABRT: return "abort";
	default: return "a signal";
	}
}

static int fatal(int sig) {
	return sig == SIGSEGV || sig == SIGBUS || sig == SIGILL || sig == SIGFPE || sig == SIGABRT || sig == SIGSYS;
}

// line finds the line of an address with addr2line; 0 if it is not in
// exercise.s.
static int line(const char *program, unsigned long long at) {
	char cmd[512], out[512];
	snprintf(cmd, sizeof cmd, "addr2line -e '%s' 0x%llx 2>/dev/null", program, at);
	FILE *p = popen(cmd, "r");
	if (!p) return 0;
	int n = 0;
	if (fgets(out, sizeof out, p)) {
		char *colon = strrchr(out, ':');
		if (colon && strstr(out, "exercise.s")) n = atoi(colon + 1);
	}
	pclose(p);
	return n;
}

// text prints line n of exercise.s, indented.
static void text(int n) {
	FILE *f = fopen("exercise.s", "r");
	if (!f) return;
	char buf[512];
	for (int i = 1; fgets(buf, sizeof buf, f); i++) {
		if (i == n) {
			buf[strcspn(buf, "\n")] = 0;
			fprintf(stderr, "    %d | %s\n", n, buf);
			break;
		}
	}
	fclose(f);
}

static char *slurp(const char *name, size_t *len) {
	FILE *f = fopen(name, "r");
	if (!f) return NULL;
	char *buf = malloc(MAX_COMPARED + 1);
	*len = fread(buf, 1, MAX_COMPARED, f);
	buf[*len] = 0;
	fclose(f);
	return buf;
}


// --- The trace ---------------------------------------------------------------

#define MAX_STEPS 5000
#define MAX_TRACE (2 << 20)
#define STACK_WORDS 16
#define SEEN_SLOTS 8192

typedef struct {
	unsigned long long addr;
	int line;
	unsigned char byte; // the original first byte under a breakpoint
} spot;

static spot *spots;
static int nspots;
static FILE *trace;
static long traced, written;
static int tracing;

static int by_addr(const void *a, const void *b) {
	unsigned long long x = ((const spot *)a)->addr, y = ((const spot *)b)->addr;
	return x < y ? -1 : x > y;
}

// lines reads which addresses belong to which line of exercise.s from the
// debug information of the program.
static void lines(const char *program) {
	char cmd[512], buf[512], name[256];
	snprintf(cmd, sizeof cmd, "readelf --debug-dump=decodedline '%s' 2>/dev/null", program);
	FILE *p = popen(cmd, "r");
	if (!p) return;
	int cap = 0;
	while (fgets(buf, sizeof buf, p)) {
		int n;
		unsigned long long at;
		if (sscanf(buf, "%255s %d %llx", name, &n, &at) != 3) continue;
		size_t len = strlen(name);
		if (len < 10 || strcmp(name + len - 10, "exercise.s") != 0 || n <= 0) continue;
		if (nspots == cap) {
			cap = cap ? cap * 2 : 64;
			spots = realloc(spots, cap * sizeof *spots);
		}
		spots[nspots++] = (spot){at, n, 0};
	}
	pclose(p);
	qsort(spots, nspots, sizeof *spots, by_addr);
	int k = 0;
	for (int i = 0; i < nspots; i++)
		if (k == 0 || spots[k - 1].addr != spots[i].addr) spots[k++] = spots[i];
	nspots = k;
}

static spot *find(unsigned long long at) {
	spot key = {at, 0, 0};
	return bsearch(&key, spots, nspots, sizeof *spots, by_addr);
}

// arm puts a breakpoint on every instruction of exercise.s, disarm takes
// them away; one byte each, so neighbours in one word do not disturb.
static void arm(pid_t pid) {
	for (int i = 0; i < nspots; i++) {
		errno = 0;
		long w = ptrace(PTRACE_PEEKTEXT, pid, spots[i].addr, 0);
		if (errno) continue;
		spots[i].byte = (unsigned char)(w & 0xff);
		ptrace(PTRACE_POKETEXT, pid, spots[i].addr, (w & ~0xffL) | 0xcc);
	}
}

static void disarm(pid_t pid) {
	for (int i = nspots - 1; i >= 0; i--) {
		errno = 0;
		long w = ptrace(PTRACE_PEEKTEXT, pid, spots[i].addr, 0);
		if (errno) continue;
		ptrace(PTRACE_POKETEXT, pid, spots[i].addr, (w & ~0xffL) | spots[i].byte);
	}
}

static const char *names[] = {"rax", "rbx", "rcx", "rdx", "rsi", "rdi", "rbp", "rsp", "r8", "r9",
	"r10", "r11", "r12", "r13", "r14", "r15", "rip"};

static void values(const struct user_regs_struct *r, unsigned long long v[17]) {
	unsigned long long a[17] = {r->rax, r->rbx, r->rcx, r->rdx, r->rsi, r->rdi, r->rbp, r->rsp, r->r8, r->r9,
		r->r10, r->r11, r->r12, r->r13, r->r14, r->r15, r->rip};
	memcpy(v, a, sizeof a);
}

static unsigned long long last[17], last_flags;
static struct {
	unsigned long long addr, value;
	int used;
} seen[SEEN_SLOTS];

static int changed(unsigned long long addr, unsigned long long value) {
	unsigned h = (unsigned)((addr >> 3) * 2654435761u) % SEEN_SLOTS;
	for (int i = 0; i < SEEN_SLOTS; i++, h = (h + 1) % SEEN_SLOTS) {
		if (!seen[h].used) {
			seen[h].used = 1, seen[h].addr = addr, seen[h].value = value;
			return 1;
		}
		if (seen[h].addr == addr) {
			if (seen[h].value == value) return 0;
			seen[h].value = value;
			return 1;
		}
	}
	return 1;
}

static void put(const char *fmt, ...) __attribute__((format(printf, 1, 2)));
static void put(const char *fmt, ...) {
	va_list ap;
	va_start(ap, fmt);
	int n = vfprintf(trace, fmt, ap);
	va_end(ap);
	if (n > 0) written += n;
}

// record writes one step: the state before the instruction at rip runs.
// It tells whether that instruction is an int3, read in the same call as the
// stack: each call to the stopped program costs time under gVisor.
static int record(pid_t pid, const struct user_regs_struct *r, int line) {
	unsigned long long v[17];
	values(r, v);
	put("{\"l\":%d,\"r\":{", line);
	int first = 1;
	for (int i = 0; i < 17; i++) {
		if (traced > 0 && v[i] == last[i]) continue;
		put("%s\"%s\":\"%llx\"", first ? "" : ",", names[i], v[i]);
		first = 0;
	}
	put("}");
	if (traced == 0 || r->eflags != last_flags) put(",\"f\":\"%llx\"", r->eflags);
	unsigned long long words[STACK_WORDS];
	unsigned char op = 0;
	struct iovec local[2] = {{&op, 1}, {words, sizeof words}};
	struct iovec remote[2] = {{(void *)r->rip, 1}, {(void *)r->rsp, sizeof words}};
	ssize_t got = process_vm_readv(pid, local, 2, remote, 2, 0) - 1;
	first = 1;
	for (int i = 0; got > 0 && i < (int)(got / 8); i++) {
		unsigned long long at = r->rsp + 8 * (unsigned long long)i;
		if (!changed(at, words[i])) continue;
		put("%s\"%llx\":\"%llx\"", first ? ",\"m\":{" : ",", at, words[i]);
		first = 0;
	}
	if (!first) put("}");
	put("}\n");
	memcpy(last, v, sizeof last);
	last_flags = r->eflags;
	traced++;
	return op == 0xcc;
}

static void finish(const char *how) {
	if (!trace) return;
	put("{\"end\":\"%s\",\"steps\":%ld}\n", how, traced);
	fclose(trace);
	trace = NULL;
	tracing = 0;
}

// step single-steps through exercise.s from a breakpoint until the program
// leaves it, ends or crashes. It returns 0 when the program left exercise.s
// or the trace is full, otherwise the status of waitpid in *st and 1.
static int step(pid_t pid, int *st, int *sig) {
	for (;;) {
		struct user_regs_struct r;
		if (ptrace(PTRACE_GETREGS, pid, 0, &r) < 0) return 0;
		spot *s = find(r.rip);
		if (!s) return 0;
		if (traced >= MAX_STEPS || written >= MAX_TRACE) {
			finish(traced >= MAX_STEPS ? "steps" : "bytes");
			return 0;
		}
		int int3 = record(pid, &r, s->line);
		if (ptrace(PTRACE_SINGLESTEP, pid, 0, 0) < 0) return 0;
		if (waitpid(pid, st, 0) < 0) return 0;
		if (WIFEXITED(*st) || WIFSIGNALED(*st)) return 1;
		*sig = WSTOPSIG(*st);
		if (*sig != SIGTRAP || int3) return 1; // a signal, or an int3 of the learner's
	}
}

int main(int argc, char **argv) {
	if (argc < 2) {
		fprintf(stderr, "usage: asmrun ./program\n");
		return 2;
	}
	size_t want_len = 0;
	char *want = slurp("expected_output.txt", &want_len);
	size_t exit_len = 0;
	char *exit_text = slurp("expected_exit.txt", &exit_len);
	fflush(stdout);

	pid_t pid = fork();
	if (pid < 0) {
		perror("fork");
		return 125;
	}
	if (pid == 0) {
		if (want && !freopen("/tmp/.asmrun-output", "w", stdout)) _exit(126);
		if (ptrace(PTRACE_TRACEME, 0, 0, 0) < 0) _exit(126);
		execv(argv[1], argv + 1);
		perror("exec");
		_exit(127);
	}
	int st;
	if (waitpid(pid, &st, 0) < 0 || !WIFSTOPPED(st)) {
		fprintf(stderr, "the program did not start\n");
		return 125;
	}
	// Ends with the tracer: nothing may run on untraced.
	ptrace(PTRACE_SETOPTIONS, pid, 0, PTRACE_O_EXITKILL);
	lines(argv[1]);
	if (nspots > 0 && (trace = fopen("trace.jsonl", "w"))) {
		tracing = 1;
		put("{\"v\":1}\n");
		arm(pid);
	}
	int pass = 0, stepped = 0;
	for (;;) {
		if (!stepped) {
			if (ptrace(PTRACE_CONT, pid, 0, pass) < 0 && errno != ESRCH) {
				perror("ptrace");
				return 125;
			}
			if (waitpid(pid, &st, 0) < 0) {
				perror("waitpid");
				return 125;
			}
		}
		stepped = 0;
		if (WIFEXITED(st) || WIFSIGNALED(st)) break;
		int sig = WSTOPSIG(st);
		pass = sig;
		if (sig == SIGTRAP && tracing) {
			struct user_regs_struct r;
			ptrace(PTRACE_GETREGS, pid, 0, &r);
			if (find(r.rip - 1)) {
				// One of ours: back to the instruction, then step through.
				r.rip -= 1;
				ptrace(PTRACE_SETREGS, pid, 0, &r);
				disarm(pid);
				pass = 0;
				if (step(pid, &st, &sig)) {
					stepped = 1;
					if (!WIFEXITED(st) && !WIFSIGNALED(st)) {
						pass = sig;
						if (fatal(sig) || sig == SIGTRAP) goto crashed;
						// Another signal: passed on, and on untraced to the next breakpoint.
						stepped = 0;
						if (tracing) arm(pid);
					}
					continue;
				}
				if (tracing) arm(pid);
				continue;
			}
		}
		if (!fatal(sig) && sig != SIGTRAP) continue;
	crashed:;
		struct user_regs_struct r;
		siginfo_t si;
		memset(&si, 0, sizeof si);
		ptrace(PTRACE_GETREGS, pid, 0, &r);
		ptrace(PTRACE_GETSIGINFO, pid, 0, &si);
		if (sig == SIGTRAP && si.si_code > 0 && si.si_code != SI_KERNEL) continue; // not an int3
		if (trace) {
			char how[32];
			snprintf(how, sizeof how, "SIG%s", sigabbrev_np(sig) ? sigabbrev_np(sig) : "?");
			finish(how);
		}
		fflush(stdout);
		if (want) {
			size_t n;
			char *got = slurp("/tmp/.asmrun-output", &n);
			if (got) fwrite(got, 1, n, stdout), fflush(stdout);
		}
		// int3 stops after the instruction.
		unsigned long long at = sig == SIGTRAP ? r.rip - 1 : r.rip;
		fprintf(stderr, "\nThe program crashed: SIG%s (%s) at address 0x%llx", sigabbrev_np(sig) ? sigabbrev_np(sig) : "?", about(sig), at);
		int n = line(argv[1], at);
		if (n > 0) {
			fprintf(stderr, ", line %d of exercise.s:\n", n);
			text(n);
		} else {
			fprintf(stderr, ", outside exercise.s (in the C library or the harness).\n");
		}
		if (sig == SIGSEGV || sig == SIGBUS) fprintf(stderr, "It tried to use the memory at address 0x%llx.\n", (unsigned long long)si.si_addr);
		if (sig == SIGTRAP) {
			kill(pid, SIGKILL);
			waitpid(pid, &st, 0);
			return 128 + SIGTRAP;
		}
		ptrace(PTRACE_CONT, pid, 0, sig);
		waitpid(pid, &st, 0);
		return 128 + sig;
	}
	finish("exit");
	int code = WIFEXITED(st) ? WEXITSTATUS(st) : 128 + WTERMSIG(st);
	if (WIFSIGNALED(st)) fprintf(stderr, "\nThe program was ended by SIG%s.\n", sigabbrev_np(WTERMSIG(st)) ? sigabbrev_np(WTERMSIG(st)) : "?");
	int wrong = 0;
	if (want) {
		size_t n;
		char *got = slurp("/tmp/.asmrun-output", &n);
		if (!got) got = calloc(1, 1), n = 0;
		fwrite(got, 1, n, stdout);
		fflush(stdout);
		if (n != want_len || memcmp(got, want, n) != 0) {
			fprintf(stderr, "\nThe output is not the expected one. Expected:\n%s", want);
			if (want_len == 0 || want[want_len - 1] != '\n') fprintf(stderr, "\n");
			wrong = 1;
		}
	}
	if (exit_text && WIFEXITED(st)) {
		int expected = atoi(exit_text);
		if (code != expected) {
			fprintf(stderr, "\nThe exit code is %d, expected %d.\n", code, expected);
			wrong = 1;
		}
	}
	if (wrong) return 1;
	if (exit_text && WIFEXITED(st)) return 0;
	return code;
}
