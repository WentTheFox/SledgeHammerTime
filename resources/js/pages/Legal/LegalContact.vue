<script setup lang="ts">
import { route } from '@/utils/route';
import LegalHeading from '@/pages/Legal/LegalHeading.vue';
import HtCard from '@/Reusable/HtCard.vue';
import HtExternalLink from '@/Reusable/HtExternalLink.vue';
import { Trans } from '@went.tf/laravel-rust-i18n/inertia/vue';
import { LegalSectionIds } from '@/utils/legal';
import { usePage } from '@inertiajs/vue3';
import { computed } from 'vue';

const page = usePage();
const developerContactUrl = computed(() => page.props.developerUrl ?? '');
</script>

<template>
    <HtCard class="legal-card">
        <template #header>
            <LegalHeading :id="LegalSectionIds.CONTACT" :level="2">
                {{ $t('legal.contact.heading') }}
            </LegalHeading>
        </template>

        <section class="legal-section">
            <p>
                <Trans i18n-key="legal.contact.whereToContact">
                    <template #t1="slotProps">
                        <HtExternalLink :href="route('discord.show')">
                            {{ slotProps.text }}
                        </HtExternalLink>
                    </template>
                    <template #t3="slotProps">
                        <HtExternalLink :href="developerContactUrl">
                            {{ slotProps.text }}
                        </HtExternalLink>
                    </template>
                </Trans>
            </p>
        </section>
    </HtCard>
</template>
