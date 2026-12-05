<script setup lang="ts">
import { Head, Link, router, usePage } from '@inertiajs/vue3';
import { ref, watch } from 'vue';

import Icon from '../../components/Icon.vue';
import Pagination from '../../components/Pagination.vue';
import UserRow from '../../components/UserRow.vue';
import { usePermissions } from '../../composables/usePermissions';
import AppLayout from '../../layouts/AppLayout.vue';
import type { Paginator, SharedProps, User } from '../../types';

const props = defineProps<{ users: Paginator<User>; filters: { search: string } }>();

const { can } = usePermissions();
const currentUserId = usePage<SharedProps>().props.auth.user?.id;
const search = ref(props.filters.search);
let timer: ReturnType<typeof setTimeout> | undefined;

watch(search, (value) => {
    clearTimeout(timer);
    timer = setTimeout(() => {
        router.get('/users', value ? { search: value } : {}, { preserveState: true, replace: true });
    }, 300);
});
</script>

<template>
    <AppLayout title="Users" :breadcrumbs="['Home', 'Administration', 'Users']">
        <Head title="Users" />

        <section class="panel overflow-hidden">
            <div class="flex flex-wrap items-center gap-2 border-b border-line px-3 py-2">
                <div class="relative w-64">
                    <Icon name="search" class="absolute top-1/2 left-2 size-3.5 -translate-y-1/2 text-muted" />
                    <input v-model="search" type="search" placeholder="Filter by name or email" class="input pl-7" />
                </div>
                <span class="ml-auto text-xs text-muted tabular-nums">{{ users.total }} records</span>
            </div>

            <div class="overflow-x-auto">
                <table class="data-table">
                    <thead>
                        <tr>
                            <th>ID</th>
                            <th>Name</th>
                            <th>Email</th>
                            <th>Roles</th>
                            <th>Status</th>
                            <th class="text-right">Joined</th>
                            <th v-if="can('users.edit')" class="w-24" />
                        </tr>
                    </thead>
                    <tbody>
                        <UserRow v-for="user in users.data" :key="user.id" :user="user">
                            <td v-if="can('users.edit')" class="text-right">
                                <Link
                                    v-if="user.id !== currentUserId"
                                    :href="`/users/${user.id}/roles`"
                                    class="text-xs font-medium text-brand hover:underline"
                                >
                                    Assign roles
                                </Link>
                            </td>
                        </UserRow>
                        <tr v-if="!users.data.length">
                            <td colspan="7" class="h-20 text-center text-muted">No records match the filter.</td>
                        </tr>
                    </tbody>
                </table>
            </div>

            <div
                v-if="users.total"
                class="flex flex-wrap items-center justify-between gap-2 border-t border-line bg-subtle px-3 py-1.5"
            >
                <span class="text-xs text-muted tabular-nums">
                    {{ users.from }}–{{ users.to }} of {{ users.total }}
                </span>
                <Pagination v-if="users.last_page > 1" :links="users.links" />
            </div>
        </section>
    </AppLayout>
</template>
