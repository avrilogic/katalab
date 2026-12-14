import { describe, expect, it } from 'vitest';
import {
	blocked,
	deadline,
	end,
	full,
	laid,
	loads,
	mission,
	missionSays,
	orders,
	people,
	play,
	spans,
	step,
	stuck,
	tasks,
	type Order,
	type Table
} from './deadlock.js';

/** Every end that any order of moves can lead to. */
function ends(o: Order, t: Table = laid()): Table[] {
	const next = people.map((p) => step(o, t, p.id)).filter((n) => n !== t);
	return next.length ? next.flatMap((n) => ends(o, n)) : [t];
}

describe('two locks', () => {
	const [own, same] = orders as [Order, Order];
	it('can end in a circle only if the orders differ', () => {
		expect(new Set(ends(own).map(full))).toEqual(new Set([true, false]));
		expect(ends(own).filter((t) => !full(t)).every((t) => stuck(own, t))).toBe(true);
		expect(ends(same).every(full)).toBe(true);
	});
	it('gets stuck when each has taken one', () => {
		const t = play(own, 'ab');
		expect(t.holder).toEqual({ spoon: 'a', knife: 'b' });
		expect(stuck(own, t)).toBe(true);
		expect(step(own, t, 'a')).toBe(t);
	});
	it('makes one wait in the same order, with empty hands', () => {
		const t = play(same, 'ab');
		expect(blocked(same, t, 'b')).toBe(true);
		expect(stuck(same, t)).toBe(false);
		expect(Object.values(t.holder)).not.toContain('b');
		expect(full(play(same, 'aaabbb'))).toBe(true);
	});
	it('is found by the tool although the program came to its end', () => {
		expect(own.says).toContain('lock-order-inversion (potential deadlock)');
		expect(same.says).toBe('');
	});
});

describe('the mission', () => {
	const off = loads.map((l) => mission(false, Number(l.id)));
	const on = loads.map((l) => mission(true, Number(l.id)));
	it('lets the important task wait as long as the middle one works', () => {
		expect(off.map((c) => c.busDone)).toEqual([12, 16, 20]);
		expect(off.map((c) => c.inTime)).toEqual([true, false, false]);
	});
	it('is in time with inheritance, however much the middle one has to do', () => {
		expect(on.map((c) => c.busDone)).toEqual([8, 8, 8]);
		expect(on.every((c) => c.busDone < deadline)).toBe(true);
	});
	it('never gives the processor to two tasks, and fills every lane', () => {
		for (const c of [...off, ...on]) {
			for (const { id } of tasks) expect(c.lanes[id]).toHaveLength(end);
			for (let t = 0; t < end; t++) {
				expect(tasks.filter(({ id }) => ['runs', 'holds'].includes(c.lanes[id][t]!)).length).toBeLessThanOrEqual(1);
			}
			expect(spans(c.lanes.bus)[0]).toEqual({ doing: 'waits', from: 3, length: c.busDone - 6 });
		}
	});
	it('says what has happened', () => {
		expect(missionSays(false, off[0]!)).toContain('still in time');
		expect(missionSays(false, off[1]!)).toContain('watchdog');
	});
});
