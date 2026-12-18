/** The model of the lesson "Estimates on the back of an envelope". */

export const secondsPerDay = 86_400;
/** What to calculate with: 86,400 is close to 10^5. */
export const roughSecondsPerDay = 100_000;

export const users = [
	{ id: '1m', name: '1 million', n: 1e6 },
	{ id: '10m', name: '10 million', n: 1e7 },
	{ id: '100m', name: '100 million', n: 1e8 }
] as const;
export const actions = [
	{ id: '1', name: '1', n: 1 },
	{ id: '5', name: '5', n: 5 },
	{ id: '20', name: '20', n: 20 }
] as const;
export const sizes = [
	{ id: 'text', name: 'Text post', note: '1 KB', bytes: 1e3 },
	{ id: 'photo', name: 'Photo', note: '2 MB', bytes: 2e6 },
	{ id: 'video', name: 'Short video', note: '50 MB', bytes: 5e7 }
] as const;
export const years = [
	{ id: '1', name: '1 year', n: 1 },
	{ id: '5', name: '5 years', n: 5 },
	{ id: '10', name: '10 years', n: 10 }
] as const;
export const peaks = [
	{ id: '2', name: '2 ×', n: 2 },
	{ id: '5', name: '5 ×', n: 5 },
	{ id: '10', name: '10 ×', n: 10 }
] as const;

export interface Input {
	users: number;
	/** Items each user adds a day. */
	actions: number;
	bytes: number;
	years: number;
	/** The busiest hour against the average. */
	peak: number;
}

export interface Result {
	perDay: number;
	/** Average requests a second, exactly and with 10^5 seconds a day. */
	average: number;
	roughAverage: number;
	peak: number;
	bytesPerDay: number;
	bytesTotal: number;
	/** Incoming bytes a second on average. */
	bandwidth: number;
}

export function estimate(i: Input): Result {
	const perDay = i.users * i.actions;
	const average = perDay / secondsPerDay;
	const bytesPerDay = perDay * i.bytes;
	return {
		perDay,
		average,
		roughAverage: perDay / roughSecondsPerDay,
		peak: average * i.peak,
		bytesPerDay,
		bytesTotal: bytesPerDay * 365 * i.years,
		bandwidth: average * i.bytes
	};
}

const SUPER = '⁰¹²³⁴⁵⁶⁷⁸⁹';
const sup = (k: number) =>
	(k < 0 ? '⁻' : '') +
	String(Math.abs(k))
		.split('')
		.map((d) => SUPER[Number(d)])
		.join('');

/** A number as a power of ten with one or two digits before it: 2 × 10⁷. */
export function power(n: number): string {
	if (n === 0) return '0';
	const k = Math.floor(Math.log10(Math.abs(n)) + 1e-9);
	const m = Math.round((n / 10 ** k) * 10) / 10;
	if (m >= 10) return power(10 ** (k + 1) * (m / 10));
	if (k === 0) return String(m);
	return m === 1 ? `10${sup(k)}` : `${m} × 10${sup(k)}`;
}

const UNITS = ['B', 'KB', 'MB', 'GB', 'TB', 'PB', 'EB'];
/** Bytes in decimal units: 1 KB is 1,000 bytes. */
export function bytes(n: number): string {
	let u = 0;
	while (n >= 1000 && u < UNITS.length - 1) {
		n /= 1000;
		u++;
	}
	const text = n >= 100 ? Math.round(n).toLocaleString('en-US') : String(Math.round(n * 10) / 10);
	return `${text} ${UNITS[u]}`;
}

/** A count a person can say: 1,200 or 3.5 million. */
export function count(n: number): string {
	if (n >= 1e9) return `${Math.round(n / 1e8) / 10} billion`;
	if (n >= 1e6) return `${Math.round(n / 1e5) / 10} million`;
	return Math.round(n).toLocaleString('en-US');
}

export interface Line {
	label: string;
	/** The arithmetic, in powers of ten; with `by` it is a fraction. */
	sum: string;
	by?: string;
	result: string;
}

/** Every line of the calculation, in order. */
export function lines(i: Input): Line[] {
	const r = estimate(i);
	return [
		{ label: 'Items a day', sum: `${power(i.users)} users × ${i.actions}`, result: `${power(r.perDay)} (${count(r.perDay)})` },
		{
			label: 'Average a second',
			sum: power(r.perDay),
			by: '10⁵ s',
			result: `about ${count(r.roughAverage)} (exactly ${count(r.average)} with 86,400 s)`
		},
		{ label: 'Peak a second', sum: `${count(r.average)} × ${i.peak}`, result: count(r.peak) },
		{ label: 'Storage a day', sum: `${power(r.perDay)} × ${bytes(i.bytes)}`, result: bytes(r.bytesPerDay) },
		{
			label: `Storage in ${i.years} ${i.years === 1 ? 'year' : 'years'}`,
			sum: `${bytes(r.bytesPerDay)} × 365 × ${i.years}`,
			result: bytes(r.bytesTotal)
		},
		{ label: 'Incoming on average', sum: `${count(r.average)} a second × ${bytes(i.bytes)}`, result: `${bytes(r.bandwidth)} a second` }
	];
}
