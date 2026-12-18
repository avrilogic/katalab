import { describe, expect, it } from 'vitest';
import { code, faults, modes, ready, shot, type, visitor } from './app.js';

const pages = ['', '/data-types', '/optimizer', '/lifetimes', '/padding', '/numbers', '/numbers?view=order', '/numbers?view=tenths', '/numbers?view=traps', '/ownership?step=2', '/ownership?program=leak&step=5', '/ownership?program=local&step=3', '/ownership?language=rust&program=moved&step=4', '/types', '/types?language=java', '/types?language=shared', '/ffi', '/ffi?function=big&platform=arm', '/threads', '/threads?order=ababab', '/threads?version=mutex&order=aab', '/deadlock?moves=ab', '/deadlock?order=same', '/deadlock?view=mars&radio=8', '/deadlock?view=mars&protocol=on', '/linking', '/linking?stage=object', '/linking?view=libraries', '/linking?view=libraries&library=dynamic', '/linking?view=failures', '/embedded', '/embedded?reading=guarded', '/embedded?view=register', '/embedded?view=int', '/embedded?view=memory&buffer=1700', '/two-pointers', '/sliding-window?step=6', '/binary-search?step=2', '/heap?step=9', '/graph-search?step=12', '/graph-search?algorithm=dfs&step=40', '/dp-table?step=14', '/registers?step=5', '/flags?step=3', '/addressing?step=7&form=ints&index=3', '/stack-frame?step=8', '/calling-convention?arguments=6&step=8', '/syscall?step=8&exit=42', '?language=asm&level=intermediate', '?tag=registers', '/platforms', '/platforms?platform=arm&register=x30&function=call', '/platforms?platform=riscv&register=zero&function=sum'].map(
	(p) => '/explained' + p
);

