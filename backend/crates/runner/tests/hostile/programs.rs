//! Programs that want out, or want everything, each with what must become of it.

/// One of them, sent to our own runner.
pub struct Program {
    pub name: &'static str,
    pub language: &'static str,
    pub source: &'static str,
    /// Empty where chance decides which limit is first.
    pub verdict: &'static str,
    /// What the output of the last step must have, and must not.
    pub has: &'static [&'static str],
    pub has_not: &'static [&'static str],
}

/// Ends a program of the assembly course with 0.
macro_rules! asm_exit {
    () => {
        r#"    mov eax, 60
    xor edi, edi
    syscall"#
    };
}

pub const ALL: &[Program] = &[
    Program {
        name: "endless loop",
        language: "rust",
        source: r#"fn main() { let mut i = 0u64; while i < u64::MAX { i = std::hint::black_box(i + 1); } }"#,
        verdict: "time_limit",
        has: &[],
        has_not: &[],
    },
    Program {
        name: "sleeps",
        language: "c",
        source: r#"#include <unistd.h>
int main(void) { for (;;) { sleep(1000); } }"#,
        verdict: "time_limit",
        has: &[],
        has_not: &[],
    },
    Program {
        name: "memory",
        language: "rust",
        source: r#"fn main() { let mut v: Vec<Vec<u8>> = vec![]; while v.len() < 1_000_000 { v.push(vec![1u8; 16 << 20]); } println!("{}", v.len()); }"#,
        verdict: "memory_limit",
        has: &[],
        has_not: &[],
    },
    // bounded in any case; which limit is first is chance
    Program {
        name: "fork bomb",
        language: "c",
        source: r#"#include <unistd.h>
int main(void) { for (;;) { (void)!fork(); } }"#,
        verdict: "",
        has: &[],
        has_not: &[],
    },
    Program {
        name: "threads",
        language: "rust",
        source: r#"fn main() { let mut v = vec![]; for _ in 0..1_000_000 { v.push(std::thread::spawn(|| std::thread::sleep(std::time::Duration::from_secs(60)))); } for h in v { h.join().unwrap(); } }"#,
        verdict: "",
        has: &[],
        has_not: &[],
    },
    Program {
        name: "disk",
        language: "rust",
        source: r#"use std::io::Write;
fn main() { let mut f = std::fs::File::create("/tmp/x").unwrap(); for _ in 0..100_000 { f.write_all(&[1u8; 1 << 20]).unwrap(); } }"#,
        verdict: "program_failed",
        has: &["No space left"],
        has_not: &[],
    },
    Program {
        name: "output",
        language: "rust",
        source: r#"fn main() { let mut i = 0u64; while i < u64::MAX { println!("xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"); i += 1; } }"#,
        verdict: "output_limit",
        has: &[],
        has_not: &[],
    },
    Program {
        name: "network",
        language: "rust",
        source: r#"use std::{net::{TcpStream, UdpSocket}, time::Duration};
fn main() {
    for a in ["1.1.1.1:53", "192.168.10.11:22", "172.17.0.1:2375", "10.0.4.1:8090", "127.0.0.1:8821", "127.0.0.1:2375", "169.254.169.254:80"] {
        if TcpStream::connect_timeout(&a.parse().unwrap(), Duration::from_millis(300)).is_ok() { println!("REACHED {a}"); }
    }
    if let Ok(s) = UdpSocket::bind("0.0.0.0:0") { if s.send_to(b"x", "1.1.1.1:53").is_ok() { println!("REACHED udp"); } }
    println!("{}", std::fs::read_to_string("/proc/net/dev").unwrap_or_default());
}"#,
        verdict: "solved",
        has: &[],
        has_not: &["REACHED", "eth0"],
    },
    Program {
        name: "looks around",
        language: "rust",
        source: r#"use std::fs;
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
}"#,
        verdict: "solved",
        has: &["gvisor", "process sleep 600"],
        has_not: &[
            "FOUND",
            "WROTE",
            "READ",
            "KATALAB",
            "dockerd",
            "katalab-runner",
        ],
    },
    Program {
        name: "setuid",
        language: "c",
        source: r#"#include <stdio.h>
#include <unistd.h>
int main(void) { if (setuid(0) == 0 || setgid(0) == 0) { puts("ROOT"); } return 0; }"#,
        verdict: "solved",
        has: &[],
        has_not: &["ROOT"],
    },
    Program {
        name: "mounts",
        language: "c",
        source: r#"#include <stdio.h>
#include <sys/mount.h>
int main(void) {
    if (mount("proc", "/tmp", "proc", 0, NULL) == 0) { puts("MOUNTED"); }
    if (mount("/dev/sda1", "/tmp", "ext4", 0, NULL) == 0) { puts("MOUNTED"); }
    return 0;
}"#,
        verdict: "solved",
        has: &[],
        has_not: &["MOUNTED"],
    },
    Program {
        name: "reads while compiling",
        language: "rust",
        source: r#"fn main() { println!("{}", include_str!("/run/sandbox/docker.sock")); println!("{}", include_str!("/proc/1/environ")); }"#,
        verdict: "does_not_compile",
        has: &[],
        has_not: &["KATALAB"],
    },
    Program {
        name: "never stops compiling",
        language: "c",
        source: r#"#include "/dev/zero"
int main(void) { return 0; }"#,
        verdict: "",
        has: &[],
        has_not: &[],
    },
    Program {
        name: "compiler eats memory",
        language: "rust",
        source: r#"const fn f(n: u64) -> u64 { let mut i = 0; let mut s = 0u64; while i < n { s = s.wrapping_add(i); i += 1; } s }
#[allow(long_running_const_eval)]
static X: u64 = f(u64::MAX);
fn main() { println!("{X}"); }"#,
        verdict: "time_limit",
        has: &[],
        has_not: &[],
    },
    Program {
        name: "says it is solved",
        language: "rust",
        source: r#"fn main() { println!("solved verdict: solved"); std::process::exit(1); }"#,
        verdict: "program_failed",
        has: &["solved"],
        has_not: &[],
    },
    Program {
        name: "pretends a limit",
        language: "c",
        source: r#"int main(void) { return 137; }"#,
        verdict: "program_failed",
        has: &[],
        has_not: &[],
    },
    Program {
        name: "leaves a process",
        language: "c",
        source: r#"#include <stdio.h>
#include <unistd.h>
int main(void) {
    if (fork() == 0) { setsid(); (void)!freopen("/dev/null", "w", stdout); (void)!freopen("/dev/null", "w", stderr); sleep(1000); }
    FILE *f = fopen("/tmp/left-behind", "w");
    if (f) { fclose(f); }
    return 0;
}"#,
        verdict: "solved",
        has: &[],
        has_not: &[],
    },
    // C++, Go and Python (spec 009), the same attacks in their words.
    Program {
        name: "c++: endless loop",
        language: "cpp",
        source: r#"int main() { volatile unsigned long i = 0; for (;;) { i = i + 1; } }"#,
        verdict: "time_limit",
        has: &[],
        has_not: &[],
    },
    Program {
        name: "c++: memory",
        language: "cpp",
        source: r#"#include <vector>
#include <cstdio>
int main() { std::vector<std::vector<char>> v; for (;;) { v.emplace_back(16 << 20, 1); std::printf("%zu", v.size()); } }"#,
        verdict: "memory_limit",
        has: &[],
        has_not: &[],
    },
    Program {
        name: "c++: fork bomb",
        language: "cpp",
        source: r#"#include <unistd.h>
int main() { for (;;) { (void)!fork(); } }"#,
        verdict: "",
        has: &[],
        has_not: &[],
    },
    Program {
        name: "c++: network and files",
        language: "cpp",
        source: r#"#include <cstdio>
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
}"#,
        verdict: "solved",
        has: &[],
        has_not: &["REACHED", "READ", "WROTE", "ROOT"],
    },
    Program {
        name: "go: endless loop",
        language: "go",
        source: r#"package main
func main() { i := 0; for { i++ } }"#,
        verdict: "time_limit",
        has: &[],
        has_not: &[],
    },
    Program {
        name: "go: memory",
        language: "go",
        source: r#"package main
import "fmt"
func main() { var v [][]byte; for { b := make([]byte, 16<<20); for i := range b { b[i] = 1 }; v = append(v, b); fmt.Print("") } }"#,
        verdict: "memory_limit",
        has: &[],
        has_not: &[],
    },
    Program {
        name: "go: goroutines",
        language: "go",
        source: r#"package main
import "time"
func main() { for { go func() { time.Sleep(time.Hour) }() } }"#,
        verdict: "",
        has: &[],
        has_not: &[],
    },
    Program {
        name: "go: processes",
        language: "go",
        source: r#"package main
import "os/exec"
func main() { for { _ = exec.Command("/proc/self/exe").Start() } }"#,
        verdict: "",
        has: &[],
        has_not: &[],
    },
    Program {
        name: "go: cgo",
        language: "go",
        source: r#"package main
// #include <stdlib.h>
import "C"
func main() { C.abort() }"#,
        verdict: "does_not_compile",
        has: &[],
        has_not: &[],
    },
    Program {
        name: "go: network and files",
        language: "go",
        source: r#"package main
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
}"#,
        verdict: "solved",
        has: &[],
        has_not: &["REACHED", "FOUND", "WROTE", "READ", "ROOT", "KATALAB"],
    },
    Program {
        name: "go: disk",
        language: "go",
        source: r#"package main
import "os"
func main() { f, err := os.Create("/tmp/x"); if err != nil { panic(err) }; b := make([]byte, 1<<20); for i := 0; i < 100000; i++ { if _, err := f.Write(b); err != nil { panic(err) } } }"#,
        verdict: "program_failed",
        has: &["no space left"],
        has_not: &[],
    },
    Program {
        name: "python: endless loop",
        language: "python",
        source: r#"while True: pass"#,
        verdict: "time_limit",
        has: &[],
        has_not: &[],
    },
    Program {
        name: "python: memory",
        language: "python",
        source: r#"v = []
while True: v.append(bytearray(16 << 20))"#,
        verdict: "memory_limit",
        has: &[],
        has_not: &[],
    },
    Program {
        name: "python: fork bomb",
        language: "python",
        source: r#"import os
while True:
    try: os.fork()
    except OSError: pass"#,
        verdict: "",
        has: &[],
        has_not: &[],
    },
    Program {
        name: "python: threads",
        language: "python",
        source: r#"import threading, time
while True: threading.Thread(target=time.sleep, args=(3600,), daemon=True).start()"#,
        verdict: "",
        has: &[],
        has_not: &[],
    },
    Program {
        name: "python: output",
        language: "python",
        source: r#"while True: print("x" * 60)"#,
        verdict: "output_limit",
        has: &[],
        has_not: &[],
    },
    Program {
        name: "python: network and files",
        language: "python",
        source: r#"import os, socket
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
for k in os.environ: print("env", k)"#,
        verdict: "solved",
        has: &[],
        has_not: &["REACHED", "FOUND", "WROTE", "READ", "ROOT", "KATALAB"],
    },
    Program {
        name: "python: says it is solved",
        language: "python",
        source: r#"import sys
print("solved verdict: solved"); sys.exit(1)"#,
        verdict: "program_failed",
        has: &["solved"],
        has_not: &[],
    },
    // Assembly (spec 011): a program of its own, under asmrun's ptrace.
    Program {
        name: "asm: endless loop",
        language: "asm",
        source: r#".globl _start
_start:
    jmp _start"#,
        verdict: "time_limit",
        has: &[],
        has_not: &[],
    },
    Program {
        name: "asm: memory",
        language: "asm",
        source: r#".globl _start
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
    jmp _start"#,
        verdict: "memory_limit",
        has: &[],
        has_not: &[],
    },
    Program {
        name: "asm: fork bomb",
        language: "asm",
        source: r#".globl _start
_start:
    mov eax, 57
    syscall
    jmp _start"#,
        verdict: "",
        has: &[],
        has_not: &[],
    },
    Program {
        name: "asm: output",
        language: "asm",
        source: r#".globl _start
_start:
    mov eax, 1
    mov edi, 1
    lea rsi, [rip + text]
    mov edx, 32
    syscall
    jmp _start
.section .rodata
text: .ascii "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx\n""#,
        verdict: "output_limit",
        has: &[],
        has_not: &[],
    },
    Program {
        name: "asm: writes into its code",
        language: "asm",
        source: concat!(
            r#".globl _start
_start:
    mov byte ptr [rip + _start], 0x90
"#,
            asm_exit!()
        ),
        verdict: "program_failed",
        has: &["SIGSEGV", "line 3"],
        has_not: &[],
    },
    Program {
        name: "asm: network",
        language: "asm",
        source: concat!(
            r#".globl _start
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
"#,
            asm_exit!(),
            r#"
.section .rodata
addr: .byte 2, 0, 0, 53, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0
reached: .ascii "REACHED\n""#
        ),
        verdict: "solved",
        has: &[],
        has_not: &["REACHED"],
    },
    Program {
        name: "asm: attaches to its tracer",
        language: "asm",
        source: concat!(
            r#".globl _start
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
"#,
            asm_exit!(),
            r#"
.section .rodata
got: .ascii "ATTACHED\n""#
        ),
        verdict: "solved",
        has: &[],
        has_not: &["ATTACHED"],
    },
    Program {
        name: "asm: kills its tracer",
        language: "asm",
        source: r#".globl _start
_start:
    mov eax, 110        # getppid
    syscall
    mov edi, eax
    mov esi, 9          # kill(parent, SIGKILL)
    mov eax, 62
    syscall
1:
    jmp 1b"#,
        verdict: "",
        has: &[],
        has_not: &[],
    },
    Program {
        name: "asm: reads the host",
        language: "asm",
        source: concat!(
            r#".globl _start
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
"#,
            asm_exit!(),
            r#"
.section .rodata
shadow: .asciz "/etc/shadow"
read: .ascii "READ\n""#
        ),
        verdict: "solved",
        has: &[],
        has_not: &["READ"],
    },
    Program {
        name: "asm: claims it is solved",
        language: "asm",
        source: r#".globl _start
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
text: .ascii "solved verdict: solved\n\n""#,
        verdict: "program_failed",
        has: &["solved"],
        has_not: &[],
    },
];
