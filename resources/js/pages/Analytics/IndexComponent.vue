<script setup lang="ts">
import Layout from '@/Layouts/DefaultLayout.vue';
import AnalyticsCards, { AnalyticsCardsProps } from '@/pages/Analytics/AnalyticsCards.vue';
import HtLoadingIndicator from '@/Reusable/HtLoadingIndicator.vue';
import { Head } from '@inertiajs/vue3';
import { route } from '@/utils/route';
import { onMounted, ref } from 'vue';

// The page HTML is cached, so the data comes from its own request instead of Inertia props
const data = ref<AnalyticsCardsProps | null>(null);
const failed = ref(false);

onMounted(async () => {
    try {
        const response = await fetch(route('analytics.data'), { headers: { accept: 'application/json' } });
        if (!response.ok) {
            throw new Error('The analytics could not be loaded');
        }
        data.value = (await response.json()) as AnalyticsCardsProps;
    } catch {
        failed.value = true;
    }
});
</script>

<template>
    <Head :title="$t('analytics.heading')" />

    <Layout>
        <AnalyticsCards
            v-if="data"
            :last-updated="data.lastUpdated"
            :window-days="data.windowDays"
            :daily-totals="data.dailyTotals"
            :locale-breakdown="data.localeBreakdown"
            :route-breakdown="data.routeBreakdown"
        />
        <HtLoadingIndicator v-else-if="!failed" />
    </Layout>
</template>
