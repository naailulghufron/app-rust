<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { computed, nextTick, onBeforeUnmount, onMounted, ref } from 'vue';

import type { NavItem, NavSection } from '../navigation';
import Icon from './Icon.vue';

/** Panel shown next to the collapsed icon rail: a searchable, grouped launcher for one menu section. */
const props = defineProps<{ section: NavSection; actions: NavItem[] }>();
const emit = defineEmits<{ close: [] }>();

const query = ref('');
const search = ref<HTMLInputElement>();

const descriptions: Record<string, string> = {
    home: 'Your overview and key figures.',
    reports: 'Trends and reports across the application.',
    access: 'Who can sign in and what they may do.',
    monitoring: 'Activity, audit trail and collected logs.',
    system: 'Backups, sign-in integrations and configuration.',
};

const groups = computed(() => {
    const term = query.value.trim().toLowerCase();
    const matches = (item: NavItem) => !term || `${item.label} ${item.keywords ?? ''}`.toLowerCase().includes(term);

    return [
        { label: 'Pages', chip: 'bg-brand/10 text-brand', items: props.section.items.filter(matches) },
        {
            label: 'Create',
            chip: 'bg-emerald-500/12 text-emerald-600 dark:text-emerald-400',
            items: props.actions.filter((item) => item.label.startsWith('New ')).filter(matches),
        },
        {
            label: 'Tools',
            chip: 'bg-amber-500/15 text-amber-700 dark:text-amber-400',
            items: props.actions.filter((item) => !item.label.startsWith('New ')).filter(matches),
        },
    ].filter((group) => group.items.length);
});

const onKeydown = (event: KeyboardEvent) => event.key === 'Escape' && emit('close');
onMounted(async () => {
    window.addEventListener('keydown', onKeydown);
    await nextTick();
    search.value?.focus();
});
onBeforeUnmount(() => window.removeEventListener('keydown', onKeydown));
</script>

<template>
    <div class="fixed inset-0 top-11 z-40 bg-shell/20" @click="emit('close')" />
    <div
        class="fixed top-11 bottom-0 left-14 z-50 flex w-[min(44rem,calc(100vw-4rem))] border-r border-line bg-surface shadow-2xl"
        role="dialog"
        :aria-label="section.label"
    >
        <div class="flex w-52 shrink-0 flex-col gap-3 border-r border-line bg-subtle p-4">
            <span class="flex size-10 items-center justify-center rounded-lg bg-shell text-white">
                <Icon :name="section.icon" class="size-5" />
            </span>
            <div>
                <h2 class="text-[15px] font-semibold">{{ section.label }}</h2>
                <p class="mt-1 text-xs leading-relaxed text-muted">{{ descriptions[section.id] }}</p>
            </div>
            <div class="relative">
                <Icon name="search" class="absolute top-1/2 left-2 size-3.5 -translate-y-1/2 text-muted" />
                <input ref="search" v-model="query" type="search" placeholder="Filter…" class="input pl-7" />
            </div>
            <p class="mt-auto text-[11px] text-muted">
                <kbd class="rounded border border-line bg-surface px-1">Ctrl K</kbd> searches everything
            </p>
        </div>

        <div class="flex-1 overflow-y-auto p-4">
            <section v-for="group in groups" :key="group.label" class="mb-4">
                <h3 class="mb-2 text-[11px] font-semibold tracking-wider text-muted uppercase">{{ group.label }}</h3>
                <div class="grid gap-1.5 sm:grid-cols-2">
                    <Link
                        v-for="item in group.items"
                        :key="item.href + item.label"
                        :href="item.href"
                        class="group flex items-center gap-3 rounded-md border border-transparent p-2 transition-colors hover:border-line hover:bg-subtle"
                        @click="emit('close')"
                    >
                        <span :class="group.chip" class="flex size-9 shrink-0 items-center justify-center rounded-md">
                            <Icon :name="item.icon" class="size-[18px]" />
                        </span>
                        <span class="min-w-0">
                            <span class="block truncate text-[13px] font-medium group-hover:text-brand">{{
                                item.label
                            }}</span>
                            <span class="block truncate text-[11px] text-muted">{{ item.keywords }}</span>
                        </span>
                    </Link>
                </div>
            </section>
            <p v-if="!groups.length" class="py-10 text-center text-xs text-muted">Nothing matches “{{ query }}”.</p>
        </div>
    </div>
</template>
