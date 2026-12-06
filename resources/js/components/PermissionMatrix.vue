<script setup lang="ts">
import { computed } from 'vue';

import type { Permission } from '../types';

/**
 * Modules × actions grid, like Dynamics 365 security roles. Permission names are `module.action`;
 * a cell without a matching permission shows a dash.
 */
const props = defineProps<{ permissions: Permission[]; readonly?: boolean; allGranted?: boolean }>();
const model = defineModel<number[]>({ default: () => [] });

const actionOrder = ['view', 'create', 'edit', 'delete', 'manage', 'restore'];
const moduleLabels: Record<string, string> = {
    dashboard: 'Dashboard',
    analytics: 'Analytics',
    users: 'Users',
    roles: 'Roles & permissions',
    logs: 'Logs',
    backups: 'Backups',
    settings: 'System settings',
};

const byName = computed(() => new Map(props.permissions.map((permission) => [permission.name, permission])));

const actions = computed(() => {
    const found = new Set(props.permissions.map((permission) => permission.name.split('.')[1]));
    return [
        ...actionOrder.filter((action) => found.has(action)),
        ...[...found].filter((action) => !actionOrder.includes(action)).sort(),
    ];
});

const modules = computed(() => {
    const seen: string[] = [];
    for (const permission of props.permissions) {
        const module = permission.name.split('.')[0];
        if (!seen.includes(module)) seen.push(module);
    }
    const order = Object.keys(moduleLabels);
    return seen.sort((a, b) => (order.indexOf(a) + 1 || 99) - (order.indexOf(b) + 1 || 99));
});

const cell = (module: string, action: string) => byName.value.get(`${module}.${action}`);
const has = (id: number) => props.allGranted || model.value.includes(id);

const rowIds = (module: string) =>
    actions.value.map((action) => cell(module, action)?.id).filter((id): id is number => id !== undefined);
const columnIds = (action: string) =>
    modules.value.map((module) => cell(module, action)?.id).filter((id): id is number => id !== undefined);

const state = (ids: number[]) => {
    const count = ids.filter(has).length;
    return count === 0 ? 'none' : count === ids.length ? 'all' : 'some';
};

function toggle(ids: number[]) {
    if (props.readonly) return;
    model.value =
        state(ids) === 'all' ? model.value.filter((id) => !ids.includes(id)) : [...new Set([...model.value, ...ids])];
}

function toggleOne(id: number) {
    toggle([id]);
}

const allIds = computed(() => props.permissions.map((permission) => permission.id));
const label = (module: string) => moduleLabels[module] ?? module.charAt(0).toUpperCase() + module.slice(1);
const title = (action: string) => action.charAt(0).toUpperCase() + action.slice(1);
</script>

<template>
    <div class="overflow-x-auto">
        <table class="data-table">
            <thead>
                <tr>
                    <th class="w-56">
                        <label class="flex items-center gap-2" :class="{ 'cursor-pointer': !readonly }">
                            <input
                                v-if="!readonly"
                                type="checkbox"
                                class="size-3.5 accent-brand"
                                :checked="state(allIds) === 'all'"
                                :indeterminate="state(allIds) === 'some'"
                                @change="toggle(allIds)"
                            />
                            Module
                        </label>
                    </th>
                    <th v-for="action in actions" :key="action" class="w-24 text-center">
                        <button
                            v-if="!readonly"
                            type="button"
                            class="tracking-wide uppercase hover:text-brand"
                            :title="`Toggle ${action} for every module`"
                            @click="toggle(columnIds(action))"
                        >
                            {{ title(action) }}
                        </button>
                        <span v-else>{{ title(action) }}</span>
                    </th>
                    <th class="w-20 text-right">Granted</th>
                </tr>
            </thead>
            <tbody>
                <tr v-for="module in modules" :key="module">
                    <td>
                        <label class="flex items-center gap-2 font-medium" :class="{ 'cursor-pointer': !readonly }">
                            <input
                                v-if="!readonly"
                                type="checkbox"
                                class="size-3.5 accent-brand"
                                :checked="state(rowIds(module)) === 'all'"
                                :indeterminate="state(rowIds(module)) === 'some'"
                                @change="toggle(rowIds(module))"
                            />
                            {{ label(module) }}
                        </label>
                    </td>
                    <td v-for="action in actions" :key="action" class="text-center">
                        <template v-if="cell(module, action)">
                            <input
                                v-if="!readonly"
                                type="checkbox"
                                class="size-4 cursor-pointer accent-brand align-middle"
                                :checked="has(cell(module, action)!.id)"
                                :title="cell(module, action)!.description ?? cell(module, action)!.name"
                                @change="toggleOne(cell(module, action)!.id)"
                            />
                            <span
                                v-else-if="has(cell(module, action)!.id)"
                                class="inline-flex size-5 items-center justify-center rounded-full bg-emerald-500/15 text-emerald-600 dark:text-emerald-400"
                                :title="cell(module, action)!.description ?? ''"
                            >
                                <svg
                                    viewBox="0 0 24 24"
                                    class="size-3"
                                    fill="none"
                                    stroke="currentColor"
                                    stroke-width="3"
                                >
                                    <path d="M20 6 9 17l-5-5" />
                                </svg>
                            </span>
                            <span v-else class="inline-block size-1.5 rounded-full bg-line" title="Not granted" />
                        </template>
                        <span v-else class="text-muted/40">—</span>
                    </td>
                    <td class="text-right text-xs text-muted tabular-nums">
                        {{ rowIds(module).filter(has).length }}/{{ rowIds(module).length }}
                    </td>
                </tr>
            </tbody>
        </table>
    </div>
</template>
