<script setup lang="ts">
import { computed, ref } from 'vue';

import { dateSettings } from '../lib/datetime';

const props = defineProps<{ signups: string[]; days: number }>();

const width = 600;
const height = 180;
const pad = { top: 12, right: 8, bottom: 24, left: 28 };
const innerWidth = width - pad.left - pad.right;
const innerHeight = height - pad.top - pad.bottom;

const buckets = computed(() => {
    const today = new Date();
    today.setHours(0, 0, 0, 0);

    return Array.from({ length: props.days }, (_, index) => {
        const day = new Date(today);
        day.setDate(today.getDate() - (props.days - 1 - index));
        const next = new Date(day);
        next.setDate(day.getDate() + 1);
        const count = props.signups.filter((at) => {
            const time = new Date(at);
            return time >= day && time < next;
        }).length;
        return { day, count };
    });
});

const max = computed(() => Math.max(4, ...buckets.value.map((bucket) => bucket.count)));
const slot = computed(() => innerWidth / props.days);
const barWidth = computed(() => Math.max(2, slot.value * 0.62));

const bars = computed(() =>
    buckets.value.map((bucket, index) => {
        const barHeight = (bucket.count / max.value) * innerHeight;
        return {
            ...bucket,
            x: pad.left + index * slot.value + (slot.value - barWidth.value) / 2,
            y: pad.top + innerHeight - barHeight,
            height: barHeight,
        };
    }),
);

const ticks = computed(() => [0, 0.5, 1].map((ratio) => Math.round(max.value * ratio)));
const tickY = (value: number) => pad.top + innerHeight * (1 - value / max.value);
const labelEvery = computed(() => Math.ceil(props.days / 7));

const hovered = ref<number | null>(null);
const label = (day: Date) => day.toLocaleDateString(dateSettings().locale, { month: 'short', day: 'numeric' });
</script>

<template>
    <div class="relative">
        <svg :viewBox="`0 0 ${width} ${height}`" class="w-full" @mouseleave="hovered = null">
            <g v-for="tick in ticks" :key="tick">
                <line
                    :x1="pad.left"
                    :x2="width - pad.right"
                    :y1="tickY(tick)"
                    :y2="tickY(tick)"
                    class="stroke-line"
                    :stroke-dasharray="tick ? '2 3' : undefined"
                />
                <text :x="pad.left - 6" :y="tickY(tick) + 3" text-anchor="end" class="fill-muted text-[9px]">
                    {{ tick }}
                </text>
            </g>

            <g v-for="(bar, index) in bars" :key="index" @mouseenter="hovered = index">
                <rect
                    :x="pad.left + index * slot"
                    :y="pad.top"
                    :width="slot"
                    :height="innerHeight"
                    :class="hovered === index ? 'fill-brand/5' : 'fill-transparent'"
                />
                <rect
                    :x="bar.x"
                    :y="bar.y"
                    :width="barWidth"
                    :height="bar.height"
                    rx="1"
                    :class="hovered === index ? 'fill-brand-hover' : 'fill-brand'"
                />
                <text
                    v-if="(days - 1 - index) % labelEvery === 0"
                    :x="bar.x + barWidth / 2"
                    :y="height - 8"
                    text-anchor="middle"
                    class="fill-muted text-[9px]"
                >
                    {{ label(bar.day) }}
                </text>
            </g>
        </svg>

        <div
            v-if="hovered !== null"
            class="pointer-events-none absolute -translate-x-1/2 -translate-y-full rounded border border-line bg-surface px-2 py-1 text-[11px] shadow-sm"
            :style="{
                left: `${((bars[hovered].x + barWidth / 2) / width) * 100}%`,
                top: `${(bars[hovered].y / height) * 100 - 3}%`,
            }"
        >
            <span class="font-semibold">{{ bars[hovered].count }}</span>
            <span class="text-muted"> · {{ label(bars[hovered].day) }}</span>
        </div>
    </div>
</template>
