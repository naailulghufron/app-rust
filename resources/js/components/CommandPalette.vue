<script setup lang="ts">
import { router, usePage } from '@inertiajs/vue3';
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue';

import { usePermissions } from '../composables/usePermissions';
import { actions, navigation, type NavItem } from '../navigation';
import type { SharedProps } from '../types';
import Icon from './Icon.vue';

/** Ctrl+K / ⌘K quick navigation, like the Azure portal and VS Code. */
const open = defineModel<boolean>('open', { default: false });

const { can } = usePermissions();
const page = usePage<SharedProps>();
const query = ref('');
const highlighted = ref(0);
const input = ref<HTMLInputElement>();

const entries = computed(() => {
    const allowed = (item: NavItem) => !item.permission || can(item.permission);
    const pages = navigation.flatMap((section) =>
        section.items.filter(allowed).map((item) => ({ ...item, group: section.label })),
    );
    const quick = actions.filter(allowed).map((item) => ({ ...item, group: 'Actions' }));

    const favorites = (page.props.favorites ?? []).map((favorite) => ({
        label: favorite.title,
        href: favorite.url,
        icon: 'star' as const,
        permission: null,
        keywords: 'favorite starred',
        group: 'Favorites',
    }));

    return [...favorites, ...pages, ...quick];
});

const results = computed(() => {
    const terms = query.value.toLowerCase().split(/\s+/).filter(Boolean);
    if (!terms.length) return entries.value;

    return entries.value.filter((entry) => {
        const text = `${entry.label} ${entry.group} ${entry.keywords ?? ''}`.toLowerCase();
        return terms.every((term) => text.includes(term));
    });
});

watch(query, () => (highlighted.value = 0));
watch(open, async (value) => {
    if (!value) return;
    query.value = '';
    await nextTick();
    input.value?.focus();
});

function go(entry: NavItem | undefined) {
    if (!entry) return;
    open.value = false;
    router.visit(entry.href);
}

function onKeydown(event: KeyboardEvent) {
    if (event.key === 'ArrowDown') {
        event.preventDefault();
        highlighted.value = Math.min(highlighted.value + 1, results.value.length - 1);
    } else if (event.key === 'ArrowUp') {
        event.preventDefault();
        highlighted.value = Math.max(highlighted.value - 1, 0);
    } else if (event.key === 'Enter') {
        event.preventDefault();
        go(results.value[highlighted.value]);
    } else if (event.key === 'Escape') {
        open.value = false;
    }
}

function onGlobalKeydown(event: KeyboardEvent) {
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'k') {
        event.preventDefault();
        open.value = !open.value;
    }
}

onMounted(() => window.addEventListener('keydown', onGlobalKeydown));
onBeforeUnmount(() => window.removeEventListener('keydown', onGlobalKeydown));
</script>

<template>
    <Teleport to="body">
        <div
            v-if="open"
            class="fixed inset-0 z-[70] flex items-start justify-center bg-black/40 p-4 pt-[12vh]"
            @click.self="open = false"
        >
            <div class="panel w-full max-w-lg overflow-hidden shadow-2xl" role="dialog" aria-label="Go to">
                <div class="flex items-center gap-2 border-b border-line px-3">
                    <Icon name="search" class="size-4 text-muted" />
                    <input
                        ref="input"
                        v-model="query"
                        placeholder="Go to a page or action…"
                        class="h-11 flex-1 bg-transparent text-[14px] outline-none placeholder:text-muted"
                        @keydown="onKeydown"
                    />
                    <kbd class="rounded border border-line px-1.5 text-[10px] text-muted">Esc</kbd>
                </div>
                <ul class="max-h-80 overflow-y-auto py-1">
                    <li
                        v-for="(entry, index) in results"
                        :key="entry.href + entry.label"
                        :class="index === highlighted ? 'bg-brand-soft text-brand' : ''"
                        class="flex cursor-pointer items-center gap-3 px-3 py-2 text-[13px]"
                        @mouseenter="highlighted = index"
                        @mousedown.prevent="go(entry)"
                    >
                        <Icon :name="entry.icon" class="size-4 shrink-0 opacity-70" />
                        <span class="flex-1 truncate">{{ entry.label }}</span>
                        <span class="text-[11px] text-muted">{{ entry.group }}</span>
                    </li>
                    <li v-if="!results.length" class="px-3 py-6 text-center text-xs text-muted">No matches</li>
                </ul>
                <div class="flex gap-3 border-t border-line bg-subtle px-3 py-1.5 text-[11px] text-muted">
                    <span><kbd class="font-mono">↑↓</kbd> move</span>
                    <span><kbd class="font-mono">Enter</kbd> open</span>
                    <span><kbd class="font-mono">Ctrl K</kbd> toggle</span>
                </div>
            </div>
        </div>
    </Teleport>
</template>
