<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue';

import { formatDate, formatDateTime, formatTime } from '../lib/datetime';
import { request } from '../lib/http';
import { formatNumber } from '../lib/number';
import type { DrawerTab } from '../types';
import Icon from './Icon.vue';

interface FileRow {
    id: number;
    uuid: string;
    name: string;
    file_name: string;
    size: number;
    uploader: string | null;
    created_at: string;
}

interface CommentRow {
    id: number;
    uuid: string;
    body: string;
    author: string | null;
    mine: boolean;
    created_at: string;
}

interface HistoryRow {
    id: number;
    event: string | null;
    level: string;
    message: string;
    actor: string | null;
    at: string;
}

/** Slide-over with a record's files, discussion and audit trail. */
const props = defineProps<{ kind: string; id: string; title: string; canEdit: boolean }>();
const tab = defineModel<DrawerTab | null>('tab', { default: null });

const base = computed(() => `/records/${props.kind}/${props.id}`);
const files = ref<FileRow[]>([]);
const comments = ref<CommentRow[]>([]);
const history = ref<HistoryRow[]>([]);
const loading = ref(false);
const error = ref<string | null>(null);

const uploadName = ref('');
const uploading = ref(false);
const dragging = ref(false);
const fileInput = ref<HTMLInputElement>();
const draft = ref('');
const posting = ref(false);

async function load(which: DrawerTab) {
    loading.value = true;
    error.value = null;
    try {
        if (which === 'files')
            files.value = (await request<{ data: FileRow[] }>('GET', `${base.value}/attachments`)).data;
        if (which === 'comments')
            comments.value = (await request<{ data: CommentRow[] }>('GET', `${base.value}/comments`)).data;
        if (which === 'history')
            history.value = (await request<{ data: HistoryRow[] }>('GET', `${base.value}/history`)).data;
    } catch (failure) {
        error.value = (failure as Error).message;
    } finally {
        loading.value = false;
    }
}

watch(tab, (value) => value && load(value), { immediate: true });

async function upload(list: FileList | null | undefined) {
    if (!list?.length) return;
    uploading.value = true;
    error.value = null;
    try {
        for (const file of Array.from(list)) {
            const form = new FormData();
            form.append('file', file);
            if (uploadName.value.trim()) form.append('name', uploadName.value.trim());
            await request('POST', `${base.value}/attachments`, form);
        }
        uploadName.value = '';
        await load('files');
    } catch (failure) {
        error.value = (failure as Error).message;
    } finally {
        uploading.value = false;
        if (fileInput.value) fileInput.value.value = '';
    }
}

async function removeFile(file: FileRow) {
    if (!confirm(`Remove ${file.file_name}?`)) return;
    await request('DELETE', `/attachments/${file.uuid}`);
    await load('files');
}

async function post() {
    if (!draft.value.trim()) return;
    posting.value = true;
    try {
        await request('POST', `${base.value}/comments`, { body: draft.value });
        draft.value = '';
        await load('comments');
    } catch (failure) {
        error.value = (failure as Error).message;
    } finally {
        posting.value = false;
    }
}

async function removeComment(comment: CommentRow) {
    await request('DELETE', `/comments/${comment.uuid}`);
    await load('comments');
}

const historyByDay = computed(() => {
    const days = new Map<string, HistoryRow[]>();
    for (const entry of history.value) {
        const day = formatDate(entry.at);
        days.set(day, [...(days.get(day) ?? []), entry]);
    }
    return [...days];
});

const size = (bytes: number) =>
    bytes < 1024
        ? `${bytes} B`
        : bytes < 1048576
          ? `${formatNumber(bytes / 1024, 1)} KB`
          : `${formatNumber(bytes / 1048576, 1)} MB`;
const extension = (name: string) => name.split('.').pop()?.slice(0, 4).toUpperCase() ?? 'FILE';

const tabs = [
    { id: 'files', label: 'Attachments', icon: 'attach' },
    { id: 'comments', label: 'Comments', icon: 'list' },
    { id: 'history', label: 'History', icon: 'history' },
] as const;

const onKeydown = (event: KeyboardEvent) => event.key === 'Escape' && (tab.value = null);
onMounted(() => window.addEventListener('keydown', onKeydown));
onBeforeUnmount(() => window.removeEventListener('keydown', onKeydown));
</script>

