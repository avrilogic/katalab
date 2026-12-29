// @ts-nocheck: a script without types, which a test of the web app reads too.
// The colours of mails, from those of the web app. Mail programs know
// neither variables nor oklch(), so `npm run gen` works out plain ones and writes
// them beside the template of the mails (docu/mail.md, "How a mail looks").

/** The variables as the browser cascades them. */
function variables(css, dark) {
	css = css.replace(/\/\*[\s\S]*?\*\//g, '').replaceAll('\r\n', '\n');
	const block = (selector) => {
		const [, rest] = css.split(selector + ' {');
		if (rest === undefined) throw new Error(`colours.css has no block for ${selector}`);
		return Object.fromEntries([...rest.split('}')[0].matchAll(/--([\w-]+):\s*([^;]+);/g)].map((m) => [m[1], m[2]]));
	};
	return { ...block(':root'), ...(dark ? block(':root.dark') : {}) };
}

/** [L, C, H, alpha] of a variable. */
function oklch(vars, name) {
	const value = vars[name] ?? '';
	const ref = value.match(/^var\(--([\w-]+)\)$/);
	if (ref) return oklch(vars, ref[1]);
	const m = value.match(/^oklch\(([\d.]+) ([\d.]+) ([\d.]+)(?: \/ ([\d.]+)%)?\)$/);
	if (!m) throw new Error(`--${name}: "${value}" is not oklch(L C H)`);
	return [Number(m[1]), Number(m[2]), Number(m[3]), m[4] ? Number(m[4]) / 100 : 1];
}

/** oklch as linear red, green and blue, 0 to 1. */
function linear([L, C, H]) {
	const [a, b] = [C * Math.cos((H * Math.PI) / 180), C * Math.sin((H * Math.PI) / 180)];
	const l = (L + 0.3963377774 * a + 0.2158037573 * b) ** 3;
	const m = (L - 0.1055613458 * a - 0.0638541728 * b) ** 3;
	const s = (L - 0.0894841775 * a - 1.291485548 * b) ** 3;
	return [
		4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
		-1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
		-0.0041960863 * l - 0.7034186147 * m + 1.707614701 * s
	].map((x) => Math.min(1, Math.max(0, x)));
}

const bend = (x) => 255 * (x <= 0.0031308 ? 12.92 * x : 1.055 * x ** (1 / 2.4) - 0.055);
const unbend = (x) => (x / 255 <= 0.04045 ? x / 255 / 12.92 : ((x / 255 + 0.055) / 1.055) ** 2.4);
const hex = (rgb) => '#' + rgb.map((x) => Math.round(x).toString(16).padStart(2, '0')).join('');
const plain = (colour) => linear(colour).map(bend);
/** A colour that lets the ground through, on that ground. */
const over = (colour, ground, alpha = colour[3] ?? 1) => plain(colour).map((x, i) => x * alpha + ground[i] * (1 - alpha));

const luminance = (rgb) => [0.2126, 0.7152, 0.0722].reduce((sum, part, i) => sum + part * unbend(rgb[i]), 0);
export function contrast(text, ground) {
	const [a, b] = [luminance(text), luminance(ground)].sort((x, y) => y - x);
	return (a + 0.05) / (b + 0.05);
}

/** As light or dark as it takes to be read on all these grounds (WCAG AA). */
function readable([L, C, H], step, ...grounds) {
	while (L > 0 && L < 1 && grounds.some((g) => contrast(plain([L, C, H]), g) < 4.5)) L += step;
	return plain([Math.min(1, Math.max(0, L)), C, H]);
}

function side(css, dark) {
	const vars = variables(css, dark);
	const get = (name) => oklch(vars, name);
	const [pl, pc, ph] = get('primary');
	const step = dark ? 0.01 : -0.01;
	const card = plain(get('card'));
	// A white card needs a ground on which it can be seen.
	const page = !dark && vars.background === vars.card ? plain([0.955, Math.min(pc / 20, 0.004), ph]) : plain(get('background'));
	const band = plain([dark ? 0.36 : Math.min(pl, 0.386), Math.min(pc * 0.66, 0.09), ph]);
	const warning = get('warning');
	const ground = over(warning, card, dark ? 0.15 : 0.1);
	const all = {
		page,
		card,
		fg: plain(get('foreground')),
		mute: readable(get('muted-foreground'), step, card, page),
		line: over(get('border'), card),
		band,
		band_fg: plain([0.985, Math.min(pc, 0.01), ph]),
		band_soft: readable([0.87, Math.min(pc, 0.025), ph], 0.01, band),
		button: plain(get('primary')),
		button_fg: plain(get('primary-foreground')),
		link: readable(get('primary'), step, card, page),
		warn: readable(warning, step, ground),
		warn_bg: ground
	};
	return Object.fromEntries(Object.entries(all).map(([name, rgb]) => [name, hex(rgb)]));
}

/** `css` is colours.css. */
export const mailColours = (css) => ({ light: side(css, false), dark: side(css, true) });
