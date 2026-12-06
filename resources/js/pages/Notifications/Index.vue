<script setup lang="ts">
import { Head, Link, router } from '@inertiajs/vue3';

import Pagination from '../../components/Pagination.vue';
import AppLayout from '../../layouts/AppLayout.vue';
import type { AppNotification, Paginator } from '../../types';

defineProps<{ notifications: Paginator<AppNotification>; filters: { unread: boolean } }>();

const tones: Record<AppNotification['level'], string> = {
    info: 'bg-brand-soft text-brand',
    success: 'badge-success',
    warning: 'badge-warning',
    danger: 'bg-rose-500/10 text-rose-700 dark:text-rose-400',
};

const open = (notification: AppNotification) =>
    router.post(
        '/notifications/read',
        { id: notification.id },
        { preserveScroll: true, onSuccess: () => notification.url && router.visit(notification.url) },
    );

const remove = (notification: AppNotification) =>
    router.delete(`/notifications/${notification.uuid}`, { preserveScroll: true });

const tabs = [
    { label: 'All', unread: false },
    { label: 'Unread', unread: true },
];
</script>

<template>
    <AppLayout title="Notifications" :breadcrumbs="['Home', 'Notifications']">
        <Head title="Notifications" />

        <template #actions>
            <Link href="/profile/notifications" class="btn">Preferences</Link>
            <button class="btn" @click="router.post('/notifications/read', {}, { preserveScroll: true })">
                Mark all read
            </button>
        </template>

        <section class="panel max-w-4xl overflow-hidden">
            <div class="flex border-b border-line px-1">
                <Link
                    v-for="item in tabs"
                    :key="item.label"
                    :href="item.unread ? '/notifications?unread=1' : '/notifications'"
                    :class="
                        filters.unread === item.unread
                            ? 'border-brand text-brand'
                            : 'border-transparent text-muted hover:text-fg'
                    "
                    class="-mb-px border-b-2 px-3 py-2 text-[13px] font-medium"
                >
                    {{ item.label }}
                </Link>
            </div>

            <ul>
                <li
                    v-for="notification in notifications.data"
                    :key="notification.id"
                    :class="{ 'bg-brand-soft/30': !notification.read_at }"
                    class="group flex items-start gap-3 border-b border-line px-4 py-3 last:border-b-0"
                >
                    <span :class="tones[notification.level]" class="badge mt-0.5 shrink-0 uppercase">
                        {{ notification.level }}
                    </span>
                    <button class="min-w-0 flex-1 text-left" @click="open(notification)">
                        <span class="block text-[13px]" :class="{ 'font-semibold': !notification.read_at }">
                            {{ notification.title }}
                        </span>
                        <span class="block text-xs whitespace-pre-line text-muted">{{ notification.body }}</span>
                    </button>
                    <span class="shrink-0 text-right text-[11px] text-muted tabular-nums">
                        {{ $datetime(notification.created_at) }}
                    </span>
                    <button
                        class="shrink-0 rounded px-1 text-muted opacity-0 group-hover:opacity-100 hover:text-rose-600"
                        title="Delete"
                        @click="remove(notification)"
                    >
                        ×
                    </button>
                </li>
                <li v-if="!notifications.data.length" class="px-4 py-12 text-center text-xs text-muted">
                    {{ filters.unread ? 'No unread notifications.' : 'No notifications yet.' }}
                </li>
            </ul>

            <div v-if="notifications.last_page > 1" class="flex justify-end border-t border-line bg-subtle px-3 py-1.5">
                <Pagination :links="notifications.links" />
            </div>
        </section>
    </AppLayout>
</template>
