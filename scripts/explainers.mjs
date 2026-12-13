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
const id = docker(['run', '-d', '--rm', '--network', 'none', '-v', `${examples}:/examples:ro`, image, 'sleep', '600']).stdout.trim();
if (!id) throw new Error('no container');

/** Runs a tool; `fails` says whether it has to. */
function run(args, fails = false) {
	const r = docker(['exec', id, ...args]);
	if ((r.status !== 0) !== fails) throw new Error(`${args.join(' ')}: exit ${r.status}\n${r.stderr}`);
	return fails ? r.stderr : r.stdout;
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

function sizes(target) {
	const flags = [`--target=${target}`, ...(target === 'avr' ? ['-mmcu=atmega328p'] : [])];
	const macros = run(['clang', ...flags, '-dM', '-E', '-x', 'c', '/dev/null']);
	const size = (name) => (name === 'CHAR' ? 1 : Number(macros.match(new RegExp(`__SIZEOF_${name}__ (\\d+)`))[1]));
	// What the compiler puts into the program for the two lines of sizes.c.
	const ir = run(['clang', ...flags, '-w', '-S', '-emit-llvm', '-o', '-', 'sizes.c']);
	const value = (name) => Number(ir.match(new RegExp(`@${name} = .*global i\\d+ (-?\\d+)`))[1]);
	return {
		target,
		sizes: Object.fromEntries(Object.entries(types).map(([t, name]) => [t, size(name)])),
		ms: value('ms'),
		letter: value('letter')
	};
}

try {
	const recorded = {
		tools: {
			clang: run(['clang', '--version']).match(/version (\d+\.\d+\.\d+)/)[1],
			rustc: run(['rustc', '--version']).match(/rustc (\S+)/)[1]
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
				run(compile);
				return [name, { compiles: true, says: run(['/tmp/a']).trimEnd() }];
			})
		)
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
