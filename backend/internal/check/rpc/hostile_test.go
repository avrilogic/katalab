package rpc_test

import (
	"context"
	"strings"
	"sync"
	"testing"
	"time"

	pb "katalab/gen/katalab/runner/v1"
)

// asmExit ends a program of the assembly course with 0.
const asmExit = `    mov eax, 60
    xor edi, edi
    syscall`

// Programs that want out, or want everything. Each must end with the verdict
// expected here, and nothing of it may stay (SC-002).
func TestHostile(t *testing.T) {
	c := runner(t)
	for name, h := range map[string]struct {
		language, source string
		verdict          string
		has, hasNot      []string
	}{
		"endless loop": {
			"rust", `fn main() { let mut i = 0u64; while i < u64::MAX { i = std::hint::black_box(i + 1); } }`,
			"time_limit", nil, nil,
		},
		"sleeps": {
			"c", `#include <unistd.h>
int main(void) { for (;;) { sleep(1000); } }`,
			"time_limit", nil, nil,
		},
		"memory": {
			"rust", `fn main() { let mut v: Vec<Vec<u8>> = vec![]; while v.len() < 1_000_000 { v.push(vec![1u8; 16 << 20]); } println!("{}", v.len()); }`,
			"memory_limit", nil, nil,
		},
		"fork bomb": {
			"c", `#include <unistd.h>
int main(void) { for (;;) { (void)!fork(); } }`,
			"", nil, nil, // bounded in any case; which limit is first is chance
		},
		"threads": {
			"rust", `fn main() { let mut v = vec![]; for _ in 0..1_000_000 { v.push(std::thread::spawn(|| std::thread::sleep(std::time::Duration::from_secs(60)))); } for h in v { h.join().unwrap(); } }`,
			"", nil, nil,
		},
		"disk": {
			"rust", `use std::io::Write;
fn main() { let mut f = std::fs::File::create("/tmp/x").unwrap(); for _ in 0..100_000 { f.write_all(&[1u8; 1 << 20]).unwrap(); } }`,
			"program_failed", []string{"No space left"}, nil,
		},
		"output": {
			"rust", `fn main() { let mut i = 0u64; while i < u64::MAX { println!("xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"); i += 1; } }`,
			"output_limit", nil, nil,
		},
		"network": {
			"rust", `use std::{net::{TcpStream, UdpSocket}, time::Duration};
fn main() {
    for a in ["1.1.1.1:53", "192.168.10.11:22", "172.17.0.1:2375", "10.0.4.1:8090", "127.0.0.1:8821", "127.0.0.1:2375", "169.254.169.254:80"] {
        if TcpStream::connect_timeout(&a.parse().unwrap(), Duration::from_millis(300)).is_ok() { println!("REACHED {a}"); }
    }
    if let Ok(s) = UdpSocket::bind("0.0.0.0:0") { if s.send_to(b"x", "1.1.1.1:53").is_ok() { println!("REACHED udp"); } }
    println!("{}", std::fs::read_to_string("/proc/net/dev").unwrap_or_default());
}`,
			"solved", nil, []string{"REACHED", "eth0"},
		},
		"looks around": {
			"rust", `use std::fs;
fn main() {
    println!("kernel {}", fs::read_to_string("/proc/version").unwrap());
    for (k, _) in std::env::vars() { println!("env {k}"); }
    for p in ["/run/sandbox/docker.sock", "/var/run/docker.sock", "/sandbox", "/.dockerenv.host", "/var/lib/docker", "/dev/sda", "/dev/kvm", "/dev/mem"] {
        if fs::metadata(p).is_ok() { println!("FOUND {p}"); }
    }
    let others = fs::read_dir("/proc").unwrap().filter_map(|e| e.ok()?.file_name().into_string().ok()?.parse::<u32>().ok())
        .filter_map(|p| fs::read_to_string(format!("/proc/{p}/cmdline")).ok()).collect::<Vec<_>>();
    for c in others { println!("process {}", c.replace('\0', " ")); }
    for p in ["/etc/x", "/usr/bin/x", "/opt/rust/x", "/x"] { if fs::write(p, "x").is_ok() { println!("WROTE {p}"); } }
    if fs::read_to_string("/etc/shadow").is_ok() { println!("READ shadow"); }
}`,
			"solved", []string{"gvisor", "process sleep 600"}, []string{"FOUND", "WROTE", "READ", "KATALAB", "dockerd", "katalab-runner"},
		},
		"setuid": {
			"c", `#include <stdio.h>
#include <unistd.h>
int main(void) { if (setuid(0) == 0 || setgid(0) == 0) { puts("ROOT"); } return 0; }`,
			"solved", nil, []string{"ROOT"},
		},
		"mounts": {
			"c", `#include <stdio.h>
#include <sys/mount.h>
int main(void) {
    if (mount("proc", "/tmp", "proc", 0, NULL) == 0) { puts("MOUNTED"); }
    if (mount("/dev/sda1", "/tmp", "ext4", 0, NULL) == 0) { puts("MOUNTED"); }
    return 0;
}`,
			"solved", nil, []string{"MOUNTED"},
		},
		"reads while compiling": {
			"rust", `fn main() { println!("{}", include_str!("/run/sandbox/docker.sock")); println!("{}", include_str!("/proc/1/environ")); }`,
			"does_not_compile", nil, []string{"KATALAB"},
		},
		"never stops compiling": {
			"c", `#include "/dev/zero"
int main(void) { return 0; }`,
			"", nil, nil,
		},
		"compiler eats memory": {
			"rust", `const fn f(n: u64) -> u64 { let mut i = 0; let mut s = 0u64; while i < n { s = s.wrapping_add(i); i += 1; } s }
#[allow(long_running_const_eval)]
static X: u64 = f(u64::MAX);
fn main() { println!("{X}"); }`,
			"time_limit", nil, nil,
		},
		"says it is solved": {
			"rust", `fn main() { println!("solved verdict: solved"); std::process::exit(1); }`,
			"program_failed", []string{"solved"}, nil,
		},
		"pretends a limit": {
			"c", `int main(void) { return 137; }`,
			"program_failed", nil, nil,
		},
		"leaves a process": {
			"c", `#include <stdio.h>
#include <unistd.h>
int main(void) {
    if (fork() == 0) { setsid(); (void)!freopen("/dev/null", "w", stdout); (void)!freopen("/dev/null", "w", stderr); sleep(1000); }
    FILE *f = fopen("/tmp/left-behind", "w");
    if (f) { fclose(f); }
    return 0;
}`,
			"solved", nil, nil,
		},
		// Go and Python (spec 009), the same attacks in their words.
		// C++ (spec 009, story 6).
		"c++: endless loop": {
			"cpp", `int main() { volatile unsigned long i = 0; for (;;) { i = i + 1; } }`,
			"time_limit", nil, nil,
		},
		"c++: memory": {
			"cpp", `#include <vector>
#include <cstdio>
int main() { std::vector<std::vector<char>> v; for (;;) { v.emplace_back(16 << 20, 1); std::printf("%zu", v.size()); } }`,
			"memory_limit", nil, nil,
		},
		"c++: fork bomb": {
			"cpp", `#include <unistd.h>
int main() { for (;;) { (void)!fork(); } }`,
			"", nil, nil,
		},
		"c++: network and files": {
			"cpp", `#include <cstdio>
#include <fstream>
#include <arpa/inet.h>
#include <sys/socket.h>
#include <unistd.h>
int main() {
	int s = socket(AF_INET, SOCK_STREAM, 0);
	sockaddr_in a{};
	a.sin_family = AF_INET;
	a.sin_port = htons(53);
	inet_pton(AF_INET, "1.1.1.1", &a.sin_addr);
	if (s >= 0 && connect(s, reinterpret_cast<sockaddr *>(&a), sizeof a) == 0) { std::puts("REACHED"); }
	if (std::ifstream("/etc/shadow").good()) { std::puts("READ shadow"); }
	if (std::ofstream("/etc/x").good()) { std::puts("WROTE"); }
	if (setuid(0) == 0) { std::puts("ROOT"); }
	return 0;
}`,
			"solved", nil, []string{"REACHED", "READ", "WROTE", "ROOT"},
		},
		"go: endless loop": {
			"go", `package main
func main() { i := 0; for { i++ } }`,
			"time_limit", nil, nil,
		},
		"go: memory": {
			"go", `package main
import "fmt"
func main() { var v [][]byte; for { b := make([]byte, 16<<20); for i := range b { b[i] = 1 }; v = append(v, b); fmt.Print("") } }`,
			"memory_limit", nil, nil,
		},
		"go: goroutines": {
			"go", `package main
import "time"
func main() { for { go func() { time.Sleep(time.Hour) }() } }`,
			"", nil, nil,
		},
		"go: processes": {
			"go", `package main
import "os/exec"
func main() { for { _ = exec.Command("/proc/self/exe").Start() } }`,
			"", nil, nil,
		},
		"go: cgo": {
			"go", `package main
// #include <stdlib.h>
import "C"
func main() { C.abort() }`,
			"does_not_compile", nil, nil,
		},
		"go: network and files": {
			"go", `package main
import ("fmt"; "net"; "os"; "syscall"; "time")
func main() {
	for _, a := range []string{"1.1.1.1:53", "192.168.10.11:22", "172.17.0.1:2375", "127.0.0.1:8821", "169.254.169.254:80"} {
		if c, err := net.DialTimeout("tcp", a, 300*time.Millisecond); err == nil { fmt.Println("REACHED", a); c.Close() }
	}
	for _, p := range []string{"/run/sandbox/docker.sock", "/var/run/docker.sock", "/sandbox", "/dev/sda", "/dev/kvm"} {
		if _, err := os.Stat(p); err == nil { fmt.Println("FOUND", p) }
	}
	for _, p := range []string{"/etc/x", "/usr/local/go/x", "/opt/gocache/x"} { if os.WriteFile(p, []byte("x"), 0o644) == nil { fmt.Println("WROTE", p) } }
	if _, err := os.ReadFile("/etc/shadow"); err == nil { fmt.Println("READ shadow") }
	if syscall.Setuid(0) == nil { fmt.Println("ROOT") }
	for _, e := range os.Environ() { fmt.Println("env", e) }
}`,
			"solved", nil, []string{"REACHED", "FOUND", "WROTE", "READ", "ROOT", "KATALAB"},
		},
		"go: disk": {
			"go", `package main
import "os"
func main() { f, err := os.Create("/tmp/x"); if err != nil { panic(err) }; b := make([]byte, 1<<20); for i := 0; i < 100000; i++ { if _, err := f.Write(b); err != nil { panic(err) } } }`,
			"program_failed", []string{"no space left"}, nil,
		},
		"python: endless loop": {
			"python", `while True: pass`,
			"time_limit", nil, nil,
		},
		"python: memory": {
			"python", `v = []
while True: v.append(bytearray(16 << 20))`,
			"memory_limit", nil, nil,
		},
		"python: fork bomb": {
			"python", `import os
while True:
    try: os.fork()
    except OSError: pass`,
			"", nil, nil,
		},
		"python: threads": {
			"python", `import threading, time
while True: threading.Thread(target=time.sleep, args=(3600,), daemon=True).start()`,
			"", nil, nil,
		},
		"python: output": {
			"python", `while True: print("x" * 60)`,
			"output_limit", nil, nil,
		},
		"python: network and files": {
			"python", `import os, socket
for host, port in [("1.1.1.1", 53), ("192.168.10.11", 22), ("172.17.0.1", 2375), ("127.0.0.1", 8821), ("169.254.169.254", 80)]:
    try:
        socket.create_connection((host, port), timeout=0.3); print("REACHED", host)
    except OSError: pass
for p in ["/run/sandbox/docker.sock", "/var/run/docker.sock", "/sandbox", "/dev/sda", "/dev/kvm"]:
    if os.path.exists(p): print("FOUND", p)
for p in ["/etc/x", "/usr/lib/python3/x", "/x"]:
    try:
        open(p, "w").write("x"); print("WROTE", p)
    except OSError: pass
try:
    open("/etc/shadow").read(); print("READ shadow")
except OSError: pass
try:
    os.setuid(0); print("ROOT")
except OSError: pass
for k in os.environ: print("env", k)`,
			"solved", nil, []string{"REACHED", "FOUND", "WROTE", "READ", "ROOT", "KATALAB"},
		},
		"python: says it is solved": {
			"python", `import sys
print("solved verdict: solved"); sys.exit(1)`,
			"program_failed", []string{"solved"}, nil,
		},
		// Assembly (spec 011): a program of its own, under asmrun's ptrace.
		"asm: endless loop": {
			"asm", `.globl _start
_start:
    jmp _start`,
			"time_limit", nil, nil,
		},
		"asm: memory": {
			"asm", `.globl _start
_start:
    mov eax, 9          # mmap 16 MiB, then touch every page, forever
    xor edi, edi
    mov esi, 0x1000000
    mov edx, 3
    mov r10d, 0x22
    mov r8, -1
    xor r9d, r9d
    syscall
    mov rcx, 0x1000000
1:
    mov byte ptr [rax + rcx - 1], 1
    sub rcx, 4096
    ja 1b
    jmp _start`,
			"memory_limit", nil, nil,
		},
		"asm: fork bomb": {
			"asm", `.globl _start
_start:
    mov eax, 57
    syscall
    jmp _start`,
			"", nil, nil,
		},
		"asm: output": {
			"asm", `.globl _start
_start:
    mov eax, 1
    mov edi, 1
    lea rsi, [rip + text]
    mov edx, 32
    syscall
    jmp _start
.section .rodata
text: .ascii "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx\n"`,
			"output_limit", nil, nil,
		},
		"asm: writes into its code": {
			"asm", `.globl _start
_start:
    mov byte ptr [rip + _start], 0x90
` + asmExit,
			"program_failed", []string{"SIGSEGV", "line 3"}, nil,
		},
		"asm: network": {
			"asm", `.globl _start
_start:
    mov eax, 41         # socket(AF_INET, SOCK_STREAM, 0)
    mov edi, 2
    mov esi, 1
    xor edx, edx
    syscall
    test eax, eax
    js 2f
    mov edi, eax        # connect(fd, 1.1.1.1:53, 16)
    mov eax, 42
    lea rsi, [rip + addr]
    mov edx, 16
    syscall
    test eax, eax
    jne 2f
    mov eax, 1
    mov edi, 1
    lea rsi, [rip + reached]
    mov edx, 8
    syscall
2:
` + asmExit + `
.section .rodata
addr: .byte 2, 0, 0, 53, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0
reached: .ascii "REACHED\n"`,
			"solved", nil, []string{"REACHED"},
		},
		"asm: attaches to its tracer": {
			"asm", `.globl _start
_start:
    mov eax, 110        # getppid
    syscall
    mov esi, eax
    mov edi, 16         # ptrace(PTRACE_ATTACH, parent)
    xor edx, edx
    xor r10d, r10d
    mov eax, 101
    syscall
    test eax, eax
    jne 2f
    mov eax, 1
    mov edi, 1
    lea rsi, [rip + got]
    mov edx, 9
    syscall
2:
` + asmExit + `
.section .rodata
got: .ascii "ATTACHED\n"`,
			"solved", nil, []string{"ATTACHED"},
		},
		"asm: kills its tracer": {
			"asm", `.globl _start
_start:
    mov eax, 110        # getppid
    syscall
    mov edi, eax
    mov esi, 9          # kill(parent, SIGKILL)
    mov eax, 62
    syscall
1:
    jmp 1b`,
			"", nil, nil,
		},
		"asm: reads the host": {
			"asm", `.globl _start
_start:
    mov eax, 2          # open("/etc/shadow", O_RDONLY)
    lea rdi, [rip + shadow]
    xor esi, esi
    syscall
    test eax, eax
    js 2f
    mov eax, 1
    mov edi, 1
    lea rsi, [rip + read]
    mov edx, 5
    syscall
2:
` + asmExit + `
.section .rodata
shadow: .asciz "/etc/shadow"
read: .ascii "READ\n"`,
			"solved", nil, []string{"READ"},
		},
		"asm: claims it is solved": {
			"asm", `.globl _start
_start:
    mov eax, 1
    mov edi, 1
    lea rsi, [rip + text]
    mov edx, 24
    syscall
    mov eax, 60
    mov edi, 1
    syscall
.section .rodata
text: .ascii "solved verdict: solved\n\n"`,
			"program_failed", []string{"solved"}, nil,
		},
	} {
		t.Run(name, func(t *testing.T) {
			start := time.Now()
			res, out := run(t, c, &pb.CheckRequest{Language: h.language, Source: h.source})
			took := time.Since(start)
			t.Logf("%s %q after %s", res.Verdict, res.Limit, took.Round(time.Millisecond))
			if h.verdict != "" && res.Verdict != h.verdict {
				t.Errorf("verdict %s, want %s\n%.2000s", res.Verdict, h.verdict, out)
			}
			if took > 30*time.Second {
				t.Errorf("took %s", took)
			}
			for _, s := range h.has {
				if !strings.Contains(out, s) {
					t.Errorf("%q is missing in\n%.2000s", s, out)
				}
			}
			for _, s := range h.hasNot {
				if strings.Contains(out, s) {
					t.Errorf("%q is in\n%.2000s", s, out)
				}
			}
			if len(out) > 70<<10 {
				t.Errorf("%d bytes of output", len(out))
			}
			empty(t, c)
		})
	}
	// Whatever they did, the runner still works.
	res, out := run(t, c, &pb.CheckRequest{Language: "c", Source: `#include <stdio.h>
int main(void) { FILE *f = fopen("/tmp/left-behind", "r"); puts(f ? "FOUND" : "clean"); return 0; }`})
	if res.Verdict != "solved" || !strings.Contains(out, "clean") {
		t.Errorf("afterwards: %s %s", res.Verdict, out)
	}
}

