import { Code, ConnectError } from '@connectrpc/connect';
import { accounts, site } from './api.js';
import type { Account } from './gen/katalab/v1/account_pb.js';
import type { GetSiteResponse } from './gen/katalab/v1/site_pb.js';

/** Who is here, and what this installation offers. */
class Session {
	/** The signed-in account; null for a guest. */
	me = $state<Account | null>(null);
	site = $state<GetSiteResponse>();
	/**
	 * What idp is called while it was not heard for a quarter of an hour and has a say in
	 * this account: until it is back, nobody manages anything. Empty: all is well.
	 */
	silent = $state('');

	async load() {
		const [about, me] = await Promise.all([
			site.getSite({}),
			accounts.getMe({}).catch((err) => {
				if (ConnectError.from(err).code === Code.Unauthenticated) return undefined;
				throw err;
			})
		]);
		this.me = me?.account ?? null;
		this.silent = me?.silent ?? '';
		this.site = about;
	}
}

export const session = new Session();
