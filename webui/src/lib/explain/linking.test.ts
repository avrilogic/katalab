import { describe, expect, it } from 'vitest';
import { builds, failures, greetAt, kilobytes, prints, stages, symbols } from './linking.js';

const shows = (id: string) => stages.find((s) => s.id === id)!.shows;

describe('the stages', () => {
	it('have replaced the text', () => {
		expect(shows('preprocessed')).toContain('i < 2');
		expect(shows('preprocessed')).toContain('void greet(const char *name);');
		expect(shows('preprocessed')).not.toContain('#');
	});
	it('have unrolled the loop and name greet only', () => {
		expect(shows('assembly').match(/call\s+greet/g)).toHaveLength(2);
		expect(shows('assembly')).not.toMatch(/\bj\w+\s/);
	});
	it('have a gap in the object file and an address in the program', () => {
		expect(shows('object')).toMatch(/R_X86_64_PLT32\s+greet/);
		expect(shows('program')).toContain(`${greetAt} <greet>`);
		expect(shows('program')).not.toContain('R_X86_64');
	});
	it('list what a file offers and lacks', () => {
		expect(symbols.main).toMatch(/U greet/);
		expect(symbols.main).toMatch(/T main/);
		expect(symbols.greet).toMatch(/T greet/);
		expect(prints).toBe('Hello you!\nHello you!');
	});
});

describe('static and dynamic', () => {
	it('differ in size and in what they need', () => {
		expect(builds.dynamic.needs).toEqual(['libgreet.so', 'libc.so.6']);
		expect(builds.static.needs).toEqual([]);
		expect(builds.static.size).toBeGreaterThan(20 * builds.dynamic.size);
	});
	it('is as the text about Rust and Go says', () => {
		expect(builds.go.needs).toEqual([]);
		expect(builds.go.size).toBeGreaterThan(builds.rust.size);
		expect(builds.rust.needs).toContain('libc.so.6');
	});
	it('gives sizes in KB', () => {
		expect(kilobytes(14472)).toBe('14 KB');
		expect(kilobytes(1511584)).toBe('1 476 KB');
	});
});

it('fails as the texts say', () => {
	const said = Object.fromEntries(failures.map((f) => [f.id, f.shows]));
	expect(said.undefined).toContain('undefined reference to `greet');
	expect(said.twice).toContain('multiple definition of `greet');
	expect(said.library).toContain('error while loading shared libraries: libgreet.so');
});
