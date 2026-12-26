// The pages of the administration, in the order of its navigation.

export type AdminPage = { href: string; label: string; waiting?: 'pictures' | 'reports' };

export const groups: { title?: string; pages: AdminPage[] }[] = [
	{
		pages: [
			{ href: '/admin', label: 'Overview' },
			{ href: '/admin/accounts', label: 'Accounts' },
			{ href: '/admin/idp', label: 'Identity service' },
			{ href: '/admin/practice', label: 'Practice' }
		]
	},
	{
		title: 'Tutor',
		pages: [
			{ href: '/admin/tutor', label: 'Usage and limits' },
			{ href: '/admin/tutor/functions', label: 'Functions' },
			{ href: '/admin/tutor/models', label: 'Models' },
			{ href: '/admin/tutor/pictures', label: 'Pictures', waiting: 'pictures' },
			{ href: '/admin/tutor/reports', label: 'Reports', waiting: 'reports' }
		]
	}
];

const moved: Record<string, string> = { '/accounts': '/admin/accounts', '/tutor': '/admin/tutor' };

/** Where a page of the administration is now that used to be elsewhere. */
export const movedTo = (path: string): string | undefined => (Object.hasOwn(moved, path) ? moved[path] : undefined);

export const isAdminPath = (path: string) => path === '/admin' || path.startsWith('/admin/');
