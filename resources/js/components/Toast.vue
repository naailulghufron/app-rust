<script setup lang="ts">
import { router } from '@inertiajs/vue3';
import { onBeforeUnmount, ref } from 'vue';

const message = ref<string | null>(null);
let timer: ReturnType<typeof setTimeout> | undefined;

const stop = router.on('flash', (event) => {
    const toast = event.detail.flash.toast;
    if (typeof toast !== 'string') return;

    message.value = toast;
    clearTimeout(timer);
    timer = setTimeout(() => (message.value = null), 3000);
});

onBeforeUnmount(() => {
    stop();
    clearTimeout(timer);
});
</script>

<template>
    <Transition
        enter-from-class="translate-y-2 opacity-0"
        leave-to-class="translate-y-2 opacity-0"
        enter-active-class="transition"
        leave-active-class="transition"
    >
        <div
            v-if="message"
            class="fixed right-4 bottom-4 z-50 flex items-center gap-2 rounded border border-line bg-surface px-3 py-2 text-xs shadow-lg"
        >
            <span class="size-1.5 rounded-full bg-emerald-500" />
            {{ message }}
        </div>
    </Transition>
</template>
