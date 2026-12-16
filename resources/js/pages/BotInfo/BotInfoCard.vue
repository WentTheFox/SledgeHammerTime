<script setup lang="ts">
import PageIcon from '@/Components/PageIcon.vue';
import { useLanguageParams } from '@/composables/useLanguageParams';
import { useUserInfo } from '@/composables/useUserInfo';
import AddAppLinks from '@/pages/AddApp/AddAppLinks.vue';
import HtCard from '@/Reusable/HtCard.vue';
import HtCopyableText from '@/Reusable/HtCopyableText.vue';
import HtLinkButton from '@/Reusable/HtLinkButton.vue';
import HtOptimizedImage from '@/Reusable/HtOptimizedImage.vue';
import { PageName } from '@/utils/pages';
import { route } from '@/utils/route';
import { faDiscord } from '@fortawesome/free-brands-svg-icons';
import { faExternalLink } from '@fortawesome/free-solid-svg-icons';
import usefulLinksBotDark from '@img/useful-links/dark/bot.png';
import usefulLinksBotLight from '@img/useful-links/light/bot.png';
import { Link } from '@inertiajs/vue3';
import { Trans } from '@went.tf/laravel-rust-i18n/inertia/vue';

const { user } = useUserInfo();
const languageParams = useLanguageParams();

defineProps<{ discordAppId: string | null }>();
</script>

<template>
    <HtCard class="bot-info">
        <template #header>
            <HtOptimizedImage class="bot-info-image theme-dark-image" :src="usefulLinksBotDark" />
            <HtOptimizedImage class="bot-info-image theme-light-image" :src="usefulLinksBotLight" />
            <h1>
                <PageIcon :page="PageName.BotInfo" class="me-1" />
                {{ $t('botInfo.heading') }}
            </h1>
        </template>

        <p class="mb-3">
            {{ $t('botInfo.description') }}
        </p>
        <p class="mb-3">
            <Trans v-if="user" i18n-key="botInfo.customizeSettingsAuthenticated">
                <template #t1="slotProps">
                    <Link :href="route('settings.edit', languageParams())" :async="false">
                        {{ slotProps.text }}
                    </Link>
                </template>
            </Trans>
            <Trans v-else i18n-key="botInfo.customizeSettingsGuest">
                <template #t1="slotProps">
                    <a :href="route('auth.redirect', { provider: 'discord' })">
                        {{ slotProps.text }}
                    </a>
                </template>
                <template #t3="slotProps">
                    <a :href="route('settings.edit', languageParams())">
                        {{ slotProps.text }}
                    </a>
                </template>
            </Trans>
        </p>
        <p class="mb-3">
            {{ $t('botInfo.addAppLead') }}
        </p>

        <AddAppLinks :horizontal="true" :open-in-new-tab="true" />
        <p class="mt-3 mb-3">
            {{ $t('botInfo.appDiscoveryLead') }}
        </p>
        <HtLinkButton
            v-if="discordAppId"
            :href="'https://discord.com/discovery/applications/' + discordAppId"
            :external="true"
            :target-blank="true"
            color="primary"
            :icon-start="faDiscord"
            :icon-end="faExternalLink"
        >
            {{ $t('botInfo.appDiscoveryCta') }}
        </HtLinkButton>
        <p class="mt-3 mb-3">
            {{ $t('botInfo.shareableLink') }}
        </p>
        <HtCopyableText :data="route('static_pages.add_bot', {}, true)" :monospace="false" />
    </HtCard>
</template>
