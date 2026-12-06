<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import { computed } from 'vue';

import { closeModule, closeOthers, closePage, useWorkspaceTabs } from '../composables/useWorkspaceTabs';

const page = usePage();
const { state, pathOf, home } = useWorkspaceTabs();

const currentPath = computed(() => pathOf(page.url));
const activeModule = computed(() => state.modules.find((module) => module.key === state.active));
const onIndex = computed(() => currentPath.value === activeModule.value?.key);

/** Middle-click closes a tab, as in browsers. */
const onAux = (event: MouseEvent, close: () => void) => {
    if (event.button === 1) {
        event.preventDefault();
        close();
    }
};
</script>

<template>
    <div class="border-b border-line bg-subtle">
        <div class="flex items-end gap-1 overflow-x-auto px-3 pt-1.5">
            <div
                v-for="module in state.modules"
                :key="module.key"
                :class="
                    module.key === state.active
                        ? 'border-rose-500 bg-rose-500 text-white'
                        : 'border-line bg-surface text-fg/80 hover:bg-page'
                "
                class="group flex h-8 shrink-0 items-center rounded-t border border-b-0 text-[13px]"
                @auxclick="onAux($event, () => closeModule(module.key))"
                @dblclick="module.key !== home && closeOthers(module.key)"
            >
                <Link :href="module.url" class="flex h-full items-center px-3 font-medium" :title="module.label">
                    <span class="max-w-40 truncate">{{ module.label }}</span>
                </Link>
                <button
                    v-if="module.key !== home"
                    :class="
                        module.key === state.active
                            ? 'text-white/80 hover:bg-white/20 hover:text-white'
                            : 'text-muted hover:bg-subtle hover:text-fg'
                    "
                    class="mr-1 flex size-5 items-center justify-center rounded text-[15px] leading-none"
                    :title="`Close ${module.label}`"
                    @click="closeModule(module.key)"
                >
                    ×
                </button>
            </div>
        </div>

        <div
            v-if="activeModule && activeModule.pages.length"
            class="flex items-end gap-1 overflow-x-auto border-t border-line bg-surface px-3 pt-1.5"
        >
            <Link
                :href="activeModule.key"
                :class="
                    onIndex
                        ? 'border-lime-600 bg-lime-500 text-white'
                        : 'border-lime-500 bg-lime-500/90 text-white hover:bg-lime-500'
                "
                class="flex h-8 w-11 shrink-0 items-center justify-center rounded-t border border-b-0"
                :title="`${activeModule.label} list`"
            >
                <svg
                    viewBox="0 0 24 24"
                    class="size-4"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="2.2"
                    stroke-linecap="round"
                >
                    <path d="M9 6h11M9 12h11M9 18h11M4 6h.01M4 12h.01M4 18h.01" />
                </svg>
            </Link>
            <div
                v-for="tab in activeModule.pages"
                :key="tab.path"
                :class="
                    tab.path === currentPath
                        ? 'border-line border-t-rose-500 bg-page font-medium text-fg'
                        : 'border-line bg-subtle text-fg/70 hover:text-fg'
                "
                class="flex h-8 shrink-0 items-center rounded-t border border-b-0 border-t-2 text-[13px]"
                @auxclick="onAux($event, () => closePage(activeModule!.key, tab.path, page.url))"
            >
                <Link :href="tab.url" class="flex h-full items-center px-3" :title="tab.label">
                    <span class="max-w-48 truncate">{{ tab.label }}</span>
                </Link>
                <button
                    class="mr-1 flex size-5 items-center justify-center rounded text-[15px] leading-none text-muted hover:bg-line hover:text-fg"
                    :title="`Close ${tab.label}`"
                    @click="closePage(activeModule!.key, tab.path, page.url)"
                >
                    ×
                </button>
            </div>
        </div>
    </div>
</template>
