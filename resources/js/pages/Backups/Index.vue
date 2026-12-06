<script setup lang="ts">
import { Head, router, useForm } from '@inertiajs/vue3';
import { ref } from 'vue';

import Icon from '../../components/Icon.vue';
import { formatDateTime } from '../../lib/datetime';
import { formatNumber } from '../../lib/number';
import { usePermissions } from '../../composables/usePermissions';
import AppLayout from '../../layouts/AppLayout.vue';

interface Backup {
    name: string;
    size: number;
    created_at: string | null;
}

interface Schedule {
    enabled: boolean;
    frequency: 'hourly' | 'daily' | 'weekly';
    hour: number;
    minute: number;
    weekday: number;
    keep: number;
    last_run_at: string | null;
    last_status: 'success' | 'failed' | null;
    last_error: string | null;
}

const props = defineProps<{ backups: Backup[]; schedule: Schedule; nextRun: string | null }>();

const weekdays = ['Sunday', 'Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday'];
const frequencies = [
    { value: 'hourly', label: 'Hourly' },
    { value: 'daily', label: 'Daily' },
    { value: 'weekly', label: 'Weekly' },
];
const pad = (value: number) => String(value).padStart(2, '0');

const scheduleForm = useForm({
    enabled: props.schedule.enabled,
    frequency: props.schedule.frequency,
    time: `${pad(props.schedule.hour)}:${pad(props.schedule.minute)}`,
    weekday: props.schedule.weekday,
    keep: props.schedule.keep,
});

const saveSchedule = () =>
    scheduleForm
        .transform(({ time, ...data }) => {
            const [hour, minute] = time.split(':').map(Number);
            return { ...data, hour, minute };
        })
        .put('/backups/schedule', { preserveScroll: true });

const describe = (schedule: Schedule) => {
    if (!schedule.enabled) return 'Off';
    const time = `${pad(schedule.hour)}:${pad(schedule.minute)} UTC`;
    if (schedule.frequency === 'hourly') return `Every hour at minute ${pad(schedule.minute)}`;
    if (schedule.frequency === 'weekly') return `Every ${weekdays[schedule.weekday]} at ${time}`;
    return `Every day at ${time}`;
};

const { can } = usePermissions();
const creating = ref(false);
const restoring = ref<Backup | null>(null);

const upload = useForm<{ file: File | null }>({ file: null });
const restore = useForm({ password: '' });

const create = () =>
    router.post('/backups', {}, { onStart: () => (creating.value = true), onFinish: () => (creating.value = false) });

const submitUpload = () => upload.post('/backups/uploads', { forceFormData: true, onSuccess: () => upload.reset() });

const destroy = (backup: Backup) => {
    if (confirm(`Delete ${backup.name}? This cannot be undone.`)) {
        router.delete(`/backups/${backup.name}`, { preserveScroll: true });
    }
};

const openRestore = (backup: Backup) => {
    restore.reset();
    restore.clearErrors();
    restoring.value = backup;
};

const submitRestore = () => {
    if (!restoring.value) return;
    restore.post(`/backups/${restoring.value.name}/restore`, {
        preserveScroll: true,
        onSuccess: () => (restoring.value = null),
        onFinish: () => restore.reset('password'),
    });
};

const size = (bytes: number) =>
    bytes < 1024
        ? `${bytes} B`
        : bytes < 1048576
          ? `${formatNumber(bytes / 1024, 1)} KB`
          : `${formatNumber(bytes / 1048576, 1)} MB`;

const date = (at: string | null) => formatDateTime(at);
const kind = (name: string) => (name.startsWith('uploaded-') ? 'Uploaded' : 'Created');
</script>

