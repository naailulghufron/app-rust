<script setup lang="ts">
import { Head, Link, router } from '@inertiajs/vue3';
import { computed, ref } from 'vue';

import Icon from '../../components/Icon.vue';
import { usePermissions } from '../../composables/usePermissions';
import AppLayout from '../../layouts/AppLayout.vue';
import type { Role } from '../../types';

const props = defineProps<{
    roles: { role: Role & { updated_at: string }; members: string[] }[];
    totalPermissions: number;
}>();

const { can } = usePermissions();
const search = ref('');

const rows = computed(() => {
    const term = search.value.trim().toLowerCase();
    return props.roles.filter(
        ({ role }) => !term || `${role.name} ${role.description ?? ''}`.toLowerCase().includes(term),
    );
});

const isSuperAdmin = (role: Role) => role.name === 'Super Admin';
const coverage = (role: Role) =>
    isSuperAdmin(role) ? 100 : Math.round(((role.permissions_count ?? 0) / Math.max(1, props.totalPermissions)) * 100);
const initials = (name: string) =>
    name
        .split(' ')
        .map((part) => part[0])
        .slice(0, 2)
        .join('')
        .toUpperCase();

const open = (role: Role) => router.visit(`/roles/${role.uuid}`);
</script>

<template>
    <AppLayout title="Roles & permissions" :breadcrumbs="['Home', 'Users & access', 'Roles']">
        <Head title="Roles" />

        <template #actions>
            <Link v-if="can('roles.create')" href="/roles/create" class="btn btn-primary">
                <Icon name="plus" class="size-3.5" />New role
            </Link>
        </template>

        <section class="panel overflow-hidden">
            <div class="flex flex-wrap items-center gap-2 border-b border-line px-3 py-2">
                <div class="relative w-64">
                    <Icon name="search" class="absolute top-1/2 left-2 size-3.5 -translate-y-1/2 text-muted" />
                    <input v-model="search" type="search" placeholder="Filter roles" class="input pl-7" />
                </div>
                <span class="ml-auto text-xs text-muted tabular-nums">
                    {{ $number(rows.length) }} roles · {{ $number(totalPermissions) }} permissions
                </span>
            </div>

            <div class="overflow-x-auto">
                <table class="data-table">
                    <thead>
                        <tr>
                            <th>Role</th>
                            <th>Description</th>
                            <th class="w-48">Permissions</th>
                            <th class="w-48">Members</th>
                            <th class="w-36">Modified</th>
                        </tr>
                    </thead>
                    <tbody>
                        <tr v-for="{ role, members } in rows" :key="role.id" class="cursor-pointer" @click="open(role)">
                            <td>
                                <div class="flex items-center gap-2">
                                    <span
                                        :class="
                                            isSuperAdmin(role)
                                                ? 'bg-amber-500/15 text-amber-600'
                                                : 'bg-brand-soft text-brand'
                                        "
                                        class="flex size-6 items-center justify-center rounded"
                                    >
                                        <Icon name="shield" class="size-3.5" />
                                    </span>
                                    <Link
                                        :href="`/roles/${role.uuid}`"
                                        class="font-medium hover:text-brand hover:underline"
                                        @click.stop
                                    >
                                        {{ role.name }}
                                    </Link>
                                    <span
                                        v-if="isSuperAdmin(role)"
                                        class="badge bg-amber-500/15 text-amber-700 dark:text-amber-400"
                                    >
                                        System
                                    </span>
                                </div>
                            </td>
                            <td class="max-w-0 truncate text-muted" :title="role.description ?? ''">
                                {{ role.description }}
                            </td>
                            <td>
                                <div class="flex items-center gap-2">
                                    <div class="h-1.5 flex-1 overflow-hidden rounded-full bg-subtle">
                                        <div
                                            :class="isSuperAdmin(role) ? 'bg-amber-500' : 'bg-brand'"
                                            class="h-full"
                                            :style="{ width: `${coverage(role)}%` }"
                                        />
                                    </div>
                                    <span class="w-12 text-right text-xs tabular-nums">
                                        {{
                                            isSuperAdmin(role) ? 'All' : `${role.permissions_count}/${totalPermissions}`
                                        }}
                                    </span>
                                </div>
                            </td>
                            <td>
                                <div class="flex items-center gap-2">
                                    <div class="flex -space-x-1.5">
                                        <span
                                            v-for="name in members"
                                            :key="name"
                                            :title="name"
                                            class="avatar size-6 text-[9.5px] ring-2 ring-surface"
                                        >
                                            {{ initials(name) }}
                                        </span>
                                    </div>
                                    <span class="text-xs text-muted tabular-nums">
                                        {{ role.users_count ? $number(role.users_count) : 'No members' }}
                                    </span>
                                </div>
                            </td>
                            <td class="text-muted tabular-nums">{{ $date(role.updated_at) }}</td>
                        </tr>
                        <tr v-if="!rows.length">
                            <td colspan="5" class="h-16 text-center text-muted">No roles match the filter.</td>
                        </tr>
                    </tbody>
                </table>
            </div>
        </section>
    </AppLayout>
</template>
