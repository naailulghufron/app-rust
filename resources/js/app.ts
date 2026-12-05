import '@fontsource/inter/400.css';
import '@fontsource/inter/500.css';
import '@fontsource/inter/600.css';
import '@fontsource/inter/700.css';
import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/vue3';

import DatePicker from './components/DatePicker.vue';
import NumberInput from './components/NumberInput.vue';
import SelectBox from './components/SelectBox.vue';
import { formatCompact, formatCurrency, formatNumber } from './lib/number';

void createInertiaApp({
    serverHead: true,
    progress: {
        color: '#F53003',
    },
    // Form controls available on every page without importing them.
    withApp: (app) => {
        app.component('DatePicker', DatePicker);
        app.component('SelectBox', SelectBox);
        app.component('NumberInput', NumberInput);

        app.config.globalProperties.$number = formatNumber;
        app.config.globalProperties.$currency = formatCurrency;
        app.config.globalProperties.$compact = formatCompact;
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
