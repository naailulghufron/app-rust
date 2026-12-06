<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import { computed, ref, watch } from 'vue';

import CommandPalette from '../components/CommandPalette.vue';
import NotificationBell from '../components/NotificationBell.vue';
import Icon from '../components/Icon.vue';
import MenuFlyout from '../components/MenuFlyout.vue';
import Toast from '../components/Toast.vue';
import WorkspaceTabs from '../components/WorkspaceTabs.vue';
import { trackPage } from '../composables/useWorkspaceTabs';
import { usePermissions } from '../composables/usePermissions';
import { actions, navigation } from '../navigation';
import type { SharedProps } from '../types';

const props = defineProps<{ title: string; breadcrumbs?: string[] }>();

const page = usePage<SharedProps>();
const user = computed(() => page.props.auth.user);
const sidebarOpen = ref(false);
const menuOpen = ref(false);
const paletteOpen = ref(false);

const { can } = usePermissions();

/** Per-viewer layout preferences; storage may be unavailable, so the layout works without it. */
function remembered<T>(key: string, fallback: T) {
    const state = ref<T>(fallback);
    try {
        const saved = localStorage.getItem(key);
        if (saved !== null) state.value = JSON.parse(saved) as T;
    } catch {
        // Private mode or blocked storage: keep the default.
    }
    watch(
        state,
        (value) => {
            try {
                localStorage.setItem(key, JSON.stringify(value));
            } catch {
                // Ignore: the preference just won't persist.
            }
        },
        { deep: true },
    );
    return state;
}

const collapsed = remembered('nav.collapsed', false);
const closedGroups = remembered<string[]>('nav.closed', []);

const sections = computed(() => [...favoriteSection.value, ...allowedSections.value]);

const favoriteSection = computed(() =>
    page.props.favorites?.length
        ? [
              {
                  id: 'favorites',
                  label: 'Favorites',
                  icon: 'star' as const,
                  items: page.props.favorites.map((favorite) => ({
                      label: favorite.title,
                      href: favorite.url,
                      icon: 'star' as const,
                      permission: null,
                  })),
              },
          ]
        : [],
);

const allowedSections = computed(() =>
    navigation
        .map((section) => ({
            ...section,
            items: section.items.filter((item) => !item.permission || can(item.permission)),
        }))
        .filter((section) => section.items.length),
);

const flyout = ref<string | null>(null);
const flyoutSection = computed(() => sections.value.find((section) => section.id === flyout.value) ?? null);
const flyoutActions = computed(() => {
    const section = flyoutSection.value;
    if (!section) return [];
    return actions.filter(
        (action) =>
            (!action.permission || can(action.permission)) &&
            section.items.some((item) => action.href === item.href || action.href.startsWith(`${item.href}/`)),
    );
});
const sectionActive = (id: string) =>
    sections.value.find((section) => section.id === id)?.items.some((item) => isActive(item.href)) ?? false;

watch(
    () => page.url,
    () => (flyout.value = null),
);

// Every page using this layout becomes (or updates) a workspace tab.
watch(
    () => [page.url, props.title] as const,
    ([url, title]) => trackPage(url, title),
    { immediate: true },
);

const isActive = (href: string) =>
    page.url === href || page.url.startsWith(`${href}/`) || page.url.startsWith(`${href}?`);
const isOpen = (id: string) => !closedGroups.value.includes(id);
const toggleGroup = (id: string) => {
    closedGroups.value = isOpen(id) ? [...closedGroups.value, id] : closedGroups.value.filter((group) => group !== id);
};

const initials = (name: string) =>
    name
        .split(' ')
        .map((part) => part[0])
        .slice(0, 2)
        .join('')
        .toUpperCase();
</script>

