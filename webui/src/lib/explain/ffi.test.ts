import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { callSays, codeOf, functions, platforms, textSays, type Platform } from './ffi.js';

/** rdi and edi, x0 and w0 are the same register. */
const whole = (register: string) =>
	register
		.replace(/^e(..)$/, 'r$1')
		.replace(/^w(\d)$/, 'x$1')
		.replace(/ \+ 8$/, '');
const registers = (code: string) => new Set((code.match(/\b(?:[re](?:ax|bx|cx|dx|si|di|sp)|[xwd]\d|xmm\d)\b/g) ?? []).map(whole));
const all = functions.flatMap((f) => platforms.map((p): [string, string, Platform] => [`${f.id} on ${p.id}`, f.id, p.id]));

describe.each(all)('%s', (_, id, platform) => {
	const f = functions.find((x) => x.id === id)!;
	const call = f.calls[platform];
	const code = codeOf(f.id, platform);

	it('reads the arguments where the page says, in both languages', () => {
		for (const text of [code.c, code.rust]) for (const w of call.ways) expect(registers(text), text).toContain(whole(w.where));
	});
	it('answers where the page says', () => {
		for (const text of [code.c, code.rust]) {
			const last = text.split('\n').at(-2)!;
			expect(whole(last.match(/^\w+ (\w+)/)![1]!)).toBe(whole(call.back));
		}
	});
	it('has the function in both languages', () => {
		for (const end of ['c', 'rs']) expect(readFileSync(`src/lib/explain/examples/ffi_${id}.${end}`, 'utf8')).toMatch(/extern "C" fn|^\w+ \w+\(/m);
	});
});

it('is the same code on x86, and the texts say where it is not', () => {
	for (const f of functions) {
		for (const p of ['linux', 'windows'] as const) expect(codeOf(f.id, p).c).toBe(codeOf(f.id, p).rust);
	}
	const small = codeOf('small', 'arm');
	expect(small.c).not.toBe(small.rust);
	expect(functions.find((f) => f.id === 'small')!.calls.arm.text).toContain('other instructions');
});

it('calls C from Rust with nothing in between', () => {
	expect(callSays).toMatch(/mov edi, 1\nmov esi, 2\ncall .*add.*\nadd eax, 3/);
	expect(textSays).toContain('not FFI-safe');
});
