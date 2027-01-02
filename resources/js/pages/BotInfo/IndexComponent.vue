<script setup lang="ts">
import Layout from '@/Layouts/DefaultLayout.vue';
import { BotCommand } from '@/model/discord';
import BotInfoCard from '@/pages/BotInfo/BotInfoCard.vue';
import CommandsReference from '@/pages/BotInfo/CommandsReference.vue';
import WebhookDeliveryStats, { WebhookDeliveryStatsPoint } from '@/pages/BotInfo/WebhookDeliveryStats.vue';
import { BotCommandTranslation, getBotCommandTranslationKey } from '@/utils/translation';
import { route } from '@/utils/route';
import { Head } from '@inertiajs/vue3';
import { useIntervalFn } from '@vueuse/core';
import { computed, onMounted, ref } from 'vue';

const props = defineProps<{
    discordAppId: string | null;
    commands: BotCommand[];
    commandTranslations: BotCommandTranslation[];
    webhookDeliveryStatsWindowHours: number;
}>();

const webhookDeliveryStats = ref<WebhookDeliveryStatsPoint[] | null>(null);
const webhookDeliveryStatsRefreshIntervalMs = 30_000;

const fetchWebhookDeliveryStats = async () => {
    try {
        const response = await fetch(route('webhook_delivery_stats.show'), { headers: { accept: 'application/json' } });
        webhookDeliveryStats.value = (await response.json()) as WebhookDeliveryStatsPoint[];
    } catch {
        webhookDeliveryStats.value ??= [];
    }
};

onMounted(fetchWebhookDeliveryStats);
// Keeps the chart live while the page is left open, without the visitor having to reload
useIntervalFn(fetchWebhookDeliveryStats, webhookDeliveryStatsRefreshIntervalMs);

const translationsByKey = computed(() =>
    Object.fromEntries(
        props.commandTranslations.map((translation) => [getBotCommandTranslationKey(translation), translation.value]),
    ),
);
</script>

<template>
    <Head :title="$t('botInfo.heading')" />

    <Layout>
        <BotInfoCard :discord-app-id="discordAppId" />

        <WebhookDeliveryStats :stats="webhookDeliveryStats" :window-hours="webhookDeliveryStatsWindowHours" />

        <CommandsReference :commands="commands" :translations="translationsByKey" />
    </Layout>
</template>
