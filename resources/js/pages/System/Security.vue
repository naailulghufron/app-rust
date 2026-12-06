<script setup lang="ts">
import { Head, useForm } from '@inertiajs/vue3';

import FormRow from '../../components/FormRow.vue';
import SystemLayout from '../../layouts/SystemLayout.vue';

const props = defineProps<{
    settings: { maxFailedLogins: number; lockoutMinutes: number; logRetentionDays: number };
    sessionMinutes: number;
}>();

const form = useForm({
    max_failed_logins: props.settings.maxFailedLogins,
    lockout_minutes: props.settings.lockoutMinutes,
    log_retention_days: props.settings.logRetentionDays,
});
</script>

<template>
    <SystemLayout section="Security">
        <Head title="Security settings" />

        <form class="panel" @submit.prevent="form.put('/system/security', { preserveScroll: true })">
            <div class="panel-head"><span class="panel-title">Account lockout</span></div>
            <div class="flex flex-col gap-3 p-4">
                <FormRow
                    label="Failed logins"
                    :error="form.errors.max_failed_logins"
                    hint="Wrong passwords in a row before the account locks (3–20)."
                >
                    <span class="w-24"><NumberInput v-model="form.max_failed_logins" :min="3" :max="20" /></span>
                </FormRow>
                <FormRow label="Lock for" :error="form.errors.lockout_minutes">
                    <span class="w-32"
                        ><NumberInput v-model="form.lockout_minutes" :min="1" :max="1440" suffix="min"
                    /></span>
                </FormRow>
            </div>

            <div class="panel-head border-t"><span class="panel-title">Audit log</span></div>
            <div class="flex flex-col gap-3 p-4">
                <FormRow
                    label="Keep logs for"
                    :error="form.errors.log_retention_days"
                    hint="Older entries are deleted daily. Match this to your retention policy (ISO 27001 A.8.15)."
                >
                    <span class="w-32">
                        <NumberInput v-model="form.log_retention_days" :min="30" :max="3650" suffix="days" />
                    </span>
                </FormRow>
            </div>

            <div class="panel-head border-t"><span class="panel-title">Fixed policies</span></div>
            <dl class="grid grid-cols-[11rem_1fr] gap-x-3 gap-y-1.5 p-4 text-xs">
                <dt class="text-muted">Password policy</dt>
                <dd>At least 12 characters with upper and lower case, a number and a symbol</dd>
                <dt class="text-muted">Idle session timeout</dt>
                <dd>{{ sessionMinutes }} minutes (<code class="font-mono">SESSION_LIFETIME</code> in .env)</dd>
                <dt class="text-muted">Login rate limit</dt>
                <dd>5 attempts per minute per email and IP</dd>
            </dl>

            <div class="flex justify-end border-t border-line bg-subtle px-4 py-2">
                <button type="submit" :disabled="form.processing" class="btn btn-primary">Save</button>
            </div>
        </form>
    </SystemLayout>
</template>
