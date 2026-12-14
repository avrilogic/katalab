import { Code, ConnectError } from '@connectrpc/connect';

/** What the server has. */
export interface Saved {
	source: string;
	version: bigint;
}

export interface Remote {
	save(source: string, version: bigint): Promise<Saved>;
	load(): Promise<Saved>;
}

/**
 * saved: the server has it. saving: on its way. unsaved: typed, about to be
 * sent. offline: could not be sent, is tried again. refused: the server does
 * not take it (too large). conflict: another device was faster.
 */
export type DraftState = 'saved' | 'saving' | 'unsaved' | 'offline' | 'refused' | 'conflict';

export const maxSource = 64 << 10;
const retry = 3000;

type Storage = Pick<globalThis.Storage, 'getItem' | 'setItem' | 'removeItem'>;

/**
 * The code of one exercise, on its way between editor and server. What was
 * typed is in the browser's storage at once, so a closed tab, a lost
 * connection or an expired session loses nothing.
 */
export class Draft {
	source = $state('');
	state = $state<DraftState>('saved');
	/** Why it is refused. */
	reason = $state('');
	/** The other version of a conflict. */
	theirs = $state.raw<Saved>();

	private version: bigint;
	private timer: ReturnType<typeof setTimeout> | undefined;
	private sending: Promise<void> | undefined;
	/** What arrived while a save was on its way; looked at after it. */
	private arrived: Saved | undefined;

	constructor(
		saved: Saved,
		private remote: Remote,
		private storage: Storage | undefined,
		private key: string,
		/** How long after the last key it is saved. */
		private pause = 1000
	) {
		this.source = saved.source;
		this.version = saved.version;
		const left = this.recall();
		if (!left || left.source === saved.source) {
			this.forget();
			return;
		}
		this.source = left.source;
		if (left.version === String(saved.version)) {
			this.state = 'unsaved';
			this.later(0);
		} else {
			this.theirs = saved;
			this.state = 'conflict';
		}
	}

	/** The editor has a new text. */
	write(source: string) {
		if (source === this.source) return;
		this.source = source;
		this.remember();
		if (this.state === 'conflict') return;
		if (new TextEncoder().encode(source).length > maxSource) {
			clearTimeout(this.timer);
			this.state = 'refused';
			this.reason = `The code is larger than ${maxSource >> 10} KiB and is not saved.`;
			return;
		}
		if (this.state !== 'offline') this.state = 'unsaved';
		this.later(this.pause);
	}

	/** Sends now what is not saved yet. */
	async flush(): Promise<void> {
		// What was typed during a save needs another one.
		await this.sending;
		if (this.state === 'unsaved' || this.state === 'offline') {
			clearTimeout(this.timer);
			await this.send();
		}
	}

	/** Ends a conflict with one of the two versions. */
	async keep(which: 'mine' | 'theirs') {
		if (!this.theirs) return;
		this.version = this.theirs.version;
		if (which === 'theirs') this.source = this.theirs.source;
		const same = this.source === this.theirs.source;
		this.theirs = undefined;
		this.state = same ? 'saved' : 'unsaved';
		if (same) this.forget();
		else {
			this.remember();
			await this.flush();
		}
	}

	/**
	 * Another page of the account has saved, or the server has it after a
	 * gap. Taken over if nothing here waits to be saved; otherwise the
	 * learner chooses, as when a save is refused.
	 */
	receive(saved: Saved) {
		if (saved.version <= this.version) return;
		if (this.sending) {
			if (!this.arrived || saved.version > this.arrived.version) this.arrived = saved;
			return;
		}
		if (saved.source === this.source) {
			this.version = saved.version;
			if (this.state !== 'saved') this.settle(saved.source);
			return;
		}
		switch (this.state) {
			case 'saved':
				this.version = saved.version;
				this.source = saved.source;
				return;
			case 'conflict':
				if (!this.theirs || saved.version > this.theirs.version) this.theirs = saved;
				return;
			default:
				clearTimeout(this.timer);
				this.theirs = saved;
				this.state = 'conflict';
		}
	}

	private later(ms: number) {
		clearTimeout(this.timer);
		this.timer = setTimeout(() => void this.flush(), ms);
	}

	private send(): Promise<void> {
		// One at a time, as each builds on the version of the one before.
		this.sending ??= this.sendOne().finally(() => {
			this.sending = undefined;
			const arrived = this.arrived;
			this.arrived = undefined;
			if (arrived) this.receive(arrived);
		});
		return this.sending;
	}

	private async sendOne() {
		const sent = this.source;
		this.state = 'saving';
		try {
			this.version = (await this.remote.save(sent, this.version)).version;
			this.settle(sent);
		} catch (err) {
			const { code, rawMessage } = ConnectError.from(err);
			if (code === Code.Aborted) await this.compare();
			else if (code === Code.InvalidArgument) [this.state, this.reason] = ['refused', rawMessage];
			else this.lost();
		}
	}

	/** The server has `source`; the editor may be further already. */
	private settle(source: string) {
		if (this.source === source) {
			this.state = 'saved';
			this.forget();
		} else {
			this.state = 'unsaved';
			this.remember();
			this.later(this.pause);
		}
	}

	private async compare() {
		try {
			const theirs = await this.remote.load();
			if (theirs.source === this.source) {
				this.version = theirs.version;
				this.settle(theirs.source);
			} else {
				this.theirs = theirs;
				this.state = 'conflict';
			}
		} catch {
			this.lost();
		}
	}

	private lost() {
		this.state = 'offline';
		this.later(retry);
	}

	// The storage may be blocked or full; then the server is all there is.
	private remember() {
		try {
			this.storage?.setItem(this.key, JSON.stringify({ source: this.source, version: String(this.version) }));
		} catch {
			// see above
		}
	}
	private forget() {
		try {
			this.storage?.removeItem(this.key);
		} catch {
			// see above
		}
	}
	private recall(): { source: string; version: string } | undefined {
		try {
			const left = JSON.parse(this.storage?.getItem(this.key) ?? 'null');
			return typeof left?.source === 'string' ? left : undefined;
		} catch {
			return undefined;
		}
	}
}