<template>
    <AppLayout title="Backup & Restore" :breadcrumbs="['Home', 'Administration', 'Backups']">
        <Head title="Backups" />

        <template #actions>
            <button class="btn btn-primary" :disabled="creating" @click="create">
                <Icon name="plus" class="size-3.5" />{{ creating ? 'Creating…' : 'Create backup' }}
            </button>
        </template>

        <div class="flex max-w-5xl flex-col gap-3">
            <section class="panel overflow-hidden">
                <div class="panel-head">
                    <span class="panel-title">Backups</span>
                    <span class="text-xs text-muted tabular-nums">{{ backups.length }} files</span>
                </div>
                <table class="data-table">
                    <thead>
                        <tr>
                            <th>File</th>
                            <th>Type</th>
                            <th>Date</th>
                            <th class="text-right">Size</th>
                            <th class="w-48" />
                        </tr>
                    </thead>
                    <tbody>
                        <tr v-for="backup in backups" :key="backup.name">
                            <td class="font-mono text-[11.5px]">{{ backup.name }}</td>
                            <td>
                                <span
                                    :class="
                                        kind(backup.name) === 'Uploaded' ? 'badge-warning' : 'bg-brand-soft text-brand'
                                    "
                                    class="badge"
                                >
                                    {{ kind(backup.name) }}
                                </span>
                            </td>
                            <td class="text-muted tabular-nums">{{ date(backup.created_at) }}</td>
                            <td class="text-right tabular-nums">{{ size(backup.size) }}</td>
                            <td>
                                <div class="flex justify-end gap-1">
                                    <a :href="`/backups/${backup.name}`" class="btn">Download</a>
                                    <button v-if="can('backups.restore')" class="btn" @click="openRestore(backup)">
                                        Restore
                                    </button>
                                    <button
                                        title="Delete"
                                        class="rounded p-1 text-muted hover:bg-subtle hover:text-rose-600"
                                        @click="destroy(backup)"
                                    >
                                        <Icon name="trash" class="size-3.5" />
                                    </button>
                                </div>
                            </td>
                        </tr>
                        <tr v-if="!backups.length">
                            <td colspan="5" class="h-16 text-center text-muted">No backups yet.</td>
                        </tr>
                    </tbody>
                </table>
            </section>

            <form class="panel" @submit.prevent="saveSchedule">
                <div class="panel-head">
                    <span class="panel-title">Schedule</span>
                    <span class="text-xs text-muted">{{ describe(schedule) }}</span>
                </div>
                <div class="flex flex-wrap items-end gap-x-4 gap-y-3 p-3">
                    <label class="flex h-7 items-center gap-2 text-[13px] font-medium">
                        <input v-model="scheduleForm.enabled" type="checkbox" class="size-3.5 accent-brand" />
                        Automatic backups
                    </label>
                    <label class="flex flex-col gap-1">
                        <span class="label">Frequency</span>
                        <span class="w-28">
                            <SelectBox
                                v-model="scheduleForm.frequency"
                                :options="frequencies"
                                :clearable="false"
                                :searchable="false"
                                :disabled="!scheduleForm.enabled"
                            />
                        </span>
                    </label>
                    <label v-if="scheduleForm.frequency === 'weekly'" class="flex flex-col gap-1">
                        <span class="label">Day</span>
                        <span class="w-32">
                            <SelectBox
                                v-model="scheduleForm.weekday"
                                :options="weekdays.map((day, index) => ({ value: index, label: day }))"
                                :clearable="false"
                                :searchable="false"
                                :disabled="!scheduleForm.enabled"
                            />
                        </span>
                    </label>
                    <label class="flex flex-col gap-1">
                        <span class="label">{{
                            scheduleForm.frequency === 'hourly' ? 'Minute (time)' : 'Time (UTC)'
                        }}</span>
                        <span class="w-28">
                            <DatePicker
                                v-model="scheduleForm.time"
                                mode="time"
                                :clearable="false"
                                :disabled="!scheduleForm.enabled"
                            />
                        </span>
                    </label>
                    <label class="flex flex-col gap-1">
                        <span class="label">Keep newest</span>
                        <span class="w-20">
                            <NumberInput
                                v-model="scheduleForm.keep"
                                :min="1"
                                :max="365"
                                :disabled="!scheduleForm.enabled"
                            />
                        </span>
                    </label>
                    <button type="submit" class="btn btn-primary" :disabled="scheduleForm.processing">
                        Save schedule
                    </button>
                </div>
                <div v-if="Object.keys(scheduleForm.errors).length" class="px-3 pb-2 text-[11.5px] text-rose-600">
                    {{ Object.values(scheduleForm.errors).join(' ') }}
                </div>
                <dl
                    class="grid grid-cols-2 gap-x-6 gap-y-1 border-t border-line bg-subtle px-3 py-2 text-xs sm:grid-cols-4"
                >
                    <dt class="text-muted">Next run</dt>
                    <dd class="tabular-nums">{{ nextRun ? date(nextRun) : '—' }}</dd>
                    <dt class="text-muted">Last run</dt>
                    <dd class="flex items-center gap-1.5 tabular-nums">
                        <span
                            v-if="schedule.last_status"
                            :class="
                                schedule.last_status === 'success' ? 'badge-success' : 'bg-rose-500/10 text-rose-700'
                            "
                            class="badge"
                        >
                            {{ schedule.last_status }}
                        </span>
                        {{ date(schedule.last_run_at) }}
                    </dd>
                    <template v-if="schedule.last_status === 'failed' && schedule.last_error">
                        <dt class="text-muted">Error</dt>
                        <dd class="col-span-3 text-rose-600">{{ schedule.last_error }}</dd>
                    </template>
                </dl>
                <p class="border-t border-line px-3 py-1.5 text-[11px] text-muted">
                    Requires the scheduler process: <code class="font-mono">laravel schedule:work</code> in development,
                    or a cron entry running <code class="font-mono">laravel schedule:run</code> every minute in
                    production.
                </p>
            </form>

            <div class="grid gap-3 md:grid-cols-2">
                <form class="panel" @submit.prevent="submitUpload">
                    <div class="panel-head"><span class="panel-title">Upload backup</span></div>
                    <div class="flex flex-col gap-2 p-3">
                        <p class="text-xs text-muted">
                            Upload a <code class="font-mono">.json.gz</code> file made by this app (max 16 MB). It is
                            added to the list; nothing is restored until you choose Restore.
                        </p>
                        <input
                            type="file"
                            accept=".gz"
                            class="text-xs file:mr-2 file:h-7 file:rounded file:border file:border-line file:bg-surface file:px-2.5 file:text-xs file:font-medium"
                            @input="upload.file = ($event.target as HTMLInputElement).files?.[0] ?? null"
                        />
                        <span v-if="upload.errors.file" class="text-[11.5px] text-rose-600">{{
                            upload.errors.file
                        }}</span>
                        <div>
                            <button type="submit" class="btn" :disabled="!upload.file || upload.processing">
                                Upload
                            </button>
                        </div>
                    </div>
                </form>

                <section class="panel">
                    <div class="panel-head"><span class="panel-title">How it works</span></div>
                    <ul class="flex list-disc flex-col gap-1 p-3 pl-7 text-xs text-muted">
                        <li>A backup holds every application table: users, roles, permissions, logs and so on.</li>
                        <li>Sessions, cache and queue tables are left out.</li>
                        <li>Scheduled backups follow the schedule on the left, in UTC.</li>
                        <li>Restore replaces all data in one transaction. If anything fails, nothing changes.</li>
                    </ul>
                </section>
            </div>
        </div>

        <div
            v-if="restoring"
            class="fixed inset-0 z-50 flex items-center justify-center bg-black/40 p-4"
            @click.self="restoring = null"
        >
            <form class="panel w-full max-w-md shadow-xl" @submit.prevent="submitRestore">
                <div class="panel-head bg-rose-500/5">
                    <span class="panel-title text-rose-700 dark:text-rose-400">Restore backup</span>
                </div>
                <div class="flex flex-col gap-3 p-4 text-[13px]">
                    <p>
                        All current data will be <b>replaced</b> with
                        <code class="font-mono text-xs">{{ restoring.name }}</code>. Changes made since that backup are
                        lost.
                    </p>
                    <p class="text-xs text-muted">Tip: create a fresh backup first so you can undo this.</p>
                    <label class="flex flex-col gap-1">
                        <span class="label">Confirm with your password</span>
                        <input
                            v-model="restore.password"
                            type="password"
                            autocomplete="current-password"
                            class="input h-8"
                            autofocus
                        />
                        <span v-if="restore.errors.password" class="text-[11.5px] text-rose-600">
                            {{ restore.errors.password }}
                        </span>
                    </label>
                </div>
                <div class="flex justify-end gap-2 border-t border-line bg-subtle px-4 py-2">
                    <button type="button" class="btn" @click="restoring = null">Cancel</button>
                    <button
                        type="submit"
                        :disabled="!restore.password || restore.processing"
                        class="btn border-rose-600 bg-rose-600 text-white hover:bg-rose-700"
                    >
                        {{ restore.processing ? 'Restoring…' : 'Restore' }}
                    </button>
                </div>
            </form>
        </div>
    </AppLayout>
</template>
