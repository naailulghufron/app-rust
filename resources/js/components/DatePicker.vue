<script setup lang="ts">
import 'flatpickr/dist/flatpickr.min.css';
import '../../css/flatpickr.css';

import flatpickr from 'flatpickr';
import type { Instance } from 'flatpickr/dist/types/instance';
import type { Options } from 'flatpickr/dist/types/options';
import { onBeforeUnmount, onMounted, ref, watch } from 'vue';

import { dateSettings } from '../lib/datetime';

/**
 * Wraps flatpickr. The model is always a plain string so it posts as-is:
 * date `2026-12-06`, time `14:30`, datetime `2026-12-06 14:30`, range `2026-12-01 to 2026-12-06`.
 */
const props = withDefaults(
    defineProps<{
        mode?: 'date' | 'time' | 'datetime' | 'range';
        placeholder?: string;
        disabled?: boolean;
        minDate?: string;
        maxDate?: string;
        clearable?: boolean;
    }>(),
    { mode: 'date', placeholder: '', clearable: true },
);

const model = defineModel<string>({ default: '' });

const input = ref<HTMLInputElement>();
let picker: Instance | undefined;

function formats() {
    const { dateFormat, time24h } = dateSettings();
    const time = time24h ? 'H:i' : 'h:i K';

    return {
        date: { dateFormat: 'Y-m-d', altFormat: dateFormat },
        time: { dateFormat: 'H:i', altFormat: time },
        datetime: { dateFormat: 'Y-m-d H:i', altFormat: `${dateFormat} ${time}` },
        range: { dateFormat: 'Y-m-d', altFormat: dateFormat },
    };
}

onMounted(() => {
    if (!input.value) return;

    const options: Partial<Options> = {
        ...formats()[props.mode],
        altInput: true,
        altInputClass: 'input flatpickr-alt',
        allowInput: false,
        time_24hr: dateSettings().time24h,
        locale: { firstDayOfWeek: dateSettings().weekStart, rangeSeparator: ' to ' },
        mode: props.mode === 'range' ? 'range' : 'single',
        enableTime: props.mode === 'time' || props.mode === 'datetime',
        noCalendar: props.mode === 'time',
        minDate: props.minDate,
        maxDate: props.maxDate,
        defaultDate: model.value ? model.value.split(' to ') : undefined,
        onChange: (dates, text) => {
            // A range emits only once both ends are picked.
            if (props.mode === 'range' && dates.length === 1) return;
            model.value = text;
        },
    };

    picker = flatpickr(input.value, options) as Instance;
    picker.altInput?.setAttribute('placeholder', props.placeholder);
    if (props.disabled) picker.altInput?.setAttribute('disabled', '');
});

watch(model, (value) => {
    if (!picker || value === picker.input.value) return;
    picker.setDate(value ? value.split(' to ') : [], false);
});

watch(
    () => props.disabled,
    (disabled) => picker?.altInput?.toggleAttribute('disabled', disabled),
);

onBeforeUnmount(() => picker?.destroy());

const clear = () => {
    picker?.clear();
    model.value = '';
};
</script>

<template>
    <span class="relative inline-flex w-full">
        <input ref="input" type="text" class="input" :disabled="disabled" />
        <button
            v-if="clearable && model && !disabled"
            type="button"
            title="Clear"
            class="absolute top-1/2 right-1.5 -translate-y-1/2 rounded px-1 text-muted hover:text-fg"
            @click="clear"
        >
            ×
        </button>
    </span>
</template>
