import '@fontsource/inter/400.css';
import '@fontsource/inter/500.css';
import '@fontsource/inter/600.css';
import '@fontsource/inter/700.css';
import '../css/app.css';
import { createInertiaApp, router, socketId } from '@inertiajs/vue3';

import DatePicker from './components/DatePicker.vue';
import NumberInput from './components/NumberInput.vue';
import SelectBox from './components/SelectBox.vue';
import { echo } from './lib/echo';
import { configureDates, formatDate, formatDateTime, formatTime } from './lib/datetime';
import { configureNumbers, formatCompact, formatCurrency, formatNumber } from './lib/number';
import type { AppSettings } from './types';

function applySettings(settings: AppSettings | undefined) {
    if (!settings) return;
    configureNumbers(settings.numberLocale, settings.currency);
    configureDates(settings);
}

void createInertiaApp({
    serverHead: true,
    progress: {
        color: '#F53003',
    },
    // Form controls available on every page without importing them.
    withApp: (app, { page }) => {
        applySettings(page.props.settings as AppSettings | undefined);

        app.component('DatePicker', DatePicker);
        app.component('SelectBox', SelectBox);
        app.component('NumberInput', NumberInput);

        app.config.globalProperties.$number = formatNumber;
        app.config.globalProperties.$currency = formatCurrency;
        app.config.globalProperties.$compact = formatCompact;
        app.config.globalProperties.$date = formatDate;
        app.config.globalProperties.$time = formatTime;
        app.config.globalProperties.$datetime = formatDateTime;
    },
});

// Lets the server leave out the tab that caused a broadcast.
socketId.resolveUsing(() => echo()?.socketId());

// Settings can change on the System Settings page, so re-read them on every visit.
router.on('navigate', (event) => applySettings(event.detail.page.props.settings as AppSettings | undefined));

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
