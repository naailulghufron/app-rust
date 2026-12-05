<script setup lang="ts">
import { Head, Link, router } from '@inertiajs/vue3';

import Icon from '../../components/Icon.vue';
import { usePermissions } from '../../composables/usePermissions';
import AppLayout from '../../layouts/AppLayout.vue';
import type { Role } from '../../types';

defineProps<{ roles: Role[] }>();

const { can } = usePermissions();

const destroy = (role: Role) => {
    if (confirm(`Delete role "${role.name}"? Users lose its permissions.`)) {
        router.delete(`/roles/${role.id}`, { preserveScroll: true });
    }
};

const isSuperAdmin = (role: Role) => role.name === 'Super Admin';
</script>

<template>
    <AppLayout title="Roles & Permissions" :breadcrumbs="['Home', 'Administration', 'Roles']">
        <Head title="Roles" />

        <template #actions>
            <Link v-if="can('roles.create')" href="/roles/create" class="btn btn-primary">
                <Icon name="plus" class="size-3.5" />New role
            </Link>
        </template>

        <section class="panel overflow-hidden">
            <div class="overflow-x-auto">
                <table class="data-table">
                    <thead>
                        <tr>
                            <th>Role</th>
                            <th>Description</th>
                            <th class="text-right">Permissions</th>
                            <th class="text-right">Users</th>
                            <th class="w-20" />
                        </tr>
                    </thead>
                    <tbody>
                        <tr v-for="role in roles" :key="role.id">
                            <td>
                                <div class="flex items-center gap-2">
                                    <Icon name="shield" class="size-3.5 text-brand" />
                                    <span class="font-medium">{{ role.name }}</span>
                                </div>
                            </td>
                            <td class="text-muted">{{ role.description }}</td>
                            <td class="text-right tabular-nums">
                                <span v-if="isSuperAdmin(role)" class="badge badge-success">All</span>
                                <template v-else>{{ role.permissions_count }}</template>
                            </td>
                            <td class="text-right tabular-nums">{{ $number(role.users_count) }}</td>
                            <td class="text-right">
                                <div v-if="!isSuperAdmin(role)" class="flex justify-end gap-0.5">
                                    <Link
                                        v-if="can('roles.edit')"
                                        :href="`/roles/${role.id}/edit`"
                                        title="Edit"
                                        class="rounded p-1 text-muted hover:bg-subtle hover:text-brand"
                                    >
                                        <Icon name="edit" class="size-3.5" />
                                    </Link>
                                    <button
                                        v-if="can('roles.delete')"
                                        title="Delete"
                                        class="rounded p-1 text-muted hover:bg-subtle hover:text-rose-600"
                                        @click="destroy(role)"
                                    >
                                        <Icon name="trash" class="size-3.5" />
                                    </button>
                                </div>
                                <span v-else class="text-[11px] text-muted">System</span>
                            </td>
                        </tr>
                    </tbody>
                </table>
            </div>
        </section>
    </AppLayout>
</template>
