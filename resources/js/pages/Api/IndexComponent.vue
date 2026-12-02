<script setup lang="ts">
import { DiscordUserInfoProps } from '@/Components/DiscordUserInfo.vue';
import Layout from '@/Layouts/DefaultLayout.vue';
import ApiKeys, { ApiKeyInfo } from '@/pages/Api/Partials/ApiKeys.vue';
import ApiKeysLogin from '@/pages/Api/Partials/ApiKeysLogin.vue';
import ApiOverview from '@/pages/Api/Partials/ApiOverview.vue';
import ApiUsage from '@/pages/Api/Partials/ApiUsage.vue';
import McpSetup from '@/pages/Api/Partials/McpSetup.vue';
import ApiReference from '@/pages/Api/Reference/ApiReference.vue';
import { OpenApiDocument } from '@/utils/openapi';
import { Head } from '@inertiajs/vue3';

defineProps<{
    apiUrl: string;
    openApi: OpenApiDocument | null;
    authenticated: boolean;
    apiKeys: ApiKeyInfo[];
    apiKeyScopes: string[];
    maxApiKeys: number;
    discordUsers: DiscordUserInfoProps[];
}>();
</script>

<template>
    <Head :title="$t('api.heading')" />

    <Layout>
        <ApiOverview />

        <ApiKeys
            v-if="authenticated"
            :api-keys="apiKeys"
            :scopes="apiKeyScopes"
            :max-keys="maxApiKeys"
            :discord-users="discordUsers"
        />
        <ApiKeysLogin v-else />

        <ApiUsage :api-url="apiUrl" :scopes="apiKeyScopes" />

        <ApiReference :spec="openApi" :api-url="apiUrl" />

        <McpSetup :api-url="apiUrl" />
    </Layout>
</template>
