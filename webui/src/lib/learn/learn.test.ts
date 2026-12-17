import { Code, ConnectError } from '@connectrpc/connect';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { plain, spans } from './ansi.js';
import { Draft, type Saved } from './draft.svelte.js';
import { adopt, guestEntry, guestIds, guestRemote, lastOfGuest } from './guest.js';
import { marks } from './messages.js';
import { search } from './search.js';
import { actionOf, keysFor } from './shortcuts.js';

describe('terminal output', () => {
	it('keeps bold and colours and drops everything else', () => {
		expect(spans('a\x1b[1m\x1b[91mred\x1b[0m\x1b[Kb\x1b[38;5;12mblue\x1b[0m')).toEqual([
			{ text: 'a', look: '' },
			{ text: 'red', look: 'b c1' },
			{ text: 'b', look: '' },
			{ text: 'blue', look: 'c4' }
		]);
		expect(plain('\x1b]0;title\x07x\x1b[2J\x07\r\ny')).toBe('x\ny');
	});
	it('leaves markup as it is', () => {
		expect(plain('<img onerror=x>')).toBe('<img onerror=x>');
	});
});

describe('places in messages', () => {
	it('of rustc, once per message', () => {
		const text = `warning: unused variable: \`y\`
 --> exercise.rs:1:5
error[E0308]: mismatched types
 --> exercise.rs:2:18
  |
2 |     let x: i32 = "a";
  |
note: something else
 --> exercise.rs:9:1
error: aborting due to 1 previous error`;
		expect(marks(text)).toEqual([
			{ line: 1, column: 5, severity: 'warning', message: 'unused variable: `y`' },
			{ line: 2, column: 18, severity: 'error', message: 'mismatched types' }
		]);
	});
	it('of a failed test', () => {
		const text = "thread 'tests::a' (7) panicked at exercise.rs:19:9:\nassertion `left == right` failed";
		expect(marks(text)).toEqual([{ line: 19, column: 9, severity: 'error', message: 'assertion `left == right` failed' }]);
	});
	it('of gcc, its sanitizers and clings.h', () => {
		const text = `exercise.c: In function 'main':
exercise.c:15:10: fatal error: x.h: No such file
exercise.c:5:3: runtime error: index 5 out of bounds
❌ Assertion failed: Expected 100, got 42
   Message: n should change
   Location: exercise.c:18`;
		expect(marks(text)).toEqual([
			{ line: 15, column: 10, severity: 'error', message: 'x.h: No such file' },
			{ line: 5, column: 3, severity: 'error', message: 'index 5 out of bounds' },
			{ line: 18, column: 1, severity: 'error', message: 'Expected 100, got 42: n should change' }
		]);
	});
});

describe('the search', () => {
	const e = (name: string, lesson = '', description = '') => ({ name, lesson, description });
	const all = [e('intro1', 'Intro'), e('if10', 'If'), e('if1', 'If'), e('ifdef', 'Preprocessor', 'Use if'), e('const', 'Variables')];
	it('puts the exact name first', () => {
		expect(search(all, 'IF1').map((x) => x.name)).toEqual(['if1', 'if10']);
		expect(search(all, 'variables con').map((x) => x.name)).toEqual(['const']);
		expect(search(all, ' ')).toEqual(all);
		expect(search(all, 'zzz')).toEqual([]);
	});
});

describe('shortcuts', () => {
	const key = (code: string, mod: object = {}) => ({ code, altKey: false, ctrlKey: false, metaKey: false, shiftKey: false, ...mod });
	it('go by position and leave AltGr alone', () => {
		expect(actionOf(key('Enter', { ctrlKey: true }))).toBe('run');
		expect(actionOf(key('Enter', { metaKey: true }))).toBe('run');
		expect(actionOf(key('Enter'))).toBeUndefined();
		expect(actionOf(key('KeyJ', { altKey: true }))).toBe('next');
		expect(actionOf(key('KeyJ', { altKey: true, ctrlKey: true }))).toBeUndefined();
		expect(actionOf(key('KeyJ'))).toBeUndefined();
	});
	it('have names for both kinds of keyboards', () => {
		expect([keysFor('run', false), keysFor('next', false)]).toEqual(['Ctrl+Enter', 'Alt+J']);
		expect([keysFor('run', true), keysFor('next', true)]).toEqual(['⌘ Enter', '⌥ J']);
	});
});

