<script setup lang="ts">
import { Head, Link, router } from '@inertiajs/vue3';
import { onBeforeUnmount, reactive, ref, watch } from 'vue';

import Icon from '../../components/Icon.vue';
import Pagination from '../../components/Pagination.vue';
import { usePermissions } from '../../composables/usePermissions';
import AppLayout from '../../layouts/AppLayout.vue';
import type { Paginator } from '../../types';

interface LogEntry {
    id: number;
    log_source_id: number | null;
    user_id: number | null;
    level: string;
    channel: string;
    event: string | null;
    message: string;
    context: unknown;
    ip_address: string | null;
    logged_at: string;
}

interface Filters {
    source: string;
    level: string;
    search: string;
    from: string;
    to: string;
}

const props = defineProps<{
    entries: Paginator<LogEntry>;
    filters: Filters;
    sources: { id: number; name: string }[];
    userNames: Record<string, string>;
    levels: string[];
}>();

const { can } = usePermissions();
const filters = reactive({ ...props.filters });
const expanded = ref<number | null>(null);
const live = ref(false);

let debounce: ReturnType<typeof setTimeout> | undefined;
watch(filters, () => {
    clearTimeout(debounce);
    debounce = setTimeout(() => {
        const query = Object.fromEntries(Object.entries(filters).filter(([, value]) => value));
        router.get('/logs', query, { preserveState: true, replace: true });
    }, 300);
});

let poll: ReturnType<typeof setInterval> | undefined;
watch(live, (on) => {
    clearInterval(poll);
    if (on) poll = setInterval(() => router.reload({ only: ['entries', 'userNames'] }), 5000);
});
onBeforeUnmount(() => clearInterval(poll));

const sourceName = (entry: LogEntry) =>
    entry.log_source_id === null
        ? 'This app'
        : (props.sources.find((source) => source.id === entry.log_source_id)?.name ?? '—');

const levelClass: Record<string, string> = {
    debug: 'bg-zinc-500/10 text-muted',
    info: 'bg-brand-soft text-brand',
    notice: 'bg-sky-500/10 text-sky-700 dark:text-sky-400',
    warning: 'badge-warning',
    error: 'bg-rose-500/10 text-rose-700 dark:text-rose-400',
    critical: 'bg-rose-600 text-white',
    alert: 'bg-rose-600 text-white',
    emergency: 'bg-rose-700 text-white',
};

const time = (at: string) =>
    new Date(at).toLocaleString(undefined, {
        month: 'short',
        day: '2-digit',
        hour: '2-digit',
        minute: '2-digit',
        second: '2-digit',
        hour12: false,
    });

const reset = () => Object.assign(filters, { source: '', level: '', search: '', from: '', to: '' });
</script>

<template>
    <AppLayout title="Logs" :breadcrumbs="['Home', 'Monitoring', 'Logs']">
        <Head title="Logs" />

        <template #actions>
            <label class="btn cursor-pointer select-none">
                <input v-model="live" type="checkbox" class="size-3 accent-brand" />
                Live
                <span v-if="live" class="size-1.5 animate-pulse rounded-full bg-emerald-500" />
            </label>
            <Link v-if="can('logs.manage')" href="/logs/sources" class="btn">Sources &amp; API keys</Link>
        </template>

        <section class="panel overflow-hidden">
            <div class="flex flex-wrap items-center gap-2 border-b border-line px-3 py-2">
                <div class="relative w-60">
                    <Icon name="search" class="absolute top-1/2 left-2 size-3.5 -translate-y-1/2 text-muted" />
                    <input
                        v-model="filters.search"
                        type="search"
                        placeholder="Search message or event"
                        class="input pl-7"
                    />
                </div>
                <select v-model="filters.source" class="input w-40">
                    <option value="">All sources</option>
                    <option value="activity">This app (activity)</option>
                    <option v-for="source in sources" :key="source.id" :value="String(source.id)">
                        {{ source.name }}
                    </option>
                </select>
                <select v-model="filters.level" class="input w-32 capitalize">
                    <option value="">All levels</option>
                    <option v-for="level in levels" :key="level" :value="level">{{ level }}</option>
                </select>
                <input v-model="filters.from" type="date" class="input w-34" title="From" />
                <span class="text-xs text-muted">–</span>
                <input v-model="filters.to" type="date" class="input w-34" title="To" />
                <button class="btn" @click="reset">Reset</button>
                <span class="ml-auto text-xs text-muted tabular-nums">{{ entries.total }} entries</span>
            </div>

            <div class="overflow-x-auto">
                <table class="data-table">
                    <thead>
                        <tr>
                            <th class="w-36">Time</th>
                            <th class="w-24">Level</th>
                            <th class="w-32">Source</th>
                            <th class="w-40">Event / channel</th>
                            <th>Message</th>
                            <th class="w-32">User</th>
                        </tr>
                    </thead>
                    <tbody>
                        <template v-for="entry in entries.data" :key="entry.id">
                            <tr class="cursor-pointer" @click="expanded = expanded === entry.id ? null : entry.id">
                                <td class="font-mono text-[11.5px] text-muted tabular-nums">
                                    {{ time(entry.logged_at) }}
                                </td>
                                <td>
                                    <span :class="levelClass[entry.level]" class="badge uppercase">{{
                                        entry.level
                                    }}</span>
                                </td>
                                <td>{{ sourceName(entry) }}</td>
                                <td class="font-mono text-[11.5px] text-muted">{{ entry.event ?? entry.channel }}</td>
                                <td class="max-w-0 truncate" :title="entry.message">{{ entry.message }}</td>
                                <td class="text-muted">
                                    {{ entry.user_id ? (userNames[entry.user_id] ?? `#${entry.user_id}`) : '—' }}
                                </td>
                            </tr>
                            <tr v-if="expanded === entry.id" class="hover:bg-transparent">
                                <td colspan="6" class="h-auto bg-subtle py-2 whitespace-normal">
                                    <div class="mb-1.5 flex flex-wrap gap-x-5 gap-y-1 text-[11.5px] text-muted">
                                        <span>ID <b class="text-fg">{{ entry.id }}</b></span>
                                        <span>Channel <b class="text-fg">{{ entry.channel }}</b></span>
                                        <span v-if="entry.ip_address"
                                            >IP <b class="text-fg">{{ entry.ip_address }}</b></span
                                        >
                                        <span>
                                            Time <b class="text-fg">{{ new Date(entry.logged_at).toISOString() }}</b>
                                        </span>
                                    </div>
                                    <p class="mb-1.5 text-[12.5px] whitespace-pre-wrap">{{ entry.message }}</p>
                                    <pre
                                        v-if="entry.context"
                                        class="max-h-64 overflow-auto rounded border border-line bg-surface p-2 font-mono text-[11px]"
                                        >{{ JSON.stringify(entry.context, null, 2) }}</pre>
                                </td>
                            </tr>
                        </template>
                        <tr v-if="!entries.data.length">
                            <td colspan="6" class="h-20 text-center text-muted">No log entries match the filters.</td>
                        </tr>
                    </tbody>
                </table>
            </div>

            <div
                v-if="entries.total"
                class="flex flex-wrap items-center justify-between gap-2 border-t border-line bg-subtle px-3 py-1.5"
            >
                <span class="text-xs text-muted tabular-nums">
                    {{ entries.from }}–{{ entries.to }} of {{ entries.total }}
                </span>
                <Pagination v-if="entries.last_page > 1" :links="entries.links" />
            </div>
        </section>
    </AppLayout>
</template>
