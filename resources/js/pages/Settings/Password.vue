<script setup lang="ts">
import { Form, Head } from '@inertiajs/vue3';

import TextField from '../../components/TextField.vue';
import SettingsLayout from '../../layouts/SettingsLayout.vue';
</script>

<template>
    <SettingsLayout section="Password">
        <Head title="Password settings" />

        <Form
            v-slot="{ errors, processing, recentlySuccessful }"
            action="/settings/password"
            method="put"
            reset-on-success
            :reset-on-error="['password', 'password_confirmation', 'current_password']"
            :options="{ preserveScroll: true }"
        >
            <div class="panel-head"><span class="panel-title">Change password</span></div>

            <div class="flex flex-col gap-3 p-4">
                <TextField
                    label="Current password"
                    name="current_password"
                    type="password"
                    autocomplete="current-password"
                    :error="errors.current_password"
                />
                <TextField
                    label="New password"
                    name="password"
                    type="password"
                    autocomplete="new-password"
                    :error="errors.password"
                />
                <TextField
                    label="Confirm password"
                    name="password_confirmation"
                    type="password"
                    autocomplete="new-password"
                />
            </div>

            <div class="flex items-center justify-end gap-2 border-t border-line bg-subtle px-4 py-2">
                <span v-if="recentlySuccessful" class="text-xs text-emerald-600">Saved</span>
                <button type="submit" :disabled="processing" class="btn btn-primary">Update password</button>
            </div>
        </Form>
    </SettingsLayout>
</template>
