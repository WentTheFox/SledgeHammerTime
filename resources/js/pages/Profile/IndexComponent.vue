<script setup lang="ts">
import type { CrowdinUserInfoProps } from '@/Components/CrowdinUserInfo.vue';
import type { DiscordUserInfoProps } from '@/Components/DiscordUserInfo.vue';
import DefaultLayout from '@/Layouts/DefaultLayout.vue';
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
}>();
</script>

<template>
    <Head :title="$t('profile.title')" />

    <DefaultLayout>
        <ProfileInfoCard />

        <UpdateProfileInformationForm />

        <ConnectedAccounts :discord-users="discordUsers" :crowdin-users="crowdinUsers" />

        <TranslationCreditsOverrides :crowdin-users="crowdinUsers" :discord-users="discordUsers" />

        <LinkAdditionalAccounts />

        <DeleteUserForm />
    </DefaultLayout>
</template>
