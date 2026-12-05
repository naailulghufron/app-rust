<script setup lang="ts">
import { Head } from '@inertiajs/vue3';
import { computed } from 'vue';

import Kpi from '../components/Kpi.vue';
import SignupChart from '../components/SignupChart.vue';
import AppLayout from '../layouts/AppLayout.vue';

const props = defineProps<{ totalUsers: number; signups: string[]; verifiedSignups: number }>();

const percent = (part: number, whole: number) => (whole ? `${Math.round((part / whole) * 100)}%` : '—');

const weekdays = computed(() => {
    const names = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'];
    const counts = names.map(() => 0);
    props.signups.forEach((at) => counts[(new Date(at).getDay() + 6) % 7]++);
    const max = Math.max(1, ...counts);
    return names.map((name, index) => ({ name, count: counts[index], share: (counts[index] / max) * 100 }));
});
</script>

<template>
    <AppLayout title="Analytics" :breadcrumbs="['Home', 'Overview', 'Analytics']">
        <Head title="Analytics" />

        <div class="flex flex-col gap-3">
            <div class="grid grid-cols-2 gap-3 xl:grid-cols-4">
                <Kpi label="Signups (30d)" :value="signups.length" />
                <Kpi label="Daily average" :value="$number(signups.length / 30, 1)" />
                <Kpi label="Verified of new" :value="percent(verifiedSignups, signups.length)" />
                <Kpi label="Share of all users" :value="percent(signups.length, totalUsers)" />
            </div>

            <div class="grid gap-3 lg:grid-cols-3">
                <section class="panel lg:col-span-2">
                    <div class="panel-head"><span class="panel-title">Daily signups · last 30 days</span></div>
                    <div class="p-3"><SignupChart :signups="signups" :days="30" /></div>
                </section>

                <section class="panel overflow-hidden">
                    <div class="panel-head"><span class="panel-title">By weekday</span></div>
                    <table class="data-table">
                        <thead>
                            <tr>
                                <th>Day</th>
                                <th>Distribution</th>
                                <th class="text-right">Count</th>
                            </tr>
                        </thead>
                        <tbody>
                            <tr v-for="day in weekdays" :key="day.name">
                                <td class="w-12 font-medium">{{ day.name }}</td>
                                <td class="w-full">
                                    <div class="h-1.5 overflow-hidden rounded-full bg-subtle">
                                        <div class="h-full bg-brand" :style="{ width: `${day.share}%` }" />
                                    </div>
                                </td>
                                <td class="text-right tabular-nums">{{ $number(day.count) }}</td>
                            </tr>
                        </tbody>
                    </table>
                </section>
            </div>
        </div>
    </AppLayout>
</template>
