<script setup lang="ts">
import { Head, router } from '@inertiajs/vue3';
import { computed, onBeforeUnmount, onMounted } from 'vue';

import SystemLayout from '../../layouts/SystemLayout.vue';

interface Usage {
    totalBytes: number;
    usedBytes: number;
}

const props = defineProps<{
    status: {
        version: string;
        environment: string;
        appUptimeSeconds: number;
        hostUptimeSeconds: number | null;
        cpuCores: number;
        loadAverage: [number, number, number] | null;
        memory: Usage | null;
        swap: Usage | null;
        appMemoryBytes: number | null;
        disks: (Usage & { label: string; mount: string })[];
        database: {
            ok: boolean;
            latencyMs: number | null;
            sizeBytes: number | null;
            connections: number | null;
        };
        queue: { pending: number | null; failed: number | null };
    };
}>();

let timer: ReturnType<typeof setInterval> | undefined;
onMounted(() => {
    timer = setInterval(() => router.reload({ only: ['status'] }), 10_000);
});
onBeforeUnmount(() => clearInterval(timer));

function bytes(value: number | null | undefined) {
    if (value == null) return '—';
    const units = ['B', 'KB', 'MB', 'GB', 'TB'];
    let size = value;
    let unit = 0;
    while (size >= 1024 && unit < units.length - 1) {
        size /= 1024;
        unit++;
    }
    return `${size.toFixed(unit ? 1 : 0)} ${units[unit]}`;
}

function duration(seconds: number | null) {
    if (seconds == null) return '—';
    const days = Math.floor(seconds / 86400);
    const hours = Math.floor((seconds % 86400) / 3600);
    const minutes = Math.floor((seconds % 3600) / 60);
    return days ? `${days}d ${hours}h` : hours ? `${hours}h ${minutes}m` : `${minutes}m`;
}

const percent = (usage: Usage) => (usage.totalBytes ? Math.round((usage.usedBytes / usage.totalBytes) * 100) : 0);
const tone = (value: number) => (value >= 90 ? 'bg-rose-500' : value >= 75 ? 'bg-amber-500' : 'bg-emerald-500');

const cpuPercent = computed(() =>
    props.status.loadAverage
        ? Math.min(100, Math.round((props.status.loadAverage[0] / props.status.cpuCores) * 100))
        : 0,
);

const meters = computed(() => [
    ...(props.status.memory ? [{ label: 'Memory (RAM)', detail: '', usage: props.status.memory }] : []),
    ...(props.status.swap ? [{ label: 'Swap', detail: '', usage: props.status.swap }] : []),
    ...props.status.disks.map((disk) => ({
        label: `Disk: ${disk.label}`,
        detail: disk.mount,
        usage: disk,
    })),
]);

const healthy = computed(() => props.status.database.ok && (props.status.queue.failed ?? 0) === 0);
</script>

<template>
    <SystemLayout section="Status">
        <Head title="System status" />

        <div class="panel">
            <div class="panel-head">
                <span class="panel-title">Application</span>
                <span
                    class="ml-auto rounded px-2 py-0.5 text-[11px] font-medium"
                    :class="healthy ? 'bg-emerald-100 text-emerald-700' : 'bg-amber-100 text-amber-700'"
                    >{{ healthy ? 'Healthy' : 'Needs attention' }}</span
                >
            </div>
            <dl class="grid grid-cols-[10rem_1fr] gap-x-3 gap-y-1.5 p-4 text-xs sm:grid-cols-[10rem_1fr_10rem_1fr]">
                <dt class="text-muted">Version</dt>
                <dd class="font-mono">{{ status.version }}</dd>
                <dt class="text-muted">Environment</dt>
                <dd>{{ status.environment }}</dd>
                <dt class="text-muted">App uptime</dt>
                <dd>{{ duration(status.appUptimeSeconds) }}</dd>
                <dt class="text-muted">Server uptime</dt>
                <dd>{{ duration(status.hostUptimeSeconds) }}</dd>
                <dt class="text-muted">App memory</dt>
                <dd>{{ bytes(status.appMemoryBytes) }}</dd>
                <dt class="text-muted">CPU cores</dt>
                <dd>{{ status.cpuCores }}</dd>
            </dl>
        </div>

        <div class="panel">
            <div class="panel-head">
                <span class="panel-title">Capacity</span>
                <span class="ml-auto text-[11px] text-muted">Refreshes every 10 s</span>
            </div>
            <div class="flex flex-col gap-3 p-4">
                <div v-if="status.loadAverage" class="flex flex-col gap-1">
                    <div class="flex justify-between text-xs">
                        <span>CPU load</span>
                        <span class="text-muted"
                            >{{ cpuPercent }}% · load
                            {{ status.loadAverage.map((n) => n.toFixed(2)).join(' / ') }}</span
                        >
                    </div>
                    <div class="h-2 overflow-hidden rounded bg-subtle">
                        <div class="h-full" :class="tone(cpuPercent)" :style="{ width: `${cpuPercent}%` }" />
                    </div>
                </div>
                <div v-for="meter in meters" :key="meter.label" class="flex flex-col gap-1">
                    <div class="flex justify-between text-xs">
                        <span
                            >{{ meter.label }}
                            <span v-if="meter.detail" class="font-mono text-muted">{{ meter.detail }}</span></span
                        >
                        <span class="text-muted"
                            >{{ bytes(meter.usage.usedBytes) }} of {{ bytes(meter.usage.totalBytes) }} ·
                            {{ percent(meter.usage) }}%</span
                        >
                    </div>
                    <div class="h-2 overflow-hidden rounded bg-subtle">
                        <div
                            class="h-full"
                            :class="tone(percent(meter.usage))"
                            :style="{ width: `${percent(meter.usage)}%` }"
                        />
                    </div>
                </div>
            </div>
        </div>

        <div class="panel">
            <div class="panel-head"><span class="panel-title">Services</span></div>
            <dl class="grid grid-cols-[10rem_1fr] gap-x-3 gap-y-1.5 p-4 text-xs">
                <dt class="text-muted">Database</dt>
                <dd :class="status.database.ok ? 'text-emerald-600' : 'text-rose-600'">
                    {{ status.database.ok ? 'Connected' : 'Unreachable' }}
                    <span v-if="status.database.latencyMs != null" class="text-muted"
                        >· {{ status.database.latencyMs.toFixed(1) }} ms</span
                    >
                </dd>
                <dt class="text-muted">Database size</dt>
                <dd>{{ bytes(status.database.sizeBytes) }}</dd>
                <dt class="text-muted">DB connections</dt>
                <dd>{{ status.database.connections ?? '—' }}</dd>
                <dt class="text-muted">Queued jobs</dt>
                <dd>{{ status.queue.pending ?? '—' }}</dd>
                <dt class="text-muted">Failed jobs</dt>
                <dd :class="(status.queue.failed ?? 0) > 0 ? 'text-rose-600' : ''">
                    {{ status.queue.failed ?? '—' }}
                </dd>
            </dl>
        </div>
    </SystemLayout>
</template>
