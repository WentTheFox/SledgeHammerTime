<script setup lang="ts">
import { route } from '@/utils/route';
import { currentLanguageInject } from '@/injection-keys';
import HtAlert from '@/Reusable/HtAlert.vue';
import { Trans } from '@went.tf/laravel-rust-i18n/inertia/vue';
import { Link } from '@inertiajs/vue3';
import { inject } from 'vue';

defineProps<{
    fallbackLocale: string;
}>();

const currentLanguage = inject(currentLanguageInject);
</script>

<template>
    <HtAlert
        v-if="currentLanguage?.locale !== fallbackLocale"
        type="warning"
        :closable="false"
        class="translations-alert"
    >
        <template #title>
            {{ $t('legal.translations.title') }}
        </template>
        <template #text>
            <Trans i18n-key="legal.translations.text">
                <template #t1="slotProps">
                    <Link :href="route('static_pages.legal', { language: fallbackLocale })">
                        {{ slotProps.text }}
                    </Link>
                </template>
            </Trans>
        </template>
    </HtAlert>
</template>

<style scoped></style>
