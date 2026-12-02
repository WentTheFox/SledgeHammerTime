<script setup lang="ts">
import HtCard from '@/Reusable/HtCard.vue';
import HtLinkButton from '@/Reusable/HtLinkButton.vue';
import { route } from '@/utils/route';
</script>

<template>
    <HtCard>
        <template #header>
            <h2>{{ $t('profile.apiKeys.heading') }}</h2>
        </template>

        <p class="mt-1 mb-3">
            {{ $t('api.keys.loginPrompt') }}
        </p>
        <HtLinkButton
            color="primary"
            :href="route('auth.redirect', { provider: 'discord' })"
            :external="true"
            :target-blank="false"
        >
            {{ $t('actions.log_in') }}
        </HtLinkButton>
    </HtCard>
</template>
