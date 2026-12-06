<script setup lang="ts">
import { Form, Head, usePage } from '@inertiajs/vue3';
import { computed } from 'vue';

import FormRow from '../../components/FormRow.vue';
import AccountLayout from '../../layouts/AccountLayout.vue';
import type { SharedProps } from '../../types';

interface Activity {
    id: number;
    level: string;
    event: string | null;
    message: string;
    context: { ip?: string } | null;
    logged_at: string;
}

defineProps<{ activity: Activity[] }>();

const page = usePage<SharedProps>();
const user = computed(() => page.props.auth.user!);
const local = computed(() => user.value.auth_source === 'local');

const methods: Record<string, { label: string; detail: string }> = {
    local: { label: 'Password', detail: 'You sign in with your email and a password set in this app.' },
    ldap: { label: 'Company directory', detail: 'You sign in with your Active Directory account and password.' },
    microsoft: { label: 'Microsoft 365', detail: 'You sign in with your work Microsoft account.' },
};

const describe = (entry: Activity) =>
    ({
        'auth.login': 'Signed in',
        'auth.logout': 'Signed out',
        'auth.failed': 'Failed sign-in',
        'auth.locked': 'Account locked',
        'auth.locked_attempt': 'Sign-in blocked (locked)',
        'auth.disabled_attempt': 'Sign-in blocked (disabled)',
        'auth.sso_refused': 'Microsoft sign-in refused',
        'password.updated': 'Password changed',
    })[entry.event ?? ''] ?? entry.message;
</script>

<template>
    <AccountLayout section="Security & sign-in">
        <Head title="Security & sign-in" />

        <section class="panel">
            <div class="panel-head"><span class="panel-title">Sign-in method</span></div>
            <div class="flex items-center gap-3 p-4">
                <span class="flex size-9 items-center justify-center rounded bg-brand-soft text-brand">
                    <svg viewBox="0 0 24 24" class="size-4" fill="none" stroke="currentColor" stroke-width="1.8">
                        <path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10" />
                    </svg>
                </span>
                <div class="min-w-0 flex-1">
                    <div class="text-[13px] font-medium">
                        {{ methods[user.auth_source]?.label ?? user.auth_source }}
                    </div>
                    <div class="text-xs text-muted">{{ methods[user.auth_source]?.detail }}</div>
                </div>
                <div v-if="local" class="text-right text-xs text-muted">
                    Password last changed<br />
                    <span class="text-fg">{{
                        user.password_changed_at ? $date(user.password_changed_at) : 'Never'
                    }}</span>
                </div>
            </div>
        </section>

        <Form
            v-if="local"
            v-slot="{ errors, processing, recentlySuccessful }"
            action="/profile/security"
            method="put"
            reset-on-success
            :reset-on-error="['password', 'password_confirmation', 'current_password']"
            :options="{ preserveScroll: true }"
            class="panel"
        >
            <div class="panel-head"><span class="panel-title">Change password</span></div>

            <div
                v-if="user.must_change_password"
                class="border-b border-amber-500/30 bg-amber-500/10 px-4 py-2 text-xs text-amber-800 dark:text-amber-300"
            >
                Your administrator requires you to choose a new password before you continue.
            </div>

            <div class="flex flex-col gap-3 p-4">
                <FormRow label="Current password" :error="errors.current_password">
                    <input
                        name="current_password"
                        type="password"
                        autocomplete="current-password"
                        class="input max-w-sm"
                    />
                </FormRow>
                <FormRow
                    label="New password"
                    :error="errors.password"
                    hint="At least 12 characters with upper and lower case letters, a number and a symbol."
                >
                    <input name="password" type="password" autocomplete="new-password" class="input max-w-sm" />
                </FormRow>
                <FormRow label="Confirm new password">
                    <input
                        name="password_confirmation"
                        type="password"
                        autocomplete="new-password"
                        class="input max-w-sm"
                    />
                </FormRow>
                <p class="text-[11.5px] text-muted sm:pl-[11.75rem]">
                    Changing your password signs you out everywhere else.
                </p>
            </div>

            <div class="flex items-center justify-end gap-2 border-t border-line bg-subtle px-4 py-2">
                <span v-if="recentlySuccessful" class="text-xs text-emerald-600">Password changed</span>
                <button type="submit" :disabled="processing" class="btn btn-primary">Change password</button>
            </div>
        </Form>

        <section v-else class="panel p-4 text-xs text-muted">
            Your password is managed by your organization. Change it there; this app never stores it.
        </section>

        <section class="panel overflow-hidden">
            <div class="panel-head">
                <span class="panel-title">Recent activity</span>
                <span class="text-xs text-muted">Not you? Change your password and tell IT.</span>
            </div>
            <table class="data-table">
                <thead>
                    <tr>
                        <th>Activity</th>
                        <th>IP address</th>
                        <th class="text-right">When</th>
                    </tr>
                </thead>
                <tbody>
                    <tr v-for="entry in activity" :key="entry.id">
                        <td>
                            <span
                                :class="entry.level === 'warning' ? 'bg-amber-500' : 'bg-emerald-500'"
                                class="mr-2 inline-block size-1.5 rounded-full"
                            />
                            {{ describe(entry) }}
                        </td>
                        <td class="font-mono text-[11.5px] text-muted">{{ entry.context?.ip ?? '—' }}</td>
                        <td class="text-right text-muted tabular-nums">{{ $datetime(entry.logged_at) }}</td>
                    </tr>
                    <tr v-if="!activity.length">
                        <td colspan="3" class="h-14 text-center text-muted">No activity yet.</td>
                    </tr>
                </tbody>
            </table>
        </section>
    </AccountLayout>
</template>
