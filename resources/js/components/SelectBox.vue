<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref, watch } from 'vue';

export interface SelectOption {
    value: string | number;
    label: string;
    hint?: string;
}

type Value = string | number;

/**
 * Searchable select in the spirit of Select2. Pass `options` for a fixed list, or `url` to load
 * options lazily: the endpoint takes `search`, `page` and `ids[]` and returns `{ data, hasMore }`.
 */
const props = withDefaults(
    defineProps<{
        options?: SelectOption[];
        url?: string;
        multiple?: boolean;
        placeholder?: string;
        disabled?: boolean;
        clearable?: boolean;
        searchable?: boolean;
    }>(),
    { options: () => [], placeholder: 'Select…', clearable: true, searchable: true },
);

const model = defineModel<Value | Value[] | null>({ default: null });

const trigger = ref<HTMLElement>();
const list = ref<HTMLElement>();
const searchInput = ref<HTMLInputElement>();
const open = ref(false);
const query = ref('');
const highlighted = ref(0);
const position = ref({ top: 0, left: 0, width: 0 });

const remote = ref<SelectOption[]>([]);
const page = ref(1);
const hasMore = ref(false);
const loading = ref(false);
const known = ref(new Map<string, SelectOption>());
let controller: AbortController | undefined;
let debounce: ReturnType<typeof setTimeout> | undefined;

const key = (value: Value) => String(value);
const selectedValues = computed<Value[]>(() =>
    props.multiple
        ? ((model.value as Value[] | null) ?? [])
        : model.value === null || model.value === ''
          ? []
          : [model.value as Value],
);
const isSelected = (value: Value) => selectedValues.value.some((selected) => key(selected) === key(value));

const remember = (options: SelectOption[]) => options.forEach((option) => known.value.set(key(option.value), option));
watch(() => props.options, remember, { immediate: true });

const selectedOptions = computed(() =>
    selectedValues.value.map((value) => known.value.get(key(value)) ?? { value, label: String(value) }),
);

const visible = computed(() => {
    if (props.url) return remote.value;
    const term = query.value.trim().toLowerCase();
    if (!term) return props.options;
    return props.options.filter((option) => `${option.label} ${option.hint ?? ''}`.toLowerCase().includes(term));
});

async function load(reset: boolean) {
    if (!props.url) return;
    controller?.abort();
    controller = new AbortController();
    loading.value = true;

    const nextPage = reset ? 1 : page.value + 1;
    const params = new URLSearchParams({ search: query.value, page: String(nextPage) });

    try {
        const response = await fetch(`${props.url}?${params}`, {
            headers: { Accept: 'application/json' },
            credentials: 'same-origin',
            signal: controller.signal,
        });
        const body: { data: SelectOption[]; hasMore: boolean } = await response.json();
        remember(body.data);
        remote.value = reset ? body.data : [...remote.value, ...body.data];
        page.value = nextPage;
        hasMore.value = body.hasMore;
        if (reset) highlighted.value = 0;
    } catch (error) {
        if ((error as Error).name !== 'AbortError') hasMore.value = false;
    } finally {
        loading.value = false;
    }
}

/** Fetches labels for selected values the component hasn't seen yet, e.g. from the URL. */
async function resolveLabels() {
    const missing = selectedValues.value.filter((value) => !known.value.has(key(value)));
    if (!props.url || !missing.length) return;

    const params = new URLSearchParams();
    missing.forEach((value) => params.append('ids[]', String(value)));
    const response = await fetch(`${props.url}?${params}`, {
        headers: { Accept: 'application/json' },
        credentials: 'same-origin',
    });
    if (response.ok) remember(((await response.json()) as { data: SelectOption[] }).data);
}
watch(selectedValues, resolveLabels, { immediate: true });

watch(query, () => {
    highlighted.value = 0;
    if (!props.url) return;
    clearTimeout(debounce);
    debounce = setTimeout(() => load(true), 250);
});

function place() {
    const rect = trigger.value?.getBoundingClientRect();
    if (!rect) return;
    const below = window.innerHeight - rect.bottom;
    const top = below < 280 && rect.top > below ? rect.top - Math.min(280, rect.top - 8) - 4 : rect.bottom + 4;
    position.value = { top, left: rect.left, width: Math.max(rect.width, 200) };
}

async function show() {
    if (props.disabled || open.value) return;
    open.value = true;
    query.value = '';
    place();
    if (props.url && !remote.value.length) load(true);
    await nextTick();
    searchInput.value?.focus();
    window.addEventListener('scroll', place, true);
    window.addEventListener('resize', place);
    document.addEventListener('mousedown', onOutside);
}

function hide() {
    open.value = false;
    window.removeEventListener('scroll', place, true);
    window.removeEventListener('resize', place);
    document.removeEventListener('mousedown', onOutside);
}

function onOutside(event: MouseEvent) {
    const target = event.target as Node;
    if (!trigger.value?.contains(target) && !list.value?.parentElement?.contains(target)) hide();
}

function choose(option: SelectOption) {
    if (props.multiple) {
        model.value = isSelected(option.value)
            ? selectedValues.value.filter((value) => key(value) !== key(option.value))
            : [...selectedValues.value, option.value];
        query.value = '';
        searchInput.value?.focus();
    } else {
        model.value = option.value;
        hide();
        trigger.value?.focus();
    }
}

function remove(value: Value) {
    model.value = props.multiple ? selectedValues.value.filter((selected) => key(selected) !== key(value)) : null;
}

function clear() {
    model.value = props.multiple ? [] : null;
}

