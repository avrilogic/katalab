import { accounts } from './api.js';
import type { Account } from './gen/katalab/v1/account_pb.js';

/** The signed-in account; null until it is loaded and after signing out. */
class Session {
	me = $state<Account | null>(null);

	async load() {
		this.me = (await accounts.getMe({})).account ?? null;
	}
}

export const session = new Session();
