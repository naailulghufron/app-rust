<script setup lang="ts">
import { Head, useForm } from '@inertiajs/vue3';
import { computed, ref } from 'vue';

import FormRow from '../../components/FormRow.vue';
import SystemLayout from '../../layouts/SystemLayout.vue';
import type { Role } from '../../types';

interface Settings {
    enabled: boolean;
    tenantId: string;
    clientId: string;
    secretExpiresOn: string | null;
    allowedDomains: string[];
    autoCreate: boolean;
    defaultRoleId: number | null;
}

const props = defineProps<{ settings: Settings; secretHint: string | null; roles: Role[]; callback: string }>();

const form = useForm({
    enabled: props.settings.enabled,
    tenant_id: props.settings.tenantId,
    client_id: props.settings.clientId,
    client_secret: '',
    secret_expires_on: props.settings.secretExpiresOn ?? '',
    allowed_domains: [...props.settings.allowedDomains],
    auto_create: props.settings.autoCreate,
    default_role_id: props.settings.defaultRoleId,
});

const replacingSecret = ref(!props.secretHint);
const copied = ref(false);
const domain = ref('');

const configured = computed(() =>
    Boolean(form.tenant_id && form.client_id && (props.secretHint || form.client_secret)),
);

const expiry = computed(() => {
    if (!form.secret_expires_on) return null;
    const days = Math.ceil((new Date(form.secret_expires_on).getTime() - Date.now()) / 86_400_000);
    if (days < 0)
        return { tone: 'text-rose-600', text: 'Expired — Microsoft sign-in will fail until you add a new secret.' };
    if (days <= 30)
        return {
            tone: 'text-amber-700 dark:text-amber-400',
            text: `Expires in ${days} day(s). Create a new secret soon.`,
        };
    return { tone: 'text-muted', text: `Valid for ${days} more days.` };
});

const addDomain = () => {
    const value = domain.value.trim().replace(/^@/, '').toLowerCase();
    if (value && !form.allowed_domains.includes(value)) form.allowed_domains.push(value);
    domain.value = '';
};

const copyCallback = async () => {
    await navigator.clipboard.writeText(props.callback);
    copied.value = true;
    setTimeout(() => (copied.value = false), 1500);
};

const save = () =>
    form.put('/system/microsoft', {
        preserveScroll: true,
        onSuccess: () => {
            form.reset('client_secret');
            replacingSecret.value = false;
        },
    });

const roleOptions = props.roles.map((role) => ({ value: role.id, label: role.name }));
</script>

<template>
    <SystemLayout section="Microsoft 365">
        <Head title="Microsoft 365 sign-in" />

        <form class="flex flex-col gap-3" @submit.prevent="save">
            <section class="panel">
                <div class="panel-head">
                    <span class="panel-title">App registration</span>
                    <span :class="configured ? 'badge-success' : 'badge-warning'" class="badge">
                        {{ configured ? 'Configured' : 'Not configured' }}
                    </span>
                </div>
                <div class="flex flex-col gap-3 p-4">
                    <FormRow
                        label="Directory (tenant) ID"
                        :error="form.errors.tenant_id"
                        hint="From Entra ID → Overview. A GUID or your verified domain; only your organization can sign in."
                    >
                        <input
                            v-model="form.tenant_id"
                            class="input max-w-md font-mono text-xs"
                            placeholder="00000000-0000-0000-0000-000000000000"
                            autocomplete="off"
                        />
                    </FormRow>
                    <FormRow label="Application (client) ID" :error="form.errors.client_id">
                        <input
                            v-model="form.client_id"
                            class="input max-w-md font-mono text-xs"
                            placeholder="00000000-0000-0000-0000-000000000000"
                            autocomplete="off"
                        />
                    </FormRow>
                    <FormRow
                        label="Client secret"
                        :error="form.errors.client_secret"
                        hint="Stored encrypted with APP_KEY. It is never shown again, not even to administrators."
                    >
                        <div v-if="secretHint && !replacingSecret" class="flex max-w-md items-center gap-2">
                            <span class="input flex items-center gap-2 bg-subtle font-mono text-xs text-muted">
                                <span class="size-1.5 rounded-full bg-emerald-500" />
                                Saved · ends in …{{ secretHint }}
                            </span>
                            <button type="button" class="btn shrink-0" @click="replacingSecret = true">Replace</button>
                        </div>
                        <div v-else class="flex max-w-md items-center gap-2">
                            <input
                                v-model="form.client_secret"
                                type="password"
                                class="input font-mono text-xs"
                                placeholder="Paste the secret Value (not the Secret ID)"
                                autocomplete="new-password"
                            />
                            <button
                                v-if="secretHint"
                                type="button"
                                class="btn shrink-0"
                                @click="
                                    replacingSecret = false;
                                    form.client_secret = '';
                                "
                            >
                                Cancel
                            </button>
                        </div>
                    </FormRow>
                    <FormRow label="Secret expires on" :error="form.errors.secret_expires_on">
                        <span class="w-44"><DatePicker v-model="form.secret_expires_on" placeholder="Optional" /></span>
                        <span v-if="expiry" :class="expiry.tone" class="text-[11.5px]">{{ expiry.text }}</span>
                    </FormRow>
                    <FormRow label="Redirect URI" hint="Add this as a Web redirect URI on the app registration.">
                        <div class="flex max-w-lg items-center gap-2">
                            <code class="input flex items-center overflow-x-auto bg-subtle font-mono text-xs">{{
                                callback
                            }}</code>
                            <button type="button" class="btn shrink-0" @click="copyCallback">
                                {{ copied ? 'Copied' : 'Copy' }}
                            </button>
                        </div>
                    </FormRow>
                </div>
            </section>

            <section class="panel">
                <div class="panel-head"><span class="panel-title">Sign-in</span></div>
                <div class="flex flex-col gap-3 p-4">
                    <FormRow label="Enabled" :error="form.errors.enabled">
                        <label class="flex h-7 items-center gap-2 text-[13px]">
                            <input v-model="form.enabled" type="checkbox" class="size-3.5 accent-brand" />
                            Show “Sign in with Microsoft” on the login page
                        </label>
                    </FormRow>
                    <FormRow
                        label="Allowed domains"
                        :error="form.errors.allowed_domains"
                        hint="Only these email domains may sign in. Leave empty to allow everyone in the tenant."
                    >
                        <div v-if="form.allowed_domains.length" class="flex max-w-md flex-wrap gap-1">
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
            </section>

            <details class="panel">
                <summary class="panel-head cursor-pointer select-none">
                    <span class="panel-title">How to set up the app registration</span>
                </summary>
                <ol class="list-decimal space-y-1 p-4 pl-9 text-xs text-muted">
                    <li>Microsoft Entra admin center → <b>App registrations</b> → <b>New registration</b>.</li>
                    <li><b>Supported account types</b>: “Accounts in this organizational directory only”.</li>
                    <li><b>Redirect URI</b>: platform “Web”, paste the redirect URI shown above.</li>
                    <li>
                        Copy the <b>Application (client) ID</b> and <b>Directory (tenant) ID</b> from the Overview page.
                    </li>
                    <li>
                        <b>Certificates &amp; secrets</b> → <b>New client secret</b>; copy its <b>Value</b> and expiry
                        date here.
                    </li>
                    <li>
                        <b>API permissions</b>: Microsoft Graph delegated <code>openid</code>, <code>profile</code>,
                        <code>email</code>, <code>User.Read</code> (granted by default).
                    </li>
                </ol>
            </details>
        </form>
    </SystemLayout>
</template>
