// Every built-in type of four languages. Sizes and ranges are recorded from
// programs in these languages; types.test.ts holds the rest against them.
import recorded from './recorded.json' with { type: 'json' };

export interface Type {
	name: string;
	/** In bytes; nothing if the language does not tell. */
	size?: number;
	range?: string;
	note: string;
	/** The row of `shared` it belongs to. */
	row?: string;
}
export interface Group {
	name: string;
	types: Type[];
}

interface Measured {
	size: number;
	align?: number;
	min: string;
	max: string;
}
export type LanguageId = keyof typeof recorded.types;

export const measured = Object.fromEntries(
	Object.entries(recorded.types).map(([id, lines]) => [
		id,
		new Map(
			lines.map((line): [string, Measured] => {
				const [name, size, align, min, max] = line.split('|');
				return [name!, { size: Number(size), align: align ? Number(align) : undefined, min: min!, max: max! }];
			})
		)
	])
) as Record<LanguageId, Map<string, Measured>>;

const raised = (n: number) => [...String(n)].map((d) => '⁰¹²³⁴⁵⁶⁷⁸⁹'[Number(d)]).join('');

/** 2147483647 as it is, longer ones as 9.2 × 10¹⁸. */
export function short(number: string): string {
	const real = number.match(/^(\d)(?:\.(\d))?\d*e\+?(\d+)$/i);
	if (real) return `${real[1]}.${real[2] ?? 0} × 10${raised(Number(real[3]))}`;
	const sign = number.startsWith('-') ? '-' : '';
	const digits = number.replace('-', '');
	if (digits.length > 10) return `${sign}${digits[0]}.${digits[1]} × 10${raised(digits.length - 1)}`;
	return sign + digits.replace(/\B(?=(\d{3})+$)/g, ' ');
}

function type(language: LanguageId, name: string, note: string, row?: string): Type {
	const m = measured[language].get(name);
	if (!m) throw new Error(`${language}: no record of ${name}`);
	const range = m.max && (m.min ? `${short(m.min)} to ${short(m.max)}` : `up to ${short(m.max)}`);
	return { name, size: m.size, range: range || undefined, note, row };
}
const untold = (name: string, note: string, row?: string): Type => ({ name, note, row });

const c = (name: string, note: string, row?: string) => type('c', name, note, row);
const rust = (name: string, note: string, row?: string) => type('rust', name, note, row);
const go = (name: string, note: string, row?: string) => type('go', name, note, row);
const java = (name: string, note: string, row?: string) => type('java', name, note, row);

