<script setup lang="ts">
import { Form, Head, usePage } from '@inertiajs/vue3';

import TextField from '../../components/TextField.vue';
import SettingsLayout from '../../layouts/SettingsLayout.vue';
import type { SharedProps } from '../../types';

const user = usePage<SharedProps>().props.auth.user!;
</script>

<template>
    <SettingsLayout section="Profile">
        <Head title="Profile settings" />

        <Form
            v-slot="{ errors, processing, recentlySuccessful }"
            action="/settings/profile"
            method="put"
            :options="{ preserveScroll: true }"
        >
            <div class="panel-head"><span class="panel-title">Profile information</span></div>

            <div class="flex flex-col gap-3 p-4">
                <TextField label="Name" name="name" :model-value="user.name" autocomplete="name" :error="errors.name" />
                <TextField
                    label="Email"
                    name="email"
                    type="email"
                    :model-value="user.email"
                    autocomplete="email"
                    :error="errors.email"
                />
            </div>

            <div class="flex items-center justify-end gap-2 border-t border-line bg-subtle px-4 py-2">
                <span v-if="recentlySuccessful" class="text-xs text-emerald-600">Saved</span>
                <button type="submit" :disabled="processing" class="btn btn-primary">Save</button>
            </div>
        </Form>
    </SettingsLayout>
</template>
