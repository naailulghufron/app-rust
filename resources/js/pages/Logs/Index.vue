<script setup lang="ts">
import { Head, Link, router } from '@inertiajs/vue3';
import { computed, onBeforeUnmount, reactive, ref, watch } from 'vue';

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
    source: string | null;
    level: string | null;
    user: string | number | null;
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

const sourceOptions = computed(() => [
    { value: 'activity', label: 'This app', hint: 'Activity log' },
    ...props.sources.map((source) => ({ value: String(source.id), label: source.name })),
]);

const levelOptions = computed(() =>
    props.levels.map((level) => ({ value: level, label: level.charAt(0).toUpperCase() + level.slice(1) })),
);

const range = computed({
    get: () => (filters.from ? [filters.from, filters.to].filter(Boolean).join(' to ') : ''),
    set: (value: string) => {
        const [from = '', to = from] = value ? value.split(' to ') : [];
        Object.assign(filters, { from, to });
    },
});

const reset = () => Object.assign(filters, { source: null, level: null, user: null, search: '', from: '', to: '' });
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
            <button class="btn" title="Check the audit log hash chain" @click="router.post('/logs/verification')">
                Verify integrity
            </button>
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
                <span class="w-44">
                    <SelectBox v-model="filters.source" :options="sourceOptions" placeholder="All sources" />
                </span>
                <span class="w-32">
                    <SelectBox
                        v-model="filters.level"
                        :options="levelOptions"
                        placeholder="All levels"
                        :searchable="false"
                    />
                </span>
                <span v-if="can('users.view')" class="w-48">
                    <SelectBox v-model="filters.user" url="/options/users" placeholder="All users" />
                </span>
                <span class="w-56"><DatePicker v-model="range" mode="range" placeholder="Any date" /></span>
                <button class="btn" @click="reset">Reset</button>
                <span class="ml-auto text-xs text-muted tabular-nums">{{ $number(entries.total) }} entries</span>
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
                    {{ $number(entries.from) }}–{{ $number(entries.to) }} of {{ $number(entries.total) }}
                </span>
                <Pagination v-if="entries.last_page > 1" :links="entries.links" />
            </div>
        </section>
    </AppLayout>
</template>
