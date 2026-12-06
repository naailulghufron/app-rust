// Keeps forms consistent: dates and times go through <DatePicker>, choices through <SelectBox>.
import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

const banned = [
    [/<select[\s>]/, 'use <SelectBox> instead of <select>'],
    [/type="(date|time|datetime-local|month|week)"/, 'use <DatePicker> instead of a native date/time input'],
];

const files = (dir) =>
    readdirSync(dir, { withFileTypes: true }).flatMap((entry) =>
        entry.isDirectory() ? files(join(dir, entry.name)) : entry.name.endsWith('.vue') ? [join(dir, entry.name)] : [],
    );

const problems = files('resources/js').flatMap((file) =>
    readFileSync(file, 'utf8')
        .split('\n')
        .flatMap((line, index) =>
            banned.filter(([pattern]) => pattern.test(line)).map(([, fix]) => `${file}:${index + 1}: ${fix}`),
        ),
);

if (problems.length) {
    console.error(problems.join('\n'));
    process.exit(1);
}
