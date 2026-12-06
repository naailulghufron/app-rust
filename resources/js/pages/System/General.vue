<script setup lang="ts">
import { Head, useForm } from '@inertiajs/vue3';
import { computed } from 'vue';

import FormRow from '../../components/FormRow.vue';
import SystemLayout from '../../layouts/SystemLayout.vue';
import type { AppSettings } from '../../types';

const props = defineProps<{ settings: AppSettings }>();

const form = useForm({
    app_name: props.settings.appName,
    company_name: props.settings.companyName,
    timezone: props.settings.timezone,
    date_format: props.settings.dateFormat,
    time_24h: props.settings.time24h,
    week_start: props.settings.weekStart,
    number_locale: props.settings.numberLocale,
    currency: props.settings.currency,
});

const timezones = Intl.supportedValuesOf('timeZone').map((zone) => ({ value: zone, label: zone.replaceAll('_', ' ') }));
const dateFormats = [
    { value: 'd M Y', label: '06 Dec 2026' },
    { value: 'Y-m-d', label: '2026-12-06' },
    { value: 'd/m/Y', label: '06/12/2026' },
    { value: 'd-m-Y', label: '06-12-2026' },
    { value: 'm/d/Y', label: '12/06/2026' },
];
const locales = [
    { value: 'id-ID', label: 'Indonesia', hint: '1.234.567,89' },
    { value: 'en-US', label: 'English (US)', hint: '1,234,567.89' },
    { value: 'en-GB', label: 'English (UK)', hint: '1,234,567.89' },
    { value: 'de-DE', label: 'Deutsch', hint: '1.234.567,89' },
    { value: 'ja-JP', label: '日本語', hint: '1,234,567.89' },
    { value: 'zh-CN', label: '中文', hint: '1,234,567.89' },
];
const currencies = ['IDR', 'USD', 'EUR', 'SGD', 'JPY', 'CNY', 'GBP', 'AUD', 'MYR'].map((code) => ({
    value: code,
    label: code,
}));
const weekStarts = [
    { value: 1, label: 'Monday' },
    { value: 0, label: 'Sunday' },
];

const preview = computed(() => {
    const date = new Date();
    const time = new Intl.DateTimeFormat('en-GB', {
        timeZone: form.timezone,
        hour: '2-digit',
        minute: '2-digit',
        hour12: !form.time_24h,
    }).format(date);
    const number = new Intl.NumberFormat(form.number_locale).format(1234567.89);
    const money = new Intl.NumberFormat(form.number_locale, {
        style: 'currency',
        currency: form.currency,
        maximumFractionDigits: 0,
    }).format(150000);

    return { time, number, money };
});

const submit = () => form.put('/system/general', { preserveScroll: true });
</script>

<template>
    <SystemLayout section="General">
        <Head title="General settings" />

        <form class="panel" @submit.prevent="submit">
            <div class="panel-head"><span class="panel-title">Organization</span></div>
            <div class="flex flex-col gap-3 p-4">
                <FormRow label="Application name" :error="form.errors.app_name">
                    <input v-model="form.app_name" class="input max-w-sm" />
                </FormRow>
                <FormRow label="Company name" :error="form.errors.company_name">
                    <input v-model="form.company_name" class="input max-w-sm" />
                </FormRow>
            </div>

            <div class="panel-head border-t"><span class="panel-title">Date &amp; time</span></div>
            <div class="flex flex-col gap-3 p-4">
                <FormRow
                    label="Time zone"
                    :error="form.errors.timezone"
                    :hint="`Current time there: ${preview.time}. Stored times stay in UTC.`"
                >
                    <span class="max-w-sm"
                        ><SelectBox v-model="form.timezone" :options="timezones" :clearable="false"
                    /></span>
                </FormRow>
                <FormRow label="Date format" :error="form.errors.date_format">
                    <span class="max-w-xs">
                        <SelectBox
                            v-model="form.date_format"
                            :options="dateFormats"
                            :clearable="false"
                            :searchable="false"
                        />
                    </span>
                </FormRow>
                <FormRow label="Time format">
                    <label class="flex h-7 items-center gap-2 text-[13px]">
                        <input v-model="form.time_24h" type="checkbox" class="size-3.5 accent-brand" />
                        24-hour clock (14:30 instead of 2:30 PM)
                    </label>
                </FormRow>
                <FormRow label="Week starts on">
                    <span class="max-w-xs">
                        <SelectBox
                            v-model="form.week_start"
                            :options="weekStarts"
                            :clearable="false"
                            :searchable="false"
                        />
                    </span>
                </FormRow>
            </div>

            <div class="panel-head border-t"><span class="panel-title">Numbers &amp; currency</span></div>
            <div class="flex flex-col gap-3 p-4">
                <FormRow label="Number format" :error="form.errors.number_locale" :hint="`Example: ${preview.number}`">
                    <span class="max-w-xs">
                        <SelectBox v-model="form.number_locale" :options="locales" :clearable="false" />
                    </span>
                </FormRow>
                <FormRow label="Currency" :error="form.errors.currency" :hint="`Example: ${preview.money}`">
                    <span class="max-w-xs">
                        <SelectBox v-model="form.currency" :options="currencies" :clearable="false" />
                    </span>
                </FormRow>
            </div>

            <div class="flex justify-end border-t border-line bg-subtle px-4 py-2">
                <button type="submit" :disabled="form.processing" class="btn btn-primary">Save</button>
            </div>
        </form>
    </SystemLayout>
</template>
