import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { defaultTheme, themes } from './themes.js';

// Reads themes.css the way the browser cascades it and checks the contrast of
// every text a component draws (WCAG AA: 4.5).
const css = readFileSync('src/themes.css', 'utf8').replace(/\/\*[\s\S]*?\*\//g, '');

function block(selector: string): Record<string, string> {
	const at = css.indexOf(selector + ' {');
	if (at < 0) throw new Error(`themes.css has no block for ${selector}`);
	const body = css.slice(css.indexOf('{', at) + 1, css.indexOf('}', at));
	return Object.fromEntries([...body.matchAll(/--([\w-]+):\s*([^;]+);/g)].map((m) => [m[1], m[2]]));
}

const light = block(':root,\n[data-theme]');
const dark = block(':root.dark,\n.dark [data-theme]');

function variables(id: string, isDark: boolean): Record<string, string> {
	const own = id === 'zinc' ? {} : block(`[data-theme='${id}']`);
	if (!isDark) return { ...light, ...own };
	const night = id === 'zinc' ? {} : block(`.dark[data-theme='${id}'],\n.dark [data-theme='${id}']`);
	// Same order as the cascade: the dark base beats a theme's light side.
	return { ...light, ...own, ...dark, ...night };
}

/** Relative luminance of an oklch() colour without transparency. */
function luminance(vars: Record<string, string>, name: string): number {
	const value = vars[name] ?? '';
	const ref = value.match(/^var\(--([\w-]+)\)$/);
	if (ref) return luminance(vars, ref[1]);
	const m = value.match(/^oklch\(([\d.]+) ([\d.]+) ([\d.]+)\)$/);
	if (!m) throw new Error(`--${name}: "${value}" is not oklch(L C H)`);
	const [L, C, H] = [Number(m[1]), Number(m[2]), (Number(m[3]) * Math.PI) / 180];
	const [a, b] = [C * Math.cos(H), C * Math.sin(H)];
	const l = (L + 0.3963377774 * a + 0.2158037573 * b) ** 3;
	const c = (L - 0.1055613458 * a - 0.0638541728 * b) ** 3;
	const s = (L - 0.0894841775 * a - 1.291485548 * b) ** 3;
	const clip = (x: number) => Math.min(1, Math.max(0, x));
	return (
		0.2126 * clip(4.0767416621 * l - 3.3077115913 * c + 0.2309699292 * s) +
		0.7152 * clip(-1.2684380046 * l + 2.6097574011 * c - 0.3413193965 * s) +
		0.0722 * clip(-0.0041960863 * l - 0.7034186147 * c + 1.707614701 * s)
	);
}

function contrast(vars: Record<string, string>, text: string, ground: string): number {
	const [x, y] = [luminance(vars, text), luminance(vars, ground)];
	return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
}

const pairs: [text: string, grounds: string[]][] = [
	['foreground', ['background', 'card', 'popover', 'muted']],
	['card-foreground', ['card']],
	['popover-foreground', ['popover']],
	['primary-foreground', ['primary']],
	['secondary-foreground', ['secondary']],
	['accent-foreground', ['accent']],
	['muted-foreground', ['background', 'card', 'popover', 'muted']],
	['primary', ['background', 'card']],
	['destructive', ['background', 'card']],
	['success', ['background', 'card']],
	['warning', ['background', 'card']],
	['info', ['background', 'card']]
];

describe.each(themes)('theme $id', ({ id }) => {
	it.each([false, true])('has readable texts (dark: %s)', (isDark) => {
		const vars = variables(id, isDark);
		const weak = pairs.flatMap(([text, grounds]) =>
			grounds
				.map((ground) => ({ pair: `${text} on ${ground}`, ratio: contrast(vars, text, ground) }))
				.filter((c) => c.ratio < 4.5)
				.map((c) => `${c.pair}: ${c.ratio.toFixed(2)}`)
		);
		expect(weak).toEqual([]);
	});
});

describe('themes', () => {
	it('lists every theme of themes.css', () => {
		const inCss = new Set([...css.matchAll(/data-theme='(\w+)'/g)].map((m) => m[1]));
		expect(new Set(themes.map((t) => t.id))).toEqual(new Set(['zinc', ...inCss]));
	});
	it('states no variable the base does not know', () => {
		for (const { id } of themes) {
			for (const name of Object.keys(variables(id, true))) expect(Object.keys(light)).toContain(name);
		}
	});
	it('starts with the default theme', () => {
		expect(readFileSync('src/app.html', 'utf8')).toContain(`data-theme="${defaultTheme}"`);
		expect(themes.map((t) => t.id)).toContain(defaultTheme);
	});
});
