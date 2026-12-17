<script setup lang="ts">
import type { CrowdinUserInfoProps } from '@/Components/CrowdinUserInfo.vue';
import type { DiscordUserInfoProps } from '@/Components/DiscordUserInfo.vue';
import type { GithubUserInfoProps } from '@/Components/GithubUserInfo.vue';
import DefaultLayout from '@/Layouts/DefaultLayout.vue';
import type { ContributorCredit } from '@/model/contributor-credit';
import ContributorCredits from '@/pages/Profile/Partials/ContributorCredits.vue';
import ConnectedAccounts from '@/pages/Profile/Partials/ConnectedAccounts.vue';
import DeleteUserForm from '@/pages/Profile/Partials/DeleteUserForm.vue';
import LinkAdditionalAccounts from '@/pages/Profile/Partials/LinkAdditionalAccounts.vue';
import ProfileInfoCard from '@/pages/Profile/Partials/ProfileInfoCard.vue';
import TranslationCreditsOverrides from '@/pages/Profile/Partials/TranslationCreditsOverrides.vue';
import UpdateProfileInformationForm from '@/pages/Profile/Partials/UpdateProfileInformationForm.vue';
import { Head } from '@inertiajs/vue3';

defineProps<{
    discordUsers: DiscordUserInfoProps[];
    crowdinUsers: CrowdinUserInfoProps[];
    githubUsers: GithubUserInfoProps[];
    githubLinkingEnabled: boolean;
    contributorCredits: ContributorCredit[];
}>();
</script>

<template>
    <Head :title="$t('profile.title')" />

    <DefaultLayout>
        <ProfileInfoCard />

        <UpdateProfileInformationForm />

        <TranslationCreditsOverrides :crowdin-users="crowdinUsers" :discord-users="discordUsers" />

        <ContributorCredits :credits="contributorCredits" :crowdin-users="crowdinUsers" :discord-users="discordUsers" />

        <ConnectedAccounts :discord-users="discordUsers" :crowdin-users="crowdinUsers" :github-users="githubUsers" />

        <LinkAdditionalAccounts :github-linking-enabled="githubLinkingEnabled" />

        <DeleteUserForm />
    </DefaultLayout>
</template>
