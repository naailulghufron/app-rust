<script setup lang="ts">
import type { User } from '../types';

defineProps<{ user: User; showLogin?: boolean }>();

const locked = (user: User) => user.locked_until !== null && new Date(user.locked_until) > new Date();

const date = (at: string) =>
    new Date(at).toLocaleDateString(undefined, { year: 'numeric', month: 'short', day: '2-digit' });
</script>

<template>
    <tr>
        <td class="w-14 font-mono text-[11.5px] text-muted tabular-nums">{{ String(user.id).padStart(5, '0') }}</td>
        <td>
            <div class="flex items-center gap-2">
                <span class="avatar size-5 text-[9.5px]">{{ user.name.charAt(0).toUpperCase() }}</span>
                <span class="font-medium">{{ user.name }}</span>
            </div>
        </td>
        <td class="text-muted">{{ user.email }}</td>
        <td v-if="user.roles">
            <div class="flex gap-1">
                <span v-for="role in user.roles" :key="role.id" class="badge bg-brand-soft text-brand">{{
                    role.name
                }}</span>
                <span v-if="!user.roles.length" class="text-muted">—</span>
            </div>
        </td>
        <td>
            <span v-if="!user.is_active" class="badge bg-zinc-500/15 text-muted">
                <span class="size-1.5 rounded-full bg-current" />Disabled
            </span>
            <span v-else-if="locked(user)" class="badge bg-rose-500/10 text-rose-700 dark:text-rose-400">
                <span class="size-1.5 rounded-full bg-current" />Locked
            </span>
            <span v-else :class="user.email_verified_at ? 'badge-success' : 'badge-warning'" class="badge">
                <span class="size-1.5 rounded-full bg-current" />
                {{ user.email_verified_at ? 'Verified' : 'Pending' }}
            </span>
        </td>
        <td v-if="showLogin" class="text-muted tabular-nums" :title="user.last_login_ip ?? ''">
            {{ user.last_login_at ? date(user.last_login_at) : 'Never' }}
        </td>
        <td class="text-right text-muted tabular-nums">{{ date(user.created_at) }}</td>
        <slot />
    </tr>
</template>
