<script setup lang="ts">
import { Head, useForm } from '@inertiajs/vue3';
import { computed, ref } from 'vue';

import FormRow from '../../components/FormRow.vue';
import Icon from '../../components/Icon.vue';
import SystemLayout from '../../layouts/SystemLayout.vue';

interface FreezeWindow {
    label: string;
    days: number[];
    from: string;
    to: string;
    startsOn: string | null;
    endsOn: string | null;
}

const props = defineProps<{
    settings: {
        ipAllowlist: string[];
        ipBlocklist: string[];
        freezeWindows: FreezeWindow[];
    };
    yourIp: string;
}>();

const weekdays = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'];

const allowText = ref(props.settings.ipAllowlist.join('\n'));
const blockText = ref(props.settings.ipBlocklist.join('\n'));

const form = useForm({
    ip_allowlist: [] as string[],
    ip_blocklist: [] as string[],
    freeze_windows: props.settings.freezeWindows.map((window) => ({
        label: window.label,
        days: [...window.days],
        from: window.from,
        to: window.to,
        starts_on: window.startsOn ?? '',
        ends_on: window.endsOn ?? '',
    })),
});

const lines = (text: string) =>
    text
        .split(/[\n,]/)
        .map((line) => line.trim())
        .filter(Boolean);

/** Errors for list items arrive as `ip_allowlist.3`; show them under the one textarea. */
const listError = (field: string) => {
    const errors = form.errors as Record<string, string>;
    const entries = lines(field === 'ip_allowlist' ? allowText.value : blockText.value);
    return Object.entries(errors)
        .filter(([key]) => key === field || key.startsWith(`${field}.`))
        .map(([key, message]) => {
            const index = Number(key.split('.')[1]);
            return Number.isNaN(index) ? message : `${entries[index]}: ${message}`;
        })
        .join(' ');
};

const windowError = (index: number, field: string) =>
    (form.errors as Record<string, string>)[`freeze_windows.${index}.${field}`];

function addWindow() {
    form.freeze_windows.push({
        label: '',
        days: [1, 2, 3, 4, 5],
        from: '00:00',
        to: '06:00',
        starts_on: '',
        ends_on: '',
    });
}

function toggleDay(days: number[], day: number) {
    const at = days.indexOf(day);
    if (at === -1) days.push(day);
    else days.splice(at, 1);
}

const allowlistActive = computed(() => lines(allowText.value).length > 0);

function submit() {
    form.transform((data) => ({
        ...data,
        ip_allowlist: lines(allowText.value),
        ip_blocklist: lines(blockText.value),
        freeze_windows: data.freeze_windows.map((window) => ({
            ...window,
            starts_on: window.starts_on || null,
            ends_on: window.ends_on || null,
        })),
    })).put('/system/access', { preserveScroll: true });
}
</script>

<template>
    <SystemLayout section="Access">
        <Head title="Access restrictions" />

        <form class="panel" @submit.prevent="submit">
            <div class="panel-head">
                <span class="panel-title">IP address rules</span>
            </div>
            <div class="flex flex-col gap-3 p-4">
                <p class="text-xs text-muted">
                    One address or CIDR range per line, like
                    <code class="font-mono">203.0.113.5</code> or <code class="font-mono">10.0.0.0/8</code>. Your
                    address is <code class="font-mono">{{ yourIp }}</code>.
                </p>
                <FormRow
                    label="Allow only"
                    :error="listError('ip_allowlist')"
                    hint="Leave empty to allow every address. When filled, all other addresses are refused."
                >
                    <textarea v-model="allowText" rows="4" class="input max-w-md font-mono text-xs" />
                </FormRow>
                <FormRow
                    label="Always block"
                    :error="listError('ip_blocklist')"
                    hint="Blocked addresses are refused even when they are on the allow list."
                >
                    <textarea v-model="blockText" rows="4" class="input max-w-md font-mono text-xs" />
                </FormRow>
                <p v-if="allowlistActive" class="text-[11.5px] text-amber-600">
                    Allow list active: anyone outside these ranges, including API log collectors, will get 403.
                </p>
            </div>

            <div class="panel-head border-t">
                <span class="panel-title">Write freeze periods</span>
                <button type="button" class="btn ml-auto" @click="addWindow">
                    <Icon name="plus" class="size-3.5" />Add period
                </button>
            </div>
            <div class="flex flex-col gap-3 p-4">
                <p class="text-xs text-muted">
                    During these periods every create, update and delete (POST, PUT, PATCH, DELETE) is refused. Viewing
                    still works, and this page stays editable so a freeze can be lifted. Times use the app's time zone;
                    an end before the start runs past midnight.
                </p>
                <p v-if="!form.freeze_windows.length" class="text-xs text-muted italic">No freeze periods.</p>

                <div
                    v-for="(window, index) in form.freeze_windows"
                    :key="index"
                    class="flex flex-col gap-2 rounded border border-line p-3"
                >
                    <div class="flex flex-wrap items-center gap-2">
                        <input v-model="window.label" class="input max-w-xs" placeholder="Month-end closing" />
                        <span class="w-28"><DatePicker v-model="window.from" mode="time" :clearable="false" /></span>
                        <span class="text-xs text-muted">to</span>
                        <span class="w-28"><DatePicker v-model="window.to" mode="time" :clearable="false" /></span>
                        <button
                            type="button"
                            class="btn ml-auto"
                            title="Remove period"
                            @click="form.freeze_windows.splice(index, 1)"
                        >
                            <Icon name="trash" class="size-3.5" />
                        </button>
                    </div>
                    <div class="flex flex-wrap items-center gap-1">
                        <button
                            v-for="(name, day) in weekdays"
                            :key="day"
                            type="button"
                            class="rounded border px-2 py-0.5 text-xs"
                            :class="
                                window.days.includes(day)
                                    ? 'border-brand bg-brand-soft text-brand'
                                    : 'border-line text-muted hover:bg-subtle'
                            "
                            @click="toggleDay(window.days, day)"
                        >
                            {{ name }}
                        </button>
                        <span class="ml-1 text-[11px] text-muted">{{ window.days.length ? '' : 'every day' }}</span>
                    </div>
                    <div class="flex flex-wrap items-center gap-2 text-xs text-muted">
                        From date
                        <span class="w-40"><DatePicker v-model="window.starts_on" /></span>
                        until
                        <span class="w-40"
                            ><DatePicker v-model="window.ends_on" :min-date="window.starts_on || undefined"
                        /></span>
                        <span>(optional)</span>
                    </div>
                    <span
                        v-for="field in ['label', 'from', 'to', 'days', 'starts_on', 'ends_on']"
                        v-show="windowError(index, field)"
                        :key="field"
                        class="text-[11.5px] text-rose-600"
                        >{{ windowError(index, field) }}</span
                    >
                </div>
            </div>

            <div class="flex justify-end border-t border-line bg-subtle px-4 py-2">
                <button type="submit" :disabled="form.processing" class="btn btn-primary">Save</button>
            </div>
        </form>
    </SystemLayout>
</template>
