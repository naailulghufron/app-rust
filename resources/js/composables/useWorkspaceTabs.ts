import { router } from '@inertiajs/vue3';
import { reactive, watch } from 'vue';

import { actions, navigation } from '../navigation';

/**
 * Two levels of tabs, like desktop ERPs: one tab per module (`/users`), and inside it one tab per
 * opened page (`/users/5/edit`). Kept in sessionStorage, so each browser tab has its own set.
 */
export interface PageTab {
    path: string;
    url: string;
    label: string;
}

export interface ModuleTab {
    key: string;
    label: string;
    icon: string;
    url: string;
    pinned?: boolean;
    pages: PageTab[];
}

const STORAGE_KEY = 'workspace.tabs';
const HOME = '/dashboard';
const MAX_MODULES = 12;
const MAX_PAGES = 10;

const state = reactive<{ modules: ModuleTab[]; active: string }>(load());

function load(): { modules: ModuleTab[]; active: string } {
    try {
        const saved = sessionStorage.getItem(STORAGE_KEY);
        if (saved) return JSON.parse(saved);
    } catch {
        // Storage blocked: start with an empty workspace.
    }
    return { modules: [], active: HOME };
}

watch(state, (value) => {
    try {
        sessionStorage.setItem(STORAGE_KEY, JSON.stringify(value));
    } catch {
        // Ignore: tabs just won't survive a reload.
    }
});

const pathOf = (url: string) => url.split('?')[0].replace(/\/+$/, '') || '/';
const moduleKey = (path: string) => `/${path.split('/')[1] ?? ''}`;

function moduleInfo(key: string, fallback: string) {
    for (const section of navigation) {
        const item = section.items.find((entry) => entry.href === key);
        if (item) return { label: item.label, icon: item.icon };
    }
    if (key === '/profile') return { label: 'My account', icon: 'users' };
    if (key === '/notifications') return { label: 'Notifications', icon: 'list' };
    return { label: fallback, icon: 'list' };
}

/** Pages reached from the menu are sections of their module, not opened records, so they get no sub-tab. */
const menuPaths = new Set([...navigation.flatMap((section) => section.items), ...actions].map((item) => item.href));

/** Records the page now on screen; called by the layout whenever the URL or title changes. */
export function trackPage(url: string, title: string) {
    const path = pathOf(url);
    const key = moduleKey(path);
    let module = state.modules.find((entry) => entry.key === key);

    if (!module) {
        module = { key, ...moduleInfo(key, title), url, pages: [] };
        state.modules.push(module);
        const closable = state.modules.filter((entry) => entry.key !== HOME && !entry.pinned);
        if (closable.length > MAX_MODULES) closeModule(closable[0].key, false);
    }

    module.url = url;
    module.icon ??= moduleInfo(key, title).icon;
    state.active = key;

    // Leftover sub-tabs from before menu pages were excluded.
    module.pages = module.pages.filter((entry) => !menuPaths.has(entry.path));

    if (path !== key && !menuPaths.has(path) && title !== module.label) {
        const page = module.pages.find((entry) => entry.path === path);
        if (page) {
            page.url = url;
            page.label = title;
        } else {
            module.pages.push({ path, url, label: title });
            if (module.pages.length > MAX_PAGES) module.pages.shift();
        }
    }
}

export function closeModule(key: string, navigate = true) {
    const index = state.modules.findIndex((entry) => entry.key === key);
    if (index === -1 || key === HOME || state.modules[index].pinned) return;

    state.modules.splice(index, 1);
    if (navigate && state.active === key) {
        const next = state.modules[index] ?? state.modules[index - 1];
        router.visit(next?.url ?? HOME);
    }
}

export function closePage(moduleKeyValue: string, path: string, currentPath: string) {
    const module = state.modules.find((entry) => entry.key === moduleKeyValue);
    if (!module) return;

    const index = module.pages.findIndex((entry) => entry.path === path);
    if (index === -1) return;

    module.pages.splice(index, 1);
    if (pathOf(currentPath) === path) {
        const next = module.pages[index] ?? module.pages[index - 1];
        router.visit(next?.url ?? module.key);
    }
}

/** Keeps Home, pinned tabs and (optionally) one more; goes Home if the current tab was closed. */
function keepOnly(keep?: string) {
    state.modules = state.modules.filter((entry) => entry.key === HOME || entry.pinned || entry.key === keep);
    if (!state.modules.some((entry) => entry.key === state.active)) router.visit(HOME);
}

export const closeOthers = (key: string) => keepOnly(key);
export const closeAll = () => keepOnly();

export function closeToRight(key: string) {
    const index = state.modules.findIndex((entry) => entry.key === key);
    const keep = new Set(state.modules.slice(0, index + 1).map((entry) => entry.key));
    state.modules = state.modules.filter((entry) => keep.has(entry.key) || entry.key === HOME || entry.pinned);
    if (!state.modules.some((entry) => entry.key === state.active)) router.visit(state.modules[index]?.url ?? HOME);
}

/** Pinned tabs move to the front, show only their icon and survive "close all". */
export function togglePin(key: string) {
    const module = state.modules.find((entry) => entry.key === key);
    if (!module || key === HOME) return;
    module.pinned = !module.pinned;

    const home = state.modules.filter((entry) => entry.key === HOME);
    const pinned = state.modules.filter((entry) => entry.key !== HOME && entry.pinned);
    const rest = state.modules.filter((entry) => entry.key !== HOME && !entry.pinned);
    state.modules = [...home, ...pinned, ...rest];
}

export function useWorkspaceTabs() {
    return { state, pathOf, moduleKey, home: HOME };
}
