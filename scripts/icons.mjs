// Renders the bitmap icons of the web app from its two SVG marks:
// webui/static/mark.svg (the app icon) and webui/static/favicon-16.svg (the
// simpler one for 16 and 32 pixels). Run it after changing either:
//
//   node scripts/icons.mjs
//
// It needs Edge, or the browser named in KATALAB_BROWSER (a Playwright channel).
import { readFileSync, writeFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const stat = join(root, 'webui', 'static');
const { chromium } = createRequire(join(root, 'webui', 'package.json'))('playwright-core');

const browser = await chromium.launch({ channel: process.env.KATALAB_BROWSER ?? 'msedge' });
const page = await browser.newPage();

// One SVG drawn at a size, on a transparent ground, as PNG bytes.
async function png(svg, size, ground = 'transparent') {
	const src = readFileSync(join(stat, svg), 'utf8');
	await page.setViewportSize({ width: size, height: size });
	await page.setContent(
		`<style>html,body{margin:0;background:${ground}}img{display:block;width:${size}px;height:${size}px}</style>` +
			`<img src="data:image/svg+xml;base64,${Buffer.from(src).toString('base64')}">`
	);
	await page.locator('img').evaluate((img) => img.decode());
	return page.screenshot({ omitBackground: ground === 'transparent', clip: { x: 0, y: 0, width: size, height: size } });
}

// An .ico file holding PNG images (understood since Windows Vista).
function ico(images) {
	const head = Buffer.alloc(6 + 16 * images.length);
	head.writeUInt16LE(1, 2);
	head.writeUInt16LE(images.length, 4);
	let at = head.length;
	images.forEach(({ size, data }, i) => {
		const e = 6 + 16 * i;
		head.writeUInt8(size >= 256 ? 0 : size, e);
		head.writeUInt8(size >= 256 ? 0 : size, e + 1);
		head.writeUInt16LE(1, e + 4);
		head.writeUInt16LE(32, e + 6);
		head.writeUInt32LE(data.length, e + 8);
		head.writeUInt32LE(at, e + 12);
		at += data.length;
	});
	return Buffer.concat([head, ...images.map((i) => i.data)]);
}

const small = { 16: await png('favicon-16.svg', 16), 32: await png('favicon-16.svg', 32), 48: await png('mark.svg', 48) };
writeFileSync(join(stat, 'favicon-32.png'), small[32]);
writeFileSync(join(stat, 'favicon.ico'), ico([16, 32, 48].map((size) => ({ size, data: small[size] }))));
writeFileSync(join(stat, 'icon-512.png'), await png('mark.svg', 512));
// iOS rounds the corners itself and fills transparency with black: the
// corners get the blue of the mark instead.
writeFileSync(join(stat, 'apple-touch-icon.png'), await png('mark.svg', 180, '#3b4fc4'));

await browser.close();
console.log('icons written to webui/static');
