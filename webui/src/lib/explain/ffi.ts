// Calls across languages: what travels in which register, and the recorded
// machine code that shows it. ffi.test.ts holds one against the other.
import recorded from './recorded.json' with { type: 'json' };

export const platforms = [
	{ id: 'linux', name: 'Linux, macOS', note: '64-bit x86' },
	{ id: 'windows', name: 'Windows', note: '64-bit x86' },
	{ id: 'arm', name: 'Linux', note: '64-bit Arm' }
] as const;
export type Platform = (typeof platforms)[number]['id'];

export interface Way {
	/** What is passed. */
	what: string;
	/** Register or place, as the machine code names it. */
	where: string;
}
export interface Call {
	ways: Way[];
	/** Where the answer comes back. */
	back: string;
	text: string;
}

export const functions: { id: keyof typeof recorded.ffi.functions; name: string; calls: Record<Platform, Call> }[] = [
	{
		id: 'numbers',
		name: 'Two ints',
		calls: {
			linux: {
				ways: [
					{ what: 'a', where: 'edi' },
					{ what: 'b', where: 'esi' }
				],
				back: 'eax',
				text: 'Whole numbers go into rdi, rsi, rdx, rcx, r8 and r9, in this order; edi is the lower half of rdi. Nothing touches the memory.'
			},
			windows: {
				ways: [
					{ what: 'a', where: 'ecx' },
					{ what: 'b', where: 'edx' }
				],
				back: 'eax',
				text: 'The same processor, another agreement: rcx, rdx, r8 and r9. So a library for Linux does not fit on Windows, even with the same machine code in it.'
			},
			arm: {
				ways: [
					{ what: 'a', where: 'w0' },
					{ what: 'b', where: 'w1' }
				],
				back: 'w0',
				text: 'Eight registers for whole numbers, x0 to x7; w0 is the lower half of x0. The answer comes back where the first number went in.'
			}
		}
	},
	{
		id: 'mixed',
		name: 'A double and an int',
		calls: {
			linux: {
				ways: [
					{ what: 'x', where: 'xmm0' },
					{ what: 'n', where: 'edi' }
				],
				back: 'xmm0',
				text: 'Numbers with a point have registers of their own. Both kinds are counted separately, so n is still the first whole number.'
			},
			windows: {
				ways: [
					{ what: 'x', where: 'xmm0' },
					{ what: 'n', where: 'edx' }
				],
				back: 'xmm0',
				text: 'Windows counts places, not kinds: n is the second argument, so it takes the second register, and the first one stays unused.'
			},
			arm: {
				ways: [
					{ what: 'x', where: 'd0' },
					{ what: 'n', where: 'w0' }
				],
				back: 'd0',
				text: 'Counted separately, as on Linux with x86.'
			}
		}
	},
	{
		id: 'small',
		name: 'A small struct',
		calls: {
			linux: {
				ways: [{ what: 'p.x and p.y', where: 'rdi' }],
				back: 'eax',
				text: 'Both ints share one register of 8 bytes. The function takes them apart: shr by 32 bits gives y. This works only if both sides lay out the struct in the same way, hence repr(C).'
			},
			windows: {
				ways: [{ what: 'p.x and p.y', where: 'rcx' }],
				back: 'eax',
				text: 'A struct of exactly 1, 2, 4 or 8 bytes travels like a whole number.'
			},
			arm: {
				ways: [{ what: 'p.x and p.y', where: 'x0' }],
				back: 'w0',
				text: 'Up to 16 bytes go in registers. The two compilers chose other instructions here; that does not matter, as long as they read x0 and answer in w0.'
			}
		}
	},
	{
		id: 'big',
		name: 'A bigger struct',
		calls: {
			linux: {
				ways: [{ what: 'q, all 32 bytes', where: 'rsp + 8' }],
				back: 'xmm0',
				text: 'More than 16 bytes are copied onto the stack. For big things an address is cheaper, and that is what most C libraries ask for.'
			},
			windows: {
				ways: [{ what: 'the address of a copy of q', where: 'rcx' }],
				back: 'xmm0',
				text: 'The caller makes a copy and passes its address, although the source says nothing about a pointer.'
			},
			arm: {
				ways: [
					{ what: 'q.a', where: 'd0' },
					{ what: 'q.b', where: 'd1' },
					{ what: 'q.c', where: 'd2' },
					{ what: 'q.d', where: 'd3' }
				],
				back: 'd0',
				text: 'Up to four numbers of the same kind with a point are spread over four registers. Nobody has to remember this: both compilers do.'
			}
		}
	}
];

export const codeOf = (id: keyof typeof recorded.ffi.functions, platform: Platform) => recorded.ffi.functions[id][platform];
export const callSays = recorded.ffi.call;
export const textSays = recorded.ffi.text;

export const crossing = {
	yes: [
		['Numbers with a size in the name', 'int32_t and i32, double and f64.'],
		['Addresses', 'A pointer, and in Rust also a reference or Option<&T>, which is a pointer that may be NULL.'],
		['Structs of such things', 'With #[repr(C)] in Rust. In Go through cgo, as C.struct_point.'],
		['Functions', 'As callbacks, if they are extern "C" too.']
	],
	no: [
		['Text and lists', 'Pass address and length. A string for C needs a 0 at its end: CString in Rust, C.CString in Go.'],
		['Who frees', 'Memory goes back to the language it came from. free does not know what the allocator of Rust or Go has done.'],
		['Panics and exceptions', 'They must not run across the border. Return an error as a number.'],
		['Enums with data, traits, generics', 'C knows nothing like them. Build a small layer of plain functions around them.']
	]
};
