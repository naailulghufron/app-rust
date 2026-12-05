<script setup lang="ts">
import { Form, Head, usePage } from '@inertiajs/vue3';

import type { SharedProps } from '../../types';

const name = usePage<SharedProps>().props.name;
</script>

<template>
    <Head title="Sign in" />

    <div class="flex min-h-screen flex-col">
        <header class="flex h-11 items-center gap-2 bg-shell px-4 text-white">
            <span class="flex size-6 items-center justify-center rounded-sm bg-brand text-[11px] font-bold">
                {{ name.charAt(0) }}
            </span>
            <span class="text-[13px] font-semibold">{{ name }}</span>
        </header>

        <div class="flex flex-1 items-center justify-center p-4">
            <div class="panel w-full max-w-[340px] shadow-sm">
                <div class="border-b border-line px-5 py-3">
                    <h1 class="text-[15px] font-semibold">Sign in</h1>
                    <p class="text-xs text-muted">Enter your credentials to continue</p>
                </div>

                <Form
                    v-slot="{ errors, processing }"
                    action="/login"
                    method="post"
                    :reset-on-error="['password']"
                    class="flex flex-col gap-3 px-5 py-4"
                >
                    <label class="flex flex-col gap-1">
                        <span class="label">Email</span>
                        <input
                            type="email"
                            name="email"
                            required
                            autofocus
                            autocomplete="email"
                            :class="{ 'border-rose-500': errors.email }"
                            class="input h-8"
                        />
                        <span v-if="errors.email" class="text-[11.5px] text-rose-600">{{ errors.email }}</span>
                    </label>

                    <label class="flex flex-col gap-1">
                        <span class="label">Password</span>
                        <input
                            type="password"
                            name="password"
                            required
                            autocomplete="current-password"
                            class="input h-8"
                        />
                        <span v-if="errors.password" class="text-[11.5px] text-rose-600">{{ errors.password }}</span>
                    </label>

                    <label class="flex items-center gap-2 text-xs text-muted">
                        <input type="checkbox" name="remember" value="1" class="size-3.5 accent-brand" />
                        Keep me signed in
                    </label>

                    <button type="submit" :disabled="processing" class="btn btn-primary mt-1 h-8 w-full text-[13px]">
                        {{ processing ? 'Signing in…' : 'Sign in' }}
                    </button>
                </Form>
            </div>
        </div>
    </div>
</template>
