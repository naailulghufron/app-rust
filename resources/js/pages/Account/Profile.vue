<script setup lang="ts">
import { Form, Head, usePage } from '@inertiajs/vue3';
import { computed } from 'vue';

import AvatarUpload from '../../components/AvatarUpload.vue';
import FormRow from '../../components/FormRow.vue';
import AccountLayout from '../../layouts/AccountLayout.vue';
import type { SharedProps } from '../../types';

const page = usePage<SharedProps>();
const user = computed(() => page.props.auth.user!);
const managed = computed(() => user.value.auth_source !== 'local');
</script>

<template>
    <AccountLayout section="Personal info">
        <Head title="Personal info" />

        <Form
            v-slot="{ errors, processing, recentlySuccessful }"
            action="/profile"
            method="put"
            :options="{ preserveScroll: true }"
            class="panel"
        >
            <div class="panel-head"><span class="panel-title">Personal info</span></div>

            <div class="flex flex-col gap-3 p-4">
                <FormRow label="Photo">
                    <AvatarUpload :user="user" action="/profile/avatar" />
                </FormRow>
                <FormRow label="Display name" :error="errors.name">
                    <input name="name" :value="user.name" autocomplete="name" class="input max-w-sm" />
                </FormRow>
                <FormRow
                    label="Email"
                    :error="errors.email"
                    :hint="managed ? 'Managed by your organization. Ask IT to change it.' : 'Used to sign in.'"
                >
                    <input
                        name="email"
                        type="email"
                        :value="user.email"
                        autocomplete="email"
                        :readonly="managed"
                        :class="{ 'bg-subtle text-muted': managed }"
                        class="input max-w-sm"
                    />
                </FormRow>
            </div>

            <div class="flex items-center justify-end gap-2 border-t border-line bg-subtle px-4 py-2">
                <span v-if="recentlySuccessful" class="text-xs text-emerald-600">Saved</span>
                <button type="submit" :disabled="processing" class="btn btn-primary">Save</button>
            </div>
        </Form>

        <section class="panel">
            <div class="panel-head"><span class="panel-title">Account details</span></div>
            <dl class="grid grid-cols-[11rem_1fr] gap-x-3 gap-y-1.5 p-4 text-xs">
                <dt class="text-muted">Roles</dt>
                <dd>{{ page.props.auth.roles.join(', ') || 'None' }}</dd>
                <dt class="text-muted">Member since</dt>
                <dd>{{ $date(user.created_at) }}</dd>
                <dt class="text-muted">Email verified</dt>
                <dd>{{ user.email_verified_at ? $date(user.email_verified_at) : 'Not verified' }}</dd>
                <dt class="text-muted">Last sign-in</dt>
                <dd>
                    {{ user.last_login_at ? $datetime(user.last_login_at) : '—' }}
                    <span v-if="user.last_login_ip" class="text-muted">from {{ user.last_login_ip }}</span>
                </dd>
            </dl>
        </section>
    </AccountLayout>
</template>