describe('a draft', () => {
	beforeEach(() => void vi.useFakeTimers());
	afterEach(() => void vi.useRealTimers());

	/** A server with one row, and the storage of one browser. */
	function setup() {
		const server = { source: 'original', version: 0n, down: false, saves: 0 };
		const store = new Map<string, string>();
		const storage = {
			getItem: (k: string) => store.get(k) ?? null,
			setItem: (k: string, v: string) => void store.set(k, v),
			removeItem: (k: string) => void store.delete(k)
		};
		const row = (): Saved => ({ source: server.source, version: server.version });
		const remote = {
			async save(source: string, version: bigint) {
				await new Promise((done) => setTimeout(done, 100));
				if (server.down) throw new ConnectError('down', Code.Unavailable);
				if (version !== server.version) throw new ConnectError('newer', Code.Aborted);
				server.saves++;
				Object.assign(server, { source, version: version + 1n });
				return row();
			},
			async load() {
				if (server.down) throw new ConnectError('down', Code.Unavailable);
				return row();
			}
		};
		return { server, store, open: (blocked = false) => new Draft(row(), remote, blocked ? undefined : storage, 'k') };
	}

	it('is saved a second after the last key', async () => {
		const { server, store, open } = setup();
		const d = open();
		d.write('a');
		expect([d.state, store.size]).toEqual(['unsaved', 1]);
		await vi.advanceTimersByTimeAsync(900);
		d.write('ab');
		await vi.advanceTimersByTimeAsync(1050);
		expect(d.state).toBe('saving');
		d.write('abc'); // while the save is on its way
		await vi.advanceTimersByTimeAsync(2000);
		expect([d.state, server.source, server.saves, store.size]).toEqual(['saved', 'abc', 2, 0]);
	});

	it('survives a closed tab', async () => {
		const { server, open } = setup();
		open().write('typed');
		vi.clearAllTimers(); // the tab is gone
		const d = open();
		expect(d.source).toBe('typed');
		await vi.advanceTimersByTimeAsync(200);
		expect([d.state, server.source]).toEqual(['saved', 'typed']);
	});

	it('waits for the connection', async () => {
		const { server, open } = setup();
		const d = open();
		server.down = true;
		d.write('a');
		await vi.advanceTimersByTimeAsync(5000);
		d.write('ab');
		expect(d.state).toBe('offline');
		server.down = false;
		await vi.advanceTimersByTimeAsync(4000);
		expect([d.state, server.source]).toEqual(['saved', 'ab']);
	});

	it('asks when another device was faster', async () => {
		for (const which of ['mine', 'theirs'] as const) {
			const { server, open } = setup();
			const d = open();
			Object.assign(server, { source: 'theirs', version: 1n });
			d.write('mine');
			await vi.advanceTimersByTimeAsync(1200);
			expect([d.state, d.source, d.theirs?.source, server.source]).toEqual(['conflict', 'mine', 'theirs', 'theirs']);
			d.write('mine!');
			const done = d.keep(which);
			await vi.advanceTimersByTimeAsync(200);
			await done;
			const want = which === 'mine' ? 'mine!' : 'theirs';
			expect([d.state, d.source, server.source]).toEqual(['saved', want, want]);
		}
	});

	it('asks also when the tab was closed in between', () => {
		const { server, open } = setup();
		open().write('mine');
		vi.clearAllTimers();
		Object.assign(server, { source: 'theirs', version: 1n });
		const d = open();
		expect([d.state, d.source, d.theirs?.source]).toEqual(['conflict', 'mine', 'theirs']);
	});

	it('does not ask if both wrote the same', async () => {
		const { server, open } = setup();
		const d = open();
		Object.assign(server, { source: 'same', version: 1n });
		d.write('same');
		await vi.advanceTimersByTimeAsync(1200);
		expect(d.state).toBe('saved');
	});

	it('names the limit and goes on when it fits again', async () => {
		const { server, open } = setup();
		const d = open();
		d.write('ä'.repeat(33 << 10));
		await vi.advanceTimersByTimeAsync(2000);
		expect([d.state, server.saves]).toEqual(['refused', 0]);
		expect(d.reason).toContain('64 KiB');
		d.write('short');
		await vi.advanceTimersByTimeAsync(1200);
		expect(d.state).toBe('saved');
	});

	it('takes over what another device saved, if nothing waits here', async () => {
		const { server, store, open } = setup();
		const d = open();
		d.receive({ source: 'from the laptop', version: 1n });
		expect([d.state, d.source, store.size]).toEqual(['saved', 'from the laptop', 0]);
		d.receive({ source: 'older', version: 1n });
		expect(d.source).toBe('from the laptop');
		Object.assign(server, { source: 'from the laptop', version: 1n });
		d.write('and on here');
		await vi.advanceTimersByTimeAsync(1200);
		expect([d.state, server.source, server.version]).toEqual(['saved', 'and on here', 2n]);
	});

	it('asks if both typed at once, and keeps the newest of the others', async () => {
		const { server, open } = setup();
		const d = open();
		d.write('mine');
		d.receive({ source: 'theirs', version: 1n });
		d.receive({ source: 'theirs, later', version: 2n });
		d.receive({ source: 'theirs', version: 1n });
		await vi.advanceTimersByTimeAsync(2000);
		expect([d.state, d.source, d.theirs?.source, server.saves]).toEqual(['conflict', 'mine', 'theirs, later', 0]);
	});

	it('does not mistake its own save for another device', async () => {
		const { server, open } = setup();
		const d = open();
		d.write('mine');
		await vi.advanceTimersByTimeAsync(1050);
		expect(d.state).toBe('saving');
		// The news of this very save comes before its answer.
		d.receive({ source: 'mine', version: 1n });
		await vi.advanceTimersByTimeAsync(200);
		expect([d.state, d.source, server.version]).toEqual(['saved', 'mine', 1n]);
		d.receive({ source: 'mine', version: 1n });
		expect(d.state).toBe('saved');
	});

	it('looks after a save at what came meanwhile from elsewhere', async () => {
		const { server, open } = setup();
		const d = open();
		d.write('mine');
		await vi.advanceTimersByTimeAsync(1050);
		d.receive({ source: 'mine', version: 1n });
		d.receive({ source: 'theirs', version: 2n });
		await vi.advanceTimersByTimeAsync(200);
		expect([d.state, d.source, server.version]).toEqual(['saved', 'theirs', 1n]);
	});

	it('works without storage', async () => {
		const { server, open } = setup();
		open(true).write('a');
		await vi.advanceTimersByTimeAsync(1200);
		expect(server.source).toBe('a');
	});
});

