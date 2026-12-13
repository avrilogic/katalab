export interface Findable {
	name: string;
	lesson: string;
	description: string;
}

/** The entries that contain every word, the best names first. */
export function search<T extends Findable>(all: T[], text: string, most = 50): T[] {
	const words = text.toLowerCase().split(/\s+/).filter(Boolean);
	if (!words.length) return all.slice(0, most);
	const rank = (e: T) => {
		const name = e.name.toLowerCase();
		const rest = `${name} ${e.lesson} ${e.description}`.toLowerCase();
		if (!words.every((w) => rest.includes(w))) return 0;
		const first = words[0]!;
		return name === first ? 4 : name.startsWith(first) ? 3 : name.includes(first) ? 2 : 1;
	};
	return all
		.map((e) => ({ e, r: rank(e) }))
		.filter((x) => x.r)
		.sort((a, b) => b.r - a.r) // keeps the order of the course among equals
		.slice(0, most)
		.map((x) => x.e);
}
