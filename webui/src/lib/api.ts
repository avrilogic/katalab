// The only place that makes clients. Pages import them from here.
import { Code, ConnectError, createClient, type Interceptor } from '@connectrpc/connect';
import { createConnectTransport } from '@connectrpc/connect-web';
import { goto } from '$app/navigation';
import { AccountService } from './gen/katalab/v1/account_pb.js';
import { CourseService } from './gen/katalab/v1/course_pb.js';
import { SiteService } from './gen/katalab/v1/site_pb.js';
import { MailService } from './gen/katalab/v1/mail_pb.js';
import { NotificationService } from './gen/katalab/v1/notification_pb.js';
import { RunService } from './gen/katalab/v1/run_pb.js';
import { LiveService } from './gen/katalab/v1/live_pb.js';
import { PracticeService } from './gen/katalab/v1/practice_pb.js';
import { ReportService } from './gen/katalab/v1/report_pb.js';
import { TutorAdminService, TutorService } from './gen/katalab/v1/tutor_pb.js';

// An expired session sends the browser to the login page and back.
const signInAgain: Interceptor = (next) => async (req) => {
	try {
		return await next(req);
	} catch (err) {
		// These only ask; being nobody is an answer for them.
		const asking = [AccountService.method.signIn, AccountService.method.getMe, NotificationService.method.lookAtBell].some((m) => m === req.method);
		if (ConnectError.from(err).code === Code.Unauthenticated && !asking && location.pathname !== '/login') {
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
export const mail = createClient(MailService, transport);
export const notifications = createClient(NotificationService, transport);
export const courses = createClient(CourseService, transport);
export const site = createClient(SiteService, transport);
export const runs = createClient(RunService, transport);
export const practice = createClient(PracticeService, transport);
export const reports = createClient(ReportService, transport);
export const tutor = createClient(TutorService, transport);
export const tutorAdmin = createClient(TutorAdminService, transport);
/** Without the way to the login page: an ended session just ends the stream. */
export const live = createClient(
	LiveService,
	createConnectTransport({ baseUrl: typeof location === 'undefined' ? 'http://localhost' : location.origin })
);

/** The message of a failed call, for a toast or an alert. */
export function errorText(err: unknown): string {
	const e = ConnectError.from(err);
	// The browser's own words for "no connection" help nobody.
	if (e.cause instanceof TypeError) return 'The server cannot be reached.';
	return e.rawMessage || 'Something went wrong.';
}
