<script setup lang="ts">
import PageIcon from '@/Components/PageIcon.vue';
import HtAlert from '@/Reusable/HtAlert.vue';
import HtCard from '@/Reusable/HtCard.vue';
import { PageName } from '@/utils/pages';
import { route } from '@/utils/route';
import { Link } from '@inertiajs/vue3';
import { Trans } from '@went.tf/laravel-rust-i18n/inertia/vue';
</script>

<template>
    <HtCard>
        <template #header>
            <h1>
                <PageIcon :page="PageName.Settings" class="me-1" />
                {{ $t('botSettings.title') }}
            </h1>
        </template>

        <template #default>
            <p class="mt-1 mb-3">
                {{ $t('botSettings.description') }}
            </p>

            <HtAlert :closable="false" type="info">
                <template #text>
                    <p class="mb-3 content-link-style">
                        <Trans i18n-key="botSettings.learnMore">
                            <template #t1="slotProps">
                                <Link :href="route('static_pages.add_bot', {})">
                                    {{ slotProps.text }}
                                </Link>
                            </template>
                        </Trans>
                    </p>
                </template>
            </HtAlert>
        </template>
    </HtCard>
</template>
