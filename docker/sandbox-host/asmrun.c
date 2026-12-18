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
#define _GNU_SOURCE
#include <errno.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/ptrace.h>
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
	int pass = 0;
	for (;;) {
		if (ptrace(PTRACE_CONT, pid, 0, pass) < 0 && errno != ESRCH) {
			perror("ptrace");
			return 125;
		}
		if (waitpid(pid, &st, 0) < 0) {
			perror("waitpid");
			return 125;
		}
		if (WIFEXITED(st) || WIFSIGNALED(st)) break;
		int sig = WSTOPSIG(st);
		pass = sig;
		if (!fatal(sig) && sig != SIGTRAP) continue;
		struct user_regs_struct r;
		siginfo_t si;
		memset(&si, 0, sizeof si);
		ptrace(PTRACE_GETREGS, pid, 0, &r);
		ptrace(PTRACE_GETSIGINFO, pid, 0, &si);
		if (sig == SIGTRAP && si.si_code > 0 && si.si_code != 128) continue; // not an int3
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
