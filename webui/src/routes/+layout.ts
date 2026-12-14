import { redirect } from '@sveltejs/kit';
import { movedTo } from '#lib/admin/pages.js';

// A pure SPA: no server rendering, no prerendering.
export const ssr = false;
export const prerender = false;

export function load({ url }) {
	const to = movedTo(url.pathname);
	if (to) redirect(307, to);
}
