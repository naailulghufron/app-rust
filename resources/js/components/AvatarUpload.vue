<script setup lang="ts">
import { router, useForm } from '@inertiajs/vue3';
import { ref } from 'vue';

import Avatar from './Avatar.vue';

/** Photo picker that uploads as soon as a file is chosen. `action` is the POST/DELETE endpoint. */
const props = defineProps<{ user: { uuid: string; name: string; avatar?: string | null }; action: string }>();

const input = ref<HTMLInputElement>();
const form = useForm<{ photo: File | null }>({ photo: null });

function upload(event: Event) {
    const file = (event.target as HTMLInputElement).files?.[0];
    if (!file) return;

    form.photo = file;
    form.post(props.action, { preserveScroll: true, forceFormData: true, onFinish: () => form.reset() });
    if (input.value) input.value.value = '';
}

function remove() {
    if (confirm('Remove this photo?')) router.delete(props.action, { preserveScroll: true });
}
</script>

<template>
    <div class="flex items-center gap-3">
        <Avatar :user="user" class="size-16 text-xl" />
        <div class="flex flex-col gap-1">
            <div class="flex gap-2">
                <button type="button" class="btn" :disabled="form.processing" @click="input?.click()">
                    {{ user.avatar ? 'Change photo' : 'Upload photo' }}
                </button>
                <button v-if="user.avatar" type="button" class="btn" @click="remove">Remove</button>
            </div>
            <span class="text-[11.5px] text-muted">JPEG, PNG or WebP, up to 2 MB. Use a clear face photo.</span>
            <span v-if="form.errors.photo" class="text-[11.5px] text-rose-600">{{ form.errors.photo }}</span>
        </div>
        <input ref="input" type="file" accept="image/jpeg,image/png,image/webp" class="hidden" @change="upload" />
    </div>
</template>
