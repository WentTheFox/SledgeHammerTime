<script setup lang="ts">
import Layout from '@/Layouts/DefaultLayout.vue';
import LegalInfoSections from '@/pages/Legal/LegalInfoSections.vue';
import TranslationsAlert from '@/pages/Legal/TranslationsAlert.vue';
import HtCard from '@/Reusable/HtCard.vue';
import { Head } from '@inertiajs/vue3';

// The language that has every string; the others fall back to it
const fallbackLocale = 'en';
</script>

<template>
    <Head :title="$t('global.nav.legal')" />

    <Layout>
        <HtCard>
            <template #header>
                <h1>{{ $t('global.nav.legal') }}</h1>
            </template>
        </HtCard>

        <TranslationsAlert :fallback-locale="fallbackLocale" />

        <LegalInfoSections />
    </Layout>
</template>
