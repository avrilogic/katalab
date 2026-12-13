import { Code, ConnectError } from '@connectrpc/connect';
import { accounts, site } from './api.js';
import type { Account } from './gen/katalab/v1/account_pb.js';
import type { GetSiteResponse } from './gen/katalab/v1/site_pb.js';

/** Who is here, and what this installation offers. */
class Session {
	/** The signed-in account; null for a guest. */
	me = $state<Account | null>(null);
	site = $state<GetSiteResponse>();

	async load() {
		const [about, me] = await Promise.all([
			site.getSite({}),
			accounts.getMe({}).catch((err) => {
				if (ConnectError.from(err).code === Code.Unauthenticated) return undefined;
				throw err;
			})
		]);
		this.me = me?.account ?? null;
		this.site = about;
	}
}

export const session = new Session();
