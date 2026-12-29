import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { contrast as between, mailColours } from '../../../scripts/mail-colours.mjs';
import { belts } from './learn/belt.js';

// Reads colours.css the way the browser cascades it and checks the contrast
// (WCAG AA: 4.5 for text, 3 for marks).
const css = readFileSync('src/colours.css', 'utf8').replace(/\/\*[\s\S]*?\*\//g, '');

function block(selector: string): Record<string, string> {
	const at = css.indexOf(selector + ' {');
	if (at < 0) throw new Error(`colours.css has no block for ${selector}`);
	const body = css.slice(css.indexOf('{', at) + 1, css.indexOf('}', at));
	return Object.fromEntries([...body.matchAll(/--([\w-]+):\s*([^;]+);/g)].map((m) => [m[1], m[2]]));
}

type Rgb = [number, number, number];
const light = block(':root');
const sides = { light, dark: { ...light, ...block(':root.dark') } };
const belt = (id: string, side: string) =>
	side === 'dark'
		? block(id === 'blue' ? ":root.dark,\n.dark [data-belt='blue']" : `.dark [data-belt='${id}']`)
		: block(id === 'blue' ? ":root,\n[data-belt='blue']" : `\n[data-belt='${id}']`);

/** A colour as sRGB from 0 to 1, with its opacity. */
function colour(vars: Record<string, string>, value: string): { rgb: Rgb; alpha: number } {
	const ref = value.match(/^var\(--([\w-]+)\)$/);
	if (ref) return colour(vars, vars[ref[1]!]!);
	const hex = value.match(/^#(..)(..)(..)$/);
	if (hex) return { rgb: hex.slice(1).map((h) => parseInt(h, 16) / 255) as Rgb, alpha: 1 };
	const m = value.match(/^oklch\(([\d.]+) ([\d.]+) ([\d.]+)(?: \/ ([\d.]+)%)?\)$/);
	if (!m) throw new Error(`"${value}" is neither oklch(L C H) nor #rrggbb`);
	const [L, C, H] = [Number(m[1]), Number(m[2]), (Number(m[3]) * Math.PI) / 180];
	const [a, b] = [C * Math.cos(H), C * Math.sin(H)];
	const l = (L + 0.3963377774 * a + 0.2158037573 * b) ** 3;
	const c = (L - 0.1055613458 * a - 0.0638541728 * b) ** 3;
	const s = (L - 0.0894841775 * a - 1.291485548 * b) ** 3;
	const linear = [
		4.0767416621 * l - 3.3077115913 * c + 0.2309699292 * s,
		-1.2684380046 * l + 2.6097574011 * c - 0.3413193965 * s,
		-0.0041960863 * l - 0.7034186147 * c + 1.707614701 * s
	].map((x) => Math.min(1, Math.max(0, x)));
	const rgb = linear.map((x) => (x <= 0.0031308 ? 12.92 * x : 1.055 * x ** (1 / 2.4) - 0.055)) as Rgb;
	return { rgb, alpha: m[4] ? Number(m[4]) / 100 : 1 };
}

function luminance(rgb: Rgb): number {
	const [r, g, b] = rgb.map((x) => (x <= 0.04045 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4));
	return 0.2126 * r! + 0.7152 * g! + 0.0722 * b!;
}
function contrast(a: Rgb, b: Rgb): number {
	const [x, y] = [luminance(a), luminance(b)];
	return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
}

const grounds = ['background', 'card', 'popover'];
const pairs: [text: string, grounds: string[]][] = [
	['foreground', [...grounds, 'muted']],
	['muted-foreground', [...grounds, 'muted']],
	['primary-foreground', ['primary']],
	['secondary-foreground', ['secondary']],
	['accent-foreground', ['accent']],
	...['primary', 'destructive', 'success', 'warning', 'info', 'chart-1'].map((t): [string, string[]] => [t, grounds]),
	...['keyword', 'type', 'string'].map((t): [string, string[]] => [`code-${t}`, ['card', 'muted']])
];

/** What stands on what in scripts/mail-colours.mjs. */
const inMails = [
	['fg', 'card'],
	['mute', 'card'],
	['mute', 'page'],
	['link', 'card'],
	['link', 'page'],
	['band_fg', 'band'],
	['band_soft', 'band'],
	['button_fg', 'button'],
	['warn', 'warn_bg'],
	['fg', 'warn_bg']
];
it.each(['light', 'dark'] as const)('gives mails readable texts (%s)', (side) => {
	const colours = mailColours(css)[side];
	const rgb = (name: string) => [1, 3, 5].map((at) => parseInt(colours[name].slice(at, at + 2), 16));
	expect(inMails.filter(([text, ground]) => between(rgb(text), rgb(ground)) < 4.45)).toEqual([]);
});

describe.each(Object.entries(sides))('%s', (side, vars) => {
	const of = (name: string) => colour(vars, vars[name]!).rgb;

	it('has readable texts', () => {
		const weak = pairs.flatMap(([text, on]) =>
			on
				.map((ground) => ({ pair: `${text} on ${ground}`, ratio: contrast(of(text), of(ground)) }))
				.filter((c) => c.ratio < 4.5)
				.map((c) => `${c.pair}: ${c.ratio.toFixed(2)}`)
		);
		expect(weak).toEqual([]);
	});

	it('has readable texts on glass, whatever lies behind', () => {
		const glass = colour(vars, vars.glass!);
		const weak = belts.flatMap(({ id }) => {
			const silk = belt(id, side);
			return ['silk-edge', 'silk-mid', 'silk-core'].flatMap((part) => {
				const under = colour(silk, silk[part]!).rgb;
				const seen = glass.rgb.map((v, i) => v * glass.alpha + under[i]! * (1 - glass.alpha)) as Rgb;
				return ['foreground', 'muted-foreground', 'primary', 'destructive']
					.map((text) => ({ text, ratio: contrast(of(text), seen) }))
					.filter((c) => c.ratio < 4.5)
					.map((c) => `${c.text} over ${id} ${part}: ${c.ratio.toFixed(2)}`);
			});
		});
		expect(weak).toEqual([]);
	});

	it.each(belts.map((b) => b.id))('shows the %s belt and the points on it', (id) => {
		const silk = belt(id, side);
		const part = (name: string) => colour(silk, silk[name]!).rgb;
		expect(contrast(part('silk-dot'), part('silk-core'))).toBeGreaterThanOrEqual(4.5);
		// One of its tones stands out from the ground.
		const ground = of('background');
		const out = Math.max(...['silk-edge', 'silk-mid', 'silk-core'].map((p) => contrast(part(p), ground)));
		expect(out).toBeGreaterThan(1.6);
	});
});
