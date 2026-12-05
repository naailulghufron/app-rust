<script setup lang="ts">
import { Head, Link, useForm, usePage } from '@inertiajs/vue3';
import { computed } from 'vue';

import { usePermissions } from '../../composables/usePermissions';
import AppLayout from '../../layouts/AppLayout.vue';
import type { Role, SharedProps, User } from '../../types';

const props = defineProps<{ user: User | null; roles: Role[]; assigned: number[] }>();

const { hasRole } = usePermissions();
const currentUserId = usePage<SharedProps>().props.auth.user?.id;
const isSelf = computed(() => props.user?.id === currentUserId);

const form = useForm({
    name: props.user?.name ?? '',
    email: props.user?.email ?? '',
    password: '',
    password_confirmation: '',
    verified: props.user ? props.user.email_verified_at !== null : true,
    role_ids: [...props.assigned],
});

const roleOptions = computed(() =>
    props.roles
        .filter((role) => role.name !== 'Super Admin' || hasRole('Super Admin'))
        .map((role) => ({ value: role.id, label: role.name, hint: role.description ?? undefined })),
);

const submit = () =>
    props.user
        ? form.put(`/users/${props.user.id}`, { onFinish: () => form.reset('password', 'password_confirmation') })
        : form.post('/users', { onFinish: () => form.reset('password', 'password_confirmation') });

const field = 'grid items-start gap-1 sm:grid-cols-[10rem_1fr] sm:gap-3';
</script>

<template>
    <AppLayout
        :title="user ? `Edit user: ${user.name}` : 'New user'"
        :breadcrumbs="['Home', 'Administration', 'Users', user ? 'Edit' : 'New']"
    >
        <Head :title="user ? 'Edit user' : 'New user'" />

        <form class="flex max-w-3xl flex-col gap-3" @submit.prevent="submit">
            <section class="panel">
                <div class="panel-head"><span class="panel-title">Account</span></div>
                <div class="flex flex-col gap-3 p-4">
                    <label :class="field">
                        <span class="label sm:pt-1.5">Name</span>
                        <span class="flex flex-col gap-1">
                            <input v-model="form.name" class="input max-w-sm" autocomplete="off" />
                            <span v-if="form.errors.name" class="text-[11.5px] text-rose-600">{{
                                form.errors.name
                            }}</span>
                        </span>
                    </label>
                    <label :class="field">
                        <span class="label sm:pt-1.5">Email</span>
                        <span class="flex flex-col gap-1">
                            <input v-model="form.email" type="email" class="input max-w-sm" autocomplete="off" />
                            <span v-if="form.errors.email" class="text-[11.5px] text-rose-600">{{
                                form.errors.email
                            }}</span>
                        </span>
                    </label>
                    <label :class="field">
                        <span class="label sm:pt-1.5">Email verified</span>
                        <span class="flex h-7 items-center gap-2 text-[13px]">
                            <input v-model="form.verified" type="checkbox" class="size-3.5 accent-brand" />
                            <span class="text-muted">Mark the email address as verified</span>
                        </span>
                    </label>
                </div>
            </section>

            <section class="panel">
                <div class="panel-head">
                    <span class="panel-title">Password</span>
                    <span v-if="user" class="text-xs text-muted">Leave blank to keep the current password</span>
                </div>
                <div class="flex flex-col gap-3 p-4">
                    <label :class="field">
                        <span class="label sm:pt-1.5">{{ user ? 'New password' : 'Password' }}</span>
                        <span class="flex flex-col gap-1">
                            <input
                                v-model="form.password"
                                type="password"
                                class="input max-w-sm"
                                autocomplete="new-password"
                            />
                            <span v-if="form.errors.password" class="text-[11.5px] text-rose-600">{{
                                form.errors.password
                            }}</span>
                        </span>
                    </label>
                    <label :class="field">
                        <span class="label sm:pt-1.5">Confirm password</span>
                        <input
                            v-model="form.password_confirmation"
                            type="password"
                            class="input max-w-sm"
                            autocomplete="new-password"
                        />
                    </label>
                </div>
            </section>

            <section class="panel">
                <div class="panel-head"><span class="panel-title">Access</span></div>
                <div class="flex flex-col gap-3 p-4">
                    <label :class="field">
                        <span class="label sm:pt-1.5">Roles</span>
                        <span class="flex max-w-md flex-col gap-1">
                            <SelectBox
                                v-model="form.role_ids"
                                :options="roleOptions"
                                multiple
                                placeholder="No roles"
                                :disabled="isSelf"
                            />
                            <span v-if="isSelf" class="text-[11.5px] text-muted">You can't change your own roles.</span>
                            <span v-if="form.errors.role_ids" class="text-[11.5px] text-rose-600">{{
                                form.errors.role_ids
                            }}</span>
                        </span>
                    </label>
                </div>
                <div class="flex items-center justify-end gap-2 border-t border-line bg-subtle px-4 py-2">
                    <Link href="/users" class="btn">Cancel</Link>
                    <button type="submit" :disabled="form.processing" class="btn btn-primary">
                        {{ user ? 'Save changes' : 'Create user' }}
                    </button>
                </div>
            </section>
        </form>
    </AppLayout>
</template>