function onKeydown(event: KeyboardEvent) {
    if (!open.value) {
        if (['ArrowDown', 'Enter', ' '].includes(event.key)) {
            event.preventDefault();
            show();
        }
        return;
    }

    if (event.key === 'ArrowDown') {
        event.preventDefault();
        highlighted.value = Math.min(highlighted.value + 1, visible.value.length - 1);
        scrollToHighlighted();
    } else if (event.key === 'ArrowUp') {
        event.preventDefault();
        highlighted.value = Math.max(highlighted.value - 1, 0);
        scrollToHighlighted();
    } else if (event.key === 'Enter') {
        event.preventDefault();
        const option = visible.value[highlighted.value];
        if (option) choose(option);
    } else if (event.key === 'Escape') {
        hide();
        trigger.value?.focus();
    } else if (event.key === 'Backspace' && props.multiple && !query.value && selectedValues.value.length) {
        remove(selectedValues.value[selectedValues.value.length - 1]);
    } else if (event.key === 'Tab') {
        hide();
    }
}

function scrollToHighlighted() {
    nextTick(() => list.value?.querySelector('[data-highlighted]')?.scrollIntoView({ block: 'nearest' }));
}

function onScroll() {
    const element = list.value;
    if (!element || loading.value || !hasMore.value) return;
    if (element.scrollTop + element.clientHeight >= element.scrollHeight - 40) load(false);
}

onBeforeUnmount(() => {
    hide();
    controller?.abort();
    clearTimeout(debounce);
});
</script>

<template>
    <div
        ref="trigger"
        :tabindex="disabled ? -1 : 0"
        role="combobox"
        :aria-expanded="open"
        :class="[
            disabled ? 'cursor-not-allowed opacity-60' : 'cursor-pointer',
            open ? 'border-brand ring-2 ring-brand/15' : '',
            multiple ? 'h-auto min-h-7 py-0.5' : '',
        ]"
        class="input relative flex items-center gap-1 pr-6 select-none"
        @click="open ? hide() : show()"
        @keydown="onKeydown"
    >
        <template v-if="multiple && selectedOptions.length">
            <span class="flex flex-wrap gap-1">
                <span
                    v-for="option in selectedOptions"
                    :key="option.value"
                    class="inline-flex h-5 items-center gap-1 rounded-sm bg-brand-soft pr-0.5 pl-1.5 text-[11.5px] text-brand"
                >
                    {{ option.label }}
                    <button
                        type="button"
                        class="rounded-sm px-0.5 hover:bg-brand/15"
                        :disabled="disabled"
                        @click.stop="remove(option.value)"
                    >
                        ×
                    </button>
                </span>
            </span>
        </template>
        <span v-else-if="!multiple && selectedOptions.length" class="truncate">{{ selectedOptions[0].label }}</span>
        <span v-else class="truncate text-muted">{{ placeholder }}</span>

        <button
            v-if="clearable && selectedOptions.length && !disabled"
            type="button"
            title="Clear"
            class="absolute top-1/2 right-5 -translate-y-1/2 px-0.5 text-muted hover:text-fg"
            @click.stop="clear"
        >
            ×
        </button>
        <svg
            class="pointer-events-none absolute top-1/2 right-1.5 size-3.5 -translate-y-1/2 text-muted"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
        >
            <path d="m6 9 6 6 6-6" />
        </svg>
    </div>

    <Teleport to="body">
        <div
            v-if="open"
            class="fixed z-[60] flex max-h-[280px] flex-col overflow-hidden rounded border border-line bg-surface text-[13px] shadow-lg"
            :style="{ top: `${position.top}px`, left: `${position.left}px`, width: `${position.width}px` }"
        >
            <div v-if="searchable" class="border-b border-line p-1.5">
                <input
                    ref="searchInput"
                    v-model="query"
                    type="search"
                    placeholder="Search…"
                    class="input"
                    @keydown="onKeydown"
                />
            </div>
            <ul ref="list" role="listbox" class="overflow-y-auto py-1" @scroll="onScroll">
                <li
                    v-for="(option, index) in visible"
                    :key="option.value"
                    role="option"
                    :aria-selected="isSelected(option.value)"
                    :data-highlighted="index === highlighted || undefined"
                    :class="[
                        index === highlighted ? 'bg-brand-soft' : '',
                        isSelected(option.value) ? 'font-medium text-brand' : '',
                    ]"
                    class="flex cursor-pointer items-center gap-2 px-2.5 py-1.5"
                    @mouseenter="highlighted = index"
                    @mousedown.prevent="choose(option)"
                >
                    <input
                        v-if="multiple"
                        type="checkbox"
                        tabindex="-1"
                        class="pointer-events-none size-3.5 accent-brand"
                        :checked="isSelected(option.value)"
                    />
                    <span class="min-w-0 flex-1">
                        <span class="block truncate">{{ option.label }}</span>
                        <span v-if="option.hint" class="block truncate text-[11px] text-muted">{{ option.hint }}</span>
                    </span>
                    <svg
                        v-if="!multiple && isSelected(option.value)"
                        class="size-3.5 shrink-0"
                        viewBox="0 0 24 24"
                        fill="none"
                        stroke="currentColor"
                        stroke-width="2.5"
                    >
                        <path d="M20 6 9 17l-5-5" />
                    </svg>
                </li>
                <li v-if="loading" class="px-2.5 py-1.5 text-xs text-muted">Loading…</li>
                <li v-else-if="!visible.length" class="px-2.5 py-1.5 text-xs text-muted">No results</li>
                <li v-else-if="hasMore" class="px-2.5 py-1 text-center text-[11px] text-muted">Scroll for more</li>
            </ul>
        </div>
    </Teleport>
</template>
