// idp for the tests, as far as a program sees it: one that KataLab is connected with by
// a line (newLine), or by hand with `client`. It asks nobody: the "browser" of a test
// says who comes (visit). What happens there to sessions and accounts says events.ts.
// What idp signs, and how a program must read it, is checked in idp-kit, not here.
import { createHash, createPublicKey, generateKeyPairSync, randomInt, sign } from 'node:crypto';
import { createServer, type IncomingMessage } from 'node:http';
import type { AddressInfo } from 'node:net';
import { Events } from './events.js';

/** Somebody with an account there. */
export interface Person {
	sub: string;
	email: string;
	name: string;
	password: string;
	/** They have a second factor: only the pages of idp can ask for that. */
	strong?: boolean;
}

/** What is different this time. */
export interface Difference {
	/** Their address is not confirmed. */
	unconfirmed?: boolean;
	/** They turn back with this error instead of signing in. */
	error?: string;
	/** The program is not told of it. */
	unannounced?: boolean;
	/** They sign in, but nobody asked them for the rest that the program wants. */
	unasked?: boolean;
}

export interface Idp {
	issuer: string;
	events: Events;
	people: Person[];
	/** What programs asked about a password that somebody typed there. */
	typed: Record<string, string>[];
	/** It answers this to the next one. */
	says?: { status: number; error: string };
	/** What a program said last when it wanted more than a sign-in. */
	wanted: Record<string, string>;
	/** It does not answer. */
	down: boolean;
	stop: () => void;
}

export const client = { id: 'katalab-test', secret: 'only-for-tests' };

/** A line with a new pairing key. */
export const newLine = (issuer: string) => `${issuer}/#key=idpp_new_${crypto.randomUUID()}`;

/** An administrator there says yes to a program that asks. */
export async function approve(link: string) {
	const done = await fetch(`${link}&say=yes`);
	if (!done.ok) throw new Error(`nobody asks with ${link}`);
}

/** What the browser does at idp; returns where idp sends it back to. */
export async function visit(address: string, as: Person, difference: Difference = {}): Promise<string> {
	const to = new URL(address);
	to.searchParams.set('as', JSON.stringify({ ...as, ...difference }));
	const back = (await fetch(to, { redirect: 'manual' })).headers.get('location');
	if (!back) throw new Error(`idp does not know what to do with ${address}`);
	const { pathname, search } = new URL(back);
	return pathname + search;
}

const encode = (v: unknown) => Buffer.from(JSON.stringify(v)).toString('base64url');
const decode = (s: string) => JSON.parse(Buffer.from(s, 'base64url').toString());

async function text(req: IncomingMessage) {
	let all = '';
	for await (const chunk of req) all += chunk;
	return all;
}

