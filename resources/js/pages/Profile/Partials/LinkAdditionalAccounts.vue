<script setup lang="ts">
import ConnectedAccountsHeading from '@/pages/Profile/Partials/ConnectedAccountsHeading.vue';
import HtCard from '@/Reusable/HtCard.vue';
import HtLinkButton from '@/Reusable/HtLinkButton.vue';
import { route } from '@/utils/route';
import { faDiscord } from '@fortawesome/free-brands-svg-icons';
</script>

<template>
    <HtCard>
        <template #header>
            <h2>
                {{ $t('profile.accounts.linkAdditional.heading') }}
            </h2>
        </template>
        <template #default>
            <p class="mt-1 mb-3">
                {{ $t('profile.accounts.linkAdditional.description') }}
            </p>

            <section class="mb-3">
                <ConnectedAccountsHeading service="discord" />
                <p class="mb-3">
                    {{ $t('profile.accounts.linkAdditional.discord.description') }}
                </p>

                <HtLinkButton
                    color="primary"
                    :icon-start="faDiscord"
                    :href="route('auth.redirect', { provider: 'discord-auth' })"
                    :external="true"
                >
                    {{ $t('profile.accounts.linkAdditional.discord.authorize') }}
                </HtLinkButton>
            </section>

            <section>
                <ConnectedAccountsHeading service="crowdin" />
                <p class="mb-3">
                    {{ $t('profile.accounts.linkAdditional.crowdin.description') }}
                </p>

                <HtLinkButton color="success" :href="route('auth.redirect', { provider: 'crowdin' })" :external="true">
                    {{ $t('profile.accounts.linkAdditional.crowdin.authorize') }}
                </HtLinkButton>
            </section>
        </template>
    </HtCard>
</template>
