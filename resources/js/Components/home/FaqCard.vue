<script setup lang="ts">
import { route } from '@/utils/route';
import HtAlert from '@/Reusable/HtAlert.vue';
import HtButton from '@/Reusable/HtButton.vue';
import HtCard from '@/Reusable/HtCard.vue';
import HtCollapsible from '@/Reusable/HtCollapsible.vue';
import HtExternalLink from '@/Reusable/HtExternalLink.vue';
import { faCaretDown, faCaretRight } from '@fortawesome/free-solid-svg-icons';
import { Trans } from '@went.tf/laravel-rust-i18n/inertia/vue';
import { ref } from 'vue';

export interface FaqEntry {
    identifier: number;
    topic: string;
    body: string;
}

defineProps<{
    faqEntries: FaqEntry[];
}>();

const openIndex = ref<number | null>(null);

const toggle = (index: number) => {
    openIndex.value = openIndex.value === index ? null : index;
};

const formatFaqIdentifier = (identifier: number) =>
    String(identifier)
        .replace(/0*([1-9]|[1-9]\d)$/, '.$1')
        .replace(/0{2}$/, '');
</script>

<template>
    <HtCard class="faq-card">
        <template #header>
            <h2>{{ $t('timestampPicker.faq.title') }}</h2>
        </template>

        <HtAlert type="info" :closable="false">
            <template #text>
                <Trans i18n-key="timestampPicker.faq.description">
                    <template #t1="slotProps">
                        <HtExternalLink :href="route('discord.show')">
                            {{ slotProps.text }}
                        </HtExternalLink>
                    </template>
                </Trans>
            </template>
        </HtAlert>

        <div class="faq-list mt-2">
            <div v-for="(entry, index) in faqEntries" :key="entry.identifier" class="faq-item">
                <HtButton
                    class="faq-toggle"
                    :full-width="true"
                    :allow-overflow="true"
                    justify="start"
                    :aria-expanded="openIndex === index"
                    :pressed="openIndex === index"
                    :icon-start="openIndex === index ? faCaretDown : faCaretRight"
                    @click="toggle(index)"
                >
                    {{ formatFaqIdentifier(entry.identifier) }}) {{ entry.topic }}
                </HtButton>

                <HtCollapsible :visible="openIndex === index" class="mt-0">
                    <div class="faq-body" v-html="entry.body" />
                </HtCollapsible>
            </div>
        </div>
    </HtCard>
</template>
