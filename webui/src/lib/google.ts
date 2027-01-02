/**
 * What the server says in ?problem= after a sign-in with Google that did not
 * work (backend/crates/server/src/account/rpc/google.rs). It sends a code; a
 * text in the address is never shown, or every link could put its own words on
 * the sign-in page.
 */
const words: Record<string, string> = {
	google_off: 'Signing in with Google is not set up.',
	google_offline: 'Google cannot be reached; try again later.',
	google_interrupted: 'The sign-in was interrupted; please try again.',
	google_unconfirmed: 'Google has not confirmed your e-mail address.',
	google_bad_address: 'Google did not send a valid e-mail address.',
	google_other: 'This account is connected with another Google account.',
	google_taken: 'This Google account is connected with another KataLab account. Please sign in once more.',
	google_closed: 'Registration is switched off.',
	google_kept:
		'An identity service keeps the account for this address, so Google cannot open it. Sign in the way you always do.',
	google_idp_says_no: 'The identity service that your account is connected with does not let it in at the moment.',
	google_exists: 'There is already an account for your e-mail address.',
	google_no_mail: 'Google cannot tell whether your e-mail address is still yours, and this server sends no mails to find out; ask its operator.',
	google_many_mails: 'Too many mails for now; look into your mailbox, or try again in an hour.',
	google_mail_failed: 'The mail to your e-mail address could not be sent; try again later.',
	google_failed: 'Signing in with Google did not work; please try again.'
};

export function googleProblem(code: string | null): string {
	if (!code) return '';
	return (Object.hasOwn(words, code) && words[code]) || words.google_failed!;
}
