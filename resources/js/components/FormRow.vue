<script setup lang="ts">
defineProps<{ label: string; error?: string; hint?: string }>();
</script>

<template>
    <div class="grid items-start gap-1 sm:grid-cols-[11rem_1fr] sm:gap-3">
        <span class="label sm:pt-1.5">{{ label }}</span>
        <div class="flex flex-col gap-1">
            <slot />
            <span v-if="hint" class="text-[11.5px] text-muted">{{ hint }}</span>
            <span v-if="error" class="text-[11.5px] text-rose-600">{{ error }}</span>
        </div>
    </div>
</template>
