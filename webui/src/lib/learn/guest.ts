import { Code, ConnectError } from '@connectrpc/connect';
import type { Remote, Saved } from './draft.svelte.js';

// The work of a guest: one entry per exercise in the browser's storage.
// After signing in it goes into the account.

const prefix = 'katalab:guest:';
const lastKey = 'katalab:guest-last';

type Store = Pick<Storage, 'getItem' | 'setItem' | 'removeItem' | 'key' | 'length'>;

interface Entry extends Saved {
	/** The code differs from the original. */
	started: boolean;
}

export function storage(): Storage | undefined {
	try {
		return localStorage;
	} catch {
		return undefined; // blocked
	}
}

export function guestEntry(id: string, store: Store | undefined = storage()): Entry | undefined {
	try {
		const e = JSON.parse(store?.getItem(prefix + id) ?? 'null');
		return typeof e?.source === 'string' ? { source: e.source, version: BigInt(e.version), started: !!e.started } : undefined;
	} catch {
		return undefined;
	}
}

export function guestIds(store: Store | undefined = storage()): string[] {
	const ids: string[] = [];
	for (let i = 0; store && i < store.length; i++) {
		const key = store.key(i);
		if (key?.startsWith(prefix)) ids.push(key.slice(prefix.length));
	}
	return ids;
}

export function lastOfGuest(store: Store | undefined = storage()): string {
	return store?.getItem(lastKey) ?? '';
}

/** What the server is for a member, the browser's storage is for a guest. */
export function guestRemote(id: string, original: string, changed: (started: boolean) => void, store: Store | undefined = storage()): Remote {
	const load = (): Saved => guestEntry(id, store) ?? { source: original, version: 0n };
	return {
		load: async () => load(),
		async save(source, version) {
			// Another tab of the same guest counts as another device.
			if (load().version !== version) throw new ConnectError('newer', Code.Aborted);
			const entry: Entry = { source, version: version + 1n, started: source !== original };
			try {
				if (!store) throw new Error('blocked');
				store.setItem(prefix + id, JSON.stringify({ ...entry, version: String(entry.version) }));
				store.setItem(lastKey, id);
			} catch {
				throw new ConnectError('Your browser keeps nothing, so this code is lost when you leave.', Code.InvalidArgument);
			}
			changed(entry.started);
			return entry;
		}
	};
}

/**
 * Moves the work of the guest into the account `owner`. Where the account
 * has other code, both stay: the guest's as an unsaved draft, so that opening
 * the exercise asks which one to keep. Returns the number moved.
 */
export async function adopt(
	owner: string,
	save: (id: string, source: string) => Promise<unknown>,
	store: Store | undefined = storage()
): Promise<number> {
	let moved = 0;
	for (const id of guestIds(store)) {
		const entry = guestEntry(id, store);
		if (entry?.started) {
			try {
				await save(id, entry.source);
				moved++;
			} catch (err) {
				const { code } = ConnectError.from(err);
				if (code === Code.Aborted || code === Code.InvalidArgument) {
					store!.setItem(`katalab:${owner}:${id}`, JSON.stringify({ source: entry.source, version: '0' }));
				} else if (code !== Code.NotFound) {
					throw err; // the rest stays for the next time
				}
			}
		}
		store!.removeItem(prefix + id);
	}
	store?.removeItem(lastKey);
	return moved;
}
