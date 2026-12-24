import { createHash, generateKeyPairSync, randomUUID, sign } from 'node:crypto';
import { createServer } from 'node:http';
import type { AddressInfo } from 'node:net';

/**
 * An OpenID provider that plays Google or the operator's own. A test tells it
 * at /issue who signs in and gets the code that the provider would put into the
 * address; a test with a browser tells it at /next who the next visitor is. A
 * visitor with `error` comes back with that instead of a code.
 */
export async function startProvider() {
	let next: { error?: string } | undefined;
	const { publicKey, privateKey } = generateKeyPairSync('ec', { namedCurve: 'P-256' });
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
			return answer(200, {
				issuer,
				authorization_endpoint: `${issuer}/auth`,
				token_endpoint: `${issuer}/token`,
				jwks_uri: `${issuer}/keys`,
				id_token_signing_alg_values_supported: ['ES256'],
				authorization_response_iss_parameter_supported: true
			});
		}
		if (url.pathname === '/keys') return answer(200, { keys: [{ ...publicKey.export({ format: 'jwk' }), kid: 'one', alg: 'ES256', use: 'sig' }] });
		if (url.pathname === '/auth') {
			// A browser test: whoever comes is this person, of a Workspace,
			// unless the test has said who.
			const q = url.searchParams;
			const gina = { sub: 'browser-test', email: `g-${randomUUID()}@example.test`, email_verified: true, hd: 'example.test', name: 'Gina Google' };
			const claims = next ?? gina;
			next = undefined;
			const back = `${q.get('redirect_uri')}?state=${q.get('state')}&iss=${encodeURIComponent(issuer)}`;
			if ('error' in claims) return void res.writeHead(303, { Location: `${back}&error=${claims.error}` }).end();
			const code = issue({ claims, nonce: q.get('nonce')!, challenge: q.get('code_challenge')!, redirect: q.get('redirect_uri')! });
			res.writeHead(303, { Location: `${back}&code=${code}` }).end();
			return;
		}
		if (url.pathname === '/next') {
			next = JSON.parse(body);
			return answer(200, {});
		}
		if (url.pathname === '/issue') return answer(200, { code: issue(JSON.parse(body)) });
		if (url.pathname === '/token') {
			const form = new URLSearchParams(body);
			// In the form or in the header, as the program likes.
			const [id, secret] = req.headers.authorization
				? Buffer.from(req.headers.authorization.replace('Basic ', ''), 'base64').toString().split(':').map(decodeURIComponent)
				: [form.get('client_id'), form.get('client_secret')];
			const known = codes.get(form.get('code') ?? '');
			codes.delete(form.get('code') ?? '');
			const proof = createHash('sha256').update(form.get('code_verifier') ?? '').digest('base64url');
			const ok =
				known &&
				proof === known.challenge &&
				form.get('redirect_uri') === known.redirect &&
				id === 'test-client' &&
				secret === 'test-secret';
			if (!ok) return answer(400, { error: 'invalid_grant' });
			const part = (v: object) => Buffer.from(JSON.stringify(v)).toString('base64url');
			const text = `${part({ alg: 'ES256', kid: 'one' })}.${part(known.claims)}`;
			const signature = sign('sha256', Buffer.from(text), { key: privateKey, dsaEncoding: 'ieee-p1363' }).toString('base64url');
			return answer(200, { access_token: 'none', token_type: 'Bearer', id_token: `${text}.${signature}` });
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
