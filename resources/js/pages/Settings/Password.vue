<script setup lang="ts">
import { Form, Head, usePage } from '@inertiajs/vue3';

import type { SharedProps } from '../../types';

import TextField from '../../components/TextField.vue';
import SettingsLayout from '../../layouts/SettingsLayout.vue';

const mustChange = usePage<SharedProps>().props.auth.user?.must_change_password;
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

            <div
                v-if="mustChange"
                class="border-b border-amber-500/30 bg-amber-500/10 px-4 py-2 text-xs text-amber-800 dark:text-amber-300"
            >
                Your administrator requires you to choose a new password before you continue.
            </div>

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

            <p class="px-4 pb-3 text-[11.5px] text-muted">
                At least 12 characters with upper and lower case letters, a number and a symbol.
            </p>

            <div class="flex items-center justify-end gap-2 border-t border-line bg-subtle px-4 py-2">
                <span v-if="recentlySuccessful" class="text-xs text-emerald-600">Saved</span>
                <button type="submit" :disabled="processing" class="btn btn-primary">Update password</button>
            </div>
        </Form>
    </SettingsLayout>
</template>
