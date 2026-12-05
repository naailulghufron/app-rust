<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import { computed, ref } from 'vue';

import Icon from '../components/Icon.vue';
import Toast from '../components/Toast.vue';
import { usePermissions } from '../composables/usePermissions';
import type { SharedProps } from '../types';

defineProps<{ title: string; breadcrumbs?: string[] }>();

const page = usePage<SharedProps>();
const user = computed(() => page.props.auth.user);
const sidebarOpen = ref(false);

const { can } = usePermissions();

const sections = computed(() =>
    (
        [
            {
                label: 'Overview',
                items: [
                    { label: 'Dashboard', href: '/dashboard', icon: 'home', permission: 'dashboard.view' },
                    { label: 'Analytics', href: '/analytics', icon: 'chart', permission: 'analytics.view' },
                ],
            },
            {
                label: 'Monitoring',
                items: [{ label: 'Logs', href: '/logs', icon: 'list', permission: 'logs.view' }],
            },
            {
                label: 'Administration',
                items: [
                    { label: 'Users', href: '/users', icon: 'users', permission: 'users.view' },
                    { label: 'Roles', href: '/roles', icon: 'shield', permission: 'roles.view' },
                    { label: 'Backups', href: '/backups', icon: 'archive', permission: 'backups.manage' },
                    { label: 'Settings', href: '/settings', icon: 'settings', permission: null },
                ],
            },
        ] as const
    )
        .map((section) => ({
            ...section,
            items: section.items.filter((item) => !item.permission || can(item.permission)),
        }))
        .filter((section) => section.items.length),
);

const isActive = (href: string) => page.url.startsWith(href);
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

            <div class="relative hidden max-w-sm flex-1 md:block">
                <Icon name="search" class="absolute top-1/2 left-2.5 size-3.5 -translate-y-1/2 text-white/40" />
                <input
                    type="search"
                    placeholder="Search…"
                    class="h-7 w-full rounded border border-white/10 bg-white/5 pr-2 pl-8 text-xs text-white outline-none placeholder:text-white/40 focus:border-white/30 focus:bg-white/10"
                />
            </div>

            <div v-if="user" class="ml-auto flex items-center gap-2">
                <div class="hidden text-right leading-tight sm:block">
                    <div class="text-xs font-medium">{{ user.name }}</div>
                    <div class="text-[11px] text-white/50">{{ user.email }}</div>
                </div>
                <span class="avatar size-7 text-[11px]">{{ initials(user.name) }}</span>
                <Link
                    href="/logout"
                    method="post"
                    as="button"
                    title="Log out"
                    class="rounded p-1.5 text-white/60 hover:bg-white/10 hover:text-white"
                >
                    <Icon name="logout" class="size-4" />
                </Link>
            </div>
        </header>

        <div class="flex min-h-0 flex-1">
            <div
                v-if="sidebarOpen"
                class="fixed inset-0 top-11 z-30 bg-black/30 lg:hidden"
                @click="sidebarOpen = false"
            />

            <aside
                :class="sidebarOpen ? 'translate-x-0' : '-translate-x-full'"
                class="fixed top-11 bottom-0 z-40 w-52 shrink-0 overflow-y-auto border-r border-line bg-surface py-2 transition-transform lg:static lg:translate-x-0"
            >
                <nav v-for="section in sections" :key="section.label" class="mb-2">
                    <div class="px-4 pt-2 pb-1 text-[10.5px] font-semibold tracking-wider text-muted uppercase">
                        {{ section.label }}
                    </div>
                    <Link
                        v-for="item in section.items"
                        :key="item.href"
                        :href="item.href"
                        :class="
                            isActive(item.href)
                                ? 'border-brand bg-brand-soft font-medium text-brand'
                                : 'border-transparent text-fg/80 hover:bg-subtle hover:text-fg'
                        "
                        class="flex h-8 items-center gap-2.5 border-l-2 px-4 text-[13px] whitespace-nowrap transition-colors"
                    >
                        <Icon :name="item.icon" class="size-4 opacity-80" />
                        {{ item.label }}
                    </Link>
                </nav>
            </aside>

            <main class="min-w-0 flex-1 overflow-y-auto">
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

                <div class="p-5">
                    <slot />
                </div>
                <Toast />
            </main>
        </div>
    </div>
</template>
