<script setup lang="ts">
import { Head, router, useForm } from '@inertiajs/vue3';
import { ref } from 'vue';

import Icon from '../../components/Icon.vue';
import { formatDateTime } from '../../lib/datetime';
import AppLayout from '../../layouts/AppLayout.vue';

interface LogSource {
    id: number;
    uuid: string;
    name: string;
    description: string | null;
    last_seen_at: string | null;
    created_at: string;
}

defineProps<{ sources: LogSource[] }>();

const form = useForm({ name: '', description: '' });
const newKey = ref<{ source: string; key: string } | null>(null);
const copied = ref(false);
const endpoint = `${window.location.origin}/api/logs`;

router.on('flash', (event) => {
    const apiKey = event.detail.flash.apiKey as { source: string; key: string } | undefined;
    if (apiKey?.key) newKey.value = apiKey;
});

const submit = () => form.post('/logs/sources', { preserveScroll: true, onSuccess: () => form.reset() });

const destroy = (source: LogSource) => {
    if (confirm(`Delete "${source.name}"? Its API key stops working and all its logs are deleted.`)) {
        router.delete(`/logs/sources/${source.uuid}`, { preserveScroll: true });
    }
};

const copy = async (text: string) => {
    await navigator.clipboard.writeText(text);
    copied.value = true;
    setTimeout(() => (copied.value = false), 1500);
};

const curl = (key: string) => `curl -X POST ${endpoint} \\
  -H "Authorization: Bearer ${key}" \\
  -H "Content-Type: application/json" \\
  -H "Accept: application/json" \\
  -d '{"logs":[{"level":"error","message":"Payment failed","channel":"billing","context":{"order_id":42}}]}'`;

const lastSeen = (at: string | null) => (at ? formatDateTime(at) : 'Never');
</script>

<template>
    <AppLayout title="Log sources" :breadcrumbs="['Home', 'Monitoring', 'Logs', 'Sources']">
        <Head title="Log sources" />

        <div class="flex max-w-5xl flex-col gap-3">
            <section v-if="newKey" class="panel border-emerald-500/50">
                <div class="panel-head bg-emerald-500/5">
                    <span class="panel-title text-emerald-700 dark:text-emerald-400">
                        API key for {{ newKey.source }}
                    </span>
                    <button class="text-xs text-muted hover:text-fg" @click="newKey = null">Dismiss</button>
                </div>
                <div class="flex flex-col gap-2 p-3">
                    <p class="text-xs text-muted">
                        Copy this key now. It is stored hashed and <b class="text-fg">will not be shown again</b>.
                    </p>
                    <div class="flex gap-2">
                        <code class="input flex items-center overflow-x-auto font-mono text-xs">{{ newKey.key }}</code>
                        <button class="btn btn-primary shrink-0" @click="copy(newKey.key)">
                            {{ copied ? 'Copied' : 'Copy' }}
                        </button>
                    </div>
                    <pre class="overflow-x-auto rounded border border-line bg-subtle p-2 font-mono text-[11px]">{{
                        curl(newKey.key)
                    }}</pre>
                </div>
            </section>

            <section class="panel overflow-hidden">
                <div class="panel-head"><span class="panel-title">Registered sources</span></div>
                <table class="data-table">
                    <thead>
                        <tr>
                            <th>Name</th>
                            <th>Description</th>
                            <th>Last received</th>
                            <th class="w-10" />
                        </tr>
                    </thead>
                    <tbody>
                        <tr v-for="source in sources" :key="source.id">
                            <td class="font-medium">{{ source.name }}</td>
                            <td class="text-muted">{{ source.description }}</td>
                            <td class="text-muted tabular-nums">
                                <span
                                    :class="source.last_seen_at ? 'bg-emerald-500' : 'bg-zinc-400'"
                                    class="mr-1.5 inline-block size-1.5 rounded-full"
                                />
                                {{ lastSeen(source.last_seen_at) }}
                            </td>
                            <td class="text-right">
                                <button
                                    title="Delete"
                                    class="rounded p-1 text-muted hover:bg-subtle hover:text-rose-600"
                                    @click="destroy(source)"
                                >
                                    <Icon name="trash" class="size-3.5" />
                                </button>
                            </td>
                        </tr>
                        <tr v-if="!sources.length">
                            <td colspan="4" class="h-16 text-center text-muted">No sources yet. Add one below.</td>
                        </tr>
                    </tbody>
                </table>
            </section>

            <form class="panel" @submit.prevent="submit">
                <div class="panel-head"><span class="panel-title">Add source</span></div>
                <div class="flex flex-wrap items-start gap-2 p-3">
                    <div class="flex w-56 flex-col gap-1">
                        <input v-model="form.name" placeholder="Name, e.g. erp-backend" class="input" />
                        <span v-if="form.errors.name" class="text-[11.5px] text-rose-600">{{ form.errors.name }}</span>
                    </div>
                    <input v-model="form.description" placeholder="Description (optional)" class="input w-72" />
                    <button type="submit" :disabled="form.processing" class="btn btn-primary">
                        <Icon name="plus" class="size-3.5" />Create &amp; generate key
                    </button>
                </div>
            </form>

            <section class="panel">
                <div class="panel-head"><span class="panel-title">API reference</span></div>
                <div class="flex flex-col gap-2 p-3 text-xs">
                    <p>
                        <code class="rounded bg-subtle px-1 font-mono">POST {{ endpoint }}</code> with header
                        <code class="rounded bg-subtle px-1 font-mono">Authorization: Bearer &lt;key&gt;</code>. Up to
                        500 entries per request; responds <code class="font-mono">202 {"accepted": n}</code>.
                    </p>
                    <table class="data-table rounded border border-line">
                        <thead>
                            <tr>
                                <th>Field</th>
                                <th>Required</th>
                                <th>Description</th>
                            </tr>
                        </thead>
                        <tbody>
                            <tr>
                                <td class="font-mono">level</td>
                                <td>yes</td>
                                <td>debug, info, notice, warning, error, critical, alert, emergency</td>
                            </tr>
                            <tr>
                                <td class="font-mono">message</td>
                                <td>yes</td>
                                <td>Up to 10,000 characters</td>
                            </tr>
                            <tr>
                                <td class="font-mono">channel</td>
                                <td>no</td>
                                <td>Module or logger name, defaults to "app"</td>
                            </tr>
                            <tr>
                                <td class="font-mono">event</td>
                                <td>no</td>
                                <td>Short machine-readable code, e.g. order.failed</td>
                            </tr>
                            <tr>
                                <td class="font-mono">context</td>
                                <td>no</td>
                                <td>Any JSON object with extra details</td>
                            </tr>
                            <tr>
                                <td class="font-mono">timestamp</td>
                                <td>no</td>
                                <td>RFC 3339, e.g. 2026-12-06T08:15:00Z; defaults to receive time</td>
                            </tr>
                        </tbody>
                    </table>
                </div>
            </section>
        </div>
    </AppLayout>
</template>
