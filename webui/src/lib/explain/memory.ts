// What the explainers about padding and numbers say about the recorded
// outputs. memory.test.ts holds the claims against the record.
import recorded from './recorded.json' with { type: 'json' };

// --- Padding -------------------------------------------------------------------

export const orders = [
	{ id: 'declared', name: 'As it came to mind' },
	{ id: 'sorted', name: 'Biggest first' },
	{ id: 'packed', name: 'Packed' }
] as const;
export const boards = [
	{ id: 'linux-x86', name: 'Linux', note: '64-bit x86' },
	{ id: 'linux-32', name: 'Linux', note: '32-bit x86' },
	{ id: 'arduino', name: 'Arduino Uno', note: '8-bit AVR' }
] as const;
export type Order = (typeof orders)[number]['id'];
export type Board = (typeof boards)[number]['id'];

const anywhere = 'This processor reads one byte at a time, so every address is as good as any other. Nothing stays empty, whatever the order.';
export const paddingSays: Record<Order, Record<Board, string>> = {
	declared: {
		'linux-x86':
			'value wants an address that 8 divides, so 7 bytes after kind stay empty. count wants one that 4 divides: 3 more. 10 of 24 bytes hold nothing.',
		'linux-32':
			'A double is content with a multiple of 4 here; that is what this platform has agreed on. So only 3 bytes stay empty before it, and 3 before count.',
		arduino: anywhere
	},
	sorted: {
		'linux-x86':
			'Every field finds its place without a gap. The 2 bytes at the end are for arrays: the value of the next one has to lie right, too.',
		'linux-32': 'Every field finds its place without a gap. Only 2 bytes at the end are left, so that the next one in an array lies right.',
		arduino: anywhere
	},
	packed: {
		'linux-x86':
			'No gaps, but value lies at address 1, where no double belongs. Through the struct the compiler reads it correctly; reading it through a double pointer is undefined behaviour.',
		'linux-32': 'No gaps, but value lies at address 1. Use this for a format that somebody else has laid down, not to save memory.',
		arduino: anywhere
	}
};

export interface Field {
	name: string;
	at: number;
	size: number;
	align: number;
}
export interface Layout {
	size: number;
	fields: Field[];
}
export const layoutOf = (order: Order, board: Board): Layout => recorded.padding.layouts[order][board];
export const rustSays = recorded.padding.rust;

export interface Piece {
	/** The field, or nothing for an empty place. */
	name?: string;
	at: number;
	span: number;
	/** Goes on from the row before. */
	rest: boolean;
}

/** The bytes of a struct in rows of eight; neighbours that belong together are one piece. */
export function rowsOf({ size, fields }: Layout): Piece[][] {
	const owner = (byte: number) => fields.find((f) => byte >= f.at && byte < f.at + f.size);
	const rows: Piece[][] = [];
	for (let byte = 0; byte < size; byte++) {
		if (byte % 8 === 0) rows.push([]);
		const row = rows.at(-1)!;
		const last = row.at(-1);
		const field = owner(byte);
		if (last && last.name === field?.name) last.span++;
		else row.push({ name: field?.name, at: byte, span: 1, rest: !!field && field.at < byte });
	}
	return rows;
}

// --- Numbers -------------------------------------------------------------------

export const views = [
	{ id: 'byte', name: 'One byte' },
	{ id: 'order', name: 'Byte order' },
	{ id: 'tenths', name: '0.1 + 0.2' },
	{ id: 'traps', name: 'Three traps' }
] as const;

export const weights = [128, 64, 32, 16, 8, 4, 2, 1];

/** Every byte as a signed char, as the recorded program prints it. */
export const signed = recorded.numbers.signed.split(' ').map(Number);

export function byteSays(byte: number): string {
	if (byte === 255) return 'One more, and the unsigned number starts again at 0. The signed one goes from -1 to 0, as it should.';
	if (byte === 127) return 'One more, and the signed number jumps to -128. The unsigned one just goes on to 128.';
	if (byte === 128) return 'Only the bit with the sign is set: the smallest signed number there is.';
	if (byte === 0) return 'One less, and the unsigned number becomes 255. The signed one becomes -1.';
	if (byte > 127) return 'The bit on the left is set. Unsigned it counts 128, signed it counts -128. So the two numbers are 256 apart.';
	return 'The bit on the left is not set, so both types see the same number.';
}

export const endings = [
	{
		id: 'little',
		name: 'Little endian',
		note: 'x86, nearly every Arm',
		bytes: recorded.numbers.order.little,
		says: 'The part that counts least comes first. So the number looks turned around when you look at the memory byte by byte.'
	},
	{
		id: 'big',
		name: 'Big endian',
		note: 'networks, IBM mainframes',
		bytes: recorded.numbers.order.big,
		says: 'The part that counts most comes first, as we write it. Network protocols do it this way, so a little endian machine has to turn the bytes around: htonl in C, to_be_bytes in Rust.'
	}
];

export interface Tenth {
	name: string;
	bits: string;
	value: string;
}
function tenthsOf(type: 'double' | 'float') {
	const lines = recorded.numbers.tenths.filter((l) => l.startsWith(type + ' ')).map((l) => l.split(' ').slice(1));
	const names: Record<string, string> = { a: '0.1', b: '0.2', 'a+b': '0.1 + 0.2', '0.3': '0.3' };
	return {
		rows: lines.slice(0, 4).map(
			([name, hex, value]): Tenth => ({
				name: names[name!]!,
				bits: BigInt('0x' + hex)
					.toString(2)
					.padStart(hex!.length * 4, '0'),
				value: value!
			})
		),
		equal: lines[4]![1] === '1'
	};
}
export const precisions = [
	{
		id: 'double',
		name: 'double',
		exponent: 11,
		...tenthsOf('double'),
		says: 'None of them has an exact place among the binary fractions, just as 1/3 has none among the decimal ones. Each is rounded, and the sum is rounded once more. It lands one step above the number that 0.3 becomes.'
	},
	{
		id: 'float',
		name: 'float',
		exponent: 8,
		...tenthsOf('float'),
		says: 'With a float the roundings happen to meet in the same number. That is luck, not precision: a float keeps about 7 digits, a double about 15.'
	}
];

export const traps = [
	{
		id: 'small',
		name: 'Small types grow',
		file: 'trap_small.c',
		prints: recorded.numbers.traps.small,
		says: 'Before it calculates, C turns everything smaller than int into int. So a + b really is 300, and only storing it in a byte cuts it down to 44. Rust keeps the type: there the same sum is too big for a u8, and a debug build panics.'
	},
	{
		id: 'minus',
		name: 'Minus meets unsigned',
		file: 'trap_minus.c',
		prints: recorded.numbers.traps.minus,
		says: 'Is -1 not below 10? When an int meets an unsigned int, it becomes unsigned, and -1 becomes 4294967295. The warning for this is -Wsign-compare. Rust does not compile such a comparison.'
	},
	{
		id: 'end',
		name: 'A byte that is the end',
		file: 'trap_end.c',
		prints: recorded.numbers.traps.end,
		says: 'EOF is -1, and in a char with a sign the byte 0xFF is -1 as well. So reading would stop in the middle of a file. That is why getchar returns an int: keep it in one.'
	}
];
