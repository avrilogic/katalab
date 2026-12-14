// C on a microcontroller: what the recorded machine code shows, and what
// follows from it. embedded.test.ts holds the texts against the record.
import recorded from './recorded.json' with { type: 'json' };

const r = recorded.embedded;

export const views = [
	{ id: 'interrupt', name: 'An interrupt comes' },
	{ id: 'register', name: 'A register' },
	{ id: 'int', name: 'An int is small' },
	{ id: 'memory', name: 'Little memory' }
] as const;

// --- An interrupt in between ---------------------------------------------------

/** The counter before and after the interrupt: the step in which both bytes change. */
export const before = 0x00ff;
export const after = 0x0100;

export const readers = [
	{ id: 'plain', name: 'Just read', file: 'embedded_ticks.c', code: r.ticks },
	{ id: 'guarded', name: 'Interrupts held back', file: 'embedded_guarded.c', code: r.guarded }
] as const;
export const strikes = [
	{ id: 'between', name: 'between the two bytes' },
	{ id: 'before', name: 'before' },
	{ id: 'after', name: 'after' }
] as const;
export type Strike = (typeof strikes)[number]['id'];

export interface Reading {
	low: number;
	high: number;
	value: number;
	/** Neither the old number nor the new one. */
	torn: boolean;
	/** The instruction before which the interrupt really runs. */
	at: number;
}

/** Runs the recorded instructions with an interrupt that counts ticks up. */
export function read(code: string, strike: Strike): Reading {
	const lines = code.split('\n');
	const loads = lines.map((l, i) => (l.startsWith('lds') ? i : -1)).filter((i) => i >= 0);
	const wanted = { before: 0, between: loads[1]!, after: loads[1]! + 1 }[strike];
	let memory = before;
	let allowed = true;
	let pending = false;
	let at = -1;
	const registers: number[] = [];
	lines.forEach((line, i) => {
		if (i === wanted) pending = true;
		if (pending && allowed) {
			memory = after;
			pending = false;
			at = i;
		}
		if (line === 'cli') allowed = false;
		if (line === 'sei') allowed = true;
		if (line.startsWith('lds')) registers.push(line.endsWith('+1') ? memory >> 8 : memory & 0xff);
	});
	const [low, high] = registers as [number, number];
	const value = high * 256 + low;
	return { low, high, value, torn: value !== before && value !== after, at };
}

export function readingSays(guarded: boolean, reading: Reading): string {
	if (reading.torn) {
		return 'The processor has 8 bits and fetches the number in two pieces. The interrupt came in between: one half is old, the other new. The result is a number that ticks never had.';
	}
	if (guarded) {
		return 'cli holds interrupts back, sei lets them in again. One that comes in between has to wait for a moment, so both halves belong together. Keep this stretch short.';
	}
	return 'This time both halves belong together. It goes well nearly always, and that makes the mistake so hard to find: it needs the right moment, and a number that is just changing both bytes.';
}

// --- A register ----------------------------------------------------------------

export const pointers = [
	{
		id: 'plain',
		name: 'Without volatile',
		file: 'embedded_register.c',
		code: r.register,
		text: 'For the compiler this is ordinary memory. Why write three times if only the last value stays? So the lamp goes on and never blinks.'
	},
	{
		id: 'volatile',
		name: 'With volatile',
		file: 'embedded_volatile.c',
		code: r.volatile,
		text: 'Now every access counts and stays in its place. Behind this address there is no memory but a pin, and writing has an effect outside. Every register of the hardware needs volatile, and so does a variable that an interrupt changes.'
	}
] as const;
/** How often the code writes to the pin. */
export const writes = (code: string) => code.split('\n').filter((l) => l.startsWith('out')).length;

// --- An int is small -----------------------------------------------------------

export const constants = [
	{ id: 'plain', name: '60 * 1000', file: 'embedded_int.c', milliseconds: r.minute.plain >>> 0, says: r.warning },
	{ id: 'long', name: '60 * 1000UL', file: 'embedded_long.c', milliseconds: r.minute.long, says: '' }
] as const;

export function duration(milliseconds: number): string {
	const days = milliseconds / 86_400_000;
	return days >= 1 ? `${days.toFixed(1)} days` : `${milliseconds / 60_000} minute`;
}

// --- Little memory -------------------------------------------------------------

/** Arduino Uno, in bytes. */
export const ram = 2048;
export const buffers = [
	{ id: '256', name: '256 bytes' },
	{ id: '1024', name: '1024 bytes' },
	{ id: '1700', name: '1700 bytes' }
] as const;
/** What the calls of an ordinary small program need at their deepest. An assumption of the picture. */
export const stack = 300;
export const other = 200;
export const collides = (buffer: number) => buffer + other + stack > ram;

export const floats = { float: r.float, fixed: r.fixed };

export const mayDo = {
	yes: [
		['Be quick', 'Read the register, put the byte into a buffer, set a flag. The rest is for the main loop.'],
		['Acknowledge', 'Tell the device that it has been heard. Otherwise it may call again at once, for ever.'],
		['Wake somebody', 'With an RTOS: give a semaphore or fill a queue, with the functions made for interrupts, such as xSemaphoreGiveFromISR.']
	],
	no: [
		['Wait', 'No delay, no lock. The one who holds the lock cannot go on until the interrupt is over.'],
		['malloc and printf', 'They are slow and may be interrupted in the middle of their own work.'],
		['Long calculations', 'Other interrupts may have to wait meanwhile, and bytes get lost.']
	]
};

export const watchOut = [
	['Sizes', 'int has 2 bytes on small chips and 4 on others. Write uint8_t, uint16_t and uint32_t, and say which one each time.'],
	['Shared variables', 'volatile makes the compiler read them every time. Reading or changing more than the processor does in one go also needs protection.'],
	['Bits in registers', 'PORTB |= 1 may be reading, changing and writing. What an interrupt changes there in between is lost.'],
	['Heap', 'Often there is none, and where there is, it crumbles with time. Give everything a fixed size when you build.'],
	['Stack', 'Nobody reports when it runs into your variables. No recursion, no big arrays in functions.'],
	['Constants', 'Put tables and texts into flash. On AVR that takes PROGMEM, on Arm const is mostly enough.'],
	['Time', 'Nothing may wait for ever. Give every wait an end, and let a watchdog start the chip anew if all else fails.'],
	['Undefined behaviour', 'No operating system catches a wrong pointer. It writes somewhere, perhaps into a register.']
];