export const languages: { id: LanguageId; name: string; intro: string; groups: Group[] }[] = [
	{
		id: 'c',
		name: 'C',
		intro: 'The oldest of the four, and the one the others meet in. The names of the first group promise minimum sizes only; the numbers here are those of 64-bit Linux.',
		groups: [
			{
				name: 'Whole numbers, size up to the platform',
				types: [
					c('signed char', 'The smallest there is. Plain char is a type of its own.', 'i8'),
					c('unsigned char', 'A byte as it is.', 'u8'),
					c('short', 'At least 2 bytes.', 'i16'),
					c('unsigned short', 'Becomes an int as soon as you calculate with it.', 'u16'),
					c('int', 'What C calculates with. At least 2 bytes, nearly everywhere 4.', 'i32'),
					c('unsigned int', 'Starts again at 0 after its end; an int must not overflow.', 'u32'),
					c('long', '8 bytes here, 4 on Windows.', 'i64'),
					c('unsigned long', 'The same trap.', 'u64'),
					c('long long', 'At least 8 bytes.', 'i64'),
					c('unsigned long long', 'At least 8 bytes.', 'u64')
				]
			},
			{
				name: 'Whole numbers with a fixed size, from stdint.h',
				types: [
					c('int8_t', 'Other names for the types above, the right ones for each platform.', 'i8'),
					c('uint8_t', 'For bytes.', 'u8'),
					c('int16_t', 'Exactly 2 bytes.', 'i16'),
					c('uint16_t', 'Exactly 2 bytes.', 'u16'),
					c('int32_t', 'Exactly 4 bytes.', 'i32'),
					c('uint32_t', 'Exactly 4 bytes.', 'u32'),
					c('int64_t', 'Exactly 8 bytes.', 'i64'),
					c('uint64_t', 'Exactly 8 bytes.', 'u64'),
					c('__int128', 'Not in the standard, but in gcc and clang on 64-bit machines.', 'i128')
				]
			},
			{
				name: 'Whole numbers as big as an address',
				types: [
					c('size_t', 'What sizeof gives. For sizes and indexes.', 'usize'),
					c('ptrdiff_t', 'The distance between two pointers.', 'isize'),
					c('uintptr_t', 'A pointer, kept as a number.', 'usize')
				]
			},
			{
				name: 'Numbers with a point',
				types: [
					c('float', 'About 7 digits.', 'f32'),
					c('double', 'About 15 digits. What you get without saying anything.', 'f64'),
					c('long double', '80 bits on x86 Linux, 64 on Windows, 128 on Arm Linux.'),
					c('double _Complex', 'Two doubles: real and imaginary part.')
				]
			},
			{
				name: 'Truth and text',
				types: [
					c('bool', 'A keyword since C23, before that from stdbool.h.', 'bool'),
					c('char', 'A byte of text, not a letter. Signed or not, as the platform likes.', 'character'),
					c('wchar_t', '4 bytes here, 2 on Windows.'),
					c('char *', 'A string is the address of its first byte; it ends with a byte 0.', 'text')
				]
			},
			{
				name: 'Addresses',
				types: [
					c('void *', 'An address of anything. It may be NULL, and nobody checks.', 'address'),
					{ ...c('function', 'The address of a function, for callbacks.', 'function'), name: 'void (*)(void)' }
				]
			},
			{
				name: 'Put together',
				types: [
					untold('struct', 'Fields one after the other, with padding.', 'struct'),
					untold('union', 'Fields in the same place; only one at a time.'),
					untold('enum', 'Names for whole numbers.', 'enum'),
					untold('int[4]', 'Elements side by side. As a parameter it is only a pointer.', 'array')
				]
			}
		]
	},
	{
		id: 'rust',
		name: 'Rust',
		intro: 'The size is in the name, and nothing is converted behind your back. Pointers come in many kinds, each with a promise that the compiler checks.',
		groups: [
			{
				name: 'Whole numbers',
				types: [
					rust('i8', 'i is signed, u unsigned, then the bits.', 'i8'),
					rust('u8', 'A byte.', 'u8'),
					rust('i16', '', 'i16'),
					rust('u16', '', 'u16'),
					rust('i32', 'What you get without saying anything.', 'i32'),
					rust('u32', '', 'u32'),
					rust('i64', '', 'i64'),
					rust('u64', '', 'u64'),
					rust('i128', 'Part of the language, on every platform.', 'i128'),
					rust('u128', 'For example for UUIDs and IPv6 addresses.'),
					rust('isize', 'As big as an address.', 'isize'),
					rust('usize', 'As big as an address. For sizes and indexes.', 'usize')
				]
			},
			{
				name: 'Numbers with a point',
				types: [rust('f32', 'About 7 digits.', 'f32'), rust('f64', 'About 15 digits. What you get without saying anything.', 'f64')]
			},
			{
				name: 'Truth, text and nothing',
				types: [
					rust('bool', 'Only true or false; a number is neither.', 'bool'),
					rust('char', 'A character of Unicode, always 4 bytes.', 'character'),
					rust('&str', 'Borrowed text in UTF-8: address and length.', 'text'),
					rust('String', 'Text that you own: address, length and capacity.', 'text'),
					rust('()', 'Nothing. It takes no place at all.'),
					untold('!', 'For what never comes back, such as a loop without an end.')
				]
			},
			{
				name: 'Addresses',
				types: [
					rust('&u8', 'A borrow. Never null, always valid.', 'address'),
					rust('&mut u8', 'A borrow that may change the value, and the only one at that time.', 'address'),
					rust('Box<u8>', 'The owner of something on the heap.', 'address'),
					rust('Option<&u8>', 'A borrow or None, and no bigger: None is the address 0.', 'address'),
					rust('*const u8', 'An address without promises, as in C. Reading it needs unsafe.', 'address'),
					rust('Rc<u8>', 'One of several owners that are counted.'),
					rust('fn()', 'The address of a function.', 'function')
				]
			},
			{
				name: 'Put together',
				types: [
					untold('struct', 'Fields, in the order that Rust finds best.', 'struct'),
					untold('enum', 'One of several cases, each with data of its own.', 'enum'),
					rust('(u8, i32)', 'A tuple: a struct without names.'),
					rust('[i32; 4]', 'Elements side by side; the length is part of the type.', 'array'),
					rust('&[i32]', 'A slice: address and length.', 'list'),
					rust('Vec<i32>', 'A list that grows: address, length and capacity.', 'list'),
					rust('Box<dyn Fn()>', 'Two addresses: the data, and the functions for it.')
				]
			}
		]
	},
	{
		id: 'go',
		name: 'Go',
		intro: 'Few types, and the useful ones are built in: text, lists, maps and channels. What looks like a value is often a small head that leads to the heap.',
		groups: [
			{
				name: 'Whole numbers',
				types: [
					go('int8', '', 'i8'),
					go('uint8', '', 'u8'),
					go('int16', '', 'i16'),
					go('uint16', '', 'u16'),
					go('int32', '', 'i32'),
					go('uint32', '', 'u32'),
					go('int64', '', 'i64'),
					go('uint64', '', 'u64'),
					go('int', '4 bytes on a 32-bit machine, 8 on a 64-bit one. What you use normally.', 'isize'),
					go('uint', 'The same without a sign.', 'usize'),
					go('uintptr', 'An address, kept as a number. It keeps nothing alive.', 'usize')
				]
			},
			{
				name: 'Numbers with a point',
				types: [
					go('float32', 'About 7 digits.', 'f32'),
					go('float64', 'About 15 digits. What you get without saying anything.', 'f64'),
					go('complex64', 'Two float32.'),
					go('complex128', 'Two float64.')
				]
			},
			{
				name: 'Truth and text',
				types: [
					go('bool', 'Only true or false.', 'bool'),
					go('byte', 'Another name for uint8.', 'u8'),
					go('rune', 'Another name for int32: a character of Unicode.', 'character'),
					go('string', 'Address and length. It cannot be changed, and it is normally UTF-8.', 'text')
				]
			},
			{
				name: 'Addresses',
				types: [
					go('*int32', 'It may be nil. The garbage collector keeps alive what it leads to.', 'address'),
					go('unsafe.Pointer', 'An address without promises, as void * in C.', 'address'),
					go('func()', 'A function, perhaps with variables that it has taken along.')
				]
			},
			{
				name: 'Put together',
				types: [
					untold('struct', 'Fields in the order you wrote, with padding.', 'struct'),
					go('[4]int32', 'Elements side by side. Assigning it copies all of them.', 'array'),
					go('[]int32', 'A slice: address, length and capacity.', 'list'),
					go('map[string]int', 'An address; the table is on the heap.'),
					go('chan int', 'An address; it connects two goroutines.'),
					go('any', 'Two addresses: what type it is, and the value.'),
					go('struct{}', 'Nothing. It takes no place.')
				]
			}
		]
	},
	{
		id: 'java',
		name: 'Java',
		intro: 'Eight primitive types, the same on every machine. Everything else is an object, and a variable holds a reference to it. How big that is, only the virtual machine knows.',
		groups: [
			{
				name: 'Whole numbers',
				types: [
					java('byte', 'Signed, so 0xE4 is -28.', 'i8'),
					java('short', '', 'i16'),
					java('int', 'Always 4 bytes. It starts again at the other end, by definition.', 'i32'),
					java('long', 'Always 8 bytes.', 'i64')
				]
			},
			{
				name: 'Numbers with a point',
				types: [java('float', 'About 7 digits.', 'f32'), java('double', 'About 15 digits.', 'f64')]
			},
			{
				name: 'Truth and text',
				types: [
					untold('boolean', 'true or false. The language does not say how big.', 'bool'),
					java('char', 'A piece of UTF-16, and the only one without a sign. An emoji needs two.', 'u16'),
					untold('String', 'An object. It cannot be changed.', 'text')
				]
			},
			{
				name: 'References',
				types: [
					untold('Object', 'A reference to any object, or null.'),
					untold('int[]', 'An array is an object, too, and knows its length.', 'list'),
					untold('Integer', 'An int as an object, for lists. == compares references.'),
					untold('record', 'A class that only holds values.', 'struct'),
					untold('enum', 'One of several fixed objects.', 'enum')
				]
			}
		]
	}
];

