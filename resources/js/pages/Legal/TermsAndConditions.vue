<script setup lang="ts">
import { DateTimeLibraryValue } from '@/classes/DateTimeLibraryValue';
import TimestampPreview from '@/Components/home/table/TimestampPreview.vue';
import { MessageTimestampFormat } from '@/model/message-timestamp-format';
import LegalHeading from '@/pages/Legal/LegalHeading.vue';
import HtCard from '@/Reusable/HtCard.vue';
import LegalLink from '@/pages/Legal/LegalLink.vue';
import HtExternalLink from '@/Reusable/HtExternalLink.vue';
import { Trans } from '@went.tf/laravel-rust-i18n/inertia/vue';
import { LegalSectionIds } from '@/utils/legal';

defineProps<{
    lastUpdated: DateTimeLibraryValue | undefined;
}>();
</script>

<template>
    <HtCard class="legal-card">
        <template #header>
            <LegalHeading :id="LegalSectionIds.TERMS_AND_CONDITIONS" :level="2">
                {{ $t('legal.terms.heading') }}
            </LegalHeading>
            <p v-if="lastUpdated">
                <Trans i18n-key="legal.lastUpdated">
                    <template #t1>
                        <TimestampPreview :ts="lastUpdated" :format="MessageTimestampFormat.LONG_DATE" />
                    </template>
                </Trans>
            </p>
        </template>
        <template #default>
            <section class="legal-section">
                <p>
                    <LegalLink i18n-key="legal.terms.license" href="https://mit-license.org/" />
                </p>
                <p>
                    {{ $t('legal.terms.noAbuse') }}
                </p>
                <p>
                    {{ $t('legal.terms.fuckWeb3') }}
                </p>
                <p>
                    {{ $t('legal.terms.accessRevocation') }}
                </p>
            </section>
        </template>
    </HtCard>
</template>
