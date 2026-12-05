<script setup lang="ts">
defineProps<{ label: string; name: string; type?: string; error?: string; autocomplete?: string }>();

const model = defineModel<string>();
</script>

<template>
    <label class="grid items-start gap-1 sm:grid-cols-[10rem_1fr] sm:gap-3">
        <span class="label sm:pt-1.5">{{ label }}</span>
        <span class="flex flex-col gap-1">
            <input
                v-model="model"
                :type="type ?? 'text'"
                :name="name"
                :autocomplete="autocomplete"
                :class="{ 'border-rose-500 focus:border-rose-500 focus:ring-rose-500/15': error }"
                class="input max-w-sm"
            />
            <span v-if="error" class="text-[11.5px] text-rose-600">{{ error }}</span>
        </span>
    </label>
</template>
