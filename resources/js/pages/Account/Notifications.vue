<script setup lang="ts">
import { Head, Link, useForm } from '@inertiajs/vue3';
import { computed } from 'vue';

import { usePermissions } from '../../composables/usePermissions';
import AccountLayout from '../../layouts/AccountLayout.vue';

interface Entry {
    kind: { key: string; label: string; group: string };
    email: boolean;
}

const props = defineProps<{ kinds: Entry[]; emailEnabled: boolean }>();

const { can } = usePermissions();
const form = useForm({ email: props.kinds.filter((entry) => entry.email).map((entry) => entry.kind.key) });

const groups = computed(() => {
    const map = new Map<string, Entry[]>();
    for (const entry of props.kinds) {
        if (entry.kind.group === 'Administration' && !can('backups.manage') && !can('settings.manage')) continue;
        map.set(entry.kind.group, [...(map.get(entry.kind.group) ?? []), entry]);
    }
    return [...map];
});
</script>

<template>
    <AccountLayout section="Notifications">
        <Head title="Notification preferences" />

        <form
            class="panel overflow-hidden"
            @submit.prevent="form.put('/profile/notifications', { preserveScroll: true })"
        >
            <div class="panel-head"><span class="panel-title">Notification preferences</span></div>

            <p
                v-if="!emailEnabled"
                class="border-b border-amber-500/30 bg-amber-500/10 px-4 py-2 text-xs text-amber-800 dark:text-amber-300"
            >
                Outgoing email isn't set up yet, so for now you'll only see notifications in the app.
                <Link v-if="can('settings.manage')" href="/system/mail" class="underline">Set up email</Link>
            </p>

            <table class="data-table">
                <thead>
                    <tr>
                        <th>Notification</th>
                        <th class="w-24 text-center">In app</th>
                        <th class="w-24 text-center">Email</th>
                    </tr>
                </thead>
                <tbody>
                    <template v-for="[group, entries] in groups" :key="group">
                        <tr class="hover:bg-transparent">
                            <td
                                colspan="3"
                                class="h-7 bg-subtle text-[11px] font-semibold tracking-wide text-muted uppercase"
                            >
                                {{ group }}
                            </td>
                        </tr>
                        <tr v-for="entry in entries" :key="entry.kind.key">
                            <td>{{ entry.kind.label }}</td>
                            <td class="text-center">
                                <input
                                    type="checkbox"
                                    checked
                                    disabled
                                    class="size-3.5 accent-brand"
                                    title="Always on"
                                />
                            </td>
                            <td class="text-center">
                                <input
                                    v-model="form.email"
                                    type="checkbox"
                                    :value="entry.kind.key"
                                    class="size-3.5 accent-brand"
                                />
                            </td>
                        </tr>
                    </template>
                </tbody>
            </table>

            <div class="flex justify-end border-t border-line bg-subtle px-4 py-2">
                <button type="submit" :disabled="form.processing" class="btn btn-primary">Save</button>
            </div>
        </form>
    </AccountLayout>
</template>
