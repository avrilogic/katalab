import { describe, expect, it } from 'vitest';
import { addBox, changeBox, connect, curve, describe as words, differ, disconnect, emptyDesign, isEmpty, moveBox, noDifference, readDesign, removeBox, writeDesign } from './work.js';

describe('the design format', () => {
	it('reads what it writes', () => {
		let d = addBox(emptyDesign.diagram, 'client');
		d = addBox(d, 'database');
		d = changeBox(d, 'b2', { db: 'key_value', label: 'Links' });
		d = connect(d, 'b1', 'b2', 'reads');
		const design = { steps: { api: 'GET /x', estimates: '' }, diagram: d };
		const text = writeDesign(design);
		expect(JSON.parse(text).v).toBe(1);
		expect(readDesign(text)).toEqual({ steps: { api: 'GET /x' }, diagram: d });
	});
	it('drops what does not fit, and never fails', () => {
		expect(readDesign('not json')).toEqual(emptyDesign);
		const hostile = JSON.stringify({
			steps: { api: 5, data: 'ok' },
			diagram: {
				boxes: [
					{ id: 'a', kind: 'script', label: '<img src=x onerror=alert(1)>', x: 1, y: 1 },
					{ id: 'b', kind: 'service', label: 'x'.repeat(100), x: -50, y: 99999, db: 'graph', capacity: -3 },
					{ id: 'b', kind: 'cache', label: 'again', x: 1, y: 1 }
				],
				arrows: [
					{ from: 'b', to: 'a' },
					{ from: 'b', to: 'b' }
				]
			}
		});
		const d = readDesign(hostile);
		expect(d.steps).toEqual({ data: 'ok' });
		expect(d.diagram.boxes).toEqual([{ id: 'b', kind: 'service', label: 'x'.repeat(40), x: 0, y: 540 }]);
		expect(d.diagram.arrows).toEqual([]);
	});
	it('places new boxes where there is room', () => {
		let d = emptyDesign.diagram;
		for (let i = 0; i < 6; i++) d = addBox(d, 'service');
		const places = new Set(d.boxes.map((b) => `${b.x},${b.y}`));
		expect(places.size).toBe(6);
		expect(new Set(d.boxes.map((b) => b.id)).size).toBe(6);
	});
	it('keeps boxes on the canvas and arrows to boxes that exist', () => {
		let d = addBox(addBox(emptyDesign.diagram, 'client'), 'service');
		d = moveBox(d, 'b1', 5000, -20);
		expect(d.boxes[0]).toMatchObject({ x: 840, y: 0 });
		d = connect(connect(d, 'b1', 'b2'), 'b1', 'b2');
		expect(d.arrows).toHaveLength(1);
		expect(connect(d, 'b1', 'b1').arrows).toHaveLength(1);
		expect(disconnect(d, 0).arrows).toHaveLength(0);
		expect(removeBox(d, 'b2')).toEqual({ boxes: [d.boxes[0]], arrows: [] });
		expect(changeBox(d, 'b2', { db: 'graph' }).boxes[1]!.db).toBeUndefined();
	});
	it('says the diagram in words', () => {
		let d = addBox(addBox(emptyDesign.diagram, 'load_balancer'), 'database');
		d = changeBox(d, 'b2', { db: 'relational', capacity: 2000 });
		d = connect(d, 'b1', 'b2', 'SQL');
		expect(words(d)).toEqual(['Box "Load balancer" (Load balancer).', 'Box "Database" (Database, relational), 2000 requests a second.', 'Arrow from "Load balancer" to "Database": SQL.']);
		expect(words(emptyDesign.diagram)).toEqual(['The diagram is empty.']);
	});
	it('tells what a suggestion changes', () => {
		const before = connect(addBox(addBox(emptyDesign.diagram, 'client'), 'database'), 'b1', 'b2');
		let after = addBox(before, 'cache');
		after = changeBox(after, 'b2', { label: 'Links' });
		after = connect(disconnect(after, 0), 'b1', 'b3');
		const d = differ(before, after);
		expect(d.added.map((b) => b.kind)).toEqual(['cache']);
		expect(d.changed.map((c) => c.after.label)).toEqual(['Links']);
		expect(d.addedArrows).toEqual([{ from: 'b1', to: 'b3' }]);
		expect(d.removedArrows).toEqual([{ from: 'b1', to: 'b2' }]);
		expect(noDifference(differ(before, before))).toBe(true);
	});
	it('draws an arrow from edge to edge', () => {
		const a = { id: 'a', kind: 'client' as const, label: '', x: 0, y: 0 };
		const b = { id: 'b', kind: 'service' as const, label: '', x: 400, y: 0 };
		expect(curve(a, b).path.startsWith('M160.0 30.0')).toBe(true);
		expect(curve(a, b).path.endsWith('400.0 30.0')).toBe(true);
	});
	it('knows an empty design', () => {
		expect(isEmpty(emptyDesign)).toBe(true);
		expect(isEmpty({ steps: { api: ' ' }, diagram: { boxes: [], arrows: [] } })).toBe(true);
		expect(isEmpty({ steps: { api: 'x' }, diagram: { boxes: [], arrows: [] } })).toBe(false);
	});
});
