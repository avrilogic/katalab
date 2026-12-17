import { goto } from '$app/navigation';
import { page } from '$app/state';

/** The option that the address names, or the first one if it names none we know. */
export function chosen<T extends { id: string }>(options: readonly T[], key: string): T {
	const id = page.url.searchParams.get(key);
	return options.find((o) => o.id === id) ?? options[0]!;
}

/** The whole number in the address, or `otherwise`. */
export function chosenNumber(key: string, most: number, otherwise: number): number {
	const text = page.url.searchParams.get(key) ?? '';
	return /^\d{1,4}$/.test(text) && Number(text) <= most ? Number(text) : otherwise;
}

/** Writes choices into the address, without a new entry in the history. */
export function choose(choices: Record<string, string>) {
	const url = new URL(page.url.href);
	for (const [key, id] of Object.entries(choices)) url.searchParams.set(key, id);
	void goto(url, { replace: true, reset: false });
}

/** The text in the address, or `otherwise`. */
export function chosenText(key: string, otherwise: string): string {
	return page.url.searchParams.get(key)?.slice(0, 200) ?? otherwise;
}