<template>
    <Teleport to="body">
        <Transition
            enter-from-class="opacity-0"
            leave-to-class="opacity-0"
            enter-active-class="transition"
            leave-active-class="transition"
        >
            <div v-if="tab" class="fixed inset-0 z-[60] bg-shell/30" @click="tab = null" />
        </Transition>
        <Transition
            enter-from-class="translate-x-full"
            leave-to-class="translate-x-full"
            enter-active-class="transition-transform duration-200"
            leave-active-class="transition-transform duration-150"
        >
            <aside
                v-if="tab"
                class="fixed top-0 right-0 bottom-0 z-[61] flex w-full max-w-md flex-col border-l border-line bg-surface shadow-2xl"
                role="dialog"
                :aria-label="title"
            >
                <header class="flex items-start gap-3 border-b border-line px-4 pt-3">
                    <div class="min-w-0 flex-1">
                        <div class="text-[11px] tracking-wide text-muted uppercase">Record</div>
                        <h2 class="truncate text-[15px] font-semibold">{{ title }}</h2>
                        <nav class="-mb-px mt-2 flex gap-1">
                            <button
                                v-for="item in tabs"
                                :key="item.id"
                                :class="
                                    tab === item.id
                                        ? 'border-brand text-brand'
                                        : 'border-transparent text-muted hover:text-fg'
                                "
                                class="flex items-center gap-1.5 border-b-2 px-2 pb-2 text-[13px] font-medium"
                                @click="tab = item.id"
                            >
                                <Icon :name="item.icon" class="size-3.5" />{{ item.label }}
                            </button>
                        </nav>
                    </div>
                    <button
                        class="rounded p-1 text-muted hover:bg-subtle hover:text-fg"
                        title="Close"
                        @click="tab = null"
                    >
                        <Icon name="close" class="size-4" />
                    </button>
                </header>

                <p
                    v-if="error"
                    class="border-b border-rose-500/30 bg-rose-500/10 px-4 py-2 text-xs text-rose-700 dark:text-rose-400"
                >
                    {{ error }}
                </p>

                <!-- Attachments -->
                <div v-if="tab === 'files'" class="flex min-h-0 flex-1 flex-col">
                    <div v-if="canEdit" class="border-b border-line p-4">
                        <input v-model="uploadName" class="input mb-2" placeholder="Description (optional)" />
                        <label
                            :class="dragging ? 'border-brand bg-brand-soft' : 'border-line hover:border-brand/50'"
                            class="flex cursor-pointer flex-col items-center gap-1 rounded-md border-2 border-dashed px-4 py-5 text-center transition-colors"
                            @dragover.prevent="dragging = true"
                            @dragleave="dragging = false"
                            @drop.prevent="
                                dragging = false;
                                upload($event.dataTransfer?.files);
                            "
                        >
                            <Icon name="attach" class="size-5 text-brand" />
                            <span class="text-[13px] font-medium">{{
                                uploading ? 'Uploading…' : 'Drop files or click to upload'
                            }}</span>
                            <span class="text-[11px] text-muted">PDF, Office, images, CSV, ZIP · up to 10 MB</span>
                            <input
                                ref="fileInput"
                                type="file"
                                multiple
                                class="hidden"
                                @change="upload(($event.target as HTMLInputElement).files)"
                            />
                        </label>
                    </div>
                    <ul class="flex-1 overflow-y-auto">
                        <li
                            v-for="file in files"
                            :key="file.id"
                            class="group flex items-center gap-3 border-b border-line px-4 py-2.5"
                        >
                            <span
                                class="flex size-9 shrink-0 items-center justify-center rounded bg-brand-soft text-[9.5px] font-bold text-brand"
                            >
                                {{ extension(file.file_name) }}
                            </span>
                            <a :href="`/attachments/${file.uuid}`" class="min-w-0 flex-1">
                                <span class="block truncate text-[13px] font-medium hover:text-brand hover:underline">{{
                                    file.name
                                }}</span>
                                <span class="block truncate text-[11px] text-muted">
                                    {{ size(file.size) }} · {{ file.uploader ?? 'Unknown' }} ·
                                    {{ formatDateTime(file.created_at) }}
                                </span>
                            </a>
                            <button
                                v-if="canEdit"
                                class="rounded p-1 text-muted opacity-0 group-hover:opacity-100 hover:text-rose-600"
                                title="Remove"
                                @click="removeFile(file)"
                            >
                                <Icon name="trash" class="size-3.5" />
                            </button>
                        </li>
                        <li v-if="!loading && !files.length" class="px-4 py-12 text-center text-xs text-muted">
                            No attachments yet.
                        </li>
                    </ul>
                </div>

                <!-- Comments -->
                <div v-else-if="tab === 'comments'" class="flex min-h-0 flex-1 flex-col">
                    <ul class="flex flex-1 flex-col gap-3 overflow-y-auto p-4">
                        <li
                            v-for="comment in comments"
                            :key="comment.id"
                            :class="comment.mine ? 'items-end' : 'items-start'"
                            class="group flex flex-col"
                        >
                            <span class="mb-0.5 text-[11px] text-muted">
                                {{ comment.mine ? 'You' : (comment.author ?? 'Former user') }} ·
                                {{ formatDateTime(comment.created_at) }}
                            </span>
                            <div class="flex items-center gap-1" :class="{ 'flex-row-reverse': !comment.mine }">
                                <button
                                    v-if="comment.mine || canEdit"
                                    class="rounded p-1 text-muted opacity-0 group-hover:opacity-100 hover:text-rose-600"
                                    title="Delete"
                                    @click="removeComment(comment)"
                                >
                                    <Icon name="trash" class="size-3" />
                                </button>
                                <p
                                    :class="
                                        comment.mine ? 'rounded-br-sm bg-brand text-white' : 'rounded-bl-sm bg-subtle'
                                    "
                                    class="max-w-72 rounded-xl px-3 py-2 text-[13px] whitespace-pre-line"
                                >
                                    {{ comment.body }}
                                </p>
                            </div>
                        </li>
                        <li v-if="!loading && !comments.length" class="m-auto text-xs text-muted">
                            No comments yet. Start the discussion.
                        </li>
                    </ul>
                    <form class="flex gap-2 border-t border-line p-3" @submit.prevent="post">
                        <textarea
                            v-model="draft"
                            rows="2"
                            class="input h-auto flex-1 resize-none py-1.5"
                            placeholder="Write a comment… (Ctrl+Enter to send)"
                            @keydown.ctrl.enter="post"
                            @keydown.meta.enter="post"
                        />
                        <button type="submit" class="btn btn-primary self-end" :disabled="posting || !draft.trim()">
                            Send
                        </button>
                    </form>
                </div>

                <!-- History -->
                <div v-else class="flex-1 overflow-y-auto px-4 py-3">
                    <section v-for="[day, entries] in historyByDay" :key="day" class="mb-4">
                        <h3
                            class="sticky top-0 mb-2 bg-surface py-1 text-[11px] font-semibold tracking-wide text-muted uppercase"
                        >
                            {{ day }}
                        </h3>
                        <ol class="relative ml-1.5 border-l border-line">
                            <li v-for="entry in entries" :key="entry.id" class="relative mb-3 pl-4">
                                <span
                                    :class="entry.level === 'warning' ? 'bg-amber-500' : 'bg-brand'"
                                    class="absolute top-1.5 -left-[4.5px] size-2 rounded-full ring-2 ring-surface"
                                />
                                <div class="flex items-baseline gap-2">
                                    <span class="font-mono text-[11px] text-muted tabular-nums">{{
                                        formatTime(entry.at)
                                    }}</span>
                                    <span class="text-[13px]">{{ entry.message }}</span>
                                </div>
                                <div class="text-[11px] text-muted">
                                    {{ entry.actor ?? 'System' }} · <code>{{ entry.event }}</code>
                                </div>
                            </li>
                        </ol>
                    </section>
                    <p v-if="!loading && !history.length" class="py-12 text-center text-xs text-muted">
                        No history recorded for this record.
                    </p>
                </div>

                <div v-if="loading" class="absolute inset-x-0 top-[6.5rem] h-0.5 overflow-hidden bg-brand-soft">
                    <div class="h-full w-1/3 animate-pulse bg-brand" />
                </div>
            </aside>
        </Transition>
    </Teleport>
</template>
