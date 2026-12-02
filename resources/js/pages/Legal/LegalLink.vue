<script setup lang="ts">
import HtExternalLink from '@/Reusable/HtExternalLink.vue';
import { Trans } from '@went.tf/laravel-rust-i18n/inertia/vue';

defineProps<{
    i18nKey: string;
    href: string;
}>();
</script>

<template>
    <Trans :i18n-key="i18nKey as never">
        <template #t1="slotProps">
            <HtExternalLink :href="href">{{ slotProps.text }}</HtExternalLink>
        </template>
    </Trans>
</template>
