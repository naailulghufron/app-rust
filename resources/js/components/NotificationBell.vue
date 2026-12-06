<script setup lang="ts">
import { Link, router, usePage } from '@inertiajs/vue3';
import { computed, onBeforeUnmount, onMounted, ref } from 'vue';

import { formatDateTime } from '../lib/datetime';
import { echo } from '../lib/echo';
import type { AppNotification, SharedProps } from '../types';
import Icon from './Icon.vue';

const page = usePage<SharedProps>();
const open = ref(false);
const unread = computed(() => page.props.notifications?.unread ?? 0);
const recent = computed(() => page.props.notifications?.recent ?? []);

const tones: Record<AppNotification['level'], string> = {
    info: 'bg-brand',
    success: 'bg-emerald-500',
    warning: 'bg-amber-500',
    danger: 'bg-rose-500',
};

function openNotification(notification: AppNotification) {
    open.value = false;
    router.post(
        '/notifications/read',
        { id: notification.id },
        {
            preserveScroll: true,
            onSuccess: () => notification.url && router.visit(notification.url),
        },
    );
}

// New notifications arrive over the socket; refresh the badge and list without a page visit.
let channel: string | null = null;
onMounted(() => {
    const userId = page.props.auth?.user?.id;
    const connection = echo();
    if (!userId || !connection) return;

    channel = `users.${userId}`;
    connection.private(channel).listen('.notification.created', (notification: AppNotification) => {
        router.reload({ only: ['notifications'] });
        window.dispatchEvent(new CustomEvent('app:toast', { detail: notification.title }));
    });
});
onBeforeUnmount(() => channel && echo()?.leave(channel));

const markAllRead = () => router.post('/notifications/read', {}, { preserveScroll: true });
</script>

<template>
    <div class="relative">
        <button
            class="relative rounded p-1.5 text-white/70 hover:bg-white/10 hover:text-white"
            :title="unread ? `${unread} unread notifications` : 'Notifications'"
            :aria-expanded="open"
            @click="open = !open"
        >
            <svg
                viewBox="0 0 24 24"
                class="size-4"
                fill="none"
                stroke="currentColor"
                stroke-width="1.8"
                stroke-linecap="round"
            >
                <path d="M6 8a6 6 0 0 1 12 0c0 7 3 9 3 9H3s3-2 3-9M10.3 21a1.94 1.94 0 0 0 3.4 0" />
            </svg>
            <span
                v-if="unread"
                class="absolute -top-0.5 -right-0.5 flex h-4 min-w-4 items-center justify-center rounded-full bg-rose-500 px-1 text-[9.5px] font-bold text-white"
            >
                {{ unread > 99 ? '99+' : unread }}
            </span>
        </button>

        <div v-if="open" class="fixed inset-0 z-40" @click="open = false" />
        <div
            v-if="open"
            class="absolute right-0 z-50 mt-1 w-80 overflow-hidden rounded border border-line bg-surface text-[13px] text-fg shadow-lg"
        >
            <div class="flex items-center justify-between border-b border-line px-3 py-2">
                <span class="font-semibold">Notifications</span>
                <button v-if="unread" class="text-xs text-brand hover:underline" @click="markAllRead">
                    Mark all read
                </button>
            </div>
            <ul class="max-h-96 overflow-y-auto">
                <li v-for="notification in recent" :key="notification.id">
                    <button
                        class="flex w-full gap-2.5 border-b border-line px-3 py-2.5 text-left last:border-b-0 hover:bg-subtle"
                        :class="{ 'bg-brand-soft/40': !notification.read_at }"
                        @click="openNotification(notification)"
                    >
                        <span :class="tones[notification.level]" class="mt-1.5 size-2 shrink-0 rounded-full" />
                        <span class="min-w-0 flex-1">
                            <span class="block truncate" :class="{ 'font-semibold': !notification.read_at }">
                                {{ notification.title }}
                            </span>
                            <span class="line-clamp-2 text-xs text-muted">{{ notification.body }}</span>
                            <span class="mt-0.5 block text-[11px] text-muted">{{
                                formatDateTime(notification.created_at)
                            }}</span>
                        </span>
                    </button>
                </li>
                <li v-if="!recent.length" class="px-3 py-8 text-center text-xs text-muted">You're all caught up.</li>
            </ul>
            <div class="flex justify-between border-t border-line bg-subtle px-3 py-1.5 text-xs">
                <Link href="/notifications" class="text-brand hover:underline" @click="open = false">View all</Link>
                <Link
                    href="/profile/notifications"
                    class="flex items-center gap-1 text-muted hover:text-fg"
                    @click="open = false"
                >
                    <Icon name="settings" class="size-3.5" />Preferences
                </Link>
            </div>
        </div>
    </div>
</template>
