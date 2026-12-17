// What the concept pages and the map share (specs/008-for-you). Pure; the
// levels themselves come from the backend.
import { Certainty, ConceptStep, type ConceptLevel } from '#lib/gen/katalab/v1/practice_pb.js';
import { explainers, type Explainer } from '#lib/explain/explainers.js';
import type { Area, Concept, Course, Summary } from '#lib/learn/learn.svelte.js';

export const stepWords: Record<ConceptStep, string> = {
	[ConceptStep.UNSPECIFIED]: 'not practised yet',
	[ConceptStep.NEW]: 'new',
	[ConceptStep.LEARNING]: 'learning',
	[ConceptStep.SOLID]: 'solid',
	[ConceptStep.MASTERED]: 'mastered'
};

export const certaintyWords: Record<Certainty, string> = {
	[Certainty.UNSPECIFIED]: '',
	[Certainty.LOW]: 'not sure yet',
	[Certainty.MEDIUM]: 'fairly sure',
	[Certainty.HIGH]: 'sure'
};

/** The areas with their concepts in order; an area without concepts is left out. */
export function grouped(areas: Area[], concepts: Concept[]): { area: Area; concepts: Concept[] }[] {
	return areas.map((area) => ({ area, concepts: concepts.filter((c) => c.area === area.id) })).filter((g) => g.concepts.length > 0);
}

export interface Tagged {
	exercise: Summary;
	/** The concept is the main one of the exercise. */
	main: boolean;
}

/** The exercises of each course that train a concept, in the order of the course. */
export function exercisesOf(concept: string, courses: Course[]): { course: Course; exercises: Tagged[] }[] {
	return courses
		.map((course) => ({
			course,
			exercises: course.all.filter((e) => e.concepts.includes(concept)).map((e) => ({ exercise: e, main: e.concepts[0] === concept }))
		}))
		.filter((c) => c.exercises.length > 0);
}

/** The explainers that name a concept, those about it first. tags come from the backend. */
export function explainersAbout(concept: string, tags: Map<string, string[]>, list: Explainer[] = explainers): Explainer[] {
	const named = list.filter((e) => tags.get(e.id)?.includes(concept));
	return [...named.filter((e) => tags.get(e.id)![0] === concept), ...named.filter((e) => tags.get(e.id)![0] !== concept)];
}

/** The level of each concept, by id. */
export function levelsById(levels: ConceptLevel[]): Map<string, ConceptLevel> {
	return new Map(levels.map((l) => [l.conceptId, l]));
}