export async function startIdp(): Promise<Idp> {
	const { privateKey } = generateKeyPairSync('ec', { namedCurve: 'P-256' });
	const key = { ...createPublicKey(privateKey).export({ format: 'jwk' }), kid: 'k1', alg: 'ES256', use: 'sig' };
	const token = (claims: object, typ = 'JWT') => {
		const text = `${encode({ alg: 'ES256', kid: 'k1', typ })}.${encode(claims)}`;
		return `${text}.${sign('sha256', Buffer.from(text), { key: privateKey, dsaEncoding: 'ieee-p1363' }).toString('base64url')}`;
	};

	let issuer = '';
	const pushed = new Map<string, URLSearchParams>();
	/** Who asks without a pairing key, by the public key. */
	const asking = new Map<string, { code: string; yes: boolean }>();
	const events = new Events(() => issuer, client.id, token);
	const idp: Idp = {
		issuer,
		events,
		people: [],
		typed: [],
		wanted: {},
		down: false,
		stop: () => {
			server.close();
			server.closeAllConnections();
		}
	};
	const keep = (asked: URLSearchParams) => {
		const request_uri = `urn:test:${crypto.randomUUID()}`;
		pushed.set(request_uri, asked);
		return { request_uri, expires_in: 60 };
	};
	/** Signs somebody in for what a program asked, and gives a code for it. */
	const code = (as: Person & Difference, q: URLSearchParams) => {
		const acr = q.get('acr_values') ?? '1';
		const nonce = q.get('nonce') ?? '';
		const sid = events.signIn(as.sub, { name: as.name, email: as.email, email_verified: !as.unconfirmed }, acr, nonce, as.unannounced);
		return encode({ as, nonce, challenge: q.get('code_challenge'), purpose: q.get('idp_purpose'), acr, sid });
	};
	const letters = () => Array.from({ length: 4 }, () => 'BCDFGHJKLMNPQRSTVWXZ'[randomInt(20)]).join('');
	const server = createServer(async (req, res) => {
		const say = (status: number, v: unknown, headers = {}) =>
			res.writeHead(status, { 'Content-Type': 'application/json', ...headers }).end(JSON.stringify(v));
		if (idp.down) return say(503, {});
		const url = new URL(req.url!, issuer);
		switch (url.pathname) {
			case '/.well-known/openid-configuration':
				return say(200, {
					issuer,
					authorization_endpoint: `${issuer}/authorize`,
					token_endpoint: `${issuer}/token`,
					jwks_uri: `${issuer}/keys`,
					pushed_authorization_request_endpoint: `${issuer}/push`,
					authorization_challenge_endpoint: `${issuer}/oauth/challenge`,
					idp_password_endpoint: `${issuer}/oauth/password`,
					id_token_signing_alg_values_supported: ['ES256'],
					token_endpoint_auth_methods_supported: ['client_secret_basic', 'private_key_jwt'],
					prompt_values_supported: ['none', 'login', 'create'],
					authorization_response_iss_parameter_supported: true
				});
			case '/keys':
				return say(200, { keys: [key] });
			case '/oauth/register': {
				const { redirect_uris } = JSON.parse(await text(req));
				if (!req.headers.authorization) {
					const { jwk } = decode(String(req.headers.dpop).split('.')[0]!);
					const one = asking.get(jwk.x) ?? { code: `${letters()}-${letters()}`, yes: false };
					asking.set(jwk.x, one);
					const link = `${issuer}/admin/connect?code=${one.code}`;
					if (!one.yes) return say(202, { code: one.code, link, ends_at: Math.floor(Date.now() / 1000) + 86_400, interval: 1 });
				} else if (!req.headers.authorization.startsWith('Bearer idpp_new_')) return say(401, { error: 'invalid_token' });
				return say(201, { client_id: client.id, redirect_uris });
			}
			case '/admin/connect': {
				const one = [...asking.values()].find((a) => a.code === url.searchParams.get('code'));
				if (one) one.yes = url.searchParams.get('say') === 'yes';
				return say(one ? 200 : 404, {});
			}
			case '/.well-known/ssf-configuration':
				return say(200, events.about());
			case '/oauth/token':
				return say(200, { access_token: 'events', token_type: 'Bearer', expires_in: 600 }, events.grant);
			case '/events/compare':
				return say(200, events.compare(JSON.parse(await text(req))));
			case '/events/poll': {
				const news = await events.poll(JSON.parse(await text(req)));
				if (!news) return say(404, { error: 'no_stream' });
				const { at, ...rest } = news;
				return say(200, rest, { 'Idp-Events': at });
			}
			case '/push': {
				const asked = new URLSearchParams(await text(req));
				if (asked.has('idp_purpose')) idp.wanted = Object.fromEntries(asked);
				return say(201, keep(asked));
			}
			case '/oauth/challenge': {
				const asked = new URLSearchParams(await text(req));
				idp.typed.push(Object.fromEntries(asked));
				if (idp.says) {
					const { status, error } = idp.says;
					idp.says = undefined;
					return say(status, { error });
				}
				const who = idp.people.find((p) => p.email === asked.get('username') && p.password === asked.get('password'));
				if (!who) return say(400, { error: 'access_denied' });
				if (who.strong) return say(400, { error: 'redirect_to_web', ...keep(asked) });
				return say(200, { authorization_code: code(who, asked) });
			}
			case '/oauth/password': {
				const asked = new URLSearchParams(await text(req));
				const sub = events.sessions.get(asked.get('sid')!)?.sub;
				const who = idp.people.find((p) => p.sub === sub);
				if (!who) return say(400, { error: 'invalid_grant' });
				if (who.strong) return say(400, { error: 'redirect_to_web', location: `${issuer}/account` });
				if (who.password !== asked.get('current_password')) return say(400, { error: 'access_denied' });
				if (asked.get('new_password')!.length < 8) return say(400, { error: 'weak_password', error_description: 'Please take at least 8 characters.' });
				who.password = asked.get('new_password')!;
				for (const sid of events.of(who.sub)) if (sid !== asked.get('sid')) events.end(sid);
				return say(200, {});
			}
			case '/authorize': {
				const q = pushed.get(url.searchParams.get('request_uri') ?? '') ?? url.searchParams;
				const as = JSON.parse(url.searchParams.get('as')!) as Person & Difference;
				const back = new URL(q.get('redirect_uri')!);
				back.searchParams.set('state', q.get('state') ?? '');
				back.searchParams.set('iss', issuer);
				if (as.error) back.searchParams.set('error', as.error);
				else back.searchParams.set('code', code(as, q));
				return res.writeHead(302, { Location: back.href }).end();
			}
			case '/token': {
				const form = new URLSearchParams(await text(req));
				const { as, nonce, challenge, purpose, acr, sid } = decode(form.get('code') ?? '') as Record<string, string> & { as: Person & Difference };
				const basic = 'Basic ' + Buffer.from(`${client.id}:${client.secret}`).toString('base64');
				const knows = form.has('client_assertion') ? form.get('client_id') === client.id : req.headers.authorization === basic;
				if (!knows) return say(401, { error: 'invalid_client' });
				const verifier = createHash('sha256').update(form.get('code_verifier') ?? '').digest('base64url');
				if (verifier !== challenge) return say(400, { error: 'invalid_grant' });
				events.redeemed(sid!);
				const now = Math.floor(Date.now() / 1000);
				return say(200, {
					token_type: 'Bearer',
					access_token: 'unused',
					id_token: token({
						iss: issuer,
						aud: client.id,
						sub: as.sub,
						nonce,
						iat: now,
						exp: now + 300,
						auth_time: now,
						acr,
						sid,
						...(purpose && !as.unasked && { idp_purpose: purpose }),
						email: as.email,
						email_verified: !as.unconfirmed,
						name: as.name
					})
				});
			}
		}
		return say(404, {});
	});
	await new Promise<void>((done) => server.listen(0, '127.0.0.1', done));
	issuer = idp.issuer = `http://127.0.0.1:${(server.address() as AddressInfo).port}`;
	return idp;
}
