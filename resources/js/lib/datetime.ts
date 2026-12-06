import type { AppSettings } from '../types';

/** Set from System Settings → General when the app starts; every date in the UI goes through here. */
let config = { timezone: 'Asia/Jakarta', dateFormat: 'd M Y', time24h: true, weekStart: 1, locale: 'id-ID' };

export function configureDates(
    settings: Pick<AppSettings, 'timezone' | 'dateFormat' | 'time24h' | 'weekStart' | 'numberLocale'>,
) {
    config = {
        timezone: settings.timezone,
        dateFormat: settings.dateFormat,
        time24h: settings.time24h,
        weekStart: settings.weekStart,
        locale: settings.numberLocale,
    };
}

export const dateSettings = () => config;

type Input = string | Date | null | undefined;

function parts(value: Date) {
    const formatted = new Intl.DateTimeFormat('en-US', {
        timeZone: config.timezone,
        year: 'numeric',
        month: '2-digit',
        day: '2-digit',
        hour: '2-digit',
        minute: '2-digit',
        hourCycle: 'h23',
    }).formatToParts(value);
    const get = (type: string) => formatted.find((part) => part.type === type)?.value ?? '';
    const monthName = new Intl.DateTimeFormat(config.locale, { timeZone: config.timezone, month: 'short' }).format(
        value,
    );

    return { Y: get('year'), m: get('month'), d: get('day'), H: get('hour'), i: get('minute'), M: monthName };
}

const toDate = (value: Input) => (value ? (value instanceof Date ? value : new Date(value)) : null);

/** `formatDate('2026-12-06T03:00:00Z')` → `06 Des 2026` with the default settings. */
export function formatDate(value: Input): string {
    const date = toDate(value);
    if (!date || Number.isNaN(date.getTime())) return '—';
    const p = parts(date);

    return config.dateFormat.replace(/[YmdM]/g, (token) => p[token as keyof typeof p]);
}

export function formatTime(value: Input): string {
    const date = toDate(value);
    if (!date || Number.isNaN(date.getTime())) return '—';
    const { H, i } = parts(date);
    if (config.time24h) return `${H}:${i}`;

    const hour = Number(H);
    return `${hour % 12 || 12}:${i} ${hour < 12 ? 'AM' : 'PM'}`;
}

export function formatDateTime(value: Input): string {
    const date = toDate(value);
    if (!date || Number.isNaN(date.getTime())) return '—';

    return `${formatDate(date)} ${formatTime(date)}`;
}
