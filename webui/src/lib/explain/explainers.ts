import recorded from './recorded.json' with { type: 'json' };

/** How much a page asks for; docu/explainers.md says when a page is which. */
export const levels = [
	{ id: 'beginner', name: 'Beginner' },
	{ id: 'intermediate', name: 'Intermediate' },
	{ id: 'advanced', name: 'Advanced' }
] as const;
export type Level = (typeof levels)[number]['id'];

export const languages = [
	{ id: 'rust', name: 'Rust' },
	{ id: 'c', name: 'C' },
	{ id: 'cpp', name: 'C++' },
	{ id: 'go', name: 'Go' },
	{ id: 'java', name: 'Java' },
	{ id: 'python', name: 'Python' },
	{ id: 'asm', name: 'Assembly' }
] as const;
export type Language = (typeof languages)[number]['id'];

export interface Explainer {
	/** Its place in the address: /explained/<id>. */
	id: string;
	question: string;
	summary: string;
	/** What to remember. */
	rule: string;
	level: Level;
	/** The languages it is about. C++ where what it says about C holds there too. */
	languages: Language[];
	/** What produced the outputs on the page. */
	tools: string;
	/** The lessons that practise it: course and lesson. */
	lessons: [course: string, lesson: string][];
}

const clang = `clang ${recorded.tools.clang}`;

