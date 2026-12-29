import { timestampDate, type Timestamp } from '@bufbuild/protobuf/wkt';

const dateTime = new Intl.DateTimeFormat(undefined, { dateStyle: 'medium', timeStyle: 'short' });

const time = new Intl.DateTimeFormat(undefined, { timeStyle: 'short' });
const day = new Intl.DateTimeFormat(undefined, { weekday: 'long', day: 'numeric', month: 'long' });

export const timeOf = (at: Date) => time.format(at);

/** The day that something happened on, as people say it. */
export function dayOf(at: Date, now = new Date()): string {
	const start = (d: Date) => new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
	// A day has 23 or 25 hours twice a year.
	const ago = Math.round((start(now) - start(at)) / 86_400_000);
	return ago === 0 ? 'Today' : ago === 1 ? 'Yesterday' : day.format(at);
}

/** A point in time in the reader's zone; empty if there is none. */
export function when(t: Timestamp | undefined): string {
	return t ? dateTime.format(timestampDate(t)) : '';
}
