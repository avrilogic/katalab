// The only place that makes clients. Pages import them from here.
import { Code, ConnectError, createClient, type Interceptor } from '@connectrpc/connect';
import { createConnectTransport } from '@connectrpc/connect-web';
import { goto } from '$app/navigation';
import { AccountService } from './gen/katalab/v1/account_pb.js';
import { CourseService } from './gen/katalab/v1/course_pb.js';
import { RunService } from './gen/katalab/v1/run_pb.js';

// An expired session sends the browser to the login page and back.
const signInAgain: Interceptor = (next) => async (req) => {
	try {
		return await next(req);
	} catch (err) {
		const signingIn = req.method === AccountService.method.signIn;
		if (ConnectError.from(err).code === Code.Unauthenticated && !signingIn && location.pathname !== '/login') {
			await goto('/login?next=' + encodeURIComponent(location.pathname + location.search));
		}
		throw err;
	}
};

const transport = createConnectTransport({
	baseUrl: typeof location === 'undefined' ? 'http://localhost' : location.origin,
	interceptors: [signInAgain],
	// A save that is on its way when the page closes shall still arrive.
	// Browsers allow that for small requests only.
	fetch: (input, init) => {
		const size = init?.body instanceof Uint8Array ? init.body.length : Infinity;
		const url = typeof input === 'string' ? input : input instanceof URL ? input.href : input.url;
		return fetch(input, { ...init, keepalive: url.endsWith('/SaveWork') && size < 60_000 });
	}
});

export const accounts = createClient(AccountService, transport);
export const courses = createClient(CourseService, transport);
export const runs = createClient(RunService, transport);

/** The message of a failed call, for a toast or an alert. */
export function errorText(err: unknown): string {
	const e = ConnectError.from(err);
	// The browser's own words for "no connection" help nobody.
	if (e.cause instanceof TypeError) return 'The server cannot be reached.';
	return e.rawMessage || 'Something went wrong.';
}
