<script setup lang="ts">
import { Head, router, useForm } from '@inertiajs/vue3';
import { ref } from 'vue';

import FormRow from '../../components/FormRow.vue';
import SystemLayout from '../../layouts/SystemLayout.vue';

interface MailSettings {
    enabled: boolean;
    host: string;
    port: number;
    encryption: 'starttls' | 'tls' | 'none';
    username: string;
    fromAddress: string;
    fromName: string;
    timeoutSeconds: number;
}

const props = defineProps<{ settings: MailSettings; hasPassword: boolean }>();

const form = useForm({
    enabled: props.settings.enabled,
    host: props.settings.host,
    port: props.settings.port,
    encryption: props.settings.encryption,
    username: props.settings.username,
    password: '',
    from_address: props.settings.fromAddress,
    from_name: props.settings.fromName,
    timeout_seconds: props.settings.timeoutSeconds,
});

const result = ref<string | null>(null);
const testing = ref(false);

router.on('flash', (event) => {
    const message = event.detail.flash.mailTest;
    if (typeof message === 'string') result.value = message;
});

const encryptions = [
    { value: 'starttls', label: 'STARTTLS (port 587)' },
    { value: 'tls', label: 'SSL/TLS (port 465)' },
    { value: 'none', label: 'None — internal relays only' },
];

const presets = {
    office365: { host: 'smtp.office365.com', port: 587, encryption: 'starttls' as const },
    gmail: { host: 'smtp.gmail.com', port: 587, encryption: 'starttls' as const },
};

const save = () => form.put('/system/mail', { preserveScroll: true, onSuccess: () => form.reset('password') });
const test = () =>
    router.post(
        '/system/mail/test',
        {},
        {
            preserveScroll: true,
            onStart: () => (testing.value = true),
            onFinish: () => (testing.value = false),
        },
    );
</script>

<template>
    <SystemLayout section="Email">
        <Head title="Email settings" />

        <form class="panel" @submit.prevent="save">
            <div class="panel-head">
                <span class="panel-title">SMTP server</span>
                <span class="flex gap-1">
                    <button type="button" class="btn" @click="Object.assign(form, presets.office365)">
                        Microsoft 365
                    </button>
                    <button type="button" class="btn" @click="Object.assign(form, presets.gmail)">Gmail</button>
                </span>
            </div>
            <div class="flex flex-col gap-3 p-4">
                <FormRow label="Enabled" :error="form.errors.enabled">
                    <label class="flex h-7 items-center gap-2 text-[13px]">
                        <input v-model="form.enabled" type="checkbox" class="size-3.5 accent-brand" />
                        Send notification emails
                    </label>
                </FormRow>
                <FormRow label="Host" :error="form.errors.host">
                    <input v-model="form.host" class="input max-w-sm" placeholder="smtp.office365.com" />
                </FormRow>
                <FormRow label="Port / encryption" :error="form.errors.port || form.errors.encryption">
                    <div class="flex max-w-sm gap-2">
                        <span class="w-24"><NumberInput v-model="form.port" :min="1" :max="65535" /></span>
                        <span class="flex-1">
                            <SelectBox
                                v-model="form.encryption"
                                :options="encryptions"
                                :clearable="false"
                                :searchable="false"
                            />
                        </span>
                    </div>
                </FormRow>
                <FormRow label="Username" :error="form.errors.username">
                    <input
                        v-model="form.username"
                        class="input max-w-sm"
                        autocomplete="off"
                        placeholder="noreply@company.co.id"
                    />
                </FormRow>
                <FormRow
                    label="Password"
                    :error="form.errors.password"
                    :hint="
                        hasPassword
                            ? 'Saved (encrypted). Leave blank to keep it.'
                            : 'Stored encrypted with APP_KEY; never shown again.'
                    "
                >
                    <input v-model="form.password" type="password" autocomplete="new-password" class="input max-w-sm" />
                </FormRow>
            </div>

            <div class="panel-head border-t"><span class="panel-title">Sender</span></div>
            <div class="flex flex-col gap-3 p-4">
                <FormRow
                    label="From address"
                    :error="form.errors.from_address"
                    hint="Must be an address the SMTP account may send as."
                >
                    <input
                        v-model="form.from_address"
                        type="email"
                        class="input max-w-sm"
                        placeholder="noreply@company.co.id"
                    />
                </FormRow>
                <FormRow label="From name" :error="form.errors.from_name">
                    <input v-model="form.from_name" class="input max-w-sm" />
                </FormRow>
                <FormRow label="Timeout" :error="form.errors.timeout_seconds">
                    <span class="w-28">
                        <NumberInput v-model="form.timeout_seconds" :min="2" :max="60" suffix="sec" />
                    </span>
                </FormRow>
            </div>

            <div
                v-if="result"
                :class="
                    result.startsWith('Test email sent') ? 'text-emerald-700 dark:text-emerald-400' : 'text-rose-600'
                "
                class="border-t border-line px-4 py-2 text-xs"
            >
                {{ result }}
            </div>

            <div class="flex justify-end gap-2 border-t border-line bg-subtle px-4 py-2">
                <button type="button" class="btn" :disabled="testing || form.isDirty" @click="test">
                    {{ testing ? 'Sending…' : 'Send test email to me' }}
                </button>
                <button type="submit" :disabled="form.processing" class="btn btn-primary">Save</button>
            </div>
        </form>

        <p class="text-[11px] text-muted">
            Emails are sent by the queue worker, so keep it running (it starts with <code>npm run dev</code>). Microsoft
            365 needs SMTP AUTH enabled for the sending mailbox.
        </p>
    </SystemLayout>
</template>
