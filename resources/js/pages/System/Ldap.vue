<script setup lang="ts">
import { Head, router, useForm } from '@inertiajs/vue3';
import { ref } from 'vue';

import FormRow from '../../components/FormRow.vue';
import SystemLayout from '../../layouts/SystemLayout.vue';
import type { Role } from '../../types';

interface LdapSettings {
    enabled: boolean;
    host: string;
    port: number;
    encryption: 'none' | 'starttls' | 'ldaps';
    baseDn: string;
    bindDn: string;
    userFilter: string;
    emailAttribute: string;
    nameAttribute: string;
    autoCreate: boolean;
    defaultRoleId: number | null;
    timeoutSeconds: number;
}

const props = defineProps<{ settings: LdapSettings; hasBindPassword: boolean; roles: Role[] }>();

const form = useForm({
    enabled: props.settings.enabled,
    host: props.settings.host,
    port: props.settings.port,
    encryption: props.settings.encryption,
    base_dn: props.settings.baseDn,
    bind_dn: props.settings.bindDn,
    bind_password: '',
    user_filter: props.settings.userFilter,
    email_attribute: props.settings.emailAttribute,
    name_attribute: props.settings.nameAttribute,
    auto_create: props.settings.autoCreate,
    default_role_id: props.settings.defaultRoleId,
    timeout_seconds: props.settings.timeoutSeconds,
});

const testResult = ref<string | null>(null);
const testing = ref(false);

router.on('flash', (event) => {
    const result = event.detail.flash.directoryTest;
    if (typeof result === 'string') testResult.value = result;
});

const encryptions = [
    { value: 'starttls', label: 'StartTLS (port 389)' },
    { value: 'ldaps', label: 'LDAPS (port 636)' },
    { value: 'none', label: 'None — not recommended' },
];
const presets = {
    ad: {
        user_filter:
            '(&(objectClass=user)(|(sAMAccountName={username})(userPrincipalName={username})(mail={username})))',
        email_attribute: 'mail',
        name_attribute: 'displayName',
    },
    openldap: {
        user_filter: '(&(objectClass=inetOrgPerson)(|(uid={username})(mail={username})))',
        email_attribute: 'mail',
        name_attribute: 'cn',
    },
};
const roleOptions = props.roles.map((role) => ({ value: role.id, label: role.name }));

const save = () => form.put('/system/ldap', { preserveScroll: true, onSuccess: () => form.reset('bind_password') });
const test = () =>
    router.post(
        '/system/ldap/test',
        {},
        {
            preserveScroll: true,
            onStart: () => (testing.value = true),
            onFinish: () => (testing.value = false),
        },
    );
</script>

<template>
    <SystemLayout section="Active Directory">
        <Head title="Active Directory sign-in" />

        <form class="panel" @submit.prevent="save">
            <div class="panel-head">
                <span class="panel-title">Directory server</span>
                <label class="flex items-center gap-2 text-xs font-medium">
                    <input v-model="form.enabled" type="checkbox" class="size-3.5 accent-brand" />
                    Enable directory sign-in
                </label>
            </div>
            <div class="flex flex-col gap-3 p-4">
                <FormRow
                    label="Host"
                    :error="form.errors.host"
                    hint="Domain controller or LDAP server, e.g. dc01.corp.local"
                >
                    <input v-model="form.host" class="input max-w-sm" placeholder="dc01.corp.local" />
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
                <FormRow label="Base DN" :error="form.errors.base_dn">
                    <input
                        v-model="form.base_dn"
                        class="input max-w-lg font-mono text-xs"
                        placeholder="DC=corp,DC=local"
                    />
                </FormRow>
                <FormRow
                    label="Bind DN"
                    :error="form.errors.bind_dn"
                    hint="A read-only service account used to look users up."
                >
                    <input
                        v-model="form.bind_dn"
                        class="input max-w-lg font-mono text-xs"
                        placeholder="CN=svc-app,OU=Service Accounts,DC=corp,DC=local"
                    />
                </FormRow>
                <FormRow
                    label="Bind password"
                    :error="form.errors.bind_password"
                    :hint="
                        hasBindPassword
                            ? 'Saved (encrypted). Leave blank to keep it.'
                            : 'Stored encrypted with APP_KEY.'
                    "
                >
                    <input
                        v-model="form.bind_password"
                        type="password"
                        autocomplete="new-password"
                        class="input max-w-sm"
                    />
                </FormRow>
            </div>

            <div class="panel-head border-t">
                <span class="panel-title">User lookup</span>
                <span class="flex gap-1">
                    <button type="button" class="btn" @click="Object.assign(form, presets.ad)">Active Directory</button>
                    <button type="button" class="btn" @click="Object.assign(form, presets.openldap)">OpenLDAP</button>
                </span>
            </div>
            <div class="flex flex-col gap-3 p-4">
                <FormRow
                    label="User filter"
                    :error="form.errors.user_filter"
                    hint="{username} is replaced with what the user types, safely escaped."
                >
                    <textarea
                        v-model="form.user_filter"
                        rows="2"
                        class="input h-auto max-w-lg py-1 font-mono text-xs"
                    />
                </FormRow>
                <FormRow
                    label="Email / name attribute"
                    :error="form.errors.email_attribute || form.errors.name_attribute"
                >
                    <div class="flex max-w-sm gap-2">
                        <input v-model="form.email_attribute" class="input font-mono text-xs" />
                        <input v-model="form.name_attribute" class="input font-mono text-xs" />
                    </div>
                </FormRow>
                <FormRow label="Timeout" :error="form.errors.timeout_seconds">
                    <span class="w-28"
                        ><NumberInput v-model="form.timeout_seconds" :min="1" :max="30" suffix="sec"
                    /></span>
                </FormRow>
            </div>

            <div class="panel-head border-t"><span class="panel-title">Accounts</span></div>
            <div class="flex flex-col gap-3 p-4">
                <FormRow label="New users">
                    <label class="flex h-7 items-center gap-2 text-[13px]">
                        <input v-model="form.auto_create" type="checkbox" class="size-3.5 accent-brand" />
                        Create an account the first time a directory user signs in
                    </label>
                </FormRow>
                <FormRow label="Default role">
                    <span class="max-w-xs">
                        <SelectBox
                            v-model="form.default_role_id"
                            :options="roleOptions"
                            placeholder="No role"
                            :disabled="!form.auto_create"
                        />
                    </span>
                </FormRow>
                <p class="text-[11.5px] text-muted sm:pl-[11.75rem]">
                    Directory users sign in with their directory password; this app never stores it. Disable or lock
                    them here, or in the directory.
                </p>
            </div>

            <div
                v-if="testResult"
                :class="testResult.startsWith('Connected') ? 'text-emerald-700 dark:text-emerald-400' : 'text-rose-600'"
                class="border-t border-line px-4 py-2 text-xs"
            >
                {{ testResult }}
            </div>

            <div class="flex justify-end gap-2 border-t border-line bg-subtle px-4 py-2">
                <button type="button" class="btn" :disabled="testing || form.isDirty" @click="test">
                    {{ testing ? 'Testing…' : 'Test saved settings' }}
                </button>
                <button type="submit" :disabled="form.processing" class="btn btn-primary">Save</button>
            </div>
        </form>
    </SystemLayout>
</template>
