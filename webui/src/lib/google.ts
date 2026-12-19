/**
 * What the server says in ?problem= after a sign-in with Google that did not
 * work (backend/internal/account/rpc/google.go). It sends a code; a text in
 * the address is never shown, or every link could put its own words on the
 * sign-in page.
 */
const words: Record<string, string> = {
	google_off: 'Signing in with Google is not set up.',
	google_offline: 'Google cannot be reached; try again later.',
	google_interrupted: 'The sign-in was interrupted; please try again.',
	google_unconfirmed: 'Google has not confirmed your e-mail address.',
	google_bad_address: 'Google did not send a valid e-mail address.',
	google_other: 'This account is connected with another Google account.',
	google_closed: 'Registration is switched off.',
	google_exists: 'There is already an account for your e-mail address.',
	google_failed: 'Signing in with Google did not work; please try again.'
};

export function googleProblem(code: string | null): string {
	if (!code) return '';
	return (Object.hasOwn(words, code) && words[code]) || words.google_failed!;
}