<template>
    <div class="flex h-screen flex-col">
        <header class="flex h-11 shrink-0 items-center gap-3 bg-shell px-3 text-white">
            <button class="rounded p-1 text-white/70 hover:bg-white/10 lg:hidden" @click="sidebarOpen = !sidebarOpen">
                <Icon name="menu" class="size-4" />
            </button>
            <Link href="/dashboard" class="flex items-center gap-2 pr-4">
                <span class="flex size-6 items-center justify-center rounded-sm bg-brand text-[11px] font-bold">
                    {{ page.props.name.charAt(0) }}
                </span>
                <span class="text-[13px] font-semibold tracking-tight">{{ page.props.name }}</span>
            </Link>

            <button
                class="hidden h-7 max-w-sm flex-1 items-center gap-2 rounded border border-white/10 bg-white/5 px-2.5 text-xs text-white/50 hover:bg-white/10 md:flex"
                @click="paletteOpen = true"
            >
                <Icon name="search" class="size-3.5" />
                <span class="flex-1 text-left">Search pages and actions…</span>
                <kbd class="rounded border border-white/15 px-1 text-[10px]">Ctrl K</kbd>
            </button>

            <div class="ml-auto flex items-center gap-1">
                <button
                    class="rounded p-1.5 text-white/70 hover:bg-white/10 md:hidden"
                    title="Search"
                    @click="paletteOpen = true"
                >
                    <Icon name="search" class="size-4" />
                </button>
                <NotificationBell />
            </div>

            <div v-if="user" class="relative">
                <button
                    class="flex items-center gap-2 rounded px-1.5 py-1 hover:bg-white/10"
                    :aria-expanded="menuOpen"
                    @click="menuOpen = !menuOpen"
                >
                    <div class="hidden text-right leading-tight sm:block">
                        <div class="text-xs font-medium">{{ user.name }}</div>
                        <div class="text-[11px] text-white/50">{{ user.email }}</div>
                    </div>
                    <span class="avatar size-7 text-[11px]">{{ initials(user.name) }}</span>
                    <Icon name="down" class="size-3 text-white/50" />
                </button>

                <div v-if="menuOpen" class="fixed inset-0 z-40" @click="menuOpen = false" />
                <div
                    v-if="menuOpen"
                    class="absolute right-0 z-50 mt-1 w-56 overflow-hidden rounded border border-line bg-surface py-1 text-[13px] text-fg shadow-lg"
                    @click="menuOpen = false"
                >
                    <div class="border-b border-line px-3 py-2">
                        <div class="truncate font-medium">{{ user.name }}</div>
                        <div class="truncate text-[11px] text-muted">{{ user.email }}</div>
                    </div>
                    <Link href="/profile" class="flex items-center gap-2 px-3 py-1.5 hover:bg-subtle">
                        <Icon name="users" class="size-4 text-muted" />My account
                    </Link>
                    <Link href="/profile/security" class="flex items-center gap-2 px-3 py-1.5 hover:bg-subtle">
                        <Icon name="shield" class="size-4 text-muted" />Security &amp; sign-in
                    </Link>
                    <Link
                        href="/logout"
                        method="post"
                        as="button"
                        class="flex w-full items-center gap-2 border-t border-line px-3 py-1.5 text-left hover:bg-subtle"
                    >
                        <Icon name="logout" class="size-4 text-muted" />Log out
                    </Link>
                </div>
            </div>
        </header>

        <div class="flex min-h-0 flex-1">
            <div
                v-if="sidebarOpen"
                class="fixed inset-0 top-11 z-30 bg-black/30 lg:hidden"
                @click="sidebarOpen = false"
            />

            <aside
                :class="[
                    sidebarOpen ? 'translate-x-0' : '-translate-x-full',
                    collapsed ? 'lg:w-14 lg:border-r-0 lg:bg-shell' : 'lg:w-56',
                ]"
                class="fixed top-11 bottom-0 z-40 flex w-56 shrink-0 flex-col border-r border-line bg-surface transition-[transform,width] lg:static lg:translate-x-0"
            >
                <nav v-if="collapsed" class="hidden flex-1 flex-col items-center gap-1 overflow-y-auto py-2 lg:flex">
                    <button
                        v-for="section in sections"
                        :key="section.id"
                        :title="section.label"
                        :aria-expanded="flyout === section.id"
                        :class="
                            flyout === section.id || sectionActive(section.id)
                                ? 'bg-white/15 text-white'
                                : 'text-white/60 hover:bg-white/10 hover:text-white'
                        "
                        class="relative flex size-10 items-center justify-center rounded transition-colors"
                        @click="flyout = flyout === section.id ? null : section.id"
                    >
                        <span
                            v-if="sectionActive(section.id)"
                            class="absolute top-2 bottom-2 -left-2 w-0.5 rounded-full bg-rose-400"
                        />
                        <Icon :name="section.icon" class="size-5" />
                    </button>
                </nav>

                <nav :class="{ 'lg:hidden': collapsed }" class="flex-1 overflow-y-auto py-2">
                    <div v-for="section in sections" :key="section.id" class="mb-1">
                        <button
                            v-if="!collapsed"
                            class="flex w-full items-center justify-between px-4 pt-2 pb-1 text-[10.5px] font-semibold tracking-wider text-muted uppercase hover:text-fg"
                            :aria-expanded="isOpen(section.id)"
                            @click="toggleGroup(section.id)"
                        >
                            {{ section.label }}
                            <Icon :name="isOpen(section.id) ? 'down' : 'up'" class="size-3" />
                        </button>
                        <div v-else class="mx-3 my-1.5 border-t border-line" />

                        <template v-if="collapsed || isOpen(section.id)">
                            <Link
                                v-for="item in section.items"
                                :key="item.href"
                                :href="item.href"
                                :title="collapsed ? item.label : undefined"
                                :class="[
                                    isActive(item.href)
                                        ? 'border-brand bg-brand-soft font-medium text-brand'
                                        : 'border-transparent text-fg/80 hover:bg-subtle hover:text-fg',
                                    collapsed ? 'lg:justify-center lg:px-0' : '',
                                ]"
                                class="flex h-8 items-center gap-2.5 border-l-2 px-4 text-[13px] whitespace-nowrap transition-colors"
                            >
                                <Icon :name="item.icon" class="size-4 shrink-0 opacity-80" />
                                <span :class="{ 'lg:hidden': collapsed }">{{ item.label }}</span>
                            </Link>
                        </template>
                    </div>
                </nav>

                <button
                    class="hidden h-9 items-center gap-2 border-t border-line px-4 text-xs text-muted hover:bg-subtle hover:text-fg lg:flex"
                    :class="{
                        'justify-center border-white/10 px-0 text-white/60 hover:bg-white/10 hover:text-white':
                            collapsed,
                    }"
                    :title="collapsed ? 'Expand menu' : 'Collapse menu'"
                    @click="collapsed = !collapsed"
                >
                    <Icon name="menu" class="size-4" />
                    <span v-if="!collapsed">Collapse menu</span>
                </button>
            </aside>

            <MenuFlyout
                v-if="collapsed && flyoutSection"
                :section="flyoutSection"
                :actions="flyoutActions"
                @close="flyout = null"
            />

            <main class="min-w-0 flex-1 overflow-y-auto">
                <WorkspaceTabs />
                <div class="border-b border-line bg-surface px-5 py-2.5">
                    <div v-if="breadcrumbs" class="mb-0.5 flex items-center gap-1 text-[11px] text-muted">
                        <template v-for="(crumb, index) in breadcrumbs" :key="crumb">
                            <span v-if="index" class="opacity-50">/</span>
                            <span>{{ crumb }}</span>
                        </template>
                    </div>
                    <div class="flex min-h-7 flex-wrap items-center justify-between gap-2">
                        <h1 class="text-[17px] font-semibold tracking-tight">{{ title }}</h1>
                        <div class="flex items-center gap-1.5"><slot name="actions" /></div>
                    </div>
                </div>

                <div class="flex items-start gap-4 p-5 max-lg:pb-20">
                    <div class="min-w-0 flex-1"><slot /></div>
                    <slot name="dock" />
                </div>
                <Toast />
                <CommandPalette v-model:open="paletteOpen" />
            </main>
        </div>
    </div>
</template>
