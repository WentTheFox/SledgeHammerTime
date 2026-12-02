<script setup lang="ts">
import TimestampTable from '@/Components/home/table/TimestampTable.vue';
import TimestampPicker from '@/Components/home/TimestampPicker.vue';
import { localSettingsInject } from '@/injection-keys';
import HtAlert from '@/Reusable/HtAlert.vue';
import HtCard from '@/Reusable/HtCard.vue';
import { useTranslation } from '@went.tf/laravel-rust-i18n/inertia/vue';
import { computed, inject, onMounted, ref } from 'vue';

const { t, tag } = useTranslation();
const settings = inject(localSettingsInject);
const mounted = ref(false);

const handleHowToClose = () => {
    settings?.setHideHowTo(true);
};

// The setting defaults to null when unset and would display the alert element during SSR without this
const showHowTo = computed(() => (settings?.hideHowTo === null ? mounted.value : !settings?.hideHowTo));

const syntaxColName = computed(() => {
    const originalText = t('timestampPicker.table.syntaxColumn');
    // Lowercase column name in text only for this language
    if (tag() === 'pt-BR') {
        return originalText.toLowerCase();
    }
    return originalText;
});

onMounted(() => {
    mounted.value = true;
});
</script>

<template>
    <HtAlert v-if="showHowTo" type="info" @close="handleHowToClose">
        <template #title>
            {{ $t('global.seoDescription') }}
        </template>
        <template #text>
            {{ $t('timestampPicker.howTo', { syntaxColName }) }}
        </template>
    </HtAlert>

    <HtCard>
        <h1 class="visually-hidden">
            {{ $t('global.seoDescription') }}
        </h1>

        <TimestampPicker />

        <TimestampTable />
    </HtCard>
</template>
