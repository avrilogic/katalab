// Renders the formulas of our own texts with KaTeX into
// webui/src/lib/math/formulas.json, so that no page needs KaTeX itself
// (docu/formulas.md).
//
//   node scripts/formulas.mjs           writes the file
//   node scripts/formulas.mjs --check   fails if the file says something else
//
// Needs `npm ci` in webui/.
import { globSync, readFileSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';

const root = new URL('..', import.meta.url);
const katex = createRequire(new URL('webui/package.json', root))('katex');
const file = new URL('webui/src/lib/math/formulas.json', root);
const read = (pattern) =>
	globSync(pattern, { cwd: fileURLToPath(root) }).map((f) => [f, readFileSync(new URL(f.replaceAll('\\', '/'), root), 'utf8')]);

/** Every text in a JSON value. */
const texts = (x) => (typeof x === 'string' ? [x] : x && typeof x === 'object' ? Object.values(x).flatMap(texts) : []);
const found = new Map();
function collect(where, text) {
	// Code has dollars of its own.
	const prose = text.replace(/```[\s\S]*?```|`[^`]*`/g, ' ');
	for (const m of prose.matchAll(/\$\$([^$]+)\$\$|\$([^$]+)\$/g)) {
		if (m[2]?.includes('\n')) throw new Error(`${where}: a formula must stand on one line: ${m[0]}`);
		found.set(m[0], where);
	}
}
for (const [f, text] of read('backend/{problems,design}/**/*.md')) collect(f, text);
for (const [f, text] of read('backend/{problems/*/problem,design/lessons/*}.json')) for (const t of texts(JSON.parse(text))) collect(f, t);
const { steps } = await import(new URL('webui/src/lib/design/lessons/approach.ts', root));
for (const t of texts(steps)) collect('approach.ts', t);
for (const [f, text] of read('webui/src/**/*.svelte')) {
	// In the markup of Svelte a brace is written as an entity.
	for (const m of text.matchAll(/<Formula tex="([^"]+)"/g)) found.set(`$${m[1].replaceAll('&#123;', '{').replaceAll('&#125;', '}')}$`, f);
}

const list = {};
for (const key of [...found.keys()].sort()) {
	const display = key.startsWith('$$');
	const tex = key.slice(display ? 2 : 1, display ? -2 : -1);
	try {
		list[key] = katex.renderToString(tex, { displayMode: display, output: 'htmlAndMathml', strict: 'error' });
	} catch (err) {
		throw new Error(`${found.get(key)}: ${key}: ${err.message}`);
	}
}
const text = JSON.stringify(list, null, '\t') + '\n';
if (!process.argv.includes('--check')) {
	writeFileSync(file, text);
	console.log(`written: webui/src/lib/math/formulas.json, ${found.size} formulas`);
} else if (readFileSync(file, 'utf8') !== text) {
	console.error('formulas.json is not what the texts need; run node scripts/formulas.mjs');
	process.exitCode = 1;
} else console.log(`${found.size} formulas, all rendered`);
