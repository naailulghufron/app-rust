<script setup lang="ts">
import { ref, watch } from 'vue';

import { DECIMAL_SEPARATOR, formatNumber, GROUP_SEPARATOR, parseNumber } from '../lib/number';

/** A number field that shows thousand separators while typing; the model stays a plain number. */
const props = withDefaults(
    defineProps<{
        decimals?: number;
        min?: number;
        max?: number;
        prefix?: string;
        suffix?: string;
        placeholder?: string;
        disabled?: boolean;
        name?: string;
    }>(),
    { decimals: 0 },
);

const model = defineModel<number | null>({ default: null });
const input = ref<HTMLInputElement>();
const text = ref(display(model.value));

function display(value: number | null) {
    return value === null || value === undefined ? '' : formatNumber(value, props.decimals);
}

watch(model, (value) => {
    if (parseNumber(text.value) !== value) text.value = display(value);
});

/** Re-formats on every keystroke and puts the caret back after the same number of digits. */
function onInput(event: Event) {
    const element = event.target as HTMLInputElement;
    const caret = element.selectionStart ?? element.value.length;
    const digitsBeforeCaret = element.value.slice(0, caret).replace(/[^\d]/g, '').length;

    let raw = element.value.replace(new RegExp(`[^\\d${escape(DECIMAL_SEPARATOR)}-]`, 'g'), '');
    const negative = raw.startsWith('-') && (props.min === undefined || props.min < 0);
    raw = raw.replace(/-/g, '');

    let [whole, fraction] = raw.split(DECIMAL_SEPARATOR);
    whole = whole.replace(/^0+(?=\d)/, '');
    const grouped = whole.replace(/\B(?=(\d{3})+(?!\d))/g, GROUP_SEPARATOR);
    const keepsFraction = props.decimals > 0 && fraction !== undefined;
    const formatted =
        (negative ? '-' : '') + grouped + (keepsFraction ? DECIMAL_SEPARATOR + fraction.slice(0, props.decimals) : '');

    text.value = formatted;
    element.value = formatted;
    model.value = parseNumber(formatted);

    let seen = 0;
    let position = 0;
    while (position < formatted.length && seen < digitsBeforeCaret) {
        if (/\d/.test(formatted[position])) seen++;
        position++;
    }
    element.setSelectionRange(position, position);
}

/** Clamps and pads decimals once the user leaves the field. */
function onBlur() {
    let value = parseNumber(text.value);
    if (value !== null) {
        if (props.min !== undefined) value = Math.max(props.min, value);
        if (props.max !== undefined) value = Math.min(props.max, value);
    }
    model.value = value;
    text.value = display(value);
}

function escape(character: string) {
    return character.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}
</script>

<template>
    <span class="relative flex w-full items-center">
        <span v-if="prefix" class="pointer-events-none absolute left-2 text-xs text-muted">{{ prefix }}</span>
        <input
            ref="input"
            :value="text"
            type="text"
            inputmode="decimal"
            autocomplete="off"
            :name="name"
            :placeholder="placeholder"
            :disabled="disabled"
            :class="{ 'pl-8': prefix, 'pr-8': suffix }"
            class="input text-right tabular-nums"
            @input="onInput"
            @blur="onBlur"
        />
        <span v-if="suffix" class="pointer-events-none absolute right-2 text-xs text-muted">{{ suffix }}</span>
    </span>
</template>
