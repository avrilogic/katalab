import { createHash, randomUUID } from 'node:crypto';
import { createServer } from 'node:http';
import type { AddressInfo } from 'node:net';

/**
 * An OpenID provider that plays Google. A test tells it at /issue who signs
 * in and gets the code that Google would put into the address; a test with a
 * browser tells it at /next who the next visitor is.
 */
export async function startGoogle() {
	let next: object | undefined;
	const codes = new Map<string, { claims: object; challenge: string; redirect: string }>();
	const server = createServer(async (req, res) => {
		const issuer = `http://127.0.0.1:${(server.address() as AddressInfo).port}`;
		const url = new URL(req.url!, issuer);
		let body = '';
		for await (const chunk of req) body += chunk;
		const answer = (status: number, value: object) => {
			res.writeHead(status, { 'Content-Type': 'application/json' }).end(JSON.stringify(value));
		};
		if (url.pathname === '/.well-known/openid-configuration') {
			return answer(200, { issuer, authorization_endpoint: `${issuer}/auth`, token_endpoint: `${issuer}/token` });
		}
		if (url.pathname === '/auth') {
			// A browser test: whoever comes is this person, of a Workspace,
			// unless the test has said who.
			const q = url.searchParams;
			const gina = { sub: 'browser-test', email: `g-${randomUUID()}@example.test`, email_verified: true, hd: 'example.test', name: 'Gina Google' };
			const claims = next ?? gina;
			next = undefined;
			const code = issue({ claims, nonce: q.get('nonce')!, challenge: q.get('code_challenge')!, redirect: q.get('redirect_uri')! });
			res.writeHead(303, { Location: `${q.get('redirect_uri')}?state=${q.get('state')}&code=${code}` }).end();
			return;
		}
		if (url.pathname === '/next') {
			next = JSON.parse(body);
			return answer(200, {});
		}
		if (url.pathname === '/issue') return answer(200, { code: issue(JSON.parse(body)) });
		if (url.pathname === '/token') {
			const form = new URLSearchParams(body);
			const known = codes.get(form.get('code') ?? '');
			codes.delete(form.get('code') ?? '');
			const proof = createHash('sha256').update(form.get('code_verifier') ?? '').digest('base64url');
			const ok =
				known &&
				proof === known.challenge &&
				form.get('redirect_uri') === known.redirect &&
				form.get('client_id') === 'test-client' &&
				form.get('client_secret') === 'test-secret';
			if (!ok) return answer(400, { error: 'invalid_grant' });
			const part = (v: object) => Buffer.from(JSON.stringify(v)).toString('base64url');
			return answer(200, { id_token: `${part({ alg: 'RS256' })}.${part(known.claims)}.c2ln` });
		}
		answer(404, {});

		function issue(r: { claims: object; nonce: string; challenge: string; redirect: string }) {
			const code = randomUUID();
			const exp = Math.floor(Date.now() / 1000) + 300;
			codes.set(code, {
				claims: { iss: issuer, aud: 'test-client', exp, nonce: r.nonce, ...r.claims },
				challenge: r.challenge,
				redirect: r.redirect
			});
			return code;
		}
	});
	await new Promise<void>((done) => server.listen(0, '127.0.0.1', done));
	return { url: `http://127.0.0.1:${(server.address() as AddressInfo).port}`, stop: () => void server.close() };
}