describe('the work of a guest', () => {
	/** The storage of a browser; full once `room` entries are in it. */
	function browser(room = 100) {
		const map = new Map<string, string>();
		return {
			map,
			get length() {
				return map.size;
			},
			key: (i: number) => [...map.keys()][i] ?? null,
			getItem: (k: string) => map.get(k) ?? null,
			removeItem: (k: string) => void map.delete(k),
			setItem(k: string, v: string) {
				if (!map.has(k) && map.size >= room) throw new Error('full');
				map.set(k, v);
			}
		};
	}
	const id = 'rustlings/if1';

	it('stays in the browser, and two tabs notice each other', async () => {
		const store = browser();
		const changed = vi.fn();
		const remote = guestRemote(id, 'original', changed, store);
		expect(await remote.load()).toEqual({ source: 'original', version: 0n });
		await remote.save('mine', 0n);
		expect(changed).toHaveBeenLastCalledWith(true);
		expect([guestEntry(id, store)?.source, lastOfGuest(store), guestIds(store)]).toEqual(['mine', id, [id]]);
		await expect(remote.save('other tab', 0n)).rejects.toMatchObject({ code: Code.Aborted });
		await remote.save('original', 1n);
		expect(changed).toHaveBeenLastCalledWith(false);
	});

	it('says so when the browser keeps nothing', async () => {
		const full = guestRemote(id, 'o', () => {}, browser(0));
		await expect(full.save('x', 0n)).rejects.toMatchObject({ code: Code.InvalidArgument });
	});

	it('goes into the account, and nothing is overwritten', async () => {
		const store = browser();
		const put = (id: string, source: string) => guestRemote(id, 'original', () => {}, store).save(source, 0n);
		await put('a/free', 'mine');
		await put('a/taken', 'mine');
		await put('a/gone', 'mine');
		await put('a/same', 'original');
		const account = new Map<string, string>();
		const save = async (id: string, source: string) => {
			if (id === 'a/taken') throw new ConnectError('', Code.Aborted);
			if (id === 'a/gone') throw new ConnectError('', Code.NotFound);
			account.set(id, source);
		};
		expect(await adopt('me', save, store)).toBe(1);
		expect([...account]).toEqual([['a/free', 'mine']]);
		expect([...store.map]).toEqual([['katalab:me:a/taken', JSON.stringify({ source: 'mine', version: '0' })]]);
		// Opening it asks, as after a change on another device.
		const d = new Draft({ source: 'theirs', version: 3n }, { save: vi.fn(), load: vi.fn() }, store, 'katalab:me:a/taken');
		expect([d.state, d.source]).toEqual(['conflict', 'mine']);
	});

	it('waits if the server is away', async () => {
		const store = browser();
		await guestRemote(id, 'o', () => {}, store).save('mine', 0n);
		const away = async () => {
			throw new ConnectError('', Code.Unavailable);
		};
		await expect(adopt('me', away, store)).rejects.toThrow();
		expect(guestEntry(id, store)?.source).toBe('mine');
	});
});

