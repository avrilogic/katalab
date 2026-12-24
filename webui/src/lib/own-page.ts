import { match } from '$app/paths';

/** Where to go after signing in: only pages of this app, otherwise the start. */
export async function ownPage(next: string): Promise<string> {
	return next.startsWith('/') && !next.startsWith('//') && (await match(next)) ? next : '/';
}
