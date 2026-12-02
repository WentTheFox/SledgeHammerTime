<script setup lang="ts">
import HtExternalLink from '@/Reusable/HtExternalLink.vue';
import { Trans } from '@went.tf/laravel-rust-i18n/inertia/vue';
</script>

<template>
    <Trans i18n-key="legal.privacy.notAffiliated">
        <template #t1>
            <HtExternalLink href="https://discord.com/company">
                <sup>[*]</sup>
            </HtExternalLink>
        </template>
        <template #t3>
            <HtExternalLink href="https://en.wikipedia.org/wiki/U_Can%27t_Touch_This">
                <sup>[**]</sup>
            </HtExternalLink>
        </template>
    </Trans>
</template>