describe('the language of a problem', async () => {
	const { preferredLanguage } = await import('./learn.svelte.js');
	const store = (l: string) => ({ getItem: () => l });
	it('is the one used last, if it can run', () => {
		expect(preferredLanguage(store('go'), ['c', 'go', 'python', 'rust'])).toBe('go');
		expect(preferredLanguage(store('go'), ['c', 'rust'])).toBe('c');
		expect(preferredLanguage(store(''), ['c', 'python', 'rust'])).toBe('python');
		expect(preferredLanguage(undefined, [])).toBe('python');
	});
});

describe('too slow', async () => {
	const { slowWords } = await import('./learn.svelte.js');
	const { RunVerdict } = await import('#lib/gen/katalab/v1/run_pb.js');
	const c = { index: 11, example: false, passed: false, shown: false, input: '', expected: '', actual: '', size: 'n = 100,000', ms: 1840, slow: true, correct: true };
	it('names the case, its size and the complexity expected', () => {
		expect(slowWords({ verdict: RunVerdict.TOO_SLOW, cases: [c], failed: 11, complexity: 'O(n)' })).toBe(
			'Correct, but too slow on case 12 (n = 100,000): 1840 ms. This problem expects O(n).'
		);
		expect(slowWords({ verdict: RunVerdict.TOO_SLOW, cases: [{ ...c, slow: false, correct: false }], failed: 11, complexity: '' })).toBe('Too slow on case 12 (n = 100,000).');
		expect(slowWords({ verdict: RunVerdict.SOLVED, cases: [], failed: 0, complexity: 'O(n)' })).toBe('');
	});
});
