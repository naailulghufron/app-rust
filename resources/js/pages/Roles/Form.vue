<script setup lang="ts">
import { Head, Link, useForm } from '@inertiajs/vue3';
import { computed } from 'vue';

import AppLayout from '../../layouts/AppLayout.vue';
import type { Permission, Role } from '../../types';

const props = defineProps<{ role: Role | null; permissions: Permission[]; granted: number[] }>();

const form = useForm({
    name: props.role?.name ?? '',
    description: props.role?.description ?? '',
    permission_ids: [...props.granted],
});

const groups = computed(() => {
    const byGroup = new Map<string, Permission[]>();
    for (const permission of props.permissions) {
        const group = permission.name.split('.')[0];
        byGroup.set(group, [...(byGroup.get(group) ?? []), permission]);
    }
    return [...byGroup].map(([name, items]) => ({ name, items }));
});

const allChecked = (items: Permission[]) => items.every((item) => form.permission_ids.includes(item.id));

const toggleGroup = (items: Permission[]) => {
    const ids = items.map((item) => item.id);
    form.permission_ids = allChecked(items)
        ? form.permission_ids.filter((id) => !ids.includes(id))
        : [...new Set([...form.permission_ids, ...ids])];
};

const action = (name: string) => name.split('.').slice(1).join('.');

const submit = () => (props.role ? form.put(`/roles/${props.role.id}`) : form.post('/roles'));
</script>

<template>
    <AppLayout
        :title="role ? `Edit role: ${role.name}` : 'New role'"
        :breadcrumbs="['Home', 'Administration', 'Roles', role ? 'Edit' : 'New']"
    >
        <Head :title="role ? 'Edit role' : 'New role'" />

        <form class="flex max-w-4xl flex-col gap-3" @submit.prevent="submit">
            <section class="panel">
                <div class="panel-head"><span class="panel-title">General</span></div>
                <div class="flex flex-col gap-3 p-4">
                    <label class="grid items-start gap-1 sm:grid-cols-[10rem_1fr] sm:gap-3">
                        <span class="label sm:pt-1.5">Name</span>
                        <span class="flex flex-col gap-1">
                            <input
                                v-model="form.name"
                                class="input max-w-sm"
                                :class="{ 'border-rose-500': form.errors.name }"
                            />
                            <span v-if="form.errors.name" class="text-[11.5px] text-rose-600">{{
                                form.errors.name
                            }}</span>
                        </span>
                    </label>
                    <label class="grid items-start gap-1 sm:grid-cols-[10rem_1fr] sm:gap-3">
                        <span class="label sm:pt-1.5">Description</span>
                        <input v-model="form.description" class="input max-w-lg" />
                    </label>
                </div>
            </section>

            <section class="panel overflow-hidden">
                <div class="panel-head">
                    <span class="panel-title">Permissions</span>
                    <span class="text-xs text-muted tabular-nums">
                        {{ form.permission_ids.length }} of {{ permissions.length }} selected
                    </span>
                </div>
                <table class="data-table">
                    <thead>
                        <tr>
                            <th class="w-40">Module</th>
                            <th>Actions</th>
                        </tr>
                    </thead>
                    <tbody>
                        <tr v-for="group in groups" :key="group.name">
                            <td class="align-top">
                                <label class="flex items-center gap-2 py-1.5 font-medium capitalize">
                                    <input
                                        type="checkbox"
                                        class="size-3.5 accent-brand"
                                        :checked="allChecked(group.items)"
                                        @change="toggleGroup(group.items)"
                                    />
                                    {{ group.name }}
                                </label>
                            </td>
                            <td class="h-auto py-1.5 whitespace-normal">
                                <div class="flex flex-wrap gap-x-5 gap-y-1">
                                    <label
                                        v-for="permission in group.items"
                                        :key="permission.id"
                                        :title="permission.description ?? ''"
                                        class="flex items-center gap-1.5"
                                    >
                                        <input
                                            v-model="form.permission_ids"
                                            type="checkbox"
                                            :value="permission.id"
                                            class="size-3.5 accent-brand"
                                        />
                                        <span class="capitalize">{{ action(permission.name) }}</span>
                                        <code class="text-[10.5px] text-muted">{{ permission.name }}</code>
                                    </label>
                                </div>
                            </td>
                        </tr>
                    </tbody>
                </table>
                <div class="flex items-center justify-end gap-2 border-t border-line bg-subtle px-4 py-2">
                    <Link href="/roles" class="btn">Cancel</Link>
                    <button type="submit" :disabled="form.processing" class="btn btn-primary">
                        {{ role ? 'Save changes' : 'Create role' }}
                    </button>
                </div>
            </section>
        </form>
    </AppLayout>
</template>
