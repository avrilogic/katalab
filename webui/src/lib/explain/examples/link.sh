# Takes the two files of the explainer about linking through every stage. The
# script records what comes after each line that begins with @@.
cp /examples/link_* /tmp && cd /tmp
part() { echo "@@$1"; }
flags="-O1 -fcf-protection=none"

part preprocessed; gcc -E -P link_main.c
part assembly; gcc $flags -S -masm=intel -fno-asynchronous-unwind-tables -o - link_main.c | grep -E '^main:|^\s+[a-z]'
gcc $flags -c -o main.o link_main.c
gcc $flags -c -o greet.o link_greet.c
part symbols; nm main.o | grep -v '\.LC'
part symbols-greet; nm greet.o | grep -v '\.LC'
part object; objdump -dr -M intel --no-show-raw-insn main.o | tail -n +8
gcc -o program main.o greet.o
part program; objdump -d -M intel --no-show-raw-insn --disassemble=main program | grep -E '^ +[0-9a-f]+:'
part address; nm program | grep -E ' (main|greet)$'
part prints; ./program

# Static and dynamic.
ar rc libgreet.a greet.o
gcc -shared -fPIC -o libgreet.so link_greet.c
gcc -o dynamic main.o -L. -lgreet
gcc -static -o static main.o greet.o
rustc -O -C strip=symbols -o rust link_hello.rs
go build -ldflags '-s -w' -o go.out link_hello.go
strip dynamic static
needs() { readelf -d "$1" | sed -n 's/.*(NEEDED).*\[\(.*\)\]/\1/p' | tr '\n' ' '; }
part sizes
mv rust rust.out; mv dynamic dynamic.out; mv static static.out
for f in dynamic static rust go; do echo "$f|$(stat -c %s $f.out)|$(needs $f.out)"; done
mv dynamic.out dynamic
part missing-library; ./dynamic 2>&1
part with-library; LD_LIBRARY_PATH=. ./dynamic

# What goes wrong.
part undefined; gcc -o x main.o 2>&1
cp link_greet.c link_again.c && gcc -c -o again.o link_again.c
part twice; gcc -o x main.o greet.o again.o 2>&1
exit 0
