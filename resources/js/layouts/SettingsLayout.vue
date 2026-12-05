<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';

import AppLayout from './AppLayout.vue';

defineProps<{ section: string }>();

const page = usePage();

const tabs = [
    { label: 'Profile', href: '/settings/profile' },
    { label: 'Password', href: '/settings/password' },
];
</script>

<template>
    <AppLayout title="Settings" :breadcrumbs="['Home', 'Administration', 'Settings', section]">
        <div class="flex max-w-4xl flex-col gap-3 md:flex-row">
            <nav class="panel flex shrink-0 flex-row overflow-hidden md:w-44 md:flex-col">
                <Link
                    v-for="tab in tabs"
                    :key="tab.href"
                    :href="tab.href"
                    :class="
                        page.url.startsWith(tab.href)
                            ? 'border-brand bg-brand-soft font-medium text-brand'
                            : 'border-transparent hover:bg-subtle'
                    "
                    class="flex h-8 items-center border-l-2 px-3 text-[13px]"
                >
                    {{ tab.label }}
                </Link>
            </nav>

            <section class="panel min-w-0 flex-1">
                <slot />
            </section>
        </div>
    </AppLayout>
</template>
