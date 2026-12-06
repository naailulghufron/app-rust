<script setup lang="ts">
import { Head, Link } from '@inertiajs/vue3';
import { computed } from 'vue';

import Kpi from '../components/Kpi.vue';
import SignupChart from '../components/SignupChart.vue';
import UserRow from '../components/UserRow.vue';
import { usePermissions } from '../composables/usePermissions';
import AppLayout from '../layouts/AppLayout.vue';
import type { User } from '../types';

const props = defineProps<{
    totalUsers: number;
    verifiedUsers: number;
    newThisWeek: number;
    newLastWeek: number;
    signups: string[];
    recentUsers: User[];
}>();

const verifiedRate = computed(() =>
    props.totalUsers ? Math.round((props.verifiedUsers / props.totalUsers) * 100) : 0,
);

const weekTrend = computed(() => {
    if (!props.newLastWeek) return props.newThisWeek ? 100 : 0;
    return Math.round(((props.newThisWeek - props.newLastWeek) / props.newLastWeek) * 100);
});

const { can } = usePermissions();

const pending = computed(() => props.totalUsers - props.verifiedUsers);
</script>

<template>
    <AppLayout title="Dashboard" :breadcrumbs="['Home', 'Overview']">
        <Head title="Dashboard" />

        <template #actions>
            <Link v-if="can('analytics.view')" href="/analytics" class="btn">View analytics</Link>
            <Link v-if="can('users.view')" href="/users" class="btn btn-primary">Manage users</Link>
        </template>

        <div class="flex flex-col gap-3">
            <div class="grid grid-cols-2 gap-3 xl:grid-cols-4">
                <Kpi label="Total users" :value="totalUsers" hint="All registered accounts" />
                <Kpi
                    label="New this week"
                    :value="newThisWeek"
                    :trend="weekTrend"
                    :hint="`${newLastWeek} previous week`"
                />
                <Kpi label="Verified" :value="verifiedUsers" :hint="`${$number(pending)} pending`" />
                <Kpi label="Verification rate" :value="`${verifiedRate}%`" hint="Of all accounts" />
            </div>

            <div class="grid gap-3 lg:grid-cols-3">
                <section class="panel lg:col-span-2">
                    <div class="panel-head">
                        <span class="panel-title">Signups · last 14 days</span>
                        <span class="text-xs text-muted tabular-nums">{{ $number(signups.length) }} total</span>
                    </div>
                    <div class="p-3">
                        <SignupChart :signups="signups" :days="14" />
                    </div>
                </section>

                <section class="panel">
                    <div class="panel-head">
                        <span class="panel-title">Account status</span>
                    </div>
                    <div class="flex flex-col gap-3 p-3">
                        <div>
                            <div class="mb-1 flex justify-between text-xs">
                                <span>Verified</span>
                                <span class="font-medium tabular-nums">{{ $number(verifiedUsers) }}</span>
                            </div>
                            <div class="h-1.5 overflow-hidden rounded-full bg-subtle">
                                <div class="h-full bg-brand" :style="{ width: `${verifiedRate}%` }" />
                            </div>
                        </div>
                        <div>
                            <div class="mb-1 flex justify-between text-xs">
                                <span>Pending verification</span>
                                <span class="font-medium tabular-nums">{{ $number(pending) }}</span>
                            </div>
                            <div class="h-1.5 overflow-hidden rounded-full bg-subtle">
                                <div class="h-full bg-amber-500" :style="{ width: `${100 - verifiedRate}%` }" />
                            </div>
                        </div>

                        <dl class="mt-1 grid grid-cols-2 border-t border-line pt-3 text-xs">
                            <dt class="text-muted">Verification rate</dt>
                            <dd class="text-right font-semibold tabular-nums">{{ verifiedRate }}%</dd>
                            <dt class="mt-1.5 text-muted">Joined this week</dt>
                            <dd class="mt-1.5 text-right font-semibold tabular-nums">{{ $number(newThisWeek) }}</dd>
                        </dl>
                    </div>
                </section>
            </div>

            <section class="panel overflow-hidden">
                <div class="panel-head">
                    <span class="panel-title">Recent users</span>
                    <Link href="/users" class="text-xs font-medium text-brand hover:underline">View all</Link>
                </div>
                <div class="overflow-x-auto">
                    <table class="data-table">
                        <thead>
                            <tr>
                                <th>ID</th>
                                <th>Name</th>
                                <th>Email</th>
                                <th>Status</th>
                                <th class="text-right">Joined</th>
                            </tr>
                        </thead>
                        <tbody>
                            <UserRow
                                v-for="user in recentUsers"
                                :key="user.id"
                                :user="user"
                                :href="can('users.edit') ? `/users/${user.uuid}/edit` : null"
                            />
                        </tbody>
                    </table>
                </div>
            </section>
        </div>
    </AppLayout>
</template>
