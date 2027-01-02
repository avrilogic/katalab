// What the idp of the tests says about sessions and accounts: a program compares what
// it knows with it, and then hears of everything that happens (docu/architecture.md,
// "Who keeps an account").
import { EventEmitter, once } from 'node:events';

/** What a program is told about somebody. */
export interface Claims {
	name?: string;
	email?: string;
	email_verified?: boolean;
}

/** What a program said when it compared last. */
export interface Compared {
	sessions: string[];
	accounts: string[];
	administrators?: string[];
	kept_here?: number;
}

interface Session {
	sub: string;
	acr: string;
	/** The nonce of the sign-in: the program knows by it which one is meant. */
	txn: string;
	/** The program has fetched its token. */
	live: boolean;
	/** Nobody is told about it. */
	hidden: boolean;
}

const types = 'https://schemas.openid.net/secevent/';

export class Events {
	readonly sessions = new Map<string, Session>();
	private readonly accounts = new Map<string, { state: 'open' | 'closed' | 'gone'; claims?: Claims }>();
	/** What the program said when it compared last. */
	compared: Compared = { sessions: [], accounts: [] };
	/** How often it has compared. */
	comparisons = 0;

	private readonly epoch = Date.now();
	private stream = 0;
	private number = 0;
	private waiting: { jti: string; claims: object }[] = [];
	private readonly bell = new EventEmitter().setMaxListeners(0);

	constructor(
		private readonly issuer: () => string,
		private readonly program: string,
		private readonly signed: (claims: object, typ: string) => string
	) {}

	/** Somebody signs in; returns the name of the session. */
	signIn(sub: string, claims: Claims, acr: string, txn: string, hidden = false): string {
		if (!this.accounts.has(sub)) this.accounts.set(sub, { state: 'open', claims });
		const sid = crypto.randomUUID();
		this.sessions.set(sid, { sub, acr, txn, live: false, hidden });
		if (!hidden) this.tell('caep/event-type/session-established', this.session(sub, sid), { acr }, txn);
		return sid;
	}

	redeemed(sid: string) {
		const one = this.sessions.get(sid);
		if (one) one.live = true;
	}

	/** They are signed out there. */
	end(sid: string) {
		const one = this.sessions.get(sid);
		if (!one) return;
		this.sessions.delete(sid);
		this.tell('caep/event-type/session-revoked', this.session(one.sub, sid));
	}

	/** Their account is closed there, open again, or gone for good. */
	turn(sub: string, state: 'open' | 'closed' | 'gone') {
		this.accounts.set(sub, { state, claims: state === 'gone' ? undefined : this.accounts.get(sub)?.claims });
		if (state !== 'open') for (const sid of this.of(sub)) this.sessions.delete(sid);
		const event = { open: 'enabled', closed: 'disabled', gone: 'purged' }[state];
		this.tell(`risc/event-type/account-${event}`, this.user(sub));
	}

	/** They are called so from now on. */
	rename(sub: string, name: string, email: string) {
		const claims = { name, email, email_verified: true };
		this.accounts.set(sub, { state: 'open', claims });
		this.tell('caep/event-type/token-claims-change', this.user(sub), { claims });
	}

	/** Somebody's sessions there. */
	of(sub: string): string[] {
		return [...this.sessions].filter(([, one]) => one.sub === sub).map(([sid]) => sid);
	}

	private user(sub: string) {
		return { format: 'iss_sub', iss: this.issuer(), sub };
	}

	private session(sub: string, id: string) {
		return { format: 'complex', user: this.user(sub), session: { format: 'opaque', id } };
	}

	private tell(type: string, sub_id: object, detail = {}, txn?: string) {
		if (!this.stream) return; // nobody listens yet
		const iat = Math.floor(Date.now() / 1000);
		const jti = `stream-${this.stream}.${++this.number}`;
		const event = { event_timestamp: iat, ...detail };
		const claims = { iss: this.issuer(), aud: this.program, iat, jti, idp_number: this.number, txn, sub_id, events: { [types + type]: event } };
		this.waiting.push({ jti, claims });
		this.bell.emit('told');
	}

	about() {
		return {
			spec_version: '1_0',
			issuer: this.issuer(),
			jwks_uri: `${this.issuer()}/keys`,
			delivery_methods_supported: ['urn:ietf:rfc:8936'],
			poll_endpoint: `${this.issuer()}/events/poll`,
			comparison_endpoint: `${this.issuer()}/events/compare`,
			authorization_schemes: [{ spec_urn: 'urn:ietf:rfc:6749' }],
			default_subjects: 'ALL'
		};
	}

	/** The header with a token for this. */
	get grant() {
		return { 'Idp-Epoch': `${this.epoch}` };
	}

	compare(has: Compared) {
		this.compared = has;
		this.comparisons++;
		this.stream ||= 1;
		this.waiting = [];
		const known = [...this.accounts].map(([sub, one]) => ({ sub, ...one }));
		return {
			stream: `stream-${this.stream}`,
			epoch: this.epoch,
			number: this.number,
			// Live only once the program names it: a picture that is taken between the token
			// and the callback would else hide the sign-in from it, now and then.
			sessions: [...this.sessions]
				.filter(([, one]) => !one.hidden)
				.map(([sid, { sub, acr, live, txn }]) => (live && has.sessions.includes(sid) ? { sid, sub, acr, live } : { sid, sub, acr, live: false, txn })),
			accounts: [...known, ...has.accounts.filter((sub) => !this.accounts.has(sub)).map((sub) => ({ sub, state: 'unknown' }))]
		};
	}

	/** Undefined: there is no stream, so the program has to compare. */
	async poll(asks: { maxEvents?: number; returnImmediately?: boolean; ack?: string[]; setErrs?: object }) {
		if (!this.stream) return undefined;
		const done = new Set([...(asks.ack ?? []), ...Object.keys(asks.setErrs ?? {})]);
		this.waiting = this.waiting.filter(({ jti }) => !done.has(jti));
		if (asks.setErrs && Object.keys(asks.setErrs).length) throw new Error(`the program cannot read: ${JSON.stringify(asks.setErrs)}`);
		const most = asks.maxEvents ?? 100;
		if (!this.waiting.length && most && !asks.returnImmediately) {
			await once(this.bell, 'told', { signal: AbortSignal.timeout(25_000) }).catch(() => {});
		}
		const now = this.waiting.slice(0, most);
		return {
			at: `${this.epoch}.${this.number}`,
			sets: Object.fromEntries(now.map(({ jti, claims }) => [jti, this.signed(claims, 'secevent+jwt')])),
			moreAvailable: now.length < this.waiting.length
		};
	}
}
