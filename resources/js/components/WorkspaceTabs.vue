<script setup lang="ts">
import { Link, usePage } from '@inertiajs/vue3';
import { computed, onBeforeUnmount, onMounted, ref } from 'vue';

import {
    closeAll,
    closeModule,
    closeOthers,
    closePage,
    closeToRight,
    togglePin,
    useWorkspaceTabs,
} from '../composables/useWorkspaceTabs';
import type { IconName } from '../types';
import Icon from './Icon.vue';

const page = usePage();
const { state, pathOf, home } = useWorkspaceTabs();

const currentPath = computed(() => pathOf(page.url));
const activeModule = computed(() => state.modules.find((module) => module.key === state.active));
const onIndex = computed(() => currentPath.value === activeModule.value?.key);
const closable = computed(() => state.modules.filter((module) => module.key !== home && !module.pinned).length);

/** Right-click menu for a module tab. */
const menu = ref<{ key: string; x: number; y: number } | null>(null);
const menuModule = computed(() => state.modules.find((module) => module.key === menu.value?.key));

function openMenu(event: MouseEvent, key: string) {
    event.preventDefault();
    menu.value = { key, x: event.clientX, y: event.clientY };
}

function act(run: () => void) {
    run();
    menu.value = null;
}

/** Middle-click closes a tab, as in browsers. */
const onAux = (event: MouseEvent, close: () => void) => {
    if (event.button === 1) {
        event.preventDefault();
        close();
    }
};

const onKeydown = (event: KeyboardEvent) => event.key === 'Escape' && (menu.value = null);
onMounted(() => window.addEventListener('keydown', onKeydown));
onBeforeUnmount(() => window.removeEventListener('keydown', onKeydown));
</script>

