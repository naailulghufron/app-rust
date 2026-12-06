<script setup lang="ts">
import { computed, ref, watch } from 'vue';

/** A user's photo, falling back to their initials when there is none or it fails to load. */
const props = defineProps<{ user: { uuid: string; name: string; avatar?: string | null } }>();

const failed = ref(false);
watch(
    () => props.user.avatar,
    () => (failed.value = false),
);

// The file name changes with every upload, so it doubles as a cache buster.
const src = computed(() =>
    props.user.avatar && !failed.value ? `/users/${props.user.uuid}/avatar?v=${props.user.avatar}` : null,
);
const initials = computed(() =>
    props.user.name
        .split(' ')
        .map((part) => part[0])
        .slice(0, 2)
        .join('')
        .toUpperCase(),
);
</script>

<template>
    <img v-if="src" :src="src" :alt="user.name" class="avatar object-cover" @error="failed = true" />
    <span v-else class="avatar" :title="user.name">{{ initials }}</span>
</template>
