import { expect, it } from 'vitest';
import { RunVerdict as V } from '#lib/gen/katalab/v1/run_pb.js';
import { after, noTries, offersWanted, refuseOffers, works } from './tries.js';

it('counts failed runs in a row', () => {
	let t = noTries;
	for (const v of [V.DOES_NOT_COMPILE, V.DOES_NOT_COMPILE, V.TESTS_FAILED]) t = after(t, v);
	expect(t.failed).toBe(3);
	expect(after(t, V.UNSPECIFIED)).toBe(t);
	expect(after(t, V.SOLVED)).toEqual(noTries);
});

it('says only what is true', () => {
	const of = (...list: V[]) => works(list.reduce(after, noTries), list.at(-1)!);
	expect(of(V.DOES_NOT_COMPILE, V.DOES_NOT_COMPILE, V.DOES_NOT_COMPILE)).toBe('');
	expect(of(V.DOES_NOT_COMPILE, V.DOES_NOT_COMPILE, V.TESTS_FAILED)).toContain('compiles now');
	expect(of(V.TESTS_FAILED, V.TESTS_FAILED, V.TESTS_FAILED)).toContain('It compiles');
	// Back to where it does not compile: no praise.
	expect(of(V.TESTS_FAILED, V.TESTS_FAILED, V.DOES_NOT_COMPILE)).toBe('');
	expect(of(V.TESTS_FAILED, V.TESTS_FAILED, V.LINT_FAILED)).toContain('style');
});

it('can be switched off', () => {
	const map = new Map<string, string>();
	const store = { getItem: (k: string) => map.get(k) ?? null, setItem: (k: string, v: string) => void map.set(k, v) };
	expect(offersWanted(store)).toBe(true);
	refuseOffers(store);
	expect(offersWanted(store)).toBe(false);
	expect(offersWanted(undefined)).toBe(true);
});
