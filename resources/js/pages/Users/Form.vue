<script setup lang="ts">
import { Head, router, useForm, usePage } from '@inertiajs/vue3';
import { computed } from 'vue';

import ActionDock from '../../components/ActionDock.vue';
import AvatarUpload from '../../components/AvatarUpload.vue';
import RecordDrawer from '../../components/RecordDrawer.vue';
import { useRecordActions } from '../../composables/useRecordActions';
import { usePermissions } from '../../composables/usePermissions';
import AppLayout from '../../layouts/AppLayout.vue';
import type { DockAction, Role, SharedProps, User } from '../../types';

const props = defineProps<{ user: User | null; roles: Role[]; assigned: number[] }>();

const { can, hasRole } = usePermissions();
const currentUserId = usePage<SharedProps>().props.auth.user?.id;
const isSelf = computed(() => props.user?.id === currentUserId);

const form = useForm({
    name: props.user?.name ?? '',
    email: props.user?.email ?? '',
    password: '',
    password_confirmation: '',
    verified: props.user ? props.user.email_verified_at !== null : true,
    active: props.user?.is_active ?? true,
    must_change_password: props.user?.must_change_password ?? true,
    unlock: false,
    role_ids: [...props.assigned],
});

const roleOptions = computed(() =>
    props.roles
        .filter((role) => role.name !== 'Super Admin' || hasRole('Super Admin'))
        .map((role) => ({ value: role.id, label: role.name, hint: role.description ?? undefined })),
);

const submit = () =>
    props.user
        ? form.put(`/users/${props.user.uuid}`, { onFinish: () => form.reset('password', 'password_confirmation') })
        : form.post('/users', { onFinish: () => form.reset('password', 'password_confirmation') });

const record = useRecordActions(() => props.user?.name ?? 'User');

const destroy = () => {
    if (props.user && confirm(`Delete ${props.user.name} (${props.user.email})? This cannot be undone.`)) {
        router.delete(`/users/${props.user.uuid}`);
    }
};

const actions = computed<DockAction[]>(() => [
    {
        key: 'save',
        label: props.user ? 'Save changes' : 'Create user',
        icon: 'save',
        tone: 'primary',
        onClick: submit,
        busy: form.processing,
        badge: form.isDirty,
        shortcut: 'mod+s',
    },
    { key: 'back', label: 'Back to users', icon: 'back', group: 'nav', href: '/users' },
    ...(props.user
        ? ([
              ...record.actions([
                  { label: 'Copy email address', onClick: () => navigator.clipboard.writeText(props.user!.email) },
                  { label: 'Actions by this user', href: `/logs?user=${props.user.uuid}` },
                  { label: 'New user', href: '/users/create' },
              ]),
          ] satisfies DockAction[])
        : []),
    ...(props.user && can('users.delete') && !isSelf.value
        ? ([
              { key: 'delete', label: 'Delete user', icon: 'trash', tone: 'danger', onClick: destroy },
          ] satisfies DockAction[])
        : []),
]);

const locked = computed(() => props.user?.locked_until && new Date(props.user.locked_until) > new Date());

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
                    <div v-if="user" :class="field">
                        <span class="label sm:pt-1.5">Photo</span>
                        <AvatarUpload :user="user" :action="`/users/${user.uuid}/avatar`" />
                    </div>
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
                        <span class="label sm:pt-1.5">Status</span>
                        <span class="flex h-7 items-center gap-2 text-[13px]">
                            <input
                                v-model="form.active"
                                type="checkbox"
                                class="size-3.5 accent-brand"
                                :disabled="isSelf"
                            />
                            <span class="text-muted">Active — disabled accounts can't sign in and are signed out</span>
                        </span>
                    </label>
                    <label v-if="locked" :class="field">
                        <span class="label sm:pt-1.5">Locked</span>
                        <span class="flex h-7 items-center gap-2 text-[13px]">
                            <input v-model="form.unlock" type="checkbox" class="size-3.5 accent-brand" />
                            <span class="text-rose-600">
                                Locked after failed logins until {{ $datetime(user!.locked_until) }}. Tick to unlock.
                            </span>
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
                    <label :class="field">
                        <span class="label sm:pt-1.5">At next login</span>
                        <span class="flex h-7 items-center gap-2 text-[13px]">
                            <input v-model="form.must_change_password" type="checkbox" class="size-3.5 accent-brand" />
                            <span class="text-muted">Require the user to choose a new password</span>
                        </span>
                    </label>
                    <p class="text-[11.5px] text-muted sm:pl-[10.75rem]">
                        At least 12 characters with upper and lower case letters, a number and a symbol.
                    </p>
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
            </section>
        </form>

        <template #dock>
            <ActionDock :actions="actions" />
        </template>

        <RecordDrawer
            v-if="user"
            v-model:tab="record.drawer.value"
            kind="users"
            :id="user.uuid"
            :title="user.name"
            :can-edit="can('users.edit')"
        />
    </AppLayout>
</template>
