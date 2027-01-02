<script setup lang="ts">
import type { DiscordUserInfoProps } from '@/Components/DiscordUserInfo.vue';
import DefaultLayout from '@/Layouts/DefaultLayout.vue';
import type { UserSettings } from '@/model/user-settings';
import AppSettingsCard from '@/pages/Settings/AppSettingsCard.vue';
import UserSettingsForm, { type UserSettingsFormBotTranslations } from '@/pages/Settings/UserSettingsForm.vue';
import HtCard from '@/Reusable/HtCard.vue';
import HtCardForms from '@/Reusable/HtCardForms.vue';
import { Head } from '@inertiajs/vue3';

defineProps<{
    userSettings: Array<{
        user: DiscordUserInfoProps;
        settings: Partial<UserSettings>;
    }>;
    defaultSettings: UserSettings;
    formatOptions?: string[];
    columnsOptions?: string[];
    botTranslations: UserSettingsFormBotTranslations;
}>();
</script>

<template>
    <Head :title="$t('botSettings.title')" />

    <DefaultLayout>
        <AppSettingsCard />

        <HtCard>
            <HtCardForms>
                <UserSettingsForm
                    v-for="entry in userSettings"
                    :key="entry.user.id"
                    :entry="entry"
                    :default-settings="defaultSettings"
                    :format-options="formatOptions"
                    :columns-options="columnsOptions"
                    :bot-translations="botTranslations"
                />
            </HtCardForms>
        </HtCard>
    </DefaultLayout>
</template>
