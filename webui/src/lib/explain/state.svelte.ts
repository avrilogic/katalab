import { goto } from '$app/navigation';
import { page } from '$app/state';

/**
 * The address on its way. `goto` takes some frames until `page.url` has it;
 * until then a page that read `page.url` showed the choice before once more.
 */
let pending = $state.raw<URL>();

/** What the address asks for, with the choices that are still on their way into it. */
export function asked(): Pick<URLSearchParams, 'get' | 'toString'> {
	const url = pending?.pathname === page.url.pathname ? pending : page.url;
	return url.searchParams;
}

/** The option that the address names, or `otherwise` (the first one) if it names none we know. */
export function chosen<T extends { id: string }>(options: readonly T[], key: string, otherwise?: string): T {
	const id = asked().get(key);
	return options.find((o) => o.id === id) ?? options.find((o) => o.id === otherwise) ?? options[0]!;
}

/** The whole number in the address, or `otherwise`. */
export function chosenNumber(key: string, most: number, otherwise: number): number {
	const text = asked().get(key) ?? '';
	return /^\d{1,4}$/.test(text) && Number(text) <= most ? Number(text) : otherwise;
}

/** Writes choices into the address, without a new entry in the history; undefined takes one out. */
export function choose(choices: Record<string, string | undefined>) {
	const url = new URL(page.url.href);
	url.search = asked().toString();
	for (const [key, id] of Object.entries(choices)) {
		if (id === undefined) url.searchParams.delete(key);
		else url.searchParams.set(key, id);
	}
	pending = url;
	void goto(url, { replace: true, reset: false }).finally(() => {
		if (pending === url) pending = undefined;
	});
}

/** The text in the address, or `otherwise`. */
export function chosenText(key: string, otherwise: string): string {
	return asked().get(key)?.slice(0, 200) ?? otherwise;
}
