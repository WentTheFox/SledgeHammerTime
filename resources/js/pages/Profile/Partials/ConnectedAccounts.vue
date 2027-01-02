<script setup lang="ts">
import CrowdinUserInfo, { type CrowdinUserInfoProps } from '@/Components/CrowdinUserInfo.vue';
import DiscordUserInfo, { type DiscordUserInfoProps } from '@/Components/DiscordUserInfo.vue';
import GithubUserInfo, { type GithubUserInfoProps } from '@/Components/GithubUserInfo.vue';
import ConnectedAccountsHeading from '@/pages/Profile/Partials/ConnectedAccountsHeading.vue';
import UnlinkConnectedAccount from '@/pages/Profile/Partials/UnlinkConnectedAccount.vue';
import HtAlert from '@/Reusable/HtAlert.vue';
import HtCard from '@/Reusable/HtCard.vue';
import { computed } from 'vue';

const props = defineProps<{
    discordUsers: DiscordUserInfoProps[];
    crowdinUsers: CrowdinUserInfoProps[];
    githubUsers: GithubUserInfoProps[];
}>();

const connectedAccountCount = computed(
    () => props.discordUsers.length + props.crowdinUsers.length + props.githubUsers.length,
);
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
                <div class="account-list">
                    <div v-for="info of discordUsers" :key="info.id" class="account-list-item">
                        <DiscordUserInfo v-bind="info" />
                        <UnlinkConnectedAccount
                            provider="discord"
                            :account-id="info.id"
                            :account-name="info.name"
                            :disabled="discordUsers.length <= 1"
                        />
                    </div>
                </div>
            </section>
            <section v-if="crowdinUsers.length > 0" class="connected-accounts-section">
                <ConnectedAccountsHeading service="crowdin" />
                <div class="account-list">
                    <div v-for="info of crowdinUsers" :key="info.id" class="account-list-item">
                        <CrowdinUserInfo v-bind="info" />
                        <UnlinkConnectedAccount
                            provider="crowdin"
                            :account-id="info.id"
                            :account-name="info.fullName || info.username"
                        />
                    </div>
                </div>
            </section>
            <section v-if="githubUsers.length > 0" class="connected-accounts-section">
                <ConnectedAccountsHeading service="github" />
                <div class="account-list">
                    <div v-for="info of githubUsers" :key="info.id" class="account-list-item">
                        <GithubUserInfo v-bind="info" />
                        <UnlinkConnectedAccount
                            provider="github"
                            :account-id="info.id"
                            :account-name="info.name || info.login"
                        />
                    </div>
                </div>
            </section>
            <HtAlert v-if="connectedAccountCount === 0" type="info" :closable="false">
                <template #text>
                    {{ $t('profile.accounts.noConnectedAccounts') }}
                </template>
            </HtAlert>
        </template>
    </HtCard>
</template>
