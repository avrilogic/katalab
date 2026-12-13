/** The themes of src/themes.css, in the order the picker shows them. */
export const themes = [
	{ id: 'zinc', name: 'Zinc' },
	{ id: 'petrol', name: 'Petrol' },
	{ id: 'violet', name: 'Violet' },
	{ id: 'forest', name: 'Forest' },
	{ id: 'tabletop', name: 'Tabletop' },
	{ id: 'blue', name: 'Blue' }
] as const;

/** What a new visitor sees. src/app.html names it too, for the first paint. */
export const defaultTheme = 'petrol';
