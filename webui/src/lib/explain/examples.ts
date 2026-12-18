// The example files as text; the same ones that the tools have read.
const files = import.meta.glob(['./examples/*.c', './examples/*.h', './examples/*.rs', './examples/*.s'], { query: '?raw', import: 'default', eager: true }) as Record<string, string>;

export function example(name: string): string {
	const text = files[`./examples/${name}`];
	if (text === undefined) throw new Error(`no example ${name}`);
	return text;
}
