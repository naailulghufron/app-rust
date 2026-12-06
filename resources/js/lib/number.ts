/** Set from System Settings → General when the app starts. `id-ID` writes 1.234.567,89. */
let NUMBER_LOCALE = 'id-ID';
let CURRENCY = 'IDR';
export let GROUP_SEPARATOR = '.';
export let DECIMAL_SEPARATOR = ',';

export function configureNumbers(locale: string, currency: string) {
    NUMBER_LOCALE = locale;
    CURRENCY = currency;
    const parts = new Intl.NumberFormat(locale).formatToParts(12345.6);
    GROUP_SEPARATOR = parts.find((part) => part.type === 'group')?.value ?? ',';
    DECIMAL_SEPARATOR = parts.find((part) => part.type === 'decimal')?.value ?? '.';
}

type Numeric = number | string | null | undefined;

const toNumber = (value: Numeric) => (value === null || value === undefined || value === '' ? null : Number(value));

/** `formatNumber(1234567.5, 2)` → `1.234.567,50`. Empty values render as `—`. */
export function formatNumber(value: Numeric, decimals = 0): string {
    const number = toNumber(value);
    if (number === null || Number.isNaN(number)) return '—';

    return new Intl.NumberFormat(NUMBER_LOCALE, {
        minimumFractionDigits: decimals,
        maximumFractionDigits: decimals,
    }).format(number);
}

/** `formatCurrency(150000)` → `Rp 150.000`. */
export function formatCurrency(value: Numeric, currency?: string, decimals = 0): string {
    currency ??= CURRENCY;
    const number = toNumber(value);
    if (number === null || Number.isNaN(number)) return '—';

    return new Intl.NumberFormat(NUMBER_LOCALE, {
        style: 'currency',
        currency,
        minimumFractionDigits: decimals,
        maximumFractionDigits: decimals,
    }).format(number);
}

/** `formatCompact(1530000)` → `1,5 jt`, for tight spaces like KPI tiles. */
export function formatCompact(value: Numeric): string {
    const number = toNumber(value);
    if (number === null || Number.isNaN(number)) return '—';

    return new Intl.NumberFormat(NUMBER_LOCALE, { notation: 'compact', maximumFractionDigits: 1 }).format(number);
}

/** Reads text typed in the app's format back into a number: `1.234,5` → `1234.5`. */
export function parseNumber(text: string): number | null {
    const normalized = text
        .split(GROUP_SEPARATOR)
        .join('')
        .replace(DECIMAL_SEPARATOR, '.')
        .replace(/[^\d.-]/g, '');

    if (normalized === '' || normalized === '-' || normalized === '.') return null;
    const number = Number(normalized);

    return Number.isNaN(number) ? null : number;
}
