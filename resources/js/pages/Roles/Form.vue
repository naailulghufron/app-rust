<script setup lang="ts">
import { Head, Link, useForm } from '@inertiajs/vue3';

import FormRow from '../../components/FormRow.vue';
import PermissionMatrix from '../../components/PermissionMatrix.vue';
import AppLayout from '../../layouts/AppLayout.vue';
import type { Permission, Role } from '../../types';

const props = defineProps<{ role: Role | null; permissions: Permission[]; granted: number[] }>();

const form = useForm({
    name: props.role?.name ?? '',
    description: props.role?.description ?? '',
    permission_ids: [...props.granted],
});

const submit = () => (props.role ? form.put(`/roles/${props.role.id}`) : form.post('/roles'));
</script>

<template>
    <AppLayout
        :title="role ? `Edit role: ${role.name}` : 'New role'"
        :breadcrumbs="['Home', 'Users & access', 'Roles', role ? role.name : 'New']"
    >
        <Head :title="role ? 'Edit role' : 'New role'" />

        <template #actions>
            <Link :href="role ? `/roles/${role.id}` : '/roles'" class="btn">Cancel</Link>
            <button type="submit" form="role-form" :disabled="form.processing" class="btn btn-primary">
                {{ role ? 'Save' : 'Create role' }}
            </button>
        </template>

        <form id="role-form" class="flex max-w-5xl flex-col gap-3" @submit.prevent="submit">
            <section class="panel">
                <div class="panel-head"><span class="panel-title">General</span></div>
                <div class="flex flex-col gap-3 p-4">
                    <FormRow label="Role name" :error="form.errors.name">
                        <input v-model="form.name" class="input max-w-sm" placeholder="e.g. Finance clerk" />
                    </FormRow>
                    <FormRow
                        label="Description"
                        :error="form.errors.description"
                        hint="Who should have this role and why."
                    >
                        <input v-model="form.description" class="input max-w-xl" />
                    </FormRow>
                </div>
            </section>

            <section class="panel overflow-hidden">
                <div class="panel-head">
                    <span class="panel-title">Permissions</span>
                    <span class="text-xs text-muted tabular-nums">
                        {{ form.permission_ids.length }} of {{ permissions.length }} granted · click a column or row to
                        toggle it
                    </span>
                </div>
                <PermissionMatrix v-model="form.permission_ids" :permissions="permissions" />
                <p v-if="form.errors.permission_ids" class="px-3 py-2 text-[11.5px] text-rose-600">
                    {{ form.errors.permission_ids }}
                </p>
            </section>

            <p class="text-[11.5px] text-muted">
                Members are managed on the role's page after saving, or on each user's form.
            </p>
        </form>
    </AppLayout>
</template>
