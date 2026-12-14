// From two files to a program, as the recorded tools do it. linking.test.ts
// holds the texts against the record.
import recorded from './recorded.json' with { type: 'json' };

const r = recorded.linking;

export interface Stage {
	id: string;
	name: string;
	/** The files at this stage: ours, and the one it needs. */
	files: [string, string];
	tool: string;
	title: string;
	shows: string;
	text: string;
}

export const stages: Stage[] = [
	{
		id: 'source',
		name: 'Source',
		files: ['main.c', 'greet.c'],
		tool: 'you',
		title: 'main.c',
		shows: '',
		text: 'Two files. main.c calls greet, but greet is written in the other one. The header only tells what it looks like.'
	},
	{
		id: 'preprocessed',
		name: 'Preprocessed',
		files: ['main.i', 'greet.i'],
		tool: 'Preprocessor',
		title: 'gcc -E main.c',
		shows: r.preprocessed,
		text: 'Everything with a # is done now. The header has been copied in, and TIMES has become 2. This is pure replacing of text; nobody has looked at types yet.'
	},
	{
		id: 'assembly',
		name: 'Assembly',
		files: ['main.s', 'greet.s'],
		tool: 'Compiler',
		title: 'gcc -S main.c',
		shows: r.assembly,
		text: 'The compiler has translated C into instructions, and unrolled the loop on the way. Each file is translated on its own. Where greet is, it does not know: it just writes the name.'
	},
	{
		id: 'object',
		name: 'Object file',
		files: ['main.o', 'greet.o'],
		tool: 'Assembler',
		title: 'objdump -dr main.o',
		shows: r.object,
		text: 'Instructions as bytes. In the place of the address of greet there is a gap, and a note beside it: put greet in here. A list says what a file offers (T) and what it lacks (U).'
	},
	{
		id: 'program',
		name: 'Program',
		files: ['program', 'program'],
		tool: 'Linker',
		title: 'objdump -d program',
		shows: r.program,
		text: 'The linker has put both files together, given everything an address and filled the gaps. Now the call leads to greet.'
	}
];
export const symbols = { main: r.symbols, greet: r['symbols-greet'] };
export const prints = r.prints;

/** The address of greet in the finished program, without zeros in front. */
export const greetAt = r.address.match(/^0*(\w+) T greet$/m)![1]!;

export interface Build {
	name: string;
	size: number;
	needs: string[];
}
export const builds = Object.fromEntries(
	r.sizes.split('\n').map((line) => {
		const [name, size, needs] = line.split('|');
		return [name!, { name: name!, size: Number(size), needs: needs!.trim().split(' ').filter(Boolean) }];
	})
) as Record<'dynamic' | 'static' | 'rust' | 'go', Build>;

export const kilobytes = (bytes: number) => `${Math.round(bytes / 1024).toLocaleString('en').replace(',', ' ')} KB`;

export const ways = [
	{
		id: 'static',
		name: 'Static',
		text: 'What the program needs of the library is copied into it. One file, and it runs on any Linux with the same kind of processor. But if a mistake is found in the library, every program has to be built anew.',
		good: ['One file to hand out', 'Nothing can be missing or too new', 'The linker leaves out what nobody calls'],
		bad: ['Bigger file', 'Every program has a copy of its own', 'A new library means building again']
	},
	{
		id: 'dynamic',
		name: 'Dynamic',
		text: 'The program only notes the name of the library. When it starts, the loader looks for the file, maps it into memory and enters the addresses. All programs share one copy, and one update is enough for all.',
		good: ['Small file', 'One copy in memory for all programs', 'One update helps everybody'],
		bad: ['The file has to be there, in the right version', 'The loader has work at every start', 'An update can also break everybody']
	}
] as const;

export const failures = [
	{
		id: 'undefined',
		name: 'Something is missing',
		who: 'The linker says',
		command: 'gcc -o program main.o',
		shows: r.undefined,
		text: 'The compiler was content, because the header promises a greet. The linker has found nobody who keeps the promise: greet.o, or -l with the name of the library, is missing. Libraries go behind the files that need them.'
	},
	{
		id: 'twice',
		name: 'Something is there twice',
		who: 'The linker says',
		command: 'gcc -o program main.o greet.o again.o',
		shows: r.twice,
		text: 'Two files define greet. Often a function or a variable stands in a header that several files include. A header declares; the definition goes into one .c file. What only one file needs gets a static in front.'
	},
	{
		id: 'library',
		name: 'The library is not there',
		who: 'The loader says',
		command: './dynamic',
		shows: r['missing-library'],
		text: 'Building went well; this comes when the program starts. The loader looks in fixed folders and in those of LD_LIBRARY_PATH, not next to the program. It works on your computer and fails on another one: here is the reason.'
	}
];
