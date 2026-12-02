<script setup lang="ts">
import PageIcon from '@/Components/PageIcon.vue';
import { useLanguageParams } from '@/composables/useLanguageParams';
import HtCard from '@/Reusable/HtCard.vue';
import { PageName } from '@/utils/pages';
import { route } from '@/utils/route';
import { Link } from '@inertiajs/vue3';
import { Trans } from '@went.tf/laravel-rust-i18n/inertia/vue';

const languageParams = useLanguageParams();
</script>

<template>
    <HtCard>
        <template #header>
            <h1>
                <PageIcon :page="PageName.Profile" class="me-1" />
                {{ $t('profile.title') }}
            </h1>
        </template>
        <template #default>
            <p class="content-link-style">
                <Trans i18n-key="profile.intro">
                    <template #t1="slotProps">
                        <Link :href="route('settings.edit', languageParams())">
                            {{ slotProps.text }}
                        </Link>
                    </template>
                </Trans>
            </p>
        </template>
    </HtCard>
</template>