/**
 * What the languages have in common. `same`: the same bits, so a value can
 * go from one to the other as it is. Otherwise only the idea is the same.
 */
export interface Row {
	id: string;
	name: string;
	same: boolean;
	note?: string;
}
export const shared: Row[] = [
	{ id: 'i8', name: '1 byte, signed', same: true },
	{ id: 'u8', name: '1 byte, unsigned', same: true },
	{ id: 'i16', name: '2 bytes, signed', same: true },
	{ id: 'u16', name: '2 bytes, unsigned', same: true },
	{ id: 'i32', name: '4 bytes, signed', same: true },
	{ id: 'u32', name: '4 bytes, unsigned', same: true },
	{ id: 'i64', name: '8 bytes, signed', same: true },
	{ id: 'u64', name: '8 bytes, unsigned', same: true },
	{ id: 'i128', name: '16 bytes, signed', same: true },
	{ id: 'isize', name: 'as big as an address, signed', same: true },
	{ id: 'usize', name: 'as big as an address', same: true },
	{ id: 'f32', name: '4 bytes, with a point', same: true },
	{ id: 'f64', name: '8 bytes, with a point', same: true },
	{ id: 'address', name: 'an address', same: true },
	{ id: 'bool', name: 'true or false', same: false, note: '1 byte in C, Rust and Go. Java does not tell.' },
	{ id: 'character', name: 'a character', same: false, note: 'A byte in C, a whole character in Rust and Go.' },
	{ id: 'text', name: 'text', same: false, note: 'A 0 at the end in C, a length in the others.' },
	{ id: 'list', name: 'a list with its length', same: false, note: 'In C you pass address and length on your own.' },
	{ id: 'array', name: 'elements side by side', same: false, note: 'The same bytes, but passed to functions differently.' },
	{ id: 'struct', name: 'fields together', same: false, note: 'The same bytes only if Rust is told repr(C).' },
	{ id: 'enum', name: 'one of several', same: false, note: 'A number in C; in Rust it may carry data.' },
	{ id: 'function', name: 'the address of a function', same: false, note: 'The same bytes, but each language calls in its own way.' }
];

/** The types of a language in a row of `shared`. */
export function inRow(language: LanguageId, row: string): Type[] {
	return languages.find((l) => l.id === language)!.groups.flatMap((g) => g.types.filter((t) => t.row === row));
}

/** The relatives of a type in the other languages. */
export function relatives(language: LanguageId, t: Type): { language: string; names: string[] }[] {
	if (!t.row) return [];
	return languages
		.filter((l) => l.id !== language)
		.map((l) => ({ language: l.name, names: inRow(l.id, t.row!).map((x) => x.name) }))
		.filter((x) => x.names.length);
}
