<script setup lang="ts">
import { Head, Link, useForm } from '@inertiajs/vue3';

import AppLayout from '../../layouts/AppLayout.vue';
import type { Role, User } from '../../types';

const props = defineProps<{ user: User; roles: Role[]; assigned: number[] }>();

const form = useForm({ role_ids: [...props.assigned] });
</script>

<template>
    <AppLayout :title="`Assign roles: ${user.name}`" :breadcrumbs="['Home', 'Administration', 'Users', 'Roles']">
        <Head title="Assign roles" />

        <form class="max-w-3xl" @submit.prevent="form.put(`/users/${user.id}/roles`)">
            <section class="panel overflow-hidden">
                <div class="panel-head">
                    <span class="panel-title">Roles</span>
                    <span class="text-xs text-muted">{{ user.email }}</span>
                </div>
                <table class="data-table">
                    <thead>
                        <tr>
                            <th class="w-10" />
                            <th>Role</th>
                            <th>Description</th>
                            <th class="text-right">Permissions</th>
                        </tr>
                    </thead>
                    <tbody>
                        <tr v-for="role in roles" :key="role.id">
                            <td>
                                <input
                                    :id="`role-${role.id}`"
                                    v-model="form.role_ids"
                                    type="checkbox"
                                    :value="role.id"
                                    class="size-3.5 accent-brand"
                                />
                            </td>
                            <td>
                                <label :for="`role-${role.id}`" class="font-medium">{{ role.name }}</label>
                            </td>
                            <td class="text-muted">{{ role.description }}</td>
                            <td class="text-right tabular-nums">
                                {{ role.name === 'Super Admin' ? 'All' : role.permissions_count }}
                            </td>
                        </tr>
                    </tbody>
                </table>
                <div class="flex items-center justify-end gap-2 border-t border-line bg-subtle px-4 py-2">
                    <Link href="/users" class="btn">Cancel</Link>
                    <button type="submit" :disabled="form.processing" class="btn btn-primary">Save</button>
                </div>
            </section>
        </form>
    </AppLayout>
</template>
