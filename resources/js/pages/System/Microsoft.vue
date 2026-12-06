<script setup lang="ts">
import { Head, useForm } from '@inertiajs/vue3';
import { ref } from 'vue';

import FormRow from '../../components/FormRow.vue';
import SystemLayout from '../../layouts/SystemLayout.vue';
import type { Role } from '../../types';

const props = defineProps<{
    settings: { enabled: boolean; allowedDomains: string[]; autoCreate: boolean; defaultRoleId: number | null };
    roles: Role[];
    configured: boolean;
    tenant: string;
    singleTenant: boolean;
    callback: string;
}>();

const form = useForm({
    enabled: props.settings.enabled,
    allowed_domains: [...props.settings.allowedDomains],
    auto_create: props.settings.autoCreate,
    default_role_id: props.settings.defaultRoleId,
});

const domain = ref('');
const addDomain = () => {
    const value = domain.value.trim().replace(/^@/, '').toLowerCase();
    if (value && !form.allowed_domains.includes(value)) form.allowed_domains.push(value);
    domain.value = '';
};

const roleOptions = props.roles.map((role) => ({ value: role.id, label: role.name }));
</script>

<template>
    <SystemLayout section="Microsoft 365">
        <Head title="Microsoft 365 sign-in" />

        <section class="panel">
            <div class="panel-head"><span class="panel-title">App registration</span></div>
            <div class="flex flex-col gap-2 p-4 text-xs">
                <p>
                    Status:
                    <span :class="configured ? 'badge-success' : 'badge-warning'" class="badge">
                        {{ configured ? 'Credentials configured' : 'Not configured' }}
                    </span>
                    · Tenant <code class="font-mono">{{ tenant }}</code>
                    <span v-if="!singleTenant" class="text-amber-700 dark:text-amber-400">
                        (any organization — set your tenant ID to restrict sign-in)
                    </span>
                </p>
                <ol class="list-decimal space-y-1 pl-5 text-muted">
                    <li>In the Microsoft Entra admin center, open <b>App registrations → New registration</b>.</li>
                    <li>
                        Add the redirect URI (Web):
                        <code class="rounded bg-subtle px-1 font-mono text-fg">{{ callback }}</code>
                    </li>
                    <li>Create a client secret under <b>Certificates &amp; secrets</b>.</li>
                    <li>
                        Under <b>Token configuration</b>, add the optional claim
                        <code class="font-mono">xms_edov</code>.
                    </li>
                    <li>
                        Put the values in <code class="font-mono">.env</code> and restart the app:
                        <pre class="mt-1 rounded border border-line bg-subtle p-2 font-mono text-[11px] text-fg">
MICROSOFT_CLIENT_ID=…
MICROSOFT_CLIENT_SECRET=…
MICROSOFT_TENANT=&lt;your tenant ID&gt;</pre>
                    </li>
                </ol>
                <p class="text-muted">Secrets stay in .env so they never sit in the database or its backups.</p>
            </div>
        </section>

        <form class="panel" @submit.prevent="form.put('/system/microsoft', { preserveScroll: true })">
            <div class="panel-head"><span class="panel-title">Sign-in</span></div>
            <div class="flex flex-col gap-3 p-4">
                <FormRow label="Enabled">
                    <label class="flex h-7 items-center gap-2 text-[13px]">
                        <input
                            v-model="form.enabled"
                            type="checkbox"
                            class="size-3.5 accent-brand"
                            :disabled="!configured"
                        />
                        Show “Sign in with Microsoft” on the login page
                    </label>
                </FormRow>
                <FormRow
                    label="Allowed domains"
                    :error="form.errors.allowed_domains"
                    hint="Only these email domains may sign in. Leave empty to allow any account the tenant accepts."
                >
                    <div class="flex max-w-md flex-wrap gap-1">
                        <span
                            v-for="(item, index) in form.allowed_domains"
                            :key="item"
                            class="inline-flex h-6 items-center gap-1 rounded-sm bg-brand-soft pr-0.5 pl-1.5 text-xs text-brand"
                        >
                            {{ item }}
                            <button type="button" class="px-0.5" @click="form.allowed_domains.splice(index, 1)">
                                ×
                            </button>
                        </span>
                    </div>
                    <div class="flex max-w-md gap-1.5">
                        <input
                            v-model="domain"
                            placeholder="company.co.id"
                            class="input"
                            @keydown.enter.prevent="addDomain"
                        />
                        <button type="button" class="btn" @click="addDomain">Add</button>
                    </div>
                </FormRow>
                <FormRow label="New users">
                    <label class="flex h-7 items-center gap-2 text-[13px]">
                        <input v-model="form.auto_create" type="checkbox" class="size-3.5 accent-brand" />
                        Create an account on first sign-in
                    </label>
                </FormRow>
                <FormRow label="Default role" hint="Given to accounts created on first sign-in.">
                    <span class="max-w-xs">
                        <SelectBox
                            v-model="form.default_role_id"
                            :options="roleOptions"
                            placeholder="No role"
                            :disabled="!form.auto_create"
                        />
                    </span>
                </FormRow>
            </div>
            <div class="flex justify-end border-t border-line bg-subtle px-4 py-2">
                <button type="submit" :disabled="form.processing" class="btn btn-primary">Save</button>
            </div>
        </form>
    </SystemLayout>
</template>
