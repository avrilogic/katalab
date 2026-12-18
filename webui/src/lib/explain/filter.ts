// The filters of /explained: by language, by topic (an area of the concept
// map or one concept of it) and by level. Pure; the topics come from the
// backend (docu/practice.md).
import { languages, levels, type Explainer, type Language, type Level } from './explainers.js';

export interface Filter {
	language?: Language;
	level?: Level;
	area?: string;
	/** A concept; stands for its area too. */
	tag?: string;
}
export interface Topics {
	areas: { id: string; name: string }[];
	concepts: { id: string; name: string; area: string }[];
	/** The concepts of each explainer, the main one first. */
	of: Map<string, string[]>;
}

/** The filter that an address names. What it does not know, it leaves out. */
export function filterOf(params: Pick<URLSearchParams, 'get'>): Filter {
	const [language, level] = [params.get('language'), params.get('level')];
	return {
		language: languages.find((l) => l.id === language)?.id,
		level: levels.find((l) => l.id === level)?.id,
		area: params.get('area') || undefined,
		tag: params.get('tag') || undefined
	};
}

/** The filter without an area or a concept that does not exist; a concept brings its area along. */
export function known(f: Filter, topics: Topics): Filter {
	const tag = topics.concepts.find((c) => c.id === f.tag);
	return { ...f, tag: tag?.id, area: tag?.area ?? topics.areas.find((a) => a.id === f.area)?.id };
}

/** The explainers that pass every part of a filter, in their order. */
export function passing(list: Explainer[], f: Filter, topics: Topics): Explainer[] {
	const areaOf = new Map(topics.concepts.map((c) => [c.id, c.area]));
	return list.filter((e) => {
		const tags = topics.of.get(e.id) ?? [];
		return (
			(!f.language || e.languages.includes(f.language)) &&
			(!f.level || e.level === f.level) &&
			(f.tag ? tags.includes(f.tag) : !f.area || tags.some((t) => areaOf.get(t) === f.area))
		);
	});
}

/** The address of the overview with a filter. */
export function addressOf(f: Filter): string {
	const params = new URLSearchParams();
	if (f.language) params.set('language', f.language);
	if (f.tag) params.set('tag', f.tag);
	else if (f.area) params.set('area', f.area);
	if (f.level) params.set('level', f.level);
	const text = params.toString();
	return '/explained' + (text && `?${text}`);
}
