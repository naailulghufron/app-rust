// Components and helpers registered globally in app.ts.
declare module 'vue' {
    interface GlobalComponents {
        DatePicker: (typeof import('./components/DatePicker.vue'))['default'];
        SelectBox: (typeof import('./components/SelectBox.vue'))['default'];
        NumberInput: (typeof import('./components/NumberInput.vue'))['default'];
    }

    interface ComponentCustomProperties {
        $number: (typeof import('./lib/number'))['formatNumber'];
        $currency: (typeof import('./lib/number'))['formatCurrency'];
        $compact: (typeof import('./lib/number'))['formatCompact'];
        $date: (typeof import('./lib/datetime'))['formatDate'];
        $time: (typeof import('./lib/datetime'))['formatTime'];
        $datetime: (typeof import('./lib/datetime'))['formatDateTime'];
    }
}

export {};
