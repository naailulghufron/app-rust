<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import { computed } from 'vue';

import Avatar from '../components/Avatar.vue';
import Icon from '../components/Icon.vue';
import type { SharedProps } from '../types';
import AppLayout from './AppLayout.vue';

defineProps<{ section: string }>();

const page = usePage<SharedProps>();
const user = computed(() => page.props.auth.user);

const tabs = [
    { label: 'Personal info', href: '/profile', hint: 'Name and email', icon: 'users' },
    { label: 'Security & sign-in', href: '/profile/security', hint: 'Password and recent activity', icon: 'shield' },
    { label: 'Notifications', href: '/profile/notifications', hint: 'What you get by email', icon: 'list' },
] as const;

const sources: Record<string, string> = {
    local: 'Password',
    ldap: 'Company directory',
    microsoft: 'Microsoft 365',
};

const isActive = (href: string) => page.url.split('?')[0] === href;
</script>

<template>
    <AppLayout title="My account" :breadcrumbs="['Home', 'My account', section]">
        <div class="flex max-w-5xl flex-col gap-3 md:flex-row">
            <aside class="flex shrink-0 flex-col gap-3 md:w-60">
                <div v-if="user" class="panel flex flex-col items-center gap-2 px-3 py-4 text-center">
                    <Avatar :user="user" class="size-14 text-xl" />
                    <div class="min-w-0">
                        <div class="truncate text-[14px] font-semibold">{{ user.name }}</div>
                        <div class="truncate text-xs text-muted">{{ user.email }}</div>
                    </div>
                    <div class="flex flex-wrap justify-center gap-1">
                        <span v-for="role in page.props.auth.roles" :key="role" class="badge bg-brand-soft text-brand">
                            {{ role }}
                        </span>
                    </div>
                    <div class="text-[11px] text-muted">
                        Signs in with {{ sources[user.auth_source] ?? user.auth_source }}
                    </div>
                </div>

                <nav class="panel flex flex-row overflow-hidden md:flex-col">
                    <Link
                        v-for="tab in tabs"
                        :key="tab.href"
                        :href="tab.href"
                        :class="
                            isActive(tab.href)
                                ? 'border-brand bg-brand-soft text-brand'
                                : 'border-transparent hover:bg-subtle'
                        "
                        class="flex items-center gap-2.5 border-l-2 px-3 py-2"
                    >
                        <Icon :name="tab.icon" class="size-4 shrink-0 opacity-80" />
                        <span class="flex flex-col">
                            <span class="text-[13px] font-medium">{{ tab.label }}</span>
                            <span class="hidden text-[11px] text-muted md:block">{{ tab.hint }}</span>
                        </span>
                    </Link>
                </nav>
            </aside>

            <div class="flex min-w-0 flex-1 flex-col gap-3">
                <slot />
            </div>
        </div>
    </AppLayout>
</template>
