<script setup lang="ts">
import { Trans, useTranslation } from '@went.tf/laravel-rust-i18n/inertia/vue';

const { t, transChoice, locale } = useTranslation();

const labels = ['date', 'time', 'dateAndTime', 'timezone'];
const counts = [0, 1, 2, 5];
</script>

<template>
    <main class="mx-auto flex min-h-screen max-w-2xl flex-col gap-6 p-8 text-zinc-700">
        <h1 class="text-2xl font-semibold">Localization ({{ locale() }})</h1>

        <p>{{ t('timestampPicker.howTo', { syntaxColName: 'Syntax' }) }}</p>

        <p>
            <Trans i18n-key="profile.intro">
                <template #t1="{ text }">
                    <a href="/settings" class="underline">{{ text }}</a>
                </template>
            </Trans>
        </p>

        <ul class="list-disc pl-6">
            <li v-for="label in labels" :key="label">{{ t(`timestampPicker.picker.label.${label}`) }}</li>
        </ul>

        <ul class="list-disc pl-6">
            <li v-for="count in counts" :key="count">
                {{ transChoice('profile.apiKeys.create.expiresInDays', count) }}
            </li>
        </ul>
    </main>
</template>
