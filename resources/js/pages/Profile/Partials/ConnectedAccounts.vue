<script setup lang="ts">
import DiscordUserInfo, { type DiscordUserInfoProps } from '@/Components/DiscordUserInfo.vue';
import ConnectedAccountsHeading from '@/pages/Profile/Partials/ConnectedAccountsHeading.vue';
import HtAlert from '@/Reusable/HtAlert.vue';
import HtCard from '@/Reusable/HtCard.vue';

defineProps<{
    discordUsers: DiscordUserInfoProps[];
}>();
</script>

<template>
    <HtCard>
        <template #header>
            <h2>{{ $t('profile.accounts.heading') }}</h2>
        </template>
        <template #default>
            <p class="mt-1 mb-3">
                {{ $t('profile.accounts.description') }}
            </p>

            <section v-if="discordUsers.length > 0" class="connected-accounts-section">
                <ConnectedAccountsHeading service="discord" />
                <DiscordUserInfo v-for="info of discordUsers" v-bind="info" :key="info.id" />
            </section>
            <HtAlert v-else type="info" :closable="false">
                <template #text>
                    {{ $t('profile.accounts.noConnectedAccounts') }}
                </template>
            </HtAlert>
        </template>
    </HtCard>
</template>
