<script setup lang="ts">
import { Link } from '@inertiajs/vue3';

import type { PaginationLink } from '../types';

defineProps<{ links: PaginationLink[] }>();

// Labels arrive with HTML entities; decode the two the paginator uses instead of rendering HTML (no v-html).
const label = (text: string) => text.replace('&laquo;', '«').replace('&raquo;', '»');
</script>

<template>
    <nav class="flex items-center gap-0.5">
        <template v-for="(link, index) in links" :key="index">
            <Link
                v-if="link.url"
                :href="link.url"
                preserve-scroll
                :class="
                    link.active
                        ? 'border-brand bg-brand text-white'
                        : 'border-transparent text-fg hover:border-line hover:bg-subtle'
                "
                class="flex h-6 min-w-6 items-center justify-center rounded border px-1.5 text-xs tabular-nums"
            >
                {{ label(link.label) }}
            </Link>
            <span v-else class="flex h-6 min-w-6 items-center justify-center px-1.5 text-xs text-muted/50">
                {{ label(link.label) }}
            </span>
        </template>
    </nav>
</template>
