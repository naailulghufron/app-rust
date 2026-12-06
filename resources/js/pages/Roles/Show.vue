<script setup lang="ts">
import { Head, Link, router, useForm, usePage } from '@inertiajs/vue3';
import { computed, ref } from 'vue';

import ActionDock from '../../components/ActionDock.vue';
import RecordDrawer from '../../components/RecordDrawer.vue';
import { useRecordActions } from '../../composables/useRecordActions';
import Icon from '../../components/Icon.vue';
import PermissionMatrix from '../../components/PermissionMatrix.vue';
import { usePermissions } from '../../composables/usePermissions';
import AppLayout from '../../layouts/AppLayout.vue';
import type { DockAction, Permission, Role, SharedProps, User } from '../../types';

const props = defineProps<{
    role: Role & { created_at: string; updated_at: string };
    permissions: Permission[];
    granted: number[];
    members: User[];
}>();

const { can, hasRole } = usePermissions();
const currentUserId = usePage<SharedProps>().props.auth.user?.id;
const isSuperAdmin = computed(() => props.role.name === 'Super Admin');
const canManageMembers = computed(() => can('roles.edit') && (!isSuperAdmin.value || hasRole('Super Admin')));

const tab = ref<'permissions' | 'members'>('permissions');
const memberSearch = ref('');
const adding = useForm<{ user_ids: number[] }>({ user_ids: [] });

const filteredMembers = computed(() => {
    const term = memberSearch.value.trim().toLowerCase();
    return props.members.filter((user) => !term || `${user.name} ${user.email}`.toLowerCase().includes(term));
});

const addMembers = () =>
    adding.post(`/roles/${props.role.uuid}/members`, { preserveScroll: true, onSuccess: () => adding.reset() });

const remove = (user: User) => {
    if (confirm(`Remove ${user.name} from ${props.role.name}?`)) {
        router.delete(`/roles/${props.role.uuid}/members/${user.uuid}`, { preserveScroll: true });
    }
};

const record = useRecordActions(() => props.role.name);

const actions = computed<DockAction[]>(() => [
    ...(can('roles.edit') && !isSuperAdmin.value
        ? ([
              {
                  key: 'edit',
                  label: 'Edit role',
                  icon: 'edit',
                  tone: 'primary',
                  href: `/roles/${props.role.uuid}/edit`,
              },
          ] satisfies DockAction[])
        : []),
    { key: 'back', label: 'Back to roles', icon: 'back', group: 'nav', href: '/roles' },
    ...record.actions(),
    {
        key: 'view',
        label: 'Show',
        icon: 'list',
        group: 'view',
        menu: [
            { label: 'Permissions', onClick: () => (tab.value = 'permissions') },
            { label: `Members (${props.members.length})`, onClick: () => (tab.value = 'members') },
        ],
    },
    ...(canManageMembers.value
        ? ([
              {
                  key: 'members',
                  label: 'Add members',
                  icon: 'users',
                  group: 'view',
                  onClick: () => (tab.value = 'members'),
              },
          ] satisfies DockAction[])
        : []),
    ...(can('roles.delete') && !isSuperAdmin.value
        ? ([
              { key: 'delete', label: 'Delete role', icon: 'trash', tone: 'danger', onClick: destroy },
          ] satisfies DockAction[])
        : []),
]);

const destroy = () => {
    if (confirm(`Delete role "${props.role.name}"? ${props.members.length} member(s) lose its permissions.`)) {
        router.delete(`/roles/${props.role.uuid}`);
    }
};
</script>