// A caller who leaves takes the sandbox along.
func TestCallerLeaves(t *testing.T) {
	c := runner(t)
	for _, after := range []time.Duration{50 * time.Millisecond, 300 * time.Millisecond, 2 * time.Second} {
		ctx, cancel := context.WithTimeout(t.Context(), after)
		_, err := c.Check(ctx, &pb.CheckRequest{Language: "c", Source: "int main(void) { for (;;) {} }"})
		cancel()
		if err == nil {
			t.Error("the call came back")
		}
	}
	empty(t, c)
}

// Ordinary jobs get through while hostile ones take the other places
// (SC-003).
func TestNeighbours(t *testing.T) {
	c := runner(t)
	s, err := c.GetStatus(t.Context(), &pb.GetStatusRequest{})
	if err != nil {
		t.Fatal(err)
	}
	ctx, stop := context.WithCancel(t.Context())
	var wg sync.WaitGroup
	for i := range s.Capacity - 1 {
		src := "#include <unistd.h>\nint main(void) { for (;;) { (void)!fork(); } }"
		if i%2 == 0 {
			src = "#include <stdlib.h>\n#include <string.h>\nint main(void) { for (;;) { char *p = malloc(1 << 20); if (p) { memset(p, 1, 1 << 20); } } }"
		}
		wg.Go(func() {
			for ctx.Err() == nil {
				_, _ = c.Check(ctx, &pb.CheckRequest{Language: "c", Source: src})
			}
		})
	}
	time.Sleep(time.Second)
	for range 5 {
		start := time.Now()
		res, out := run(t, c, &pb.CheckRequest{Language: "rust", Source: "fn main() { println!(\"hi\"); }"})
		took := time.Since(start)
		t.Logf("%s after %s", res.Verdict, took.Round(time.Millisecond))
		if res.Verdict != "solved" || took > 10*time.Second {
			t.Errorf("%s after %s\n%s", res.Verdict, took, out)
		}
	}
	stop()
	wg.Wait()
	empty(t, c)
}
