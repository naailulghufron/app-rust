<script setup lang="ts">
import { Link, router } from '@inertiajs/vue3';
import { onBeforeUnmount, onMounted, ref } from 'vue';

import type { DockAction, DockMenuItem } from '../types';
import Icon from './Icon.vue';

/**
 * The record toolbar on the right edge of forms and detail pages: one connected card with the
 * primary action on top, grouped secondary actions, and destructive actions set apart at the bottom.
 */
const props = defineProps<{ actions: DockAction[] }>();

const openMenu = ref<string | null>(null);

const primary = () => props.actions.filter((action) => action.tone === 'primary');
const danger = () => props.actions.filter((action) => action.tone === 'danger');
const groups = () => {
    const map = new Map<string, DockAction[]>();
    for (const action of props.actions.filter((action) => !action.tone || action.tone === 'default')) {
        const group = action.group ?? 'default';
        map.set(group, [...(map.get(group) ?? []), action]);
    }
    return [...map.values()];
};

function run(action: DockAction) {
    if (action.disabled || action.busy) return;
    if (action.menu) {
        openMenu.value = openMenu.value === action.key ? null : action.key;
        return;
    }
    openMenu.value = null;
    if (action.onClick) action.onClick();
    else if (action.href) router.visit(action.href);
}

function choose(item: DockMenuItem) {
    openMenu.value = null;
    if (item.onClick) item.onClick();
    else if (item.href) router.visit(item.href);
}

function onKeydown(event: KeyboardEvent) {
    if (event.key === 'Escape') openMenu.value = null;
    const key = event.key.toLowerCase();
    if ((event.ctrlKey || event.metaKey) && (key === 's' || key === 'p')) {
        const action = props.actions.find((entry) => entry.shortcut === `mod+${key}`);
        if (action) {
            event.preventDefault();
            run(action);
        }
    }
}

onMounted(() => window.addEventListener('keydown', onKeydown));
onBeforeUnmount(() => window.removeEventListener('keydown', onKeydown));

const base =
    'group relative flex size-11 items-center justify-center transition-colors disabled:cursor-not-allowed disabled:opacity-40 max-lg:size-10';
</script>

<template>
    <div v-if="openMenu" class="fixed inset-0 z-30" @click="openMenu = null" />

    <nav
        aria-label="Record actions"
        class="z-30 flex overflow-visible rounded-lg border border-line bg-surface shadow-sm max-lg:fixed max-lg:inset-x-3 max-lg:bottom-3 max-lg:justify-around max-lg:shadow-xl lg:sticky lg:top-4 lg:flex-col"
    >
        <template v-for="action in primary()" :key="action.key">
            <button
                type="button"
                :disabled="action.disabled || action.busy"
                :class="base"
                class="bg-brand text-white hover:bg-brand-hover lg:rounded-t-[7px] max-lg:rounded-md"
                :aria-label="action.label"
                @click="run(action)"
            >
                <svg v-if="action.busy" class="size-5 animate-spin" viewBox="0 0 24 24" fill="none">
                    <circle cx="12" cy="12" r="9" stroke="currentColor" stroke-width="2.5" opacity=".3" />
                    <path d="M21 12a9 9 0 0 0-9-9" stroke="currentColor" stroke-width="2.5" />
                </svg>
                <Icon v-else :name="action.icon" class="size-5" />
                <span
                    v-if="action.badge"
                    class="absolute top-2 right-2 size-2 rounded-full bg-amber-300 ring-2 ring-brand"
                />
                <span class="dock-tip"
                    >{{ action.label }}<kbd v-if="action.shortcut" class="ml-2 opacity-60">Ctrl S</kbd></span
                >
            </button>
        </template>

        <template v-for="(group, index) in groups()" :key="index">
            <div class="bg-line max-lg:w-px lg:h-px" />
            <div v-for="action in group" :key="action.key" class="relative flex">
                <component
                    :is="action.href && !action.menu ? Link : 'button'"
                    :href="action.href && !action.menu ? action.href : undefined"
                    type="button"
                    :disabled="action.disabled"
                    :class="[
                        base,
                        openMenu === action.key
                            ? 'bg-brand-soft text-brand'
                            : 'text-fg/70 hover:bg-subtle hover:text-brand',
                    ]"
                    :aria-label="action.label"
                    :aria-expanded="action.menu ? openMenu === action.key : undefined"
                    @click="action.href && !action.menu ? undefined : run(action)"
                >
                    <Icon :name="action.icon" class="size-[18px]" />
                    <span
                        v-if="action.menu"
                        class="absolute right-1 bottom-1 size-0 border-4 border-transparent border-r-current border-b-current opacity-40"
                    />
                    <span v-if="action.badge" class="absolute top-2 right-2 size-1.5 rounded-full bg-rose-500" />
                    <span v-if="openMenu !== action.key" class="dock-tip">{{ action.label }}</span>
                </component>

                <div
                    v-if="action.menu && openMenu === action.key"
                    class="absolute z-40 w-56 overflow-hidden rounded-md border border-line bg-surface py-1 text-[13px] shadow-xl max-lg:bottom-full max-lg:mb-2 lg:top-0 lg:right-full lg:mr-2"
                >
                    <div
                        class="border-b border-line px-3 pb-1.5 pt-1 text-[11px] font-semibold tracking-wide text-muted uppercase"
                    >
                        {{ action.label }}
                    </div>
                    <button
                        v-for="item in action.menu"
                        :key="item.label"
                        type="button"
                        :class="item.danger ? 'text-rose-600' : ''"
                        class="block w-full px-3 py-1.5 text-left hover:bg-subtle"
                        @click="choose(item)"
                    >
                        {{ item.label }}
                    </button>
                </div>
            </div>
        </template>

        <template v-if="danger().length">
            <div class="bg-line max-lg:w-px lg:mt-4 lg:h-px" />
            <button
                v-for="action in danger()"
                :key="action.key"
                type="button"
                :disabled="action.disabled"
                :class="base"
                class="text-fg/60 hover:bg-rose-500/10 hover:text-rose-600 lg:rounded-b-[7px] max-lg:rounded-md"
                :aria-label="action.label"
                @click="run(action)"
            >
                <Icon :name="action.icon" class="size-[18px]" />
                <span class="dock-tip">{{ action.label }}</span>
            </button>
        </template>
    </nav>
</template>

<style scoped>
@reference '../../css/app.css';

.dock-tip {
    @apply pointer-events-none absolute top-1/2 right-full mr-2 -translate-y-1/2 rounded bg-shell px-2 py-1 text-xs font-medium whitespace-nowrap text-white opacity-0 shadow-md transition-opacity max-lg:hidden;
}

.group:hover .dock-tip,
.group:focus-visible .dock-tip {
    @apply opacity-100;
}
</style>
