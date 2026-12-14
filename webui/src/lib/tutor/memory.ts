import { TutorBlockState, type TutorMemoryStep } from '#lib/gen/katalab/v1/tutor_pb.js';

// The measures of the drawing in pixels, so that the ribbons meet what they
// lead from and to.
export const drawn = { head: 28, row: 32, gap: 8, cell: 34, cellGap: 4, pad: 8, state: 24, columns: 4 };

const blockHeight = (cells: number) => {
	const rows = Math.ceil(cells / drawn.columns);
	return 2 * drawn.pad + rows * drawn.cell + (rows - 1) * drawn.cellGap + drawn.state;
};

export interface Ribbon {
	key: string;
	from: number;
	/** Where it ends; undefined if its target is gone. */
	to?: number;
	dead: boolean;
	/** It leads to another variable, so it comes back to the stack. */
	back?: boolean;
}

/** From every address a ribbon to its block. */
export function ribbonsOf(step: TutorMemoryStep): Ribbon[] {
	const blocks = new Map<string, { y: number; dead: boolean }>();
	let y = 0;
	for (const b of step.heap) {
		blocks.set(b.id, { y: y + drawn.pad + drawn.cell / 2, dead: b.state === TutorBlockState.FREED });
		y += blockHeight(b.cells.length) + drawn.gap;
	}
	const list: Ribbon[] = [];
	// The middle of every variable.
	y = 0;
	const rows = step.stack.map((f) => {
		const first = y + drawn.head + drawn.row / 2;
		y += drawn.head + f.variables.length * drawn.row + drawn.gap;
		return f.variables.map((_, i) => first + i * drawn.row);
	});
	y = 0;
	for (const [i, f] of step.stack.entries()) {
		y += drawn.head;
		for (const [j, v] of f.variables.entries()) {
			const key = `${i}.${j}`;
			const block = blocks.get(v.to);
			const other = rows[v.toFrame - 1]?.[v.toVariable - 1];
			if (other !== undefined) {
				list.push({ key, from: y + drawn.row / 2, to: other, dead: false, back: true });
			} else if (block || v.dangling) {
				list.push({ key, from: y + drawn.row / 2, to: block?.y, dead: !block || block.dead });
			}
			y += drawn.row;
		}
		y += drawn.gap;
	}
	return list;
}

/** The height that every step fits into, so that nothing jumps. */
export function heightOf(steps: TutorMemoryStep[]): number {
	return Math.max(
		60,
		...steps.flatMap((s) => [
			s.stack.reduce((h, f) => h + drawn.head + f.variables.length * drawn.row + drawn.gap, 0),
			s.heap.reduce((h, b) => h + blockHeight(b.cells.length) + drawn.gap, 0)
		])
	);
}

export const stateNames: Record<TutorBlockState, string> = {
	[TutorBlockState.UNSPECIFIED]: '',
	[TutorBlockState.LIVE]: 'in use',
	[TutorBlockState.FREED]: 'given back',
	[TutorBlockState.LOST]: 'nobody knows its address'
};

/** The step in words, for who does not see the drawing. */
export function wordsOf(s: TutorMemoryStep): string {
	const stack = s.stack.map((f) => {
		const list = f.variables.map((v) => {
			if (v.dangling) return `${v.name} leads to something that is gone`;
			const frame = s.stack[v.toFrame - 1];
			const other = frame?.variables[v.toVariable - 1];
			if (frame && other) return `${v.name} leads to ${other.name} of ${frame.name}`;
			if (v.to) return `${v.name} leads to ${v.to}`;
			return `${v.name}: ${v.value || 'nothing'}${v.moved ? ', moved away' : ''}`;
		});
		return `${f.name} has ${list.join('; ') || 'no variables'}`;
	});
	const heap = s.heap.map((b) => `${b.id} holds ${b.cells.join(', ')}, ${stateNames[b.state]}`);
	return `Stack: ${stack.join('. ') || 'empty'}. Heap: ${heap.join('. ') || 'empty'}.`;
}
