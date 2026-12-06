<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';

import AppLayout from './AppLayout.vue';

defineProps<{ section: string }>();

const page = usePage();

const tabs = [
    { label: 'General', href: '/system/general', hint: 'Name, time zone, formats' },
    { label: 'Security', href: '/system/security', hint: 'Lockout, retention' },
    { label: 'Microsoft 365', href: '/system/microsoft', hint: 'Entra ID single sign-on' },
    { label: 'Active Directory', href: '/system/ldap', hint: 'LDAP sign-in' },
    { label: 'Email', href: '/system/mail', hint: 'SMTP for notifications' },
    { label: 'Access', href: '/system/access', hint: 'IP rules, write freeze' },
    { label: 'Status', href: '/system/status', hint: 'Capacity and health' },
];
</script>

<template>
    <AppLayout title="System Settings" :breadcrumbs="['Home', 'Administration', 'System Settings', section]">
        <div class="flex max-w-5xl flex-col gap-3 md:flex-row">
            <nav class="panel flex shrink-0 flex-row overflow-x-auto md:w-52 md:flex-col">
                <Link
                    v-for="tab in tabs"
                    :key="tab.href"
                    :href="tab.href"
                    :class="
                        page.url.startsWith(tab.href)
                            ? 'border-brand bg-brand-soft text-brand'
                            : 'border-transparent hover:bg-subtle'
                    "
                    class="flex flex-col border-l-2 px-3 py-1.5"
                >
                    <span class="text-[13px] font-medium">{{ tab.label }}</span>
                    <span class="hidden text-[11px] text-muted md:block">{{ tab.hint }}</span>
                </Link>
            </nav>

            <div class="flex min-w-0 flex-1 flex-col gap-3">
                <slot />
            </div>
        </div>
    </AppLayout>
</template>
