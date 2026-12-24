import { googleProblem } from './google.js';

/**
 * What the server says in ?problem= when the operator's identity provider
 * opened nothing (backend/internal/account/rpc/idp.go). As with Google it is a
 * code, never a text.
 */
const words: Record<string, (name: string) => string> = {
	idp_off: () => 'No other provider to sign in with is set up.',
	idp_offline: (name) => `${name} cannot be reached at the moment. Sign in another way, or try again later.`,
	idp_interrupted: () => 'That took too long, or began in another browser; please try again.',
	idp_refused: (name) => `${name} did not sign you in. Perhaps you turned back, or your account there may not use KataLab.`,
	idp_unknown: (name) =>
		`No KataLab account is connected with your account at ${name}. Sign in another way first, then connect it under Account. If you have no account here, create one.`,
	idp_taken: (name) => `Your account at ${name} is connected with another KataLab account. Disconnect it there first.`,
	idp_connected: (name) => `Your KataLab account is connected with ${name} already. Disconnect it first to take another one.`,
	idp_no_mail: () => 'Connecting needs a code by mail, and this server sends no mails; ask its operator.',
	idp_many_mails: () => 'Too many mails for now; look into your mailbox, or try again in an hour.',
	idp_mail_failed: () => 'The mail with the code could not be sent; try again later.',
	idp_failed: (name) => `That did not work with ${name}; please try again.`
};

/** The words for ?problem=, of either provider; name is what the site calls its own. */
export function signInProblem(code: string | null, name: string | undefined): string {
	if (!code?.startsWith('idp_')) return googleProblem(code);
	return ((Object.hasOwn(words, code) && words[code]) || words.idp_failed!)(name || 'The provider');
}
