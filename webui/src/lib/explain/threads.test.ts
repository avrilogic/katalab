import { describe, expect, it } from 'vitest';
import { act, finished, lucky, machine, nextOf, play, rustSays, start, threads, unlucky, versions, waits, type State, type Version } from './threads.js';

/** Every end that any order can lead to. */
function ends(v: Version, s: State = start()): State[] {
	if (finished(v, s)) return [s];
	return threads.flatMap((t) => {
		const n = act(v, s, t);
		return n === s ? [] : ends(v, n);
	});
}

describe.each(versions)('$id', (v) => {
	const counts = new Set(ends(v).map((s) => s.counter));
	it('ends with 2, and only without protection sometimes with 1', () => {
		expect([...counts].sort()).toEqual(v.id === 'plain' ? [1, 2] : [2]);
	});
	it('always comes to an end', () => {
		expect(ends(v).length).toBeGreaterThan(0);
		for (const s of ends(v)) expect(s.lock).toBeUndefined();
	});
	it('has presets that do what they say', () => {
		expect(play(v, lucky(v)).counter).toBe(2);
		expect(finished(v, play(v, lucky(v)))).toBe(true);
		expect(finished(v, play(v, unlucky(v)))).toBe(true);
		expect(play(v, unlucky(v)).counter).toBe(v.id === 'plain' ? 1 : 2);
	});
});

it('makes the second thread wait at the lock', () => {
	const v = versions[2]!;
	const s = play(v, 'aab');
	expect(waits(v, s, 'b')).toBe(true);
	expect(nextOf(v, s, 'b')).toBe('lock');
	expect(s.history).toHaveLength(2);
});

describe('the tools', () => {
	it('find the race, and nothing in the other two', () => {
		expect(versions.map((v) => v.says.includes('data race'))).toEqual([true, false, false]);
		expect(versions.slice(1).map((v) => v.says)).toEqual(['200000', '200000']);
		expect(rustSays).toContain('cannot borrow `counter` as mutable more than once');
	});
	it('show the three steps on Arm, and one locked instruction on x86', () => {
		expect(machine.plain.arm).toMatch(/ldr .*\nadd .*\nstr /);
		expect(machine.atomic.arm).toMatch(/ldaxr .*\nadd .*\nstlxr .*\ncbnz/);
		expect(machine.plain.x86).toMatch(/^inc /);
		expect(machine.atomic.x86).toMatch(/^lock inc /);
	});
});
