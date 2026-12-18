/**
 * The model of the lesson "How to approach a design": the steps of a design
 * task in KataLab, worked through on one small example, a snippet bin (paste
 * text, get a link to share it).
 */

export const product = 'a snippet bin: paste a piece of text, get a short link, share it';

export interface Step {
	id: string;
	name: string;
	/** What the step gives for the snippet bin. */
	gives: string[];
	/** The step where it goes wrong when this one is skipped; null: after the design is done. */
	hurts: string | null;
	/** What goes wrong there. */
	skipped: string;
}

export const steps: readonly Step[] = [
	{
		id: 'requirements',
		name: 'Requirements',
		gives: [
			'Functional: paste text, get a short link; anyone with the link can read the text.',
			'Functional: a snippet expires after a day, a week, or never.',
			'Non-functional: a link opens fast; nobody can guess the link of someone else’s snippet.',
			'Out of scope for now: accounts and editing.'
		],
		hurts: 'data',
		skipped: 'Nobody asked about expiry, so the data model has no field for it. Storage grows for ever, and accounts nobody wanted are half built.'
	},
	{
		id: 'estimate',
		name: 'Estimate',
		gives: [
			'100,000 new snippets a day: $\\dfrac{10^5}{10^5\\,\\text{s}} \\approx 1$ write a second.',
			'Ten reads for each write: about 10 reads a second (11.6 exactly), maybe 60 at the peak.',
			'5 KB a snippet: 0.5 GB a day, about 180 GB a year.',
			'So one database holds years of data, and the reads fit in a small cache.'
		],
		hurts: 'design',
		skipped: 'Without numbers the design gets shards and a queue for one write a second: much to run, nothing gained.'
	},
	{
		id: 'api',
		name: 'API',
		gives: [
			'POST /snippets with the text and the expiry; it answers with the id and the link.',
			'GET /snippets/{id} answers with the text, or 404 when it does not exist or has expired.',
			'No update and no delete in the first version.'
		],
		hurts: 'deep',
		skipped: 'Nobody decided what an expired link answers. One server says 404, another still shows the text.'
	},
	{
		id: 'data',
		name: 'Data model',
		gives: [
			'One table, snippets: id (8 characters), text, created_at, expires_at.',
			'It is only ever looked up by its id, so a key-value store would do as well.',
			'Very long texts could go to object storage, with only their key in the table.'
		],
		hurts: 'design',
		skipped: 'The store is chosen before anyone knows that every lookup is by id. Joins and indexes are paid for and never used.'
	},
	{
		id: 'design',
		name: 'High-level design',
		gives: [
			'Client → load balancer → two app servers → cache → database.',
			'A cleanup job deletes expired snippets once an hour.'
		],
		hurts: 'deep',
		skipped: 'There is no picture of the whole. Nobody sees that a single app server is a single point of failure, or where the cache belongs.'
	},
	{
		id: 'deep',
		name: 'Deep dive',
		gives: [
			'The ids: 8 random characters from 62 give $62^8 \\approx 2 \\times 10^{14}$ possible ids; on the rare clash, try again.',
			'Expiry: an expired snippet answers 404 at once; the cleanup job removes it later, in batches.'
		],
		hurts: 'tradeoffs',
		skipped: 'Ids come from a counter, 1, 2, 3. Anyone can read every snippet by counting: the requirement “only with the link” is broken.'
	},
	{
		id: 'tradeoffs',
		name: 'Trade-offs',
		gives: [
			'Random ids cannot be guessed, but a clash must be checked on every write.',
			'The cache makes reads fast, but it may serve an expired snippet unless its time to live ends with the snippet.',
			'One database is simple, but it is one place to fail: keep a replica.'
		],
		hurts: null,
		skipped: 'Months later nobody knows why it was built this way, and the next change undoes a decision that was never written down.'
	}
];

export function find(id: string): Step | undefined {
	return steps.find((s) => s.id === id);
}

export function position(id: string): number {
	return steps.findIndex((s) => s.id === id);
}

/** True when the ids name every step once, in the order of the course. */
export function inOrder(ids: readonly string[]): boolean {
	return ids.length === steps.length && ids.every((id, i) => steps[i]!.id === id);
}

export interface View {
	step: Step;
	skipped: boolean;
	/** The step that goes wrong when this one is skipped; undefined when none or not skipped. */
	hurt?: Step;
}

export function view(id: string, skip: boolean): View {
	const step = find(id) ?? steps[0]!;
	return { step, skipped: skip, hurt: skip && step.hurts ? find(step.hurts) : undefined };
}