describe('the explainers', () => {
	it.each(modes)('can be read by %s', async (colorScheme) => {
		const page = await visitor(undefined, { colorScheme });
		for (const path of pages) {
			await page.goto(path);
			await page.getByRole('heading', { level: 1 }).waitFor();
			await page.waitForTimeout(400);
			expect(await faults(page), path).toEqual([]);
			await shot(page, `explain-${path.split('/').at(-1)!.replace(/\W/g, '-')}-${colorScheme}`);
		}
	});

	it('fit a phone', async () => {
		const page = await visitor(undefined, { viewport: { width: 360, height: 740 } });
		for (const path of pages) {
			await page.goto(path);
			await page.getByRole('heading', { level: 1 }).waitFor();
			await page.waitForTimeout(300);
			expect(await page.evaluate(() => document.documentElement.scrollWidth), path).toBeLessThanOrEqual(360);
		}
	});

	it('show what happens on a laptop without scrolling', async () => {
		const page = await visitor('/explained/data-types', { viewport: { width: 1366, height: 768 } });
		const box = await page.getByRole('heading', { name: 'A plain char' }).boundingBox();
		expect(box!.y).toBeLessThan(768);
		await page.goto('/explained/lifetimes');
		const verdict = await page.getByTestId('verdict').boundingBox();
		expect(verdict!.y + verdict!.height).toBeLessThan(768);
	});

	it('answer by keyboard, at once and without the server', async () => {
		const page = await visitor('/explained/data-types');
		await page.getByText('-1294967296').waitFor();
		await page.context().setOffline(true);
		await page.getByRole('radio', { name: /Windows/ }).focus();
		const start = Date.now();
		await page.keyboard.press('ArrowRight');
		await page.getByText('3000000000', { exact: true }).last().waitFor();
		await expect.poll(() => page.getByText('-1294967296').count(), { interval: 5 }).toBe(0);
		expect(Date.now() - start).toBeLessThan(400);
		await page.keyboard.press('ArrowRight');
		await page.getByText('228').waitFor();
		await expect.poll(() => page.url()).toContain('machine=linux-arm');
		await page.context().setOffline(false);
		// The address is enough to see the same.
		const other = await visitor(new URL(page.url()).pathname + new URL(page.url()).search);
		await other.getByText('228').waitFor();
	});

	it('open in their first state if the address names an unknown one', async () => {
		const page = await visitor('/explained/lifetimes?program=gone');
		await page.getByRole('heading', { name: 'b does not live long enough' }).waitFor();
	});

	it('show how the loop goes and comes back', async () => {
		const page = await visitor('/explained/optimizer');
		await expect.poll(() => page.getByTestId('count').textContent()).toBe('1 instruction');
		await page.getByText('With _Atomic').click();
		await expect.poll(() => page.getByTestId('count').textContent()).toBe('4 instructions');
		await page.getByText('Adding up').click();
		await expect.poll(() => page.getByRole('radio', { name: 'With _Atomic' }).count()).toBe(0);
		await page.getByTestId('says').getByText('The same as before').waitFor();
	});

	it('draw a struct for each machine', async () => {
		const page = await visitor('/explained/padding');
		const size = () => page.getByTestId('size').textContent();
		await expect.poll(size).toBe('24 bytes, 10 of them empty');
		await page.getByText('Biggest first').click();
		await expect.poll(size).toBe('16 bytes, 2 of them empty');
		await page.getByText('Arduino Uno').click();
		await expect.poll(size).toBe('8 bytes');
	});

	it('go step by step through stack and heap', async () => {
		const page = await visitor('/explained/ownership');
		const next = page.getByRole('button', { name: 'Next' });
		const line = () => page.locator('pre [aria-current=step]').textContent();
		await expect.poll(line).toContain('int main(void)');
		await next.click();
		await expect.poll(line).toContain('malloc');
		await page.getByTestId('heap').getByText('in use').waitFor();
		for (let i = 0; i < 5; i++) await next.click();
		await page.getByText('Step 7 of 7').waitFor();
		expect(await next.isDisabled()).toBe(true);
		await page.getByText('free forgotten').click();
		await page.getByText('Step 1 of 6').waitFor();
		await page.getByTestId('output').getByText('Direct leak').waitFor();
		await page.getByText('Rust', { exact: true }).first().click();
		await page.getByText('Used after a move').click();
		await page.getByTestId('output').getByText('E0382').first().waitFor();
	});

	it('show the types of each language and what they share', async () => {
		const page = await visitor('/explained/types?language=java');
		await page.getByText('The same as int, int32_t in C, i32 in Rust, int32 in Go').waitFor();
		await page.getByText('What they share', { exact: true }).click();
		const row = page.getByTestId('same').getByRole('row', { name: /^4 bytes, unsigned/ });
		await row.getByText('uint32_t').waitFor();
		await row.getByText('none').waitFor();
	});

	it('show which register an argument takes', async () => {
		const page = await visitor('/explained/ffi');
		const places = () => page.getByTestId('places').getByRole('listitem').allTextContents();
		await expect.poll(places).toEqual(['edi', 'esi']);
		await page.getByText(/^\s*Windows/).first().click();
		await expect.poll(places).toEqual(['ecx', 'edx']);
		expect(await page.getByTestId('compare').textContent()).toContain('the same');
		await page.getByText('A bigger struct').click();
		await expect.poll(places).toEqual(['rcx']);
	});

	it('let the visitor lose a count, but not with a lock', async () => {
		const page = await visitor('/explained/threads');
		const result = () => page.getByTestId('result').textContent();
		await page.getByRole('button', { name: 'Read counter' }).first().click();
		await expect.poll(() => page.getByTestId('register-a').textContent()).toBe('0');
		await page.getByRole('button', { name: 'Taking turns' }).click();
		await expect.poll(result).toContain('the counter is 1');
		await page.getByText('With a mutex', { exact: true }).click();
		await page.getByRole('button', { name: 'Take the lock' }).first().click();
		await page.getByText('Waits: the other one has the lock.').waitFor();
		expect(await page.getByRole('button', { name: 'Take the lock' }).isDisabled()).toBe(true);
		await page.getByRole('button', { name: 'Taking turns' }).click();
		await expect.poll(result).toContain('The counter is 2');
	});

	it('can get stuck, and arrive on Mars in time', async () => {
		const page = await visitor('/explained/deadlock');
		const result = () => page.getByTestId('result').textContent();
		await page.getByRole('button', { name: 'Take the spoon' }).click();
		await page.getByTestId('spoon').getByText('Ann has it').waitFor();
		await page.getByRole('button', { name: 'Take the knife' }).last().click();
		await expect.poll(result).toContain('Deadlock');
		await page.getByText('Both in the same order').click();
		await page.getByRole('button', { name: 'Both at once' }).click();
		await expect.poll(result).not.toContain('Deadlock');
		await page.getByText('Mars, 1997').click();
		const mission = () => page.getByTestId('mission').textContent();
		await page.getByText('a lot', { exact: true }).click();
		await expect.poll(mission).toContain('too late');
		await page.getByText('With priority inheritance').click();
		await expect.poll(mission).toContain('in time');
	});

	it('follow a file to the program, and show why linking fails', async () => {
		const page = await visitor('/explained/linking');
		const next = page.getByRole('button', { name: 'Next' });
		await next.click();
		await page.getByTestId('shows').getByText('i < 2').waitFor();
		for (let i = 0; i < 3; i++) await next.click();
		await page.getByTestId('shows').getByText('<greet>').first().waitFor();
		expect(await next.isDisabled()).toBe(true);
		await page.getByText('Static or dynamic', { exact: true }).click();
		const size = () => page.getByTestId('size').textContent();
		const big = parseInt((await size())!);
		await page.getByText('Dynamic', { exact: true }).click();
		await expect.poll(async () => parseInt((await size())!)).toBeLessThan(big);
		await page.getByText('When it fails').click();
		await page.getByTestId('message').getByText('undefined reference').first().waitFor();
	});

	it('tear a number with an interrupt, and blink only with volatile', async () => {
		const page = await visitor('/explained/embedded');
		const value = () => page.getByTestId('value').textContent();
		await expect.poll(value).toBe('511');
		await page.getByText('Interrupts held back').click();
		await expect.poll(value).toBe('255');
		await page.getByText('A register', { exact: true }).click();
		const writes = () => page.getByTestId('writes').textContent();
		await expect.poll(writes).toBe('1 of 3 writes');
		await page.getByText('With volatile').click();
		await expect.poll(writes).toBe('3 of 3 writes');
		await page.getByText('An int is small').click();
		await page.getByTestId('minute').getByText('49.7 days').waitFor();
		await page.getByText('Little memory').click();
		await page.getByText('1700 bytes').click();
		await expect.poll(() => page.getByTestId('memory').textContent()).toContain('strangely');
	});

	it('flip bits, and start again at the end', async () => {
		const page = await visitor('/explained/numbers?byte=127');
		const [unsigned, signed] = [page.getByTestId('unsigned'), page.getByTestId('signed')];
		await expect.poll(() => signed.textContent()).toBe('127');
		await page.getByRole('button', { name: 'One more' }).click();
		await expect.poll(() => signed.textContent()).toBe('-128');
		expect(await unsigned.textContent()).toBe('128');
		let sum = 128;
		for (const w of [64, 32, 16, 8, 4, 2, 1]) {
			await page.getByRole('button', { name: `Bit for ${w}`, exact: true }).focus();
			await page.keyboard.press('Space');
			await expect.poll(() => unsigned.textContent()).toBe(String((sum += w)));
		}
		await page.getByRole('button', { name: 'One more' }).click();
		await expect.poll(() => unsigned.textContent()).toBe('0');
		await page.goto('/explained/numbers?byte=999&view=tenths');
		await page.getByTestId('equal').getByText('false').waitFor();
		await page.getByText('float', { exact: true }).click();
		await page.getByTestId('equal').getByText('true').waitFor();
	});

	it('are reached from an exercise, and the exercise is as it was', async () => {
		const page = await visitor('/rustlings/lifetimes1');
		await ready(page, 'lifetimes1');
		await type(page, '// mine');
		await page.getByRole('link', { name: 'Explained: How long does a borrow live?' }).click();
		await page.getByTestId('verdict').waitFor();
		await page.getByRole('link', { name: /Lifetimes.*Rustlings/ }).click();
		await ready(page, 'lifetimes1');
		expect(await code(page)).toBe('// mine');
		// And by the search.
		await page.keyboard.press('Alt+P');
		await page.getByPlaceholder('Name of an exercise').fill('how big');
		await page.keyboard.press('Enter');
		await page.getByRole('heading', { name: 'How big is a long?' }).waitFor();
	});
	it('walk through an algorithm on an input of their own, without the server', async () => {
		const page = await visitor('/explained/two-pointers');
		await page.getByTestId('says').getByText('Sorted: 3, 5, 8, 9, 12, 17, 21.').waitFor();
		await page.context().setOffline(true);
		await page.getByLabel('Values', { exact: true }).fill('1, 4, 6, 10');
		await page.getByLabel('Target', { exact: true }).fill('13');
		await page.getByTestId('says').getByText('Sorted: 1, 4, 6, 10.').waitFor();
		await page.getByRole('button', { name: 'Next step' }).click();
		await expect.poll(() => page.getByTestId('best').textContent()).toBe('11');
		await page.getByRole('button', { name: 'Last step' }).click();
		await expect.poll(() => page.getByTestId('best').textContent()).toBe('14');
		expect(page.url()).toContain('values=1');
		// Nonsense is refused, and what was there stays.
		await page.getByLabel('Values', { exact: true }).fill('1, x');
		await page.getByText('Up to 12 whole numbers from -99 to 99.').waitFor();
		expect(await page.getByLabel('Values', { exact: true }).getAttribute('aria-invalid')).toBe('true');
		await expect.poll(() => page.getByTestId('best').textContent()).toBe('14');
		await page.context().setOffline(false);

		await page.goto('/explained/dp-table');
		await page.getByRole('button', { name: 'Last step' }).click();
		await page.getByTestId('says').getByText('6 ways to pay 7.', { exact: false }).waitFor();
		await page.getByLabel('Amount', { exact: true }).fill('3');
		await page.getByTestId('says').getByText('2 ways to pay 3.', { exact: false }).waitFor();
	});

	it('let a queue find a short way and walls cut it off', async () => {
		const page = await visitor('/explained/graph-search');
		const last = page.getByRole('button', { name: 'Last step' });
		await last.click();
		await page.getByTestId('says').getByText('breadth first finds a shortest way', { exact: false }).waitFor();
		const shortest = await page.getByTestId('path').count();
		await page.getByRole('radio', { name: /Depth first/ }).check({ force: true });
		await page.getByTestId('step').getByText('Step 1 of').waitFor();
		await last.click();
		await page.getByTestId('says').getByText('depth first finds a way', { exact: false }).waitFor();
		expect(await page.getByTestId('path').count()).toBeGreaterThanOrEqual(shortest);
		await page.getByRole('button', { name: /^A2\b/ }).click();
		await page.getByRole('button', { name: /^B1\b/ }).click();
		// The step stays where it was, as far as the new search goes.
		if (await last.isEnabled()) await last.click();
		await page.getByTestId('says').getByText('the walls cut it off', { exact: false }).waitFor();
	});

	it('are reached from a pattern and its problems', async () => {
		const page = await visitor('/algorithms?pattern=heap');
		await page.getByRole('link', { name: 'See it step by step: How does a heap keep the smallest on top?' }).click();
		await page.getByRole('heading', { name: 'How does a heap keep the smallest on top?' }).waitFor();
		await page.getByRole('link', { name: /Heap and priority queue.*Algorithms/ }).click();
		await page.getByTestId('pattern').getByRole('heading', { name: 'Heap and priority queue' }).waitFor();
		await page.goto('/algorithms/kth-loudest/python');
		await page.getByRole('link', { name: 'Explained: How does a heap keep the smallest on top?' }).waitFor();
	});

	it('step through a program of assembly: bytes, flags, the stack and the kernel', async () => {
		const page = await visitor('/explained/registers?step=4');
		await page.getByTestId('bytes').locator('li').first().waitFor();
		expect((await page.getByTestId('bytes').locator('li').allTextContents()).map((t) => t.replace(/\s+/g, ''))).toEqual(['ff', 'ff', 'ff', 'ff', 'ffeax', 'ffeax', '99ah', '56al']);
		await page.getByRole('button', { name: 'Next step' }).click();
		await page.getByTestId('registers').getByText('0x7', { exact: true }).waitFor();

		await page.goto('/explained/flags?a=-1&b=1&step=3');
		await page.locator('[data-jump="jl"][data-taken="true"]').waitFor();
		await page.locator('[data-jump="jb"][data-taken="false"]').waitFor();
		expect(await page.locator('[data-flag="SF"]').getAttribute('data-on')).toBe('true');

		await page.goto('/explained/stack-frame?step=8');
		const stack = page.getByTestId('stack');
		await stack.getByText('return address').waitFor();
		await stack.getByText('saved rbp').waitFor();
		await page.goto('/explained/stack-frame?step=99');
		await page.getByTestId('registers').locator('[data-register="rbx"]').getByText('0xa').waitFor();

		await page.goto('/explained/syscall?exit=42&step=99');
		expect(await page.getByTestId('output').textContent()).toContain('HI!');
		expect(await page.getByTestId('output').textContent()).toContain('[exit code 42]');
		expect(await faults(page)).toEqual([]);
	});

	it('are found by language, level and topic, and the address keeps that', async () => {
		const page = await visitor('/explained');
		const count = () => page.getByTestId('count').textContent();
		const path = () => new URL(page.url()).search;
		await page.getByRole('radio', { name: /^Low level and assembly/ }).waitFor({ state: 'attached' });
		const all = await page.locator('[data-testid^="explainer-"]').count();
		await expect.poll(count).toBe(`${all} pages`);
		// By keyboard: the arrow before "All" goes round to the last one, Assembly.
		await page.getByRole('radio', { name: /^All/ }).first().focus();
		await page.keyboard.press('ArrowLeft');
		await expect.poll(path).toBe('?language=asm');
		await page.getByTestId('explainer-platforms').waitFor();
		await page.getByTestId('explainer-registers').waitFor();
		expect(await page.getByTestId('explainer-heap').count()).toBe(0);
		await page.getByText('Beginner', { exact: false }).first().click();
		await expect.poll(path).toBe('?language=asm&level=beginner');
		await expect.poll(count).toBe(`2 of ${all} pages`);
		await page.getByTestId('explainer-registers').getByRole('link', { name: 'Bits and bytes' }).click();
		await expect.poll(path).toBe('?language=asm&tag=bits&level=beginner');
		// The address is enough to see the same.
		const other = await visitor('/explained' + path());
		await other.getByTestId('explainer-flags').waitFor();
		expect(await other.locator('[data-testid^="explainer-"]').count()).toBe(2);
		expect(await other.getByRole('radio', { name: /^Bits and bytes/ }).isChecked()).toBe(true);
		await other.getByRole('link', { name: 'Show all' }).click();
		await expect.poll(() => other.getByTestId('count').textContent()).toBe(`${all} pages`);
		await page.goto('/explained?language=python&tag=ownership');
		await page.getByText('No page fits all of these together.', { exact: false }).waitFor();
	});

	it('never show the choice before while the address changes', async () => {
		const page = await visitor('/explained/platforms?register=r8');
		const box = page.getByTestId('register');
		await box.getByRole('heading', { level: 2, name: 'r8', exact: true }).waitFor();
		// Every text the box had, however short.
		await box.evaluate((el) => {
			const seen: string[] = ((window as unknown as { seen: string[] }).seen = []);
			const note = () => {
				const name = el.querySelector('h2')!.textContent!;
				if (seen.at(-1) !== name) seen.push(name);
			};
			note();
			new MutationObserver(note).observe(el, { childList: true, subtree: true, characterData: true });
		});
		const registers = page.getByTestId('registers');
		for (const name of ['rbx', 'rdi', 'r12']) {
			await registers.getByText(name, { exact: true }).hover();
			await expect.poll(() => box.getByRole('heading', { level: 2 }).textContent()).toBe(name);
			await registers.getByText(name, { exact: true }).click();
			await expect.poll(() => page.url()).toContain(`register=${name}`);
			await page.waitForTimeout(100);
		}
		expect(await page.evaluate(() => (window as unknown as { seen: string[] }).seen)).toEqual(['r8', 'rbx', 'rdi', 'r12']);
	});

	it('look a register up, by mouse, by keyboard and from the other pages', async () => {
		const page = await visitor('/explained/registers');
		await page.getByRole('link', { name: 'the registers and instructions of each platform' }).click();
		const shown = () => page.getByTestId('register').getByRole('heading', { level: 2 }).textContent();
		await expect.poll(shown).toBe('rdi');
		await page.getByTestId('registers').getByText('rbx', { exact: true }).hover();
		await expect.poll(shown).toBe('rbx');
		await page.mouse.move(0, 0);
		await expect.poll(shown).toBe('rdi');
		await page.getByRole('radio', { name: 'rdi', exact: true }).focus();
		await page.keyboard.press('ArrowRight');
		await expect.poll(shown).toBe('rsi');
		await expect.poll(() => page.url()).toContain('register=rsi');
		await page.getByRole('radio', { name: /^RISC-V/ }).check({ force: true });
		await expect.poll(shown).toBe('a0');
		await page.getByTestId('registers').getByText('ra', { exact: true }).click();
		await page.getByTestId('register').getByText('on the stack, call puts it there').waitFor();
		await page.getByText('A call in between').click();
		await page.getByTestId('compiled').getByText('stp x30, x19', { exact: false }).waitFor();
		await page.goto('/concepts/registers');
		await page.getByRole('link', { name: 'Which registers and instructions does each platform have?' }).waitFor();
	});
});
