<script setup lang="ts">
import { formatNumber } from '../lib/number';

defineProps<{ label: string; value: string | number; hint?: string; trend?: number }>();
</script>

<template>
    <div class="panel px-3 py-2.5">
        <div class="text-[11px] font-medium tracking-wide text-muted uppercase">{{ label }}</div>
        <div class="mt-1 flex items-baseline gap-2">
            <span class="text-xl font-semibold tabular-nums">{{
                typeof value === 'number' ? formatNumber(value) : value
            }}</span>
            <span
                v-if="trend !== undefined"
                :class="trend >= 0 ? 'text-emerald-600 dark:text-emerald-400' : 'text-rose-600 dark:text-rose-400'"
                class="text-[11px] font-medium tabular-nums"
            >
                {{ trend >= 0 ? '▲' : '▼' }} {{ Math.abs(trend) }}%
            </span>
        </div>
        <div v-if="hint" class="mt-0.5 text-[11px] text-muted">{{ hint }}</div>
    </div>
</template>