<template>
    <div class="no-print border-b border-line bg-surface">
        <div class="flex items-center gap-0.5 px-3 py-1">
            <div class="flex min-w-0 flex-1 items-center gap-0.5 overflow-x-auto">
                <div
                    v-for="module in state.modules"
                    :key="module.key"
                    :class="[
                        module.key === state.active
                            ? 'bg-page text-brand shadow-[inset_0_-2px_0_var(--brand)]'
                            : 'text-muted hover:bg-subtle hover:text-fg',
                        module.pinned ? 'bg-subtle/70' : '',
                    ]"
                    class="group relative flex h-8 shrink-0 items-center rounded-md text-[13px] transition-colors"
                    @auxclick="onAux($event, () => closeModule(module.key))"
                    @contextmenu="openMenu($event, module.key)"
                >
                    <Link
                        :href="module.url"
                        :class="module.pinned || module.key === home ? 'px-2.5' : 'pr-1.5 pl-2.5'"
                        class="flex h-full items-center gap-2"
                        :title="module.pinned ? `${module.label} (pinned)` : module.label"
                    >
                        <Icon :name="module.icon as IconName" class="size-4 shrink-0" />
                        <span v-if="module.key !== home && !module.pinned" class="max-w-40 truncate font-medium">
                            {{ module.label }}
                        </span>
                    </Link>
                    <span
                        v-if="module.pinned"
                        class="absolute top-1 right-1 size-1.5 rounded-full bg-brand"
                        aria-hidden="true"
                    />
                    <button
                        v-if="module.key !== home && !module.pinned"
                        :class="module.key === state.active ? 'opacity-60' : 'opacity-0 group-hover:opacity-60'"
                        class="mr-1 flex size-5 items-center justify-center rounded hover:bg-line hover:opacity-100"
                        :title="`Close ${module.label}`"
                        @click="closeModule(module.key)"
                    >
                        <Icon name="close" class="size-3" />
                    </button>
                </div>
            </div>

            <button
                v-if="closable"
                class="ml-1 flex h-7 shrink-0 items-center gap-1 rounded-md px-2 text-[11.5px] text-muted hover:bg-subtle hover:text-fg"
                title="Close all tabs except Home and pinned tabs"
                @click="closeAll()"
            >
                <Icon name="close" class="size-3" />Close all
            </button>
        </div>

        <div
            v-if="activeModule && activeModule.pages.length"
            class="flex items-center gap-1.5 overflow-x-auto border-t border-line bg-subtle/60 px-3 py-1.5"
        >
            <Link
                :href="activeModule.key"
                :class="onIndex ? 'text-brand' : 'text-muted hover:text-fg'"
                class="flex h-6 shrink-0 items-center gap-1 pr-1.5 text-xs font-medium"
                :title="`${activeModule.label} list`"
            >
                <Icon name="back" class="size-3.5" />List
            </Link>
            <span class="h-4 w-px shrink-0 bg-line" />
            <div
                v-for="tab in activeModule.pages"
                :key="tab.path"
                :class="
                    tab.path === currentPath
                        ? 'border-brand/40 bg-brand-soft text-brand'
                        : 'border-line bg-surface text-fg/75 hover:border-brand/30 hover:text-fg'
                "
                class="flex h-6 shrink-0 items-center rounded-full border text-xs transition-colors"
                @auxclick="onAux($event, () => closePage(activeModule!.key, tab.path, page.url))"
            >
                <Link :href="tab.url" class="flex h-full items-center gap-1.5 pr-1 pl-2.5" :title="tab.label">
                    <span
                        :class="tab.path === currentPath ? 'bg-brand' : 'bg-muted/40'"
                        class="size-1.5 rounded-full"
                    />
                    <span class="max-w-48 truncate">{{ tab.label }}</span>
                </Link>
                <button
                    class="mr-1 flex size-4 items-center justify-center rounded-full opacity-60 hover:bg-line hover:opacity-100"
                    :title="`Close ${tab.label}`"
                    @click="closePage(activeModule!.key, tab.path, page.url)"
                >
                    <Icon name="close" class="size-2.5" />
                </button>
            </div>
        </div>

        <Teleport to="body">
            <div v-if="menu" class="fixed inset-0 z-[70]" @click="menu = null" @contextmenu.prevent="menu = null" />
            <div
                v-if="menu && menuModule"
                class="fixed z-[71] w-52 overflow-hidden rounded-md border border-line bg-surface py-1 text-[13px] shadow-xl"
                :style="{ left: `${menu.x}px`, top: `${menu.y}px` }"
                role="menu"
            >
                <div class="truncate border-b border-line px-3 pt-1 pb-1.5 text-[11px] font-semibold text-muted">
                    {{ menuModule.label }}
                </div>
                <button
                    v-if="menuModule.key !== home"
                    class="flex w-full items-center gap-2 px-3 py-1.5 text-left hover:bg-subtle"
                    @click="act(() => togglePin(menuModule!.key))"
                >
                    <Icon name="sparkle" class="size-3.5 text-muted" />{{ menuModule.pinned ? 'Unpin tab' : 'Pin tab' }}
                </button>
                <button
                    v-if="menuModule.key !== home && !menuModule.pinned"
                    class="flex w-full items-center gap-2 px-3 py-1.5 text-left hover:bg-subtle"
                    @click="act(() => closeModule(menuModule!.key))"
                >
                    <Icon name="close" class="size-3.5 text-muted" />Close
                </button>
                <button
                    class="flex w-full items-center gap-2 px-3 py-1.5 text-left hover:bg-subtle"
                    @click="act(() => closeOthers(menuModule!.key))"
                >
                    <Icon name="close" class="size-3.5 text-muted" />Close others
                </button>
                <button
                    class="flex w-full items-center gap-2 px-3 py-1.5 text-left hover:bg-subtle"
                    @click="act(() => closeToRight(menuModule!.key))"
                >
                    <Icon name="close" class="size-3.5 text-muted" />Close tabs to the right
                </button>
                <button
                    class="flex w-full items-center gap-2 border-t border-line px-3 py-1.5 text-left hover:bg-subtle"
                    @click="act(closeAll)"
                >
                    <Icon name="close" class="size-3.5 text-muted" />Close all
                </button>
            </div>
        </Teleport>
    </div>
</template>
