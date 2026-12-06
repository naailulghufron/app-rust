export interface User {
    id: number;
    uuid: string;
    name: string;
    email: string;
    email_verified_at: string | null;
    created_at: string;
    updated_at: string;
    is_active: boolean;
    must_change_password: boolean;
    locked_until: string | null;
    last_login_at: string | null;
    last_login_ip: string | null;
    password_changed_at: string | null;
    auth_source: string;
    avatar?: string | null;
    roles?: Role[];
}

export interface Permission {
    id: number;
    name: string;
    description: string | null;
}

export interface Role {
    id: number;
    uuid: string;
    name: string;
    description: string | null;
    permissions_count?: number;
    users_count?: number;
}

export interface AppSettings {
    appName: string;
    companyName: string;
    timezone: string;
    dateFormat: string;
    time24h: boolean;
    weekStart: number;
    numberLocale: string;
    currency: string;
}

export interface AppNotification {
    id: number;
    uuid: string;
    kind: string;
    level: 'info' | 'success' | 'warning' | 'danger';
    title: string;
    body: string;
    url: string | null;
    read_at: string | null;
    created_at: string;
}

export interface SharedProps {
    name: string;
    settings: AppSettings;
    notifications: { unread: number; recent: AppNotification[] };
    favorites: { id: number; url: string; title: string }[];
    auth: { user: User | null; roles: string[]; permissions: string[] };
    status: string | null;
    [key: string]: unknown;
}

export interface PaginationLink {
    url: string | null;
    label: string;
    active: boolean;
}

export interface Paginator<T> {
    data: T[];
    links: PaginationLink[];
    current_page: number;
    last_page: number;
    from: number | null;
    to: number | null;
    total: number;
}

export type IconName =
    | 'home'
    | 'users'
    | 'chart'
    | 'settings'
    | 'logout'
    | 'menu'
    | 'search'
    | 'check'
    | 'sparkle'
    | 'up'
    | 'shield'
    | 'plus'
    | 'trash'
    | 'edit'
    | 'down'
    | 'list'
    | 'archive'
    | 'save'
    | 'print'
    | 'attach'
    | 'approve'
    | 'more'
    | 'close'
    | 'back'
    | 'history'
    | 'star';

export type DrawerTab = 'files' | 'comments' | 'history';

export interface DockMenuItem {
    label: string;
    href?: string;
    onClick?: () => void;
    danger?: boolean;
}

export interface DockAction {
    key: string;
    label: string;
    icon: IconName;
    /** `primary` sits on top, `danger` at the bottom, everything else in groups between. */
    tone?: 'primary' | 'default' | 'danger';
    /** Actions with the same group are drawn together; a divider separates groups. */
    group?: string;
    href?: string;
    onClick?: () => void;
    menu?: DockMenuItem[];
    disabled?: boolean;
    busy?: boolean;
    /** Shows a dot, e.g. unsaved changes on Save. */
    badge?: boolean;
    /** `mod+s` runs the action on Ctrl+S / ⌘S. */
    shortcut?: 'mod+s' | 'mod+p';
}
