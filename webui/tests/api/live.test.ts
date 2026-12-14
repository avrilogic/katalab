import { Code } from '@connectrpc/connect';
import { describe, expect, inject, it } from 'vitest';
import { WorkState } from '../../src/lib/gen/katalab/v1/course_pb.js';
import type { WatchResponse } from '../../src/lib/gen/katalab/v1/live_pb.js';
import { Browser, check, newPerson, refused, signedIn } from './client.js';

const id = 'rustlings/variables1';

/** Watches until `ready`, then hands out what comes. */
async function watch(b: Browser) {
	const stop = new AbortController();
	const stream = b.live.watch({}, { signal: stop.signal })[Symbol.asyncIterator]();
	const first = await stream.next();
	expect(first.value?.event.case).toBe('ready');
	return {
		next: async (): Promise<WatchResponse['event']> => {
			for (;;) {
				const { value, done } = await stream.next();
				if (done) throw new Error('the stream ended');
				if (value.event.case !== 'heartbeat') return value.event;
			}
		},
		stop: () => stop.abort()
	};
}

describe('live', () => {
	it('tells the other devices of an account what was saved and solved', async () => {
		const { browser: laptop, email, password } = await newPerson();
		const desktop = await signedIn({ email, password });
		const stranger = (await newPerson()).browser;
		const onDesktop = await watch(desktop);
		const onLaptop = await watch(laptop);
		const theirs = await watch(stranger);

		await laptop.courses.saveWork({ exerciseId: id, source: 'typed on the laptop', version: 0n });
		for (const w of [onDesktop, onLaptop]) {
			const e = await w.next();
			expect(e.case).toBe('work');
			expect(e.value).toMatchObject({ exerciseId: id, work: { source: 'typed on the laptop', version: 1n, state: WorkState.STARTED } });
		}
		if (inject('hasRunner')) {
			const solution = (await import('node:fs')).readFileSync(
				new URL('../../../backend/exercises/rustlings/01_variables/variables1.solution.rs', import.meta.url),
				'utf8'
			);
			await check(laptop, id, solution);
			expect(await onDesktop.next()).toMatchObject({ case: 'work', value: { work: { version: 1n, state: WorkState.SOLVED } } });
		}
		// The stranger hears nothing of it, only what is theirs.
		await stranger.courses.saveWork({ exerciseId: id, source: 'mine', version: 0n });
		expect(await theirs.next()).toMatchObject({ case: 'work', value: { work: { source: 'mine' } } });
		for (const w of [onDesktop, onLaptop, theirs]) w.stop();
	});

	it('is for members only', async () => {
		const guest = new Browser();
		await refused(guest.live.watch({})[Symbol.asyncIterator]().next(), Code.Unauthenticated);
	});
});
