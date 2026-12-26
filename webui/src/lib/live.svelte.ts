import { Code, ConnectError } from '@connectrpc/connect';
import { errorText, live as api } from './api.js';
import { learn } from './learn/learn.svelte.js';

/** Without a word from the server for so long, the connection is dead. */
const silence = 60_000;
/** A hidden tab lets go after this long; it reads again when it is back. */
const hidden = 15_000;
const firstPause = 1000;
const longestPause = 30_000;

/**
 * Keeps this page in step with the other pages of the account: what is saved
 * or solved elsewhere shows here. One stream per visible tab, opened again
 * whenever it breaks; after each gap the page reads again what it shows.
 */
class Live {
	/** The stream is open and nothing is missed. */
	connected = $state(false);
	/** Why idp does not let this account in any more, while the page is open. */
	refused = $state('');
	private account = '';
	private run: AbortController | undefined;
	private wake: (() => void) | undefined;
	private away: ReturnType<typeof setTimeout> | undefined;
	private listening = false;

	/** Watches for the account, or stops for nobody. */
	follow(account: string | undefined) {
		account ??= '';
		// The same account again, after signing in anew: start if it stopped.
		if (account === this.account && this.run) return;
		this.stop();
		this.account = account;
		this.listen();
		if (this.account && this.visible()) this.start();
	}

	private visible() {
		return typeof document === 'undefined' || document.visibilityState === 'visible';
	}

	private listen() {
		if (this.listening || typeof document === 'undefined') return;
		this.listening = true;
		document.addEventListener('visibilitychange', () => {
			clearTimeout(this.away);
			if (!this.account) return;
			if (this.visible()) {
				if (this.run) this.wake?.();
				else this.start();
			} else this.away = setTimeout(() => this.stop(), hidden);
		});
		// Back online: no need to wait for the next try.
		window.addEventListener('online', () => this.wake?.());
	}

	private start() {
		const run = (this.run = new AbortController());
		void this.loop(run.signal);
	}

	private stop() {
		this.run?.abort();
		this.run = undefined;
		this.connected = false;
	}

	private async loop(signal: AbortSignal) {
		let pause = firstPause;
		while (!signal.aborted) {
			const attempt = new AbortController();
			const end = () => attempt.abort();
			signal.addEventListener('abort', end);
			let dead: ReturnType<typeof setTimeout> | undefined;
			const alive = () => {
				clearTimeout(dead);
				dead = setTimeout(end, silence);
			};
			alive();
			try {
				for await (const { event } of api.watch({}, { signal: attempt.signal })) {
					alive();
					if (event.case === 'ready') {
						this.connected = true;
						pause = firstPause;
						learn.resync().catch((err) => console.warn('reading again', err));
					} else if (event.case === 'work') {
						learn.changed(event.value.exerciseId, event.value.work!);
					}
				}
				// The server ended it (restart, time is up): come again soon.
			} catch (err) {
				if (signal.aborted) return;
				const { code } = ConnectError.from(err);
				if (code === Code.PermissionDenied) this.refused = errorText(err);
				// Signed out, here or elsewhere: other calls take the page to the login.
				if (code === Code.Unauthenticated || code === Code.FailedPrecondition || code === Code.PermissionDenied) {
					if (this.run?.signal === signal) this.stop();
					return;
				}
				if (code === Code.ResourceExhausted) pause = longestPause;
			} finally {
				clearTimeout(dead);
				signal.removeEventListener('abort', end);
				this.connected = false;
			}
			await this.sleep(pause * (0.5 + Math.random()), signal);
			pause = Math.min(pause * 2, longestPause);
		}
	}

	private sleep(ms: number, signal: AbortSignal) {
		return new Promise<void>((done) => {
			const finish = () => {
				clearTimeout(timer);
				signal.removeEventListener('abort', finish);
				this.wake = undefined;
				done();
			};
			const timer = setTimeout(finish, ms);
			signal.addEventListener('abort', finish);
			this.wake = finish;
		});
	}
}

export const live = new Live();
