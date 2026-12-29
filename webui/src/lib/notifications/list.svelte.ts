import { toast } from 'svelte-sonner';
import { errorText, notifications } from '../api.js';
import type { Notification } from '../gen/katalab/v1/notification_pb.js';

/** The number at the bell. */
class Bell {
	count = $state(0);
	private asking = false;

	/** Asks for it. That nobody answers is no news for somebody who reads a page. */
	async look() {
		if (this.asking || document.hidden) return;
		this.asking = true;
		try {
			this.count = Number((await notifications.lookAtBell({})).count);
		} catch {
			// The next call says it, or the next minute is better.
		} finally {
			this.asking = false;
		}
	}
}
export const bell = new Bell();

/** What stands at the bell, and on the page with everything. */
export class List {
	entries = $state.raw<Notification[]>([]);
	more = $state(false);
	busy = $state(false);
	/** Whether there was an answer yet. */
	there = $state(false);
	private onlyNew = false;

	private async act(what: () => Promise<unknown>) {
		this.busy = true;
		try {
			await what();
		} catch (err) {
			toast.error(errorText(err));
		} finally {
			this.busy = false;
		}
	}

	load = (onlyNew = false) =>
		this.act(async () => {
			this.onlyNew = onlyNew;
			const found = await notifications.listNotifications({ onlyNew });
			// Meanwhile somebody chose the other part.
			if (this.onlyNew !== onlyNew) return;
			({ entries: this.entries, more: this.more } = found);
			bell.count = Number(found.count);
			this.there = true;
		});

	older = () =>
		this.act(async () => {
			const found = await notifications.listNotifications({ onlyNew: this.onlyNew, before: this.entries.at(-1)?.id });
			this.entries = [...this.entries, ...found.entries];
			this.more = found.more;
		});

	private seen(which: (e: Notification) => boolean) {
		this.entries = this.entries.map((e) => (which(e) ? { ...e, read: true } : e));
	}

	read = (which: Notification[]) =>
		this.act(async () => {
			const ids = which.filter((e) => !e.read).map((e) => e.id);
			if (!ids.length) return;
			bell.count = Number((await notifications.markRead({ ids })).count);
			this.seen((e) => ids.includes(e.id));
		});

	/** All that was there when the list was loaded; what came since stays new. */
	readAll = () =>
		this.act(async () => {
			const [newest] = this.entries;
			if (!newest) return;
			bell.count = Number((await notifications.markRead({ until: newest.id })).count);
			this.seen(() => true);
		});
}