/** Every explainer, in the order of the overview. Another one is an entry here, a page in routes/explained and a picture in Art.svelte. */
export const explainers: Explainer[] = [
	{
		id: 'data-types',
		question: 'How big is a long?',
		summary: 'The data types of C on Linux, Windows, a Mac and a microcontroller, and their names in Rust, Go and Java.',
		rule: 'When the width matters, write it down: int32_t, int64_t, uint8_t. Use size_t for sizes, and never keep a pointer in a long.',
		level: 'beginner',
		languages: ['c', 'cpp', 'rust', 'go', 'java'],
		tools: `Sizes and values: ${clang} for each machine.`,
		lessons: [
			['clings', '02_types'],
			['clings', '03_fixed_width_ints'],
			['rustlings', '04_primitive_types'],
			['clings', '18_memory_layout']
		]
	},
	{
		id: 'optimizer',
		question: 'What does the optimizer do to your code?',
		summary: 'Three small C functions as the machine gets them, and why one of them forgets to wait.',
		rule: 'The compiler keeps the promises of the C standard, not the text of your program. Undefined behaviour is a promise you broke first.',
		level: 'advanced',
		languages: ['c', 'cpp', 'asm'],
		tools: `Machine code: ${clang} for 64-bit x86 Linux.`,
		lessons: [
			['clings', '28_undefined_behavior'],
			['clings', '02_types'],
			['rustlings', '20_threads']
		]
	},
	{
		id: 'lifetimes',
		question: 'How long does a borrow live?',
		summary: 'Rust lifetimes as ribbons beside the code: an owner must last at least as long as what is borrowed from it.',
		rule: "A borrow must not outlive its owner. 'a makes nothing live longer; it only tells the compiler what belongs together.",
		level: 'intermediate',
		languages: ['rust'],
		tools: `Messages and output: rustc ${recorded.tools.rustc}.`,
		lessons: [
			['rustlings', '16_lifetimes'],
			['rustlings', '06_move_semantics'],
			['clings', '16_malloc_free']
		]
	},
	{
		id: 'padding',
		question: 'Why is this struct so big?',
		summary: 'Fourteen bytes of fields take up 24. Where the others are, and how the order of the fields gets rid of most of them.',
		rule: 'Put the biggest fields first. And never write a struct to a file or a network just as it lies in memory.',
		level: 'intermediate',
		languages: ['c', 'cpp', 'rust'],
		tools: `Sizes and places: ${clang} for each machine; rustc ${recorded.tools.rustc} for Rust.`,
		lessons: [
			['clings', '18_memory_layout'],
			['clings', '06_simple_structs'],
			['rustlings', '07_structs']
		]
	},
	{
		id: 'numbers',
		question: 'What do the bytes of a number mean?',
		summary: 'Flip the bits of a byte, turn four bytes around, and see why 0.1 + 0.2 is not 0.3.',
		rule: 'Bits have no meaning of their own; the type gives it to them. Where two types meet, look twice.',
		level: 'beginner',
		languages: ['c', 'cpp', 'rust'],
		tools: `Values and output: ${clang} for 64-bit x86 Linux; big endian: the same for an IBM mainframe (s390x).`,
		lessons: [
			['clings', '02_types'],
			['clings', '03_fixed_width_ints'],
			['clings', '24_unions_bitfields'],
			['rustlings', '23_conversions']
		]
	},
	{
		id: 'ownership',
		question: 'Who cleans up this memory?',
		summary: 'One small program in C and in Rust, step by step through stack and heap, and what happens when nobody or everybody feels responsible.',
		rule: 'Whatever is fetched from the heap must be given back exactly once. C leaves that to you; in Rust the owner does it.',
		level: 'beginner',
		languages: ['c', 'rust'],
		tools: `Output and messages: clang ${recorded.tools.clang}, AddressSanitizer of gcc ${recorded.tools.gcc} and rustc ${recorded.tools.rustc} on 64-bit x86 Linux; addresses left out.`,
		lessons: [
			['clings', '16_malloc_free'],
			['rustlings', '06_move_semantics'],
			['clings', '17_realloc'],
			['rustlings', '19_smart_pointers']
		]
	},
	{
		id: 'types',
		question: 'Which types does a language have?',
		summary: 'All built-in types of C, Rust, Go and Java with size and range, and where the four mean the same.',
		rule: 'Numbers are the same nearly everywhere, text and lists nowhere. Between languages, agree on sizes, not on names.',
		level: 'beginner',
		languages: ['c', 'rust', 'go', 'java'],
		tools: `Sizes and ranges: programs in all four languages, with clang ${recorded.tools.clang}, rustc ${recorded.tools.rustc}, Go ${recorded.tools.go} and Java ${recorded.tools.java} on 64-bit x86 Linux.`,
		lessons: [
			['rustlings', '04_primitive_types'],
			['clings', '02_types'],
			['rustlings', '09_strings'],
			['clings', '04_string_literals']
		]
	},
	{
		id: 'ffi',
		question: 'How do two languages call each other?',
		summary: 'What goes into which register when Rust, Go or Java call C, and why that can cost next to nothing.',
		rule: 'Between languages everybody speaks C: numbers with a fixed size, addresses, and structs laid out as in C. Memory is freed where it was fetched.',
		level: 'advanced',
		languages: ['c', 'rust', 'go', 'java', 'asm'],
		tools: `Machine code: clang ${recorded.tools.clang} and rustc ${recorded.tools.rustc} at full optimization, for each platform.`,
		lessons: [
			['clings', '25_linkage'],
			['clings', '10_functions'],
			['rustlings', '23_conversions'],
			['clings', '06_simple_structs']
		]
	},
	{
		id: 'threads',
		question: 'Why do two threads lose count?',
		summary: 'Be the scheduler: let two threads count in any order you like, without protection, with an atomic and with a mutex.',
		rule: 'As soon as two threads share something and one of them writes, it needs an agreement: an atomic, a lock or a message.',
		level: 'intermediate',
		languages: ['c', 'rust', 'asm'],
		tools: `ThreadSanitizer of gcc ${recorded.tools.gcc} on 64-bit x86 Linux, machine code of clang ${recorded.tools.clang} at full optimization, rustc ${recorded.tools.rustc}.`,
		lessons: [
			['rustlings', '20_threads'],
			['rustlings', '19_smart_pointers'],
			['clings', '28_undefined_behavior']
		]
	},
	{
		id: 'deadlock',
		question: 'Why does nobody move on?',
		summary:
			'Get two threads stuck with a spoon and a knife, and see how the most important task of a Mars probe had to wait for an unimportant one.',
		rule: 'Take locks always in the same order, hold them briefly, and let the one who holds a lock inherit the priority of those who wait for it.',
		level: 'advanced',
		languages: ['c'],
		tools: `ThreadSanitizer of gcc ${recorded.tools.gcc} on 64-bit x86 Linux. The picture of Mars is a simulation of one processor with three tasks.`,
		lessons: [
			['rustlings', '20_threads'],
			['rustlings', '19_smart_pointers']
		]
	},
	{
		id: 'linking',
		question: 'How does a file become a program?',
		summary: 'Follow two small C files through preprocessor, compiler, assembler and linker, and compare static and dynamic libraries.',
		rule: 'The compiler translates one file at a time and trusts the headers. The linker finds out whether everything is really there, exactly once.',
		level: 'intermediate',
		languages: ['c', 'cpp', 'rust', 'go', 'asm'],
		tools: `gcc ${recorded.tools.gcc} with its binutils, rustc ${recorded.tools.rustc} and Go ${recorded.tools.go} on 64-bit x86 Linux.`,
		lessons: [
			['clings', '25_linkage'],
			['clings', '22_preprocessor'],
			['clings', '21_macros'],
			['rustlings', '10_modules']
		]
	},
	{
		id: 'embedded',
		question: 'What is different in C on a microcontroller?',
		summary: 'Let an interrupt strike at the wrong moment, make a lamp blink that the compiler had optimized away, and run out of 2048 bytes.',
		rule: 'Close to the hardware nobody catches you: say every size, mark what changes from outside, protect what an interrupt shares, and know how much memory you use.',
		level: 'advanced',
		languages: ['c', 'cpp', 'asm'],
		tools: `Machine code and warnings: clang ${recorded.tools.clang} for the ATmega328P of an Arduino Uno, optimized for size.`,
		lessons: [
			['clings', '24_unions_bitfields'],
			['clings', '03_fixed_width_ints'],
			['clings', '28_undefined_behavior'],
			['clings', '18_memory_layout']
		]
	},
	{
		id: 'two-pointers',
		question: 'How do two pointers find a pair?',
		summary: 'Close in on a sorted list from both ends and see why one pass is enough where trying every pair takes n².',
		rule: 'Sort first, then let each step rule out a whole row of pairs: move the pointer whose value can no longer help.',
		level: 'beginner',
		languages: ['python'],
		tools: 'The steps are computed in your browser from the Python program beside them.',
		lessons: [
			['algorithms', 'two-pointers'],
			['algorithms', 'sliding-window']
		]
	},
	{
		id: 'sliding-window',
		question: 'How does a window slide?',
		summary: 'Grow a window on the right, shrink it on the left, and find the longest run within a budget in one pass.',
		rule: 'Each value enters the window once and leaves it once. Grow while it fits, shrink while it does not.',
		level: 'intermediate',
		languages: ['python'],
		tools: 'The steps are computed in your browser from the Python program beside them.',
		lessons: [
			['algorithms', 'sliding-window'],
			['algorithms', 'two-pointers']
		]
	},
	{
		id: 'binary-search',
		question: 'How does binary search halve the work?',
		summary: 'Look in the middle, throw away the half that cannot hold the answer, and count how few looks a sorted list needs.',
		rule: 'Keep a range the answer must be in and halve it each step. Decide once whether hi is inside or after the end, and stick to it.',
		level: 'beginner',
		languages: ['python'],
		tools: 'The steps are computed in your browser from the Python program beside them.',
		lessons: [['algorithms', 'binary-search']]
	},
	{
		id: 'heap',
		question: 'How does a heap keep the smallest on top?',
		summary: 'Push values into a heap and pop them again: a value climbs or sinks along one branch, and the list stays a tree.',
		rule: 'A parent is never larger than its children. Push and pop repair that along one branch: log n steps.',
		level: 'intermediate',
		languages: ['python'],
		tools: 'The steps are computed in your browser from the Python program beside them.',
		lessons: [
			['algorithms', 'heap'],
			['algorithms', 'advanced-graphs'],
			['algorithms', 'intervals']
		]
	},
	{
		id: 'graph-search',
		question: 'How do breadth first and depth first search differ?',
		summary: 'Build walls in a maze and watch a queue spread out in rings while a stack runs down one corridor.',
		rule: 'A queue finds shortest ways, a stack goes deep. Mark a cell when it starts to wait, so it waits only once.',
		level: 'intermediate',
		languages: ['python'],
		tools: 'The steps are computed in your browser from the Python programs beside them.',
		lessons: [
			['algorithms', 'graphs'],
			['algorithms', 'advanced-graphs'],
			['algorithms', 'trees']
		]
	},
	{
		id: 'dp-table',
		question: 'How does a table of dynamic programming fill?',
		summary: 'Count the ways to pay an amount with coins, cell by cell, each from two cells that are already there.',
		rule: 'Give each small question one cell, answer it once, and fill the cells in an order where what a cell needs is already there.',
		level: 'advanced',
		languages: ['python'],
		tools: 'The steps are computed in your browser from the Python program beside them.',
		lessons: [
			['algorithms', 'dp-1d'],
			['algorithms', 'dp-2d']
		]
	},
	{
		id: 'registers',
		question: 'What is in a register?',
		summary: 'Write into rax, eax, ax, ah and al and watch which of its eight bytes change.',
		rule: 'A write to 8 or 16 bits keeps the rest of the register; a write to 32 bits clears the upper half; a write to 64 bits takes all of it.',
		level: 'beginner',
		languages: ['asm'],
		tools: 'The steps are computed in your browser by a small model of the processor, from the program beside them.',
		lessons: [
			['assembly', 'registers'],
			['assembly', 'bits']
		]
	},
	{
		id: 'flags',
		question: 'How does cmp decide a jump?',
		summary: 'Compare two numbers, see the four flags it sets, and which jumps then go, signed and unsigned.',
		rule: 'cmp subtracts and keeps only the flags. Signed jumps (jl, jg) read SF and OF, unsigned ones (jb, ja) read CF: the same bits, two answers.',
		level: 'beginner',
		languages: ['asm'],
		tools: 'The steps are computed in your browser by a small model of the processor, from the program beside them.',
		lessons: [
			['assembly', 'flow'],
			['assembly', 'bits']
		]
	},
	{
		id: 'addressing',
		question: 'How does an instruction find its memory?',
		summary: 'Read from an array of long, of int and of structs, and watch base, index, scale and displacement make the address.',
		rule: 'An address is base + index × scale + displacement, with a scale of 1, 2, 4 or 8. lea computes it without reading.',
		level: 'intermediate',
		languages: ['asm'],
		tools: 'The steps are computed in your browser by a small model of the processor, from the program beside them.',
		lessons: [
			['assembly', 'memory'],
			['assembly', 'structs'],
			['assembly', 'strings']
		]
	},
	{
		id: 'stack-frame',
		question: 'What happens on the stack in a call?',
		summary: 'Call a function and watch the return address, the saved rbp and a local appear on the stack, and go again.',
		rule: 'call pushes where to come back to, the function builds its frame below it, leave and ret take it all down again in the opposite order.',
		level: 'intermediate',
		languages: ['asm'],
		tools: 'The steps are computed in your browser by a small model of the processor, from the program beside them.',
		lessons: [
			['assembly', 'functions'],
			['assembly', 'frames']
		]
	},
	{
		id: 'calling-convention',
		question: 'Where do the arguments of a function go?',
		summary: 'Call a function with one to six arguments and see them arrive in rdi, rsi, rdx, rcx, r8 and r9, and the result leave in rax.',
		rule: 'On Linux: arguments in rdi, rsi, rdx, rcx, r8, r9, the result in rax. rbx, rbp and r12 to r15 must come back as they were.',
		level: 'intermediate',
		languages: ['asm'],
		tools: 'The steps are computed in your browser by a small model of the processor, from the program beside them.',
		lessons: [
			['assembly', 'functions'],
			['assembly', 'tables']
		]
	},
	{
		id: 'syscall',
		question: 'How does a program talk to the kernel?',
		summary: 'Write a line and end the program with two system calls, without any library, and see what each register carries.',
		rule: 'The number of the call in rax, its arguments in rdi, rsi and rdx, then syscall. write is 1, exit is 60.',
		level: 'intermediate',
		languages: ['asm'],
		tools: 'The steps are computed in your browser by a small model of the processor, from the program beside them.',
		lessons: [
			['assembly', 'memory'],
			['assembly', 'kernel']
		]
	},
	{
		id: 'platforms',
		question: 'Which registers and instructions does each platform have?',
		summary: 'x86-64, ARM64 and RISC-V side by side, to look things up: what each register is for, and the instructions for the same operation.',
		rule: 'The names differ, the roles do not: some registers carry arguments, some may be lost in a call, some must come back as they were, and one points at the stack.',
		level: 'intermediate',
		languages: ['asm', 'c'],
		tools: `Machine code, sizes of instructions, and which registers carry arguments or are saved: ${clang} for Linux on each processor, and for Windows on x86-64.`,
		lessons: [
			['assembly', 'registers'],
			['assembly', 'memory'],
			['assembly', 'functions'],
			['assembly', 'frames'],
			['assembly', 'kernel']
		]
	}
];

export const hrefOf = (e: Explainer) => `/explained/${e.id}`;

/** The explainers that belong to a lesson. */
export function explainersOf(course: string, lesson: string): Explainer[] {
	return explainers.filter((e) => e.lessons.some(([c, l]) => c === course && l === lesson));
}