<template>
    <AppLayout :title="role.name" :breadcrumbs="['Home', 'Users & access', 'Roles', role.name]">
        <Head :title="role.name" />

        <div class="flex max-w-6xl flex-col gap-3">
            <section class="panel grid gap-px overflow-hidden bg-line sm:grid-cols-4">
                <div class="bg-surface px-4 py-3 sm:col-span-2">
                    <div class="text-[11px] font-medium tracking-wide text-muted uppercase">Description</div>
                    <div class="mt-0.5 text-[13px]">{{ role.description || '—' }}</div>
                </div>
                <div class="bg-surface px-4 py-3">
                    <div class="text-[11px] font-medium tracking-wide text-muted uppercase">Permissions</div>
                    <div class="mt-0.5 text-xl font-semibold tabular-nums">
                        {{ isSuperAdmin ? 'All' : `${granted.length}/${permissions.length}` }}
                    </div>
                </div>
                <div class="bg-surface px-4 py-3">
                    <div class="text-[11px] font-medium tracking-wide text-muted uppercase">Members</div>
                    <div class="mt-0.5 text-xl font-semibold tabular-nums">{{ $number(members.length) }}</div>
                </div>
            </section>

            <p
                v-if="isSuperAdmin"
                class="rounded border border-amber-500/30 bg-amber-500/10 px-3 py-2 text-xs text-amber-800 dark:text-amber-300"
            >
                System role: grants every permission, including ones added later. It can't be edited or deleted. Only
                Super Admins can change its members.
            </p>

            <section class="panel overflow-hidden">
                <div class="flex border-b border-line px-1">
                    <button
                        v-for="item in [
                            { id: 'permissions', label: 'Permissions' },
                            { id: 'members', label: `Members (${members.length})` },
                        ] as const"
                        :key="item.id"
                        :class="
                            tab === item.id ? 'border-brand text-brand' : 'border-transparent text-muted hover:text-fg'
                        "
                        class="-mb-px border-b-2 px-3 py-2 text-[13px] font-medium"
                        @click="tab = item.id"
                    >
                        {{ item.label }}
                    </button>
                </div>

                <PermissionMatrix
                    v-if="tab === 'permissions'"
                    :model-value="granted"
                    :permissions="permissions"
                    :all-granted="isSuperAdmin"
                    readonly
                />

                <template v-else>
                    <div class="flex flex-wrap items-start gap-2 border-b border-line px-3 py-2">
                        <div class="relative w-56">
                            <Icon name="search" class="absolute top-1/2 left-2 size-3.5 -translate-y-1/2 text-muted" />
                            <input
                                v-model="memberSearch"
                                type="search"
                                placeholder="Filter members"
                                class="input pl-7"
                            />
                        </div>
                        <form
                            v-if="canManageMembers"
                            class="ml-auto flex items-start gap-2"
                            @submit.prevent="addMembers"
                        >
                            <span class="w-72">
                                <SelectBox
                                    v-model="adding.user_ids"
                                    url="/options/users"
                                    multiple
                                    placeholder="Add people…"
                                />
                            </span>
                            <button
                                type="submit"
                                class="btn btn-primary"
                                :disabled="!adding.user_ids.length || adding.processing"
                            >
                                <Icon name="plus" class="size-3.5" />Add
                            </button>
                        </form>
                    </div>

                    <table class="data-table">
                        <thead>
                            <tr>
                                <th>Name</th>
                                <th>Email</th>
                                <th>Status</th>
                                <th>Last sign-in</th>
                                <th v-if="canManageMembers" class="w-20" />
                            </tr>
                        </thead>
                        <tbody>
                            <tr v-for="user in filteredMembers" :key="user.id">
                                <td>
                                    <div class="flex items-center gap-2">
                                        <span class="avatar size-6 text-[10px]">{{
                                            user.name.charAt(0).toUpperCase()
                                        }}</span>
                                        <Link
                                            v-if="can('users.edit')"
                                            :href="`/users/${user.uuid}/edit`"
                                            class="font-medium hover:text-brand hover:underline"
                                        >
                                            {{ user.name }}
                                        </Link>
                                        <span v-else class="font-medium">{{ user.name }}</span>
                                    </div>
                                </td>
                                <td class="text-muted">{{ user.email }}</td>
                                <td>
                                    <span
                                        :class="user.is_active ? 'badge-success' : 'bg-zinc-500/15 text-muted'"
                                        class="badge"
                                    >
                                        {{ user.is_active ? 'Active' : 'Disabled' }}
                                    </span>
                                </td>
                                <td class="text-muted tabular-nums">
                                    {{ user.last_login_at ? $datetime(user.last_login_at) : 'Never' }}
                                </td>
                                <td v-if="canManageMembers" class="text-right">
                                    <button
                                        v-if="user.id !== currentUserId"
                                        class="text-xs font-medium text-rose-600 hover:underline"
                                        @click="remove(user)"
                                    >
                                        Remove
                                    </button>
                                    <span v-else class="text-[11px] text-muted">You</span>
                                </td>
                            </tr>
                            <tr v-if="!filteredMembers.length">
                                <td :colspan="canManageMembers ? 5 : 4" class="h-16 text-center text-muted">
                                    {{ members.length ? 'No members match the filter.' : 'No members yet.' }}
                                </td>
                            </tr>
                        </tbody>
                    </table>
                </template>
            </section>

            <p class="text-[11px] text-muted">
                Created {{ $datetime(role.created_at) }} · Modified {{ $datetime(role.updated_at) }}
            </p>
        </div>
        <template #dock>
            <ActionDock :actions="actions" />
        </template>

        <RecordDrawer
            v-model:tab="record.drawer.value"
            kind="roles"
            :id="role.uuid"
            :title="role.name"
            :can-edit="can('roles.edit')"
        />
    </AppLayout>
</template>
