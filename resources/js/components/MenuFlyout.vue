<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { computed, onBeforeUnmount, onMounted } from 'vue';

import type { NavItem, NavSection } from '../navigation';
import Icon from './Icon.vue';

/** Tile panel shown next to the collapsed icon rail, one per menu group. */
const props = defineProps<{ section: NavSection; actions: NavItem[] }>();
const emit = defineEmits<{ close: [] }>();

const tones = {
    page: 'border-sky-300 bg-sky-50 text-sky-800 hover:border-sky-500 hover:bg-sky-100 dark:border-sky-500/40 dark:bg-sky-500/10 dark:text-sky-300',
    create: 'border-lime-400 bg-lime-50 text-lime-800 hover:border-lime-600 hover:bg-lime-100 dark:border-lime-500/40 dark:bg-lime-500/10 dark:text-lime-300',
    tool: 'border-violet-300 bg-violet-50 text-violet-800 hover:border-violet-500 hover:bg-violet-100 dark:border-violet-500/40 dark:bg-violet-500/10 dark:text-violet-300',
};

const tiles = computed(() => [
    ...props.section.items.map((item) => ({ ...item, tone: tones.page })),
    ...props.actions.map((item) => ({ ...item, tone: item.label.startsWith('New ') ? tones.create : tones.tool })),
]);

const onKeydown = (event: KeyboardEvent) => event.key === 'Escape' && emit('close');
onMounted(() => window.addEventListener('keydown', onKeydown));
onBeforeUnmount(() => window.removeEventListener('keydown', onKeydown));
</script>

<template>
    <div class="fixed inset-0 top-11 z-40" @click="emit('close')" />
    <div
        class="fixed top-[3.25rem] left-16 z-50 w-[min(52rem,calc(100vw-5rem))] rounded-md border border-line bg-surface p-4 shadow-2xl"
        role="dialog"
        :aria-label="section.label"
    >
        <h2 class="text-xl font-light tracking-tight">{{ section.label }}</h2>
        <div class="mt-3 mb-4 h-px bg-rose-500/70" />

        <div class="grid grid-cols-[repeat(auto-fill,minmax(7.5rem,1fr))] gap-2.5">
            <Link
                v-for="tile in tiles"
                :key="tile.href + tile.label"
                :href="tile.href"
                :class="tile.tone"
                class="flex h-28 flex-col items-center justify-center gap-3 rounded border px-2 text-center shadow-sm transition-colors"
                @click="emit('close')"
            >
                <Icon :name="tile.icon" class="size-9 stroke-[1.3]" />
                <span class="text-[13px] leading-tight">{{ tile.label }}</span>
            </Link>
        </div>
    </div>
</template>
