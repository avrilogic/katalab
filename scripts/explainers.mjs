// Runs the examples of the explainers through the real tools and records what
// these say in webui/src/lib/explain/recorded.json (spec 005).
//
//   node scripts/explainers.mjs           writes the file
//   node scripts/explainers.mjs --check   fails if the file says something else
//
// Needs Docker. Every example is a file in webui/src/lib/explain/examples/.
import { spawnSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const root = new URL('..', import.meta.url);
const examples = fileURLToPath(new URL('webui/src/lib/explain/examples/', root));
const file = new URL('webui/src/lib/explain/recorded.json', root);

function docker(args, input) {
	const r = spawnSync('docker', args, { input, encoding: 'utf8', maxBuffer: 1 << 26 });
	if (r.error) throw r.error;
	return r;
}
const image = 'katalab-explainers';
const built = docker(['build', '-q', '-t', image, fileURLToPath(new URL('docker/explainers/', root))]);
if (built.status !== 0) throw new Error(built.stderr);

// One container for all, without a network; the examples are read-only.
// ThreadSanitizer needs fixed addresses, and setarch may ask for them only
// without the filter for system calls. Only our own examples run here.
const id = docker(['run', '-d', '--rm', '--network', 'none', '--security-opt', 'seccomp=unconfined', '-v', `${examples}:/examples:ro`, image, 'sleep', '600']).stdout.trim();
if (!id) throw new Error('no container');

/** Runs a tool; `fails` says whether it has to, `listen` that its messages are wanted. */
function run(args, fails = false, input = undefined, listen = fails) {
	const r = docker(['exec', '-i', id, ...args], input);
	if ((r.status !== 0) !== fails) throw new Error(`${args.join(' ')}: exit ${r.status}\n${r.stderr}`);
	return listen ? r.stderr : r.stdout;
}

/** The instructions of one function, without what only the assembler needs. */
function assembly(text) {
	return text
		.split('\n')
		.map((l) => l.replace(/#.*/, '').trimEnd())
		.filter((l) => /^(\.LBB|[a-z_]+:)/.test(l) || /^\s+[a-z]/.test(l))
		.map((l) => l.replace(/^\s+/, '    ').replace(/\t/g, ' '))
		.filter((l, i, all) => i <= all.findLastIndex((x) => /^    (ret|jmp)/.test(x)))
		.join('\n');
}

const machines = {
	'linux-x86': 'x86_64-linux-gnu',
	'linux-arm': 'aarch64-linux-gnu',
	mac: 'arm64-apple-macosx',
	windows: 'x86_64-pc-windows-msvc',
	'linux-32': 'i686-linux-gnu',
	arduino: 'avr'
};
const types = {
	char: 'CHAR',
	short: 'SHORT',
	int: 'INT',
	long: 'LONG',
	'long long': 'LONG_LONG',
	float: 'FLOAT',
	double: 'DOUBLE',
	'void *': 'POINTER',
	size_t: 'SIZE_T'
};

const flagsOf = (target) => [`--target=${target}`, ...(target === 'avr' ? ['-mmcu=atmega328p'] : [])];
/** The value of a global variable, read from clang's intermediate code. */
const valueIn = (ir, name) => Number(ir.match(new RegExp(`@${name} = .*global i\\d+ (-?\\d+)`))[1]);

function sizes(target) {
	const flags = flagsOf(target);
	const macros = run(['clang', ...flags, '-dM', '-E', '-x', 'c', '/dev/null']);
	const size = (name) => (name === 'CHAR' ? 1 : Number(macros.match(new RegExp(`__SIZEOF_${name}__ (\\d+)`))[1]));
	// What the compiler puts into the program for the two lines of sizes.c.
	const ir = run(['clang', ...flags, '-w', '-S', '-emit-llvm', '-o', '-', 'sizes.c']);
	const value = (name) => valueIn(ir, name);
	return {
		target,
		sizes: Object.fromEntries(Object.entries(types).map(([t, name]) => [t, size(name)])),
		ms: value('ms'),
		letter: value('letter')
	};
}

/** Where the fields of struct reading lie, and what their types ask for. */
function layout(order, target) {
	const fields = { kind: 'char', value: 'double', flag: 'char', count: 'int' };
	const source = [
		readFileSync(`${examples}padding.${order}.c`, 'utf8'),
		'int size = sizeof(struct reading);',
		...Object.entries(fields).flatMap(([name, type]) => [
			`int at_${name} = __builtin_offsetof(struct reading, ${name});`,
			`int size_${name} = sizeof(${type});`,
			`int align_${name} = _Alignof(${type});`
		])
	].join('\n');
	const ir = run(['clang', ...flagsOf(target), '-x', 'c', '-S', '-emit-llvm', '-o', '-', '-'], false, source);
	return {
		size: valueIn(ir, 'size'),
		fields: Object.keys(fields)
			.map((name) => ({ name, at: valueIn(ir, `at_${name}`), size: valueIn(ir, `size_${name}`), align: valueIn(ir, `align_${name}`) }))
			.sort((a, b) => a.at - b.at)
	};
}

/** The four bytes of order.c as they lie in the object file. */
function bytes(target) {
	run(['clang', `--target=${target}`, '-c', '-o', '/tmp/order.o', 'order.c']);
	return run(['readelf', '-x', '.data', '/tmp/order.o']).match(/0x0+ ([0-9a-f]{8}) /)[1].match(/../g);
}

/** What a C program prints on 64-bit x86 Linux. */
function program(file) {
	run(['clang', '-w', '-o', '/tmp/c', file]);
	return run(['/tmp/c']).trimEnd();
}
/** What AddressSanitizer says about a C program: the lines about our own code, without addresses that change. */
function sanitized(file) {
	run(['gcc', '-g', '-w', '-fsanitize=address', '-o', '/tmp/s', file]);
	return run(['/tmp/s'], true)
		.split('\n')
		.filter((l) => /ERROR:|^(READ|WRITE) of|^(freed|previously allocated) by|^Direct leak|^SUMMARY| in (main|squares) /.test(l))
		.map((l) =>
			l
				.trim()
				.replace(/^==\d+==/, '')
				.replace(/ (on|at) (unknown )?address 0x.*/, '')
				.replace(/ (at|thread|allocated from).*0x.*|( by)? thread T0.*/, '$2')
				.replace(/^#\d+ 0x[0-9a-f]+ /, '    ')
				.replace(/ \(.*BuildId.*\)/, '')
				.replace('/examples/', '')
		)
		.join('\n');
}
/** What ThreadSanitizer says, or else what the program prints. Which thread came first changes, so only the finding is kept. */
function raced(file) {
	run(['gcc', '-g', '-w', '-fsanitize=thread', '-o', '/tmp/t', file]);
	const r = docker(['exec', id, 'setarch', '-R', '/tmp/t']);
	const found = r.stderr.split('\n').filter((l) => /^(WARNING|SUMMARY)/.test(l));
	if (!found.length && r.status !== 0) throw new Error(r.stderr);
	// It may find the same race once or twice.
	const lines = new Set(found.map((l) => l.replace(/ \(pid=\d+\)/, '').replace('/examples/', '')));
	return found.length ? [...lines].join('\n') : r.stdout.trim();
}
/** The warnings of clang for a program that it does compile. */
function warnings(file) {
	const r = docker(['exec', id, 'clang', '-Wall', '-fsyntax-only', file]);
	if (r.status !== 0) throw new Error(r.stderr);
	return r.stderr.trimEnd();
}
/** Runs a shell script and takes what it says apart at the lines that begin with @@. */
function parts(file) {
	const [, ...pieces] = run(['sh', file]).split(/^@@/m);
	return Object.fromEntries(
		pieces.map((p) => [p.slice(0, p.indexOf('\n')), p.slice(p.indexOf('\n') + 1).replaceAll('link_', '').replaceAll('\t', '    ').trimEnd()])
	);
}
function rust(file) {
	run(['rustc', '--edition', '2024', '-o', '/tmp/a', file]);
	return run(['/tmp/a']).trimEnd();
}

/** One function in C or Rust as each platform gets it, at full optimization. */
const callers = {
	linux: ['x86_64-linux-gnu', 'x86_64-unknown-linux-gnu'],
	windows: ['x86_64-pc-windows-msvc', 'x86_64-pc-windows-msvc'],
	arm: ['aarch64-linux-gnu', 'aarch64-unknown-linux-gnu']
};
function instructionsOf(file, [clang, rustc]) {
	const x86 = clang.startsWith('x86');
	// rustc wants a folder that it may write to.
	const out = ['-o', '/tmp/f.s', file];
	if (file.endsWith('.c')) {
		run(['clang', `--target=${clang}`, '-O2', '-S', '-ffreestanding', '-fno-asynchronous-unwind-tables', ...(x86 ? ['-masm=intel'] : []), ...out]);
	} else {
		run(['rustc', '--edition', '2024', '--crate-type', 'lib', '--target', rustc, '-O', '-C', 'panic=abort', '--emit', 'asm', ...(x86 ? ['-C', 'llvm-args=-x86-asm-syntax=intel'] : []), ...out]);
	}
	return run(['cat', '/tmp/f.s'])
		.split('\n')
		.map((l) => l.replace(x86 ? /#.*/ : /\/\/.*/, '').trim().replace(/\s+/g, ' '))
		.filter((l) => /^[a-z]/.test(l) && !l.endsWith(':'))
		.join('\n');
}

/** The instructions for the processor of an Arduino Uno, optimized for size. */
function onArduino(file) {
	return run(['clang', ...flagsOf('avr'), '-ffreestanding', '-Os', '-S', '-o', '-', file])
		.split('\n')
		.filter((l) => /^\s+[a-z]/.test(l))
		.map((l) => l.trim().replace(/\s+/g, ' '))
		.join('\n');
}
const minute = (file) => valueIn(run(['clang', ...flagsOf('avr'), '-ffreestanding', '-w', '-S', '-emit-llvm', '-o', '-', file]), 'minute');

/** The processors of the page about registers and instructions, and the registers it asks the compiler about. */
const numbered = (name, from, to) => Array.from({ length: to - from + 1 }, (_, i) => `${name}${from + i}`);
const x86Registers = ['rax', 'rbx', 'rcx', 'rdx', 'rsi', 'rdi', 'rbp', ...numbered('r', 8, 15)];
const processors = {
	x86: { target: 'x86_64-linux-gnu', comment: /#.*/, registers: x86Registers },
	arm: { target: 'aarch64-linux-gnu', comment: /\/\/.*/, registers: [...numbered('x', 0, 17), ...numbered('x', 19, 28)] },
	riscv: { target: 'riscv64-linux-gnu', comment: /#.*/, registers: [...numbered('a', 0, 7), ...numbered('t', 0, 6), ...numbered('s', 0, 11)] },
	// Only for what differs there.
	windows: { target: 'x86_64-pc-windows-msvc', comment: /#.*/, registers: x86Registers }
};
/** A C file for one processor, at a level that keeps a loop a loop. */
function compiledFor({ target, comment }, file, source) {
	const intel = target.startsWith('x86') ? ['-masm=intel'] : [];
	const flags = [`--target=${target}`, '-O1', '-w', '-ffreestanding', '-fno-asynchronous-unwind-tables', '-fomit-frame-pointer', ...intel];
	return run(['clang', ...flags, '-S', '-o', '-', '-x', 'c', file], false, source)
		.split('\n')
		.map((l) => l.replace(comment, '').trimEnd())
		.filter((l) => /^(?!\.Lfunc)\.?[A-Za-z_]\w*:/.test(l) || /^\s+[a-z]/.test(l))
		.map((l) => l.replace(/^\s+/, '    ').replace(/\t/g, ' '));
}
/** The registers that a function saves before it uses them: those that its caller counts on. */
function kept(processor) {
	const source = processor.registers.map((r) => `void use_${r}(void) { __asm__ volatile("" ::: "${r}"); }`).join('\n');
	const functions = compiledFor(processor, '-', source).join('\n').split(/^use_/m).slice(1);
	if (functions.length !== processor.registers.length) throw new Error(`${processor.target}: ${functions.length} functions`);
	return processor.registers.filter((r, i) => new RegExp(`^ .*\\b${r}\\b`, 'm').test(functions[i]));
}
/** Where the numbers 1 to 9 go as the arguments of a call; what is missing lies on the stack. */
function argumentsOf(processor) {
	const source = `void f(${Array(9).fill('long long').join(', ')});\nvoid g(void) { f(1, 2, 3, 4, 5, 6, 7, 8, 9); }`;
	const code = compiledFor(processor, '-', source);
	const moves = code.map((l) => l.match(/^ +(?:mov|li) (\w+), #?(\d)$/)).filter(Boolean);
	// A register that is stored at once was only on the way to the stack.
	const passed = moves.filter(([, register]) => !code.some((l) => new RegExp(`^ +(str|sd) ${register.replace('w', '[wx]')},`).test(l)));
	return passed.sort((a, b) => a[2] - b[2]).map((m) => m[1]);
}
/** How many bytes each piece of arch_ops takes, from one label to the next. */
function opSizes(name, { target }) {
	run(['clang', `--target=${target}`, '-c', '-o', '/tmp/ops.o', `arch_ops.${name}.s`]);
	const at = [...run(['readelf', '-sW', '/tmp/ops.o']).matchAll(/: ([0-9a-f]{16}) .* op_(\w+)$/gm)].map((m) => [m[2], parseInt(m[1], 16)]).sort((a, b) => a[1] - b[1]);
	return Object.fromEntries(at.slice(0, -1).map(([op, from], i) => [op, at[i + 1][1] - from]));
}

try {
	const recorded = {
		tools: {
			clang: run(['clang', '--version']).match(/version (\d+\.\d+\.\d+)/)[1],
			rustc: run(['rustc', '--version']).match(/rustc (\S+)/)[1],
			gcc: run(['gcc', '-dumpfullversion']).trim(),
			go: run(['go', 'version']).match(/go(\d\S+)/)[1],
			java: run(['java', '--version']).match(/ (\d+)\./)[1]
		},
		machines: Object.fromEntries(Object.entries(machines).map(([name, target]) => [name, sizes(target)])),
		assembly: Object.fromEntries(
			['wait', 'wait.volatile', 'wait.atomic', 'bigger', 'bigger.unsigned', 'sum'].map((name) => [
				name,
				[0, 1, 2].map((level) =>
					assembly(
						run(['clang', '--target=x86_64-linux-gnu', `-O${level}`, '-S', '-masm=intel', '-fno-asynchronous-unwind-tables', '-o', '-', `${name}.c`])
					)
				)
			])
		),
		lifetimes: Object.fromEntries(
			[
				['after', true],
				['inside', false],
				['longer', false],
				['without', true]
			].map(([name, fails]) => {
				const compile = ['rustc', '--edition', '2024', '-o', '/tmp/a', `lifetimes_${name}.rs`];
				if (fails) return [name, { compiles: false, says: run(compile, true).trimEnd() }];
				return [name, { compiles: true, says: rust(`lifetimes_${name}.rs`) }];
			})
		),
		padding: {
			layouts: Object.fromEntries(
				['declared', 'sorted', 'packed'].map((order) => [
					order,
					Object.fromEntries(['linux-x86', 'linux-32', 'arduino'].map((m) => [m, layout(order, machines[m])]))
				])
			),
			rust: rust('padding.rs')
		},
		// Every type as the language itself describes it on 64-bit x86 Linux.
		types: {
			c: program('types.c').split('\n'),
			rust: rust('types.rs').split('\n'),
			go: run(['go', 'run', 'types.go']).trimEnd().split('\n'),
			java: run(['java', 'Types.java']).trimEnd().split('\n')
		},
		ffi: {
			functions: Object.fromEntries(
				['numbers', 'mixed', 'small', 'big'].map((name) => [
					name,
					Object.fromEntries(
						Object.entries(callers).map(([id, targets]) => [
							id,
							{ c: instructionsOf(`ffi_${name}.c`, targets), rust: instructionsOf(`ffi_${name}.rs`, targets) }
						])
					)
				])
			),
			call: instructionsOf('ffi_call.rs', callers.linux),
			text: run(['rustc', '--edition', '2024', '--emit', 'metadata', '-o', '/tmp/m', 'ffi_text.rs'], false, undefined, true).trimEnd()
		},
		threads: {
			plain: raced('threads_plain.c'),
			atomic: raced('threads_atomic.c'),
			mutex: raced('threads_mutex.c'),
			machine: Object.fromEntries(
				['plain', 'atomic'].map((v) => [v, { x86: instructionsOf(`count_${v}.c`, callers.linux), arm: instructionsOf(`count_${v}.c`, callers.arm) }])
			),
			rust: run(['rustc', '--edition', '2024', '-o', '/tmp/a', 'threads_plain.rs'], true)
				// Where the standard library has been built is nobody's business.
				.replace(/\n +--> \/rustc.*/, '')
				.trimEnd()
		},
		// The second one gives no warning and prints nothing.
		deadlock: { own: raced('deadlock.c'), same: raced('deadlock_ordered.c') },
		linking: parts('link.sh'),
		embedded: {
			...Object.fromEntries(['ticks', 'guarded', 'register', 'volatile', 'float', 'fixed'].map((n) => [n, onArduino(`embedded_${n}.c`)])),
			minute: { plain: minute('embedded_int.c'), long: minute('embedded_long.c') },
			warning: run(['clang', ...flagsOf('avr'), '-ffreestanding', '-fsyntax-only', 'embedded_int.c'], false, undefined, true).trimEnd()
		},
		owner: {
			ok: program('owner_ok.c'),
			leak: sanitized('owner_leak.c'),
			after: sanitized('owner_after.c'),
			local: warnings('owner_local.c'),
			'rust-ok': rust('owner_ok.rs'),
			'rust-moved': run(['rustc', '--edition', '2024', '-o', '/tmp/a', 'owner_moved.rs'], true).trimEnd()
		},
		processors: Object.fromEntries(
			Object.entries(processors).map(([name, p]) => [
				name,
				{
					kept: kept(p),
					arguments: argumentsOf(p),
					...(name !== 'windows' && {
						bytes: opSizes(name, p),
						code: Object.fromEntries(['larger', 'sum', 'call'].map((f) => [f, compiledFor(p, `arch_${f}.c`).join('\n')]))
					})
				}
			])
		),
		numbers: {
			order: { little: bytes('x86_64-linux-gnu'), big: bytes('s390x-linux-gnu') },
			signed: program('byte.c'),
			tenths: program('tenths.c').split('\n'),
			traps: Object.fromEntries(['small', 'minus', 'end'].map((t) => [t, program(`trap_${t}.c`)]))
		}
	};
	const text = JSON.stringify(recorded, null, '\t') + '\n';
	if (!process.argv.includes('--check')) {
		writeFileSync(file, text);
		console.log('written: webui/src/lib/explain/recorded.json');
	} else if (readFileSync(file, 'utf8') !== text) {
		console.error('recorded.json differs from what the tools say; run node scripts/explainers.mjs and read the texts of the explainers again');
		process.exitCode = 1;
	} else console.log('the explainers show what the tools say');
} finally {
	docker(['kill', id]);
}
