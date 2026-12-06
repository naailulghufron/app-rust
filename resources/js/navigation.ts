/** The app's menu, shared by the sidebar and the command palette. Grouped by task, like Microsoft 365 admin. */
export interface NavItem {
    label: string;
    href: string;
    icon: 'home' | 'chart' | 'users' | 'shield' | 'list' | 'archive' | 'settings' | 'star';
    permission: string | null;
    keywords?: string;
}

export interface NavSection {
    id: string;
    label: string;
    icon: NavItem['icon'];
    items: NavItem[];
}

export const navigation: NavSection[] = [
    {
        id: 'home',
        icon: 'home',
        label: 'Home',
        items: [
            {
                label: 'Dashboard',
                href: '/dashboard',
                icon: 'home',
                permission: 'dashboard.view',
                keywords: 'overview home',
            },
        ],
    },
    {
        id: 'reports',
        icon: 'chart',
        label: 'Reports',
        items: [
            {
                label: 'Analytics',
                href: '/analytics',
                icon: 'chart',
                permission: 'analytics.view',
                keywords: 'signups growth',
            },
        ],
    },
    {
        id: 'access',
        icon: 'users',
        label: 'Users & access',
        items: [
            { label: 'Users', href: '/users', icon: 'users', permission: 'users.view', keywords: 'accounts people' },
            {
                label: 'Roles & permissions',
                href: '/roles',
                icon: 'shield',
                permission: 'roles.view',
                keywords: 'rbac access',
            },
        ],
    },
    {
        id: 'monitoring',
        icon: 'list',
        label: 'Monitoring',
        items: [
            { label: 'Logs', href: '/logs', icon: 'list', permission: 'logs.view', keywords: 'audit activity events' },
            {
                label: 'System status',
                href: '/system/status',
                icon: 'chart',
                permission: 'settings.manage',
                keywords: 'health capacity ram memory disk storage cpu',
            },
        ],
    },
    {
        id: 'system',
        icon: 'settings',
        label: 'System',
        items: [
            {
                label: 'Backup & restore',
                href: '/backups',
                icon: 'archive',
                permission: 'backups.manage',
                keywords: 'database restore schedule',
            },
            {
                label: 'System settings',
                href: '/system',
                icon: 'settings',
                permission: 'settings.manage',
                keywords: 'timezone ldap active directory microsoft 365 sso security',
            },
        ],
    },
];

/** Extra jump targets for the command palette, beyond the menu. */
export const actions: NavItem[] = [
    { label: 'New user', href: '/users/create', icon: 'users', permission: 'users.create', keywords: 'create add' },
    { label: 'New role', href: '/roles/create', icon: 'shield', permission: 'roles.create', keywords: 'create add' },
    {
        label: 'Log sources & API keys',
        href: '/logs/sources',
        icon: 'list',
        permission: 'logs.manage',
        keywords: 'collector',
    },
    {
        label: 'Time zone & formats',
        href: '/system/general',
        icon: 'settings',
        permission: 'settings.manage',
        keywords: 'date number currency',
    },
    {
        label: 'Security policy',
        href: '/system/security',
        icon: 'settings',
        permission: 'settings.manage',
        keywords: 'lockout retention',
    },
    {
        label: 'Microsoft 365 sign-in',
        href: '/system/microsoft',
        icon: 'settings',
        permission: 'settings.manage',
        keywords: 'sso entra azure',
    },
    {
        label: 'Active Directory sign-in',
        href: '/system/ldap',
        icon: 'settings',
        permission: 'settings.manage',
        keywords: 'ldap ad directory',
    },
    {
        label: 'Access restrictions',
        href: '/system/access',
        icon: 'shield',
        permission: 'settings.manage',
        keywords: 'ip allow block whitelist blacklist freeze maintenance',
    },
    { label: 'Notifications', href: '/notifications', icon: 'list', permission: null, keywords: 'alerts bell inbox' },
    {
        label: 'Email (SMTP) settings',
        href: '/system/mail',
        icon: 'settings',
        permission: 'settings.manage',
        keywords: 'smtp mail notifications',
    },
    { label: 'My account', href: '/profile', icon: 'users', permission: null, keywords: 'profile name email' },
    {
        label: 'Change password',
        href: '/profile/security',
        icon: 'shield',
        permission: null,
        keywords: 'security sign-in',
    },
];
